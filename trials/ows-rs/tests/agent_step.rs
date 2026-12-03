// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The registered function `agent` against a stub intake (st010-the-agent-step).
//!
//! The stub answers as the operator's intake was read to: 202 and an id of its
//! own, the same for an item it has seen. The tests send the agent's replies.

mod support;

use std::fs;
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ows_trial::{Agent, Document, Replies, Run, Runner, Settings};
use serde_json::{Value, json};
use support::{Answer, Stub, until};
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::sync::Notify;

const ONE_STEP: &str = include_str!("../documents/agent-step.yaml");
const REQUESTS: &str = "/channels/requests";

/// A runner with its reply endpoint, and a stub intake.
struct Trial {
    intake: Stub,
    runner: Runner,
    replies: Arc<Replies>,
    endpoint: String,
    _dir: TempDir,
}

impl Trial {
    async fn new() -> Self {
        let intake = Stub::serve().await;
        intake.set(REQUESTS, Answer::With(202, json!({"item": "4f2c"})));
        let replies = Arc::new(Replies::default());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}/channels/replies", listener.local_addr().unwrap());
        let router = replies.router();
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let dir = TempDir::new().unwrap();
        let runner = Runner::open(
            &dir.path().join("runs.db"),
            Settings {
                agent: Some(Agent::new("trial-runner", replies.clone())),
                ..Settings::default()
            },
        )
        .unwrap();
        Self {
            intake,
            runner,
            replies,
            endpoint,
            _dir: dir,
        }
    }

    async fn start(&self, document: &Document, topic: &str) -> Run {
        self.runner
            .start(document, json!({"intake": self.intake.url, "topic": topic}))
            .await
            .unwrap()
    }

    /// The id in the item of `topic`, once it was sent.
    async fn item(&self, topic: &str) -> String {
        let find = || {
            self.intake
                .bodies(REQUESTS)
                .iter()
                .find(|item| item["input"]["topic"] == topic)
                .map(|item| item["id"].as_str().unwrap().to_string())
        };
        until(&format!("the item of {topic}"), async || find().is_some()).await;
        find().unwrap()
    }
}

/// Sends a reply as an agent's output channel does.
async fn reply(endpoint: &str, body: &Value) -> u16 {
    reqwest::Client::new()
        .post(endpoint)
        .json(body)
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

fn written(id: &str, text: &str) -> Value {
    json!({"id": id, "state": "Written", "output": {"text": text}})
}

#[tokio::test]
async fn the_switch_takes_the_branch_of_the_state_that_came_back() {
    let trial = Trial::new().await;
    let document = trial.runner.load(ONE_STEP).unwrap();

    let run = trial.start(&document, "tides").await;
    let instance = run.id.clone().unwrap();
    let id = trial.item("tides").await;
    assert_eq!(id, format!("{instance}#draft"));
    let sent = trial.intake.sent(REQUESTS);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].root.as_deref(), Some("trial-runner"));
    assert_eq!(sent[0].body, json!({"id": id, "input": {"topic": "tides"}}));
    assert_eq!(reply(&trial.endpoint, &written(&id, "The sea")).await, 202);
    assert_eq!(
        run.wait().await.unwrap(),
        json!({"result": "accepted", "text": "The sea"})
    );

    let run = trial.start(&document, "dragons").await;
    let id = trial.item("dragons").await;
    let refused = json!({"id": id, "state": "Refused", "output": null});
    assert_eq!(reply(&trial.endpoint, &refused).await, 202);
    assert_eq!(
        run.wait().await.unwrap(),
        json!({"result": "refused", "state": "Refused"})
    );
}

