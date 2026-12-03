// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The smoke test: a machine composed of two templates, run from scripted
//! results, has the record that the core's own test of it fixes on the native
//! target. The declarations and that record are compiled in.

use std::time::Duration;

use caramel_oxide::check::check_texts;
use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::{Engine, Outcome, Step};

/// A file of the core's scripted run tests, its text compiled in.
macro_rules! native {
    ($path:literal) => {
        include_str!(concat!(
            "../../../caramel-oxide/tests/ft002_the_scripted_run/",
            $path
        ))
    };
}

/// The profile and every file it reaches.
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

/// The snapshot of the native run's record, after a head that ends in a line of
/// its own.
const SNAPSHOT: &str =
    native!("snapshots/ft002_the_scripted_run__composed__an_order_is_sent_by_both_templates.snap");

#[test]
fn a_scripted_run_has_the_native_record() {
    let set = check_texts(&DESK).expect("the set is clean");
    let agent = set.agent("profile.yaml").expect("the profile has an agent");
    let mut engine = Engine::new(agent, Some(b"an order")).expect("the engine runs it");
    let mut outputs = OUTPUTS.iter();
    let finished = loop {
        match engine.next_step() {
            Step::Finished(finished) => break finished,
            Step::Effect(effect) => {
                let output = outputs.next().expect("the run has two exec steps");
                let end = ExecEnd::Exited {
                    status: 0,
                    output: output.as_bytes().to_vec(),
                };
                let given = engine.resume(effect.id, Outcome::Exec(end), Duration::ZERO);
                given.expect("a program's end is what the engine waits for");
            }
        }
    };
    assert_eq!(finished.report(), b"sent to Ana\n");
    let (_, native) = SNAPSHOT
        .trim_start_matches("---\n")
        .split_once("\n---\n")
        .expect("a snapshot has a head");
    assert_eq!(engine.record().to_string().trim_end(), native.trim_end());
}
