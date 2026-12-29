// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! The smoke test: a machine composed of two templates, and one that talks with
//! a model, run from scripted results, have the records that the core's own
//! tests of them fix on the native target. The declarations and those records
//! are compiled in.

use std::time::Duration;

use caramel_oxide::check::check_texts;
use caramel_oxide::engine::chat::ChatEnd;
use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::json::{self, Value};
use caramel_oxide::engine::{Engine, Finished, Outcome, Request, Step};

/// A file of the core's scripted run tests, its text compiled in.
macro_rules! native {
    ($path:literal) => {
        include_str!(concat!(
            "../../../caramel-oxide/tests/ft002_the_scripted_run/",
            $path
        ))
    };
}

/// The profile of two templates, and every file it reaches.
const DESK: [(&str, &str); 7] = [
    ("profile.yaml", native!("desk/profile.yaml")),
    ("selection.yaml", native!("desk/selection.yaml")),
    ("words.yaml", native!("desk/words.yaml")),
    ("types.yaml", native!("desk/types.yaml")),
    ("machine.yaml", native!("desk/machine.yaml")),
    ("inspect.yaml", native!("desk/inspect.yaml")),
    ("ship.yaml", native!("desk/ship.yaml")),
];

/// What the programs of the run's two exec steps print.
const OUTPUTS: [&str; 2] = [r#"{"weight": 3.5, "to": "Ana"}"#, "sent to Ana\n"];

/// The snapshot of that run's record on the native target.
const SENT: &str =
    native!("snapshots/ft002_the_scripted_run__composed__an_order_is_sent_by_both_templates.snap");

/// The profile of a conversation, and every file it reaches.
const TALK: [(&str, &str); 7] = [
    ("profile.yaml", native!("talk/profile.yaml")),
    ("selection.yaml", native!("talk/selection.yaml")),
    ("words.yaml", native!("talk/words.yaml")),
    ("types.yaml", native!("talk/types.yaml")),
    ("model.yaml", native!("talk/model.yaml")),
    ("dialect.yaml", native!("talk/dialect.yaml")),
    ("machine.yaml", native!("talk/machine.yaml")),
];

/// What the model replies, and what the program of each call prints.
const REPLIES: &str = native!("talk/conversation.json");

/// The snapshot of that run's record on the native target.
const TALKED: &str = native!(
    "snapshots/ft002_the_scripted_run__conversation__a_conversation_goes_through_both_parts_of_a_machine.snap"
);

/// Runs a profile to its end with what `host` gives for each request, and holds
/// its record to a snapshot.
fn run(
    texts: &[(&str, &str)],
    request: Option<&[u8]>,
    mut host: impl FnMut(Request) -> Outcome,
    snapshot: &str,
) -> Finished {
    let set = check_texts(texts).expect("the set is clean");
    let agent = set.agent("profile.yaml").expect("the profile has an agent");
    let mut engine = Engine::new(agent, request).expect("the engine runs it");
    let finished = loop {
        match engine.next_step() {
            Step::Finished(finished) => break finished,
            Step::Effect(effect) => {
                let given = engine.resume(effect.id, host(effect.request), Duration::ZERO);
                given.expect("the outcome is what the engine waits for");
            }
        }
    };
    // Its head ends in a line of its own.
    let (_, native) = snapshot
        .trim_start_matches("---\n")
        .split_once("\n---\n")
        .expect("a snapshot has a head");
    assert_eq!(engine.record().to_string().trim_end(), native.trim_end());
    finished
}

/// The end of a program that did what it should.
fn printed(output: &str) -> Outcome {
    Outcome::Exec(ExecEnd::Exited {
        status: 0,
        output: output.as_bytes().to_vec(),
    })
}

#[test]
fn a_scripted_run_has_the_native_record() {
    let mut outputs = OUTPUTS.iter();
    let host = |_| printed(outputs.next().expect("the run has two exec steps"));
    let finished = run(&DESK, Some(b"an order"), host, SENT);
    assert_eq!(finished.report(), b"sent to Ana\n");
}

#[test]
fn a_conversation_has_the_native_record() {
    let replies = json::parse(REPLIES).expect("the replies are JSON");
    let mut replies = replies.as_array().expect("a list").iter();
    let mut prints = "Echo a text.";
    let mut asked = 0;
    let host = |request| match request {
        Request::Chat(_) => {
            let reply = replies.next().expect("the model is asked once for each");
            prints = reply["prints"].as_str().unwrap_or_default();
            asked += 1;
            let reply: &Value = &reply["reply"];
            let body = format!(r#"{{"message": {{"content": {}}}}}"#, json::json(reply));
            Outcome::Chat(ChatEnd::Answered {
                status: 200,
                body: body.into_bytes(),
            })
        }
        _ => printed(prints),
    };
    run(&TALK, None, host, TALKED);
    assert_eq!(asked, 11);
}
