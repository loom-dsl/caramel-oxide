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

//! A file tool in a machine: the step before it is its message, and a host does
//! its work and gives back what became of it (srd024-the-tool-kinds R10). The
//! unit tests of the tools have each of their texts.

use std::time::Duration;

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::file::{FileEnd, FileRequest, PathFault};
use caramel_oxide::engine::{Engine, Outcome, Request, ResumeError, Step};

use super::helpers::{BUDGET, Scripted, edited, exit, play, refused};

/// A machine whose first step is `a`, which is a file tool here.
const FIRST: &str = "  - {state: S0, signal: Seed, next: S1, action: a, summary: true}
  - {state: S1, signal: ToolDone, next: Done}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
";

/// A machine that runs it on what a program wrote.
const SECOND: &str = "  - {state: S0, signal: Seed, next: S1, action: b}
  - {state: S1, signal: ToolDone, next: S2, action: a, summary: true}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
  - {state: S2, signal: ToolDone, next: Done}
  - {state: S2, signal: ToolFailed, next: Refused}
  - {state: S2, signal: CommandError, next: Failed}
";

const EXEC: &str = "type: exec, binary: a,";

/// Returns the agent of a machine whose tool `a` is declared with `fields`.
fn machine(transitions: &str, fields: &str) -> Checked<Agent> {
    edited(BUDGET, transitions, (EXEC, fields))
}

fn read(path: &str) -> Request {
    Request::File(FileRequest::Read {
        path: path.to_owned(),
    })
}

fn content(text: &str) -> Outcome {
    Outcome::File(FileEnd::Read {
        file: b"f".into(),
        content: text.into(),
    })
}

#[test]
fn the_message_of_a_file_tool_is_the_step_before_it() {
    const READ: &str = "type: builtin, init: file_read,";
    let played = play(
        machine(FIRST, READ),
        Some(r#"{"path": "f"}"#),
        &[Scripted::new("a", content("x\n"))],
    );
    assert_eq!(played.end(), "succeeded in Done after 1");
    assert_eq!(played.report(), "1|x\n2|\n");
    assert_eq!(played.effects[0].request, read("f"));
    assert_eq!(played.effects[0].limit, Duration::from_secs(90));

    let played = play(
        machine(SECOND, READ),
        Some(r#"{"path": "f"}"#),
        &[
            exit("b", 0, r#"{"path": "d/g"}"#),
            Scripted::new("a", Outcome::File(FileEnd::Rejected(PathFault::Outside))),
        ],
    );
    assert_eq!(played.end(), "failed in Refused after 2");
    assert_eq!(played.effects[1].request, read("d/g"));
    let report = "path rejected: path d/g is outside the workspace\n";
    assert_eq!(played.report(), report);
}

#[test]
fn a_message_without_the_fields_asks_nothing_of_a_host() {
    for (init, request) in [
        ("file_read", "{}"),
        ("file_write", r#"{"path": "f"}"#),
        ("file_edit", r#"{"path": "f", "old_string": "x"}"#),
        ("file_find", r#"{"path": "f"}"#),
    ] {
        let agent = machine(FIRST, &format!("type: builtin, init: {init},"));
        let played = play(agent, Some(request), &[]);
        assert_eq!(played.end(), "failed in Refused after 1", "{init}");
    }
}

#[test]
fn an_end_of_another_kind_is_refused_and_the_step_still_waits() {
    let agent = machine(FIRST, "type: builtin, init: file_read,");
    let mut engine = Engine::new(agent, Some(br#"{"path": "f"}"#)).expect("an engine");
    let Step::Effect(effect) = engine.next_step() else {
        panic!("the run waits for a host");
    };
    for other in [
        Outcome::Exec(ExecEnd::TimedOut),
        Outcome::File(FileEnd::Written { file: b"f".into() }),
    ] {
        let given = engine.resume(effect.id, other, Duration::ZERO);
        assert_eq!(given, Err(ResumeError::Kind(effect.id)));
    }
    let given = engine.resume(effect.id, content("x"), Duration::ZERO);
    assert_eq!(given, Ok(()));
    assert!(matches!(engine.next_step(), Step::Finished(_)));
}

#[test]
fn an_output_cap_that_is_no_number_refuses_the_profile() {
    let fields = "type: builtin, init: file_find, output_cap: many,";
    assert_eq!(
        refused(machine(FIRST, fields)).to_string(),
        "tool a: output_cap is no number of 64 bits"
    );
}
