// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! An agent's lifecycle against a stub of the Kubernetes API
//! (st011-an-agents-lifecycle), run through the command, since the client reads
//! its authorities from the process's environment.

mod support;

use std::fs;
use std::process::{Output, Stdio};

use serde_json::{Value, json};
use support::api::{Api, TOKEN};
use support::until;
use tokio::process::{Child, Command};

const DOCUMENT: &str = include_str!("../documents/agent-lifecycle.yaml");

/// The lifecycle document, its input, and the API it calls.
struct Trial {
    api: Api,
}

impl Trial {
    async fn new(ready_on: u32) -> Self {
        let trial = Self {
            api: Api::serve(ready_on).await,
        };
        fs::write(trial.api.file("document.yaml"), DOCUMENT).unwrap();
        trial.input(false);
        trial
    }

    /// Writes the document's input.
    fn input(&self, fail: bool) {
        let images = json!({
            "runtime": "registry/agent-core@sha256:1",
            "conformance-task": "registry/conformance-task@sha256:2",
            "conformance-shared": "registry/conformance-shared@sha256:3",
            "agent-core-tools": "registry/agent-core-tools@sha256:4",
        });
        let input = json!({
            "api": self.api.url, "namespace": "trial", "name": "one", "images": images, "fail": fail,
        });
        fs::write(self.api.file("input.json"), input.to_string()).unwrap();
    }

    fn command(&self) -> Command {
        let file = |name: &str| self.api.file(name);
        let mut command = Command::new(env!("CARGO_BIN_EXE_ows-trial"));
        command
            .arg("run")
            .arg(file("document.yaml"))
            .arg("--input")
            .arg(file("input.json"))
            .arg("--store")
            .arg(file("runs.db"))
            .args(["--allow-host", "127.0.0.1", "--secret"])
            .arg(format!("token={}", file("token").display()))
            .env("SSL_CERT_FILE", file("ca.crt"))
            .kill_on_drop(true)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    async fn run(&self) -> Output {
        self.command().output().await.unwrap()
    }

    fn spawn(&self) -> Child {
        self.command().spawn().unwrap()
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
async fn an_agent_is_created_awaited_used_and_deleted() {
    let trial = Trial::new(3).await;
    assert_eq!(
        output(&trial.run().await),
        json!({"result": "used", "generation": 1})
    );
    assert_eq!(
        trial.api.calls(),
        ["POST 201", "GET 200", "GET 200", "GET 200", "DELETE 200"]
    );
    // The token is in no record of the run.
    let store = fs::read(trial.api.file("runs.db")).unwrap();
    assert!(!store.windows(TOKEN.len()).any(|at| at == TOKEN.as_bytes()));
}

#[tokio::test]
async fn an_agent_is_deleted_after_a_catch_too() {
    let trial = Trial::new(1).await;
    trial.input(true);
    assert_eq!(
        output(&trial.run().await),
        json!({"result": "failed", "why": "The work on the agent failed", "status": 500})
    );
    assert_eq!(trial.api.calls().last().unwrap(), "DELETE 200");
    assert!(trial.api.agents().is_empty());
}

#[tokio::test]
async fn a_count_of_attempts_that_runs_out_is_an_error() {
    let trial = Trial::new(0).await;
    let short = DOCUMENT
        .replace("delay: { seconds: 1 }", "delay: { milliseconds: 20 }")
        .replace("count: 60", "count: 4");
    assert_ne!(short, DOCUMENT);
    fs::write(trial.api.file("document.yaml"), short).unwrap();

    assert_eq!(
        output(&trial.run().await),
        json!({"result": "failed", "why": "The agent did not become Ready", "status": 504})
    );
    // The first read and four attempts more.
    let reads = trial
        .api
        .calls()
        .iter()
        .filter(|call| *call == "GET 200")
        .count();
    assert_eq!(reads, 5);
    assert_eq!(trial.api.calls().last().unwrap(), "DELETE 200");
}

#[tokio::test]
async fn a_resumed_run_passes_over_a_repeated_create_and_a_repeated_delete() {
    // Killed while it awaits the Agent, which is there.
    let trial = Trial::new(0).await;
    let mut killed = trial.spawn();
    until("a read of the Agent", async || trial.api.calls().len() >= 2).await;
    killed.kill().await.unwrap();
    trial.api.cluster.lock().unwrap().ready_on = 1;
    assert_eq!(output(&trial.run().await)["result"], "used");
    let calls = trial.api.calls();
    assert_eq!(calls.iter().filter(|call| *call == "POST 409").count(), 1);
    assert_eq!(calls.iter().filter(|call| *call == "POST 201").count(), 1);

    // An Agent that is gone before the document deletes it.
    let trial = Trial::new(0).await;
    let mut running = trial.spawn();
    until("a read of the Agent", async || trial.api.calls().len() >= 2).await;
    running.kill().await.unwrap();
    trial.input(false);
    let gone = DOCUMENT.replace(
        "/agents/\" + $context.name }\n                authentication",
        "/agents/gone\" }\n                authentication",
    );
    assert_ne!(gone, DOCUMENT);
    fs::write(trial.api.file("document.yaml"), gone).unwrap();
    trial.api.cluster.lock().unwrap().ready_on = 1;
    assert_eq!(output(&trial.run().await)["result"], "used");
    assert_eq!(trial.api.calls().last().unwrap(), "DELETE 404");
}

#[tokio::test]
async fn the_apis_certificate_is_checked_and_the_token_is_asked_for() {
    // Without the cluster's authority no request is made, nor with another's.
    let trial = Trial::new(1).await;
    let another = Trial::new(1).await;
    let mut without = trial.command();
    without.env_remove("SSL_CERT_FILE");
    let mut wrong = trial.command();
    wrong.env("SSL_CERT_FILE", another.api.file("ca.crt"));
    for mut command in [without, wrong] {
        let refused = command.output().await.unwrap();
        assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
        assert!(trial.api.calls().is_empty());
    }

    // With another token the API refuses.
    let trial = Trial::new(1).await;
    fs::write(trial.api.file("token"), "another").unwrap();
    assert_eq!(trial.run().await.status.code(), Some(1));
    assert_eq!(trial.api.calls(), ["POST 401", "DELETE 401"]);
}