#[tokio::test]
async fn a_reply_that_comes_before_the_posts_answer_is_not_lost() {
    let trial = Trial::new().await;
    let release = Arc::new(Notify::new());
    trial.intake.set(REQUESTS, Answer::When(release.clone()));
    let document = trial.runner.load(ONE_STEP).unwrap();

    let run = trial.start(&document, "tides").await;
    let id = trial.item("tides").await;
    assert_eq!(reply(&trial.endpoint, &written(&id, "early")).await, 202);
    release.notify_one();
    assert_eq!(run.wait().await.unwrap()["text"], "early");
}

#[tokio::test]
async fn two_instances_wait_at_once_and_each_gets_its_own_reply() {
    let trial = Trial::new().await;
    let document = trial.runner.load(ONE_STEP).unwrap();

    let first = trial.start(&document, "one").await;
    let second = trial.start(&document, "two").await;
    let (one, two) = (trial.item("one").await, trial.item("two").await);
    assert_ne!(one, two);
    assert_eq!(trial.replies.waiting(), 2);

    assert_eq!(reply(&trial.endpoint, &written(&two, "second")).await, 202);
    assert_eq!(second.wait().await.unwrap()["text"], "second");
    assert_eq!(trial.replies.waiting(), 1);
    assert_eq!(reply(&trial.endpoint, &written(&one, "first")).await, 202);
    assert_eq!(first.wait().await.unwrap()["text"], "first");
}

#[tokio::test]
async fn the_first_reply_is_the_steps_and_a_later_one_changes_nothing() {
    let trial = Trial::new().await;
    // A step that asks for its id again, as one in a retry does, is given the
    // same reply and sends nothing.
    let document = trial
        .runner
        .load(
            r"
document: { dsl: '1.0.3', namespace: trial, name: again, version: '0.1.0' }
do:
  - once:
      call: agent
      with: &step
        intake: ${ $context.intake }
        channel: requests
        step: draft
        input: '${ {topic: $context.topic} }'
  - pause:
      wait: { milliseconds: 300 }
  - again:
      call: agent
      with: *step
",
        )
        .unwrap();

    let run = trial.start(&document, "tides").await;
    let id = trial.item("tides").await;
    assert_eq!(reply(&trial.endpoint, &written(&id, "first")).await, 202);
    assert_eq!(reply(&trial.endpoint, &written(&id, "later")).await, 202);
    assert_eq!(
        run.wait().await.unwrap(),
        json!({"state": "Written", "output": {"text": "first"}})
    );
    assert_eq!(trial.intake.bodies(REQUESTS).len(), 1);
}

#[tokio::test]
async fn a_step_with_no_reply_ends_in_a_timeout_its_catch_receives() {
    let trial = Trial::new().await;
    let document = trial
        .runner
        .load(
            r"
document: { dsl: '1.0.3', namespace: trial, name: silent, version: '0.1.0' }
do:
  - attempt:
      try:
        - draft:
            call: agent
            with:
              intake: ${ $context.intake }
              channel: requests
              step: draft
              input: '${ {topic: $context.topic} }'
            timeout: { after: { milliseconds: 200 } }
      catch:
        errors:
          with: { status: 408 }
        as: error
        do:
          - late:
              set: { result: late, type: '${ $error.type }' }
",
        )
        .unwrap();

    let run = trial.start(&document, "tides").await;
    let id = trial.item("tides").await;
    assert_eq!(
        run.wait().await.unwrap(),
        json!({
            "result": "late",
            "type": "https://open-workflow-specification.org/spec/1.0.0/errors/timeout"
        })
    );
    assert_eq!(trial.replies.waiting(), 0, "the wait is closed");
    // The reply that comes after all is taken, and no step has a use for it.
    assert_eq!(reply(&trial.endpoint, &written(&id, "late")).await, 202);
}

