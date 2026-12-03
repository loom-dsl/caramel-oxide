// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The runner as a service, over HTTP and in a process of its own
//! (st012-two-agents-on-kind R1.3 and R1.4).

mod support;

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};
use support::served::{Served, Starting};
use support::{Answer, Stub};
use tempfile::TempDir;

const ONE_STEP: &str = include_str!("../documents/agent-step.yaml");
const REQUESTS: &str = "/channels/requests";

/// A document and a store in a directory, and a stub intake.
struct Trial {
    intake: Stub,
    dir: TempDir,
}

impl Trial {
    async fn new(document: &str) -> Self {
        let intake = Stub::serve().await;
        intake.set(REQUESTS, Answer::With(202, json!({"item": "4f2c"})));
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("document.yaml"), document).unwrap();
        Self { intake, dir }
    }

    async fn serve(&self) -> Served {
        Served::start(self.dir.path(), &[]).await
    }

    async fn start(&self, served: &Served, topic: &str) -> String {
        let input = json!({"intake": self.intake.url, "topic": topic});
        served.instance(&input).await
    }

    /// The topics the agent was sent, in the order of the instances `ids`.
    fn topics(&self, ids: &[&String]) -> Vec<Value> {
        let items = self.intake.bodies(REQUESTS);
        let topic = |id: &&String| {
            let of = items
                .iter()
                .find(|item| item["id"] == format!("{id}#draft"));
            of.unwrap()["input"]["topic"].clone()
        };
        ids.iter().map(topic).collect()
    }
}

#[tokio::test]
async fn an_instance_is_started_and_read_by_its_id() {
    let trial = Trial::new(ONE_STEP).await;
    let served = trial.serve().await;
    assert_eq!(served.get("/api/lifecycle/health").await.0, 200);

    let id = trial.start(&served, "tides").await;
    trial.intake.received(REQUESTS, 1).await;
    assert_eq!(trial.topics(&[&id]), ["tides"]);
    // A post names the root the operator gave the service.
    let root = trial.intake.sent(REQUESTS)[0].root.clone();
    assert_eq!(root.as_deref(), Some("workflow-runner"));
    let instance = served.read(&id).await;
    assert_eq!(instance["id"], json!(id));
    assert_eq!(instance["phase"], "running");
    assert_eq!(instance.get("output"), None);

    let step = format!("{id}#draft");
    served
        .reply(&step, "Written", json!({"text": "The sea"}))
        .await;
    assert_eq!(
        served.ended(&id).await,
        json!({
            "id": id, "phase": "completed",
            "output": {"result": "accepted", "text": "The sea"}
        })
    );
    assert_eq!(served.get("/instances/another").await.0, 404);
}

#[tokio::test]
async fn an_instance_that_fails_gives_its_error() {
    let trial = Trial::new(ONE_STEP).await;
    trial.intake.set(REQUESTS, Answer::With(503, json!("full")));
    let served = trial.serve().await;

    let id = trial.start(&served, "tides").await;
    let instance = served.ended(&id).await;
    assert_eq!(instance["phase"], "faulted");
    assert_eq!(instance["error"]["status"], 503);
    assert_eq!(instance.get("output"), None);
}

#[tokio::test]
async fn an_input_the_document_refuses_starts_no_instance() {
    let trial = Trial::new(
        r"
document: { dsl: '1.0.3', namespace: trial, name: typed, version: '0.1.0' }
input:
  schema:
    format: json
    document: { type: object, required: [topic] }
do:
  - answer:
      set: { topic: '${ .topic }' }
",
    )
    .await;
    let served = trial.serve().await;

    let (status, answer) = served.post("/instances", &json!({})).await;
    assert_eq!(status, 400);
    assert_eq!(answer["error"]["status"], 400, "{answer}");
    let no_json = reqwest::Client::new()
        .post(format!("{}/instances", served.url))
        .body("topic")
        .send();
    assert_eq!(no_json.await.unwrap().status(), 400);
    // The one after it gets its own id and its own end.
    let id = served.instance(&json!({"topic": "tides"})).await;
    assert_eq!(served.ended(&id).await["output"], json!({"topic": "tides"}));
}

#[tokio::test]
async fn two_instances_in_flight_end_each_with_its_own_output() {
    let trial = Trial::new(ONE_STEP).await;
    let served = trial.serve().await;

    let one = trial.start(&served, "one").await;
    let two = trial.start(&served, "two").await;
    trial.intake.received(REQUESTS, 2).await;
    assert_eq!(trial.topics(&[&one, &two]), ["one", "two"]);
    for id in [&one, &two] {
        assert_eq!(served.read(id).await["phase"], "running");
    }

    let second = json!({"text": "second"});
    served
        .reply(&format!("{two}#draft"), "Written", second)
        .await;
    assert_eq!(served.ended(&two).await["output"]["text"], "second");
    assert_eq!(served.read(&one).await["phase"], "running");
    let first = json!({"text": "first"});
    served
        .reply(&format!("{one}#draft"), "Written", first)
        .await;
    assert_eq!(served.ended(&one).await["output"]["text"], "first");
}

#[tokio::test]
async fn a_service_started_again_resumes_the_unfinished_and_answers_for_the_finished() {
    let trial = Trial::new(ONE_STEP).await;
    let killed = trial.serve().await;
    let finished = trial.start(&killed, "zero").await;
    let text = json!({"text": "done"});
    trial.intake.received(REQUESTS, 1).await;
    killed
        .reply(&format!("{finished}#draft"), "Written", text)
        .await;
    let before = killed.ended(&finished).await;
    let one = trial.start(&killed, "one").await;
    let two = trial.start(&killed, "two").await;
    trial.intake.received(REQUESTS, 3).await;
    killed.kill().await;

    let served = trial.serve().await;
    assert_eq!(served.read(&finished).await, before);
    // Both send their items again, with the ids they had.
    trial.intake.received(REQUESTS, 5).await;
    let items = trial.intake.bodies(REQUESTS);
    for item in &items[1..3] {
        assert!(items[3..].contains(item), "{item} is sent again");
    }
    for (id, topic) in [(&two, "two"), (&one, "one")] {
        assert_eq!(served.read(id).await["phase"], "running");
        let text = json!({"text": topic});
        served.reply(&format!("{id}#draft"), "Written", text).await;
        let output = served.ended(id).await["output"].clone();
        assert_eq!(output, json!({"result": "accepted", "text": topic}));
    }
}

#[tokio::test]
async fn one_service_at_a_time_has_the_store() {
    let trial = Trial::new(ONE_STEP).await;
    let first = trial.serve().await;
    let id = trial.start(&first, "tides").await;
    trial.intake.received(REQUESTS, 1).await;

    // The pod that replaces another starts while that one is ending.
    let mut second = Starting::spawn(trial.dir.path(), &[]);
    second.says("another runner has").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(trial.intake.bodies(REQUESTS).len(), 1, "it resumed nothing");

    assert!(first.end().await.success());
    let second = second.serves().await;
    trial.intake.received(REQUESTS, 2).await;
    let text = json!({"text": "late"});
    second.reply(&format!("{id}#draft"), "Written", text).await;
    assert_eq!(second.ended(&id).await["output"]["text"], "late");
}
