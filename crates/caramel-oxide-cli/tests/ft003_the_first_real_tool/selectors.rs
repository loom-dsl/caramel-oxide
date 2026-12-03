// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A selector that no step can have published what it reads, which ends the
//! program before a step runs (R-MACH-009, srd023-the-run R2.5).
//!
//! Each of the statement's four faults is put into the word of these tests, and
//! `agent-kernel` refuses the same word when there is one on the PATH.

use std::process::Command;

use super::desk::{Desk, MADE, Run, run};
use super::words::{AGENT_KERNEL, is_there};

const DECLARATIONS: &str = "word/declarations.yaml";

/// What the second script's entry reads as the word stands.
const READ: &str = "source: $from(seed).second, optional: true, default: \":\"";

/// The step that runs the first script, with a label, and one that runs it
/// without when the run starts with the engine's own signal.
const FIRST: &str = "next: One, action: first, summary: true}\n";
const FIRST_TWICE: &str = "next: One, action: first, summary: true, label: started}\n  \
                           - {state: Idle, signal: CommandError, next: One, action: first}\n";

/// What the second script's entry reads instead, and the finding it draws.
const FAULTS: [(&str, &str); 5] = [
    (
        "source: $from(third).$",
        "no step on a path to `One` on `Ran` publishes `third`",
    ),
    (
        "source: $from(second).$, optional: true",
        "no step on a path to `One` on `Ran` publishes `second`",
    ),
    (
        "source: $from(first:Walked).$",
        "no step that publishes `first` ends with `Walked`",
    ),
    (
        "source: $from(first:Ran).second",
        "the message of `first` with `Ran` has no `second`",
    ),
    (
        "source: $from(started).$",
        "some path to `One` on `Ran` does not publish `started`",
    ),
];

/// An entry without a fault, because some path publishes its label.
const OPTIONAL: &str = "source: $from(started).$, optional: true, default: \":\"";

/// Returns a word whose second script reads `entry`.
fn desk(entry: &str) -> Desk {
    let desk = Desk::new();
    desk.change(DECLARATIONS, READ, entry);
    desk.change("word/machine.yaml", FIRST, FIRST_TWICE);
    desk
}

/// Runs the word, whose first script leaves a file.
fn run_on(program: &str, desk: &Desk) -> Run {
    desk.write(
        "request.json",
        &format!(r#"{{"first": "touch {MADE}", "second": ":"}}"#),
    );
    let mut command = Command::new(program);
    run(command
        .args([
            "--profile",
            "word/profile.yaml",
            "--request",
            "request.json",
        ])
        .current_dir(desk.path("")))
}

#[test]
fn a_selector_that_nothing_publishes_ends_the_program_before_a_step() {
    for (entry, finding) in FAULTS {
        let desk = desk(entry);
        let refused = run_on(env!("CARGO_BIN_EXE_caramel-oxide"), &desk);
        refused.is_refused("R-MACH-009");
        assert!(refused.stderr.contains(finding), "{}", refused.stderr);
        assert!(!desk.has_made(), "{entry}: the first script ran");
    }
    let some = desk(OPTIONAL);
    let done = run_on(env!("CARGO_BIN_EXE_caramel-oxide"), &some);
    done.ended(0, "succeeded", "Done");
    assert!(some.has_made());
}

#[test]
fn agent_kernel_refuses_the_same_selectors() {
    if !is_there() {
        eprintln!("skipped: no {AGENT_KERNEL} on the PATH to refuse the selectors");
        return;
    }
    for (entry, _) in FAULTS {
        let desk = desk(entry);
        let refused = run_on(AGENT_KERNEL, &desk);
        assert_eq!(refused.code, Some(1), "{entry}: {}", refused.stderr);
        assert!(refused.stderr.contains("$from("), "{}", refused.stderr);
        assert!(!desk.has_made(), "{entry}: the first script ran");
    }
    let some = desk(OPTIONAL);
    run_on(AGENT_KERNEL, &some).ended(0, "succeeded", "Done");
}
