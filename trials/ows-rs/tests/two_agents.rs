// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The document of the runs on kind, against stubs of the Kubernetes API and of
//! the operator's intake (st012-two-agents-on-kind R1.6 to R1.8).

mod support;

use std::fs;

use serde_json::{Value, json};
use support::api::Api;
use support::served::Served;
use support::{Answer, Stub};

const DOCUMENT: &str = include_str!("../documents/two-agents.yaml");
const DRAFTS: &str = "/channels/drafts";
const PRINTS: &str = "/channels/prints";

struct Trial {
    api: Api,
    intake: Stub,
}

impl Trial {
    async fn new(ready_on: u32) -> Self {
        let api = Api::serve(ready_on).await;
        let intake = Stub::serve().await;
        for channel in [DRAFTS, PRINTS] {
            intake.set(channel, Answer::With(202, json!({"item": "4f2c"})));
        }
        let document = DOCUMENT
            .replace("https://kubernetes.default.svc", &api.url)
            .replace("http://drafter-drafts.NAMESPACE.svc:8080", &intake.url)
            .replace("http://printer-prints.NAMESPACE.svc:8080", &intake.url)
            .replace("NAMESPACE", "trial")
            .replace("delay: { seconds: 1 }", "delay: { milliseconds: 20 }")
            .replace("count: 60", "count: 4");
        fs::write(api.file("document.yaml"), document).unwrap();
        Self { api, intake }
    }

    async fn serve(&self) -> Served {
        let secret = format!("token={}", self.api.file("token").display());
        let authority = self.api.file("ca.crt").display().to_string();
        let variables = [
            ("OWS_TRIAL_ALLOW_HOSTS", "127.0.0.1"),
            ("OWS_TRIAL_SECRETS", &secret),
            ("SSL_CERT_FILE", &authority),
        ];
        Served::start(self.api.dir.path(), &variables).await
    }

    /// Waits for the `count`th item of `channel` and answers it.
    async fn item(&self, channel: &str, count: usize) -> Value {
        self.intake.received(channel, count).await;
        self.intake.bodies(channel)[count - 1].clone()
    }
}

fn input(text: &str) -> Value {
    json!({"text": text, "seconds": "0"})
}

#[tokio::test]
async fn the_second_agents_output_is_the_instances() {
    let trial = Trial::new(2).await;
    let served = trial.serve().await;
    let id = served.instance(&input("hello")).await;

    let draft = trial.item(DRAFTS, 1).await;
    assert_eq!(
        draft,
        json!({"id": format!("{id}#draft"), "input": {"do": "write", "key": id, "text": "hello"}})
    );
    assert_eq!(trial.api.agents(), ["drafter", "printer"]);
    let text = json!({"text": "HELLO"});
    served.reply(&format!("{id}#draft"), "Drafted", text).await;
    assert_eq!(
        trial.item(PRINTS, 1).await,
        json!({"id": format!("{id}#print"), "input": {"text": "HELLO", "seconds": "0"}})
    );
    let printed = json!({"printed": "*** HELLO ***"});
    served
        .reply(&format!("{id}#print"), "Printed", printed)
        .await;

    let instance = served.ended(&id).await;
    assert_eq!(
        instance["output"],
        json!({"result": "printed", "text": "*** HELLO ***"}),
        "{instance}"
    );
    assert!(trial.api.agents().is_empty());
    assert_eq!(trial.intake.bodies(DRAFTS).len(), 1);
}

#[tokio::test]
async fn the_first_agents_work_is_undone_when_the_second_fails() {
    let trial = Trial::new(1).await;
    let served = trial.serve().await;
    let id = served.instance(&input("jam")).await;
    trial.item(DRAFTS, 1).await;
    let text = json!({"text": "JAM"});
    served.reply(&format!("{id}#draft"), "Drafted", text).await;
    trial.item(PRINTS, 1).await;
    let jammed = json!({"jammed": "JAM"});
    served.reply(&format!("{id}#print"), "Jammed", jammed).await;

    assert_eq!(
        trial.item(DRAFTS, 2).await,
        json!({"id": format!("{id}#undo"), "input": {"do": "withdraw", "key": id, "text": ""}})
    );
    let withdrawn = json!({"withdrawn": id});
    served
        .reply(&format!("{id}#undo"), "Withdrawn", withdrawn)
        .await;
    let instance = served.ended(&id).await;
    assert_eq!(
        instance["output"],
        json!({
            "result": "undone", "why": "The printer jammed",
            "undo": "Withdrawn", "output": {"withdrawn": id}
        }),
        "{instance}"
    );
    assert!(trial.api.agents().is_empty());
}

#[tokio::test]
async fn agents_that_are_there_already_are_neither_created_nor_deleted() {
    let trial = Trial::new(1).await;
    let served = trial.serve().await;
    let there = json!({"text": "hello", "seconds": "0", "there": true});
    let id = served.instance(&there).await;
    trial.item(DRAFTS, 1).await;
    let text = json!({"text": "HELLO"});
    served.reply(&format!("{id}#draft"), "Drafted", text).await;
    trial.item(PRINTS, 1).await;
    let printed = json!({"printed": "*** HELLO ***"});
    served
        .reply(&format!("{id}#print"), "Printed", printed)
        .await;
    let instance = served.ended(&id).await;
    assert_eq!(instance["output"]["result"], "printed", "{instance}");
    assert!(trial.api.calls().is_empty());
}

#[tokio::test]
async fn an_agent_that_is_never_ready_ends_the_instance_and_leaves_none_behind() {
    let trial = Trial::new(0).await;
    let served = trial.serve().await;
    let id = served.instance(&input("hello")).await;
    let instance = served.ended(&id).await;
    assert_eq!(
        instance["output"],
        json!({"result": "refused", "state": "Absent", "why": "The agent did not become Ready"}),
        "{instance}"
    );
    assert!(trial.intake.bodies(DRAFTS).is_empty());
    // The second was never created, and its delete finds nothing.
    let calls = trial.api.calls();
    assert_eq!(calls[calls.len() - 2..], ["DELETE 200", "DELETE 404"]);
}

#[tokio::test]
async fn a_service_killed_during_the_print_repeats_the_print_and_nothing_before_it() {
    let trial = Trial::new(1).await;
    let killed = trial.serve().await;
    let id = killed.instance(&input("hello")).await;
    trial.item(DRAFTS, 1).await;
    let text = json!({"text": "HELLO"});
    killed.reply(&format!("{id}#draft"), "Drafted", text).await;
    trial.item(PRINTS, 1).await;
    killed.kill().await;

    let served = trial.serve().await;
    let again = trial.item(PRINTS, 2).await;
    assert_eq!(again, trial.intake.bodies(PRINTS)[0]);
    let printed = json!({"printed": "*** HELLO ***"});
    served
        .reply(&format!("{id}#print"), "Printed", printed)
        .await;
    let instance = served.ended(&id).await;
    assert_eq!(
        instance["output"],
        json!({"result": "printed", "text": "*** HELLO ***"}),
        "{instance}"
    );
    assert_eq!(trial.intake.bodies(DRAFTS).len(), 1);
    assert!(trial.api.agents().is_empty());
}