#[tokio::test]
async fn an_item_the_intake_does_not_take_is_an_error_with_its_status() {
    let trial = Trial::new().await;
    let refusal = json!({"error": "the root is not an emitter of the channel"});
    trial.intake.set(REQUESTS, Answer::With(403, refusal));
    let document = trial.runner.load(ONE_STEP).unwrap();

    let error = trial
        .start(&document, "tides")
        .await
        .wait()
        .await
        .unwrap_err();
    assert_eq!(error.problem.status, 403);
    assert!(error.problem.detail.unwrap().contains("not an emitter"));
    assert_eq!(trial.replies.waiting(), 0, "the wait is closed");
}

#[tokio::test]
async fn a_post_that_is_no_reply_is_refused() {
    let trial = Trial::new().await;
    let no_state = json!({"id": "i#draft", "output": null});
    assert_eq!(reply(&trial.endpoint, &no_state).await, 400);
}

/// The command over the one-step document, and the address its replies go to.
struct Started {
    child: Child,
    endpoint: String,
}

async fn command(dir: &TempDir) -> Started {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ows-trial"))
        .arg("run")
        .arg(dir.path().join("document.yaml"))
        .arg("--input")
        .arg(dir.path().join("input.json"))
        .arg("--store")
        .arg(dir.path().join("runs.db"))
        .args(["--listen", "127.0.0.1:0"])
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let line = lines.next_line().await.unwrap().unwrap();
    let address = line.strip_prefix("ows-trial: replies on ").unwrap();
    let endpoint = format!("http://{address}/channels/replies");
    tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
    Started { child, endpoint }
}

#[tokio::test]
async fn a_step_repeated_by_a_resumed_run_sends_the_same_id() {
    let intake = Stub::serve().await;
    intake.set(REQUESTS, Answer::With(202, json!({"item": "4f2c"})));
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("document.yaml"), ONE_STEP).unwrap();
    let input = json!({"intake": intake.url, "topic": "tides"});
    fs::write(dir.path().join("input.json"), input.to_string()).unwrap();

    let mut killed = command(&dir).await;
    intake.received(REQUESTS, 1).await;
    killed.child.kill().await.unwrap();

    let resumed = command(&dir).await;
    intake.received(REQUESTS, 2).await;
    let items = intake.bodies(REQUESTS);
    assert_eq!(items[0], items[1], "the item of both posts");

    // The agent ran twice, and each run replies.
    let id = items[0]["id"].as_str().unwrap();
    assert_eq!(reply(&resumed.endpoint, &written(id, "first")).await, 202);
    let ended = resumed.child.wait_with_output().await.unwrap();
    assert!(ended.status.success());
    let output: Value = serde_json::from_slice(&ended.stdout).unwrap();
    assert_eq!(output, json!({"result": "accepted", "text": "first"}));
}

/// `trial.sh long-wait` runs this by name. If it fails, the trial stops
/// (st010-the-agent-step R1.5).
#[tokio::test]
#[ignore = "takes five minutes"]
async fn a_wait_of_five_minutes_holds() {
    let trial = Trial::new().await;
    let document = trial.runner.load(ONE_STEP).unwrap();

    let started = Instant::now();
    let long = trial.start(&document, "long").await;
    let id = trial.item("long").await;
    // Other instances go on while it waits.
    for minute in 1..=5 {
        let topic = format!("minute {minute}");
        let short = trial.start(&document, &topic).await;
        let other = trial.item(&topic).await;
        assert_eq!(reply(&trial.endpoint, &written(&other, &topic)).await, 202);
        assert_eq!(short.wait().await.unwrap()["text"], topic);
        assert_eq!(trial.replies.waiting(), 1, "the long step waits");
        tokio::time::sleep(Duration::from_mins(1)).await;
    }
    assert_eq!(trial.replies.waiting(), 1, "the long step waits");
    let waited = started.elapsed();
    assert!(waited >= Duration::from_mins(5));
    assert_eq!(reply(&trial.endpoint, &written(&id, "at last")).await, 202);
    assert_eq!(
        long.wait().await.unwrap(),
        json!({"result": "accepted", "text": "at last"})
    );
    println!("the agent function waited {waited:?} and took the reply");
}
