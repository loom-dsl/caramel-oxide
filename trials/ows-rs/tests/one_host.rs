// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The command over documents on one host
//! (st009-the-runner-on-one-host R1.3 and R1.4).

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::{Output, Stdio};

use ows_core::{ExecutionRecord, Phase};
use ows_stores::SqliteExecutionStore;
use serde_json::{Value, json};
use support::{Answer, Stub, until};
use tempfile::TempDir;
use tokio::process::{Child, Command};

/// A document, its input, and its store, and the command over them.
struct Host {
    dir: TempDir,
    document: PathBuf,
}

impl Host {
    fn new(document: &str, input: &Value) -> Self {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("document.yaml");
        fs::write(&path, document).unwrap();
        fs::write(dir.path().join("input.json"), input.to_string()).unwrap();
        Self {
            dir,
            document: path,
        }
    }

    /// The one-host document of the trial, with an order of `quantity`.
    fn one_host(stub: &Stub, quantity: u32) -> Self {
        Self::new(
            include_str!("../documents/one-host.yaml"),
            &json!({"stub": stub.url, "order": "o-1", "quantity": quantity}),
        )
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ows-trial"));
        command
            .arg("run")
            .arg(&self.document)
            .arg("--input")
            .arg(self.dir.path().join("input.json"))
            .arg("--store")
            .arg(self.store_path())
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn store_path(&self) -> PathBuf {
        self.dir.path().join("runs.db")
    }

    /// Starts the command and leaves it running.
    fn spawn(&self) -> Child {
        self.command()
            .args(["--allow-host", "127.0.0.1"])
            .spawn()
            .unwrap()
    }

    /// Runs the command to its end.
    async fn run(&self) -> Output {
        self.spawn().wait_with_output().await.unwrap()
    }

    async fn records(&self) -> Vec<ExecutionRecord> {
        SqliteExecutionStore::open(self.store_path())
            .unwrap()
            .all_records()
            .await
            .unwrap()
    }

    /// Waits until the store says the task at `index` of the top level is next.
    async fn next_is(&self, index: u64) {
        until(&format!("the checkpoint before task {index}"), async || {
            // The command may hold the database's lock, or not have made it yet.
            let Ok(store) = SqliteExecutionStore::open(self.store_path()) else {
                return false;
            };
            let Ok(records) = store.all_records().await else {
                return false;
            };
            records
                .first()
                .is_some_and(|record| record.pointer["next"] == index)
        })
        .await;
    }
}

fn output(ran: &Output) -> Value {
    assert!(ran.status.success(), "{}", stderr(ran));
    serde_json::from_slice(&ran.stdout).unwrap()
}

fn stderr(ran: &Output) -> String {
    String::from_utf8_lossy(&ran.stderr).into_owned()
}

#[tokio::test]
async fn each_branch_of_the_switch_runs_to_the_end() {
    for (quantity, lane) in [(3, "parcel"), (30, "freight")] {
        let stub = Stub::serve().await;
        stub.set("/orders", Answer::With(200, json!({"state": "taken"})));
        stub.set("/receipts", Answer::With(200, json!({"receipt": "r-1"})));
        let host = Host::one_host(&stub, quantity);

        assert_eq!(output(&host.run().await), json!({"receipt": "r-1"}));
        assert_eq!(
            stub.bodies("/orders"),
            [json!({"order": "o-1", "lane": lane})]
        );
        assert_eq!(
            stub.bodies("/receipts"),
            [json!({"order": "o-1", "result": {"state": "taken"}})]
        );
        assert_eq!(host.records().await[0].phase, Phase::Completed);
    }
}

#[tokio::test]
async fn the_catch_is_taken_when_the_stub_answers_the_error_it_names() {
    let stub = Stub::serve().await;
    stub.set("/orders", Answer::With(503, json!({})));
    let host = Host::one_host(&stub, 3);

    output(&host.run().await);
    assert_eq!(
        stub.bodies("/receipts"),
        [json!({"order": "o-1", "result": {"state": "refused", "status": 503}})]
    );
}

#[tokio::test]
async fn an_error_the_catch_does_not_name_ends_the_run() {
    let stub = Stub::serve().await;
    stub.set("/orders", Answer::With(500, json!({})));
    let host = Host::one_host(&stub, 3);

    let failed = host.run().await;
    assert_eq!(failed.status.code(), Some(1), "{}", stderr(&failed));
    assert!(stderr(&failed).contains(r#""status":500"#));
    assert!(stub.bodies("/receipts").is_empty());
    assert_eq!(host.records().await[0].phase, Phase::Faulted);

    // A failed run has ended, so the next start is a new one.
    stub.set("/orders", Answer::With(200, json!({})));
    output(&host.run().await);
    assert_eq!(host.records().await.len(), 2);
}

#[tokio::test]
async fn no_host_is_called_unless_the_command_allows_it() {
    let stub = Stub::serve().await;
    let host = Host::one_host(&stub, 3);

    let refused = host.command().output().await.unwrap();
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(stub.bodies("/orders").is_empty());
}

#[tokio::test]
async fn a_run_killed_between_two_tasks_does_not_repeat_the_one_that_finished() {
    let stub = Stub::serve().await;
    let host = Host::new(
        r#"
document: { dsl: '1.0.3', namespace: trial, name: between, version: '0.1.0' }
do:
  - first:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/first" }' }
  - between:
      wait: { seconds: 3 }
  - second:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/second" }' }
"#,
        &json!({"stub": stub.url}),
    );

    let mut killed = host.spawn();
    host.next_is(1).await;
    killed.kill().await.unwrap();
    assert!(stub.bodies("/second").is_empty());

    let resumed = host.run().await;
    output(&resumed);
    assert!(stderr(&resumed).contains("resume run"));
    assert_eq!(stub.bodies("/first").len(), 1);
    assert_eq!(stub.bodies("/second").len(), 1);

    let records = host.records().await;
    assert_eq!(records.len(), 1, "the resumed run keeps its id");
    assert_eq!(records[0].phase, Phase::Completed);
}

#[tokio::test]
async fn a_run_killed_inside_a_task_repeats_that_task_and_no_other() {
    let stub = Stub::serve().await;
    stub.set("/orders", Answer::With(200, json!({"state": "taken"})));
    stub.set("/receipts", Answer::Hold);
    let host = Host::one_host(&stub, 3);

    let mut killed = host.spawn();
    stub.received("/receipts", 1).await;
    killed.kill().await.unwrap();

    stub.set("/receipts", Answer::With(200, json!({"receipt": "r-1"})));
    assert_eq!(output(&host.run().await), json!({"receipt": "r-1"}));
    assert_eq!(stub.bodies("/orders").len(), 1);
    let receipt = json!({"order": "o-1", "result": {"state": "taken"}});
    assert_eq!(stub.bodies("/receipts"), [receipt.clone(), receipt]);
}

#[tokio::test]
async fn a_run_its_own_timeout_ended_is_not_resumed() {
    let stub = Stub::serve().await;
    stub.set("/slow", Answer::Hold);
    let host = Host::new(
        r#"
document: { dsl: '1.0.3', namespace: trial, name: late, version: '0.1.0' }
timeout: { after: { seconds: 1 } }
do:
  - earlier:
      wait: { milliseconds: 300 }
  - slow:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/slow" }' }
"#,
        &json!({"stub": stub.url}),
    );

    let late = host.run().await;
    assert_eq!(late.status.code(), Some(1), "{}", stderr(&late));
    assert!(stderr(&late).contains(r#""status":408"#));
    assert_eq!(host.records().await[0].phase, Phase::Faulted);

    stub.set("/slow", Answer::With(200, json!({})));
    let next = host.run().await;
    output(&next);
    assert!(stderr(&next).contains("start run"), "{}", stderr(&next));
    assert_eq!(host.records().await.len(), 2);
}
