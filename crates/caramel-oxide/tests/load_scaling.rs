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

//! How loading grows (srd018-the-verdict R7.1, AC7): a generated chain machine
//! of 5,000 states loads and checks in about five times the time of one of
//! 1,000 states.
//!
//! It is a check of behaviour, not a deadline. It compares the two times with
//! each other and never with a clock, so a slow host or the debug build that
//! `cargo test` makes passes as a fast one does. Each set is held in memory and
//! goes through the core's public [`check_texts`], so the test reads and writes
//! no file.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use caramel_oxide::check::check_texts;

/// The states of the shorter chain.
const SHORT: usize = 1_000;

/// The states of the longer chain, five times as many.
const LONG: usize = 5_000;

/// How many times each chain is loaded and checked. The fastest time counts,
/// so that a pause of the host in one run does not decide the verdict.
const RUNS: usize = 3;

/// The most times longer the longer chain may take than the shorter one.
///
/// Loading that grows in proportion to the states takes five times as long,
/// and a little more where the index's lookups grow with the logarithm of its
/// size. Loading that searched every transition again for each one, as
/// caramel-oxide#298 found, took twenty-five times as long. Ten lies between
/// the two, far enough from five that a noisy host does not fail it, and far
/// enough from twenty-five that the quadratic search could not pass.
const MOST: f64 = 10.0;

/// Returns the files of a chain of `states` working states: `Idle` leads to
/// `S1` on `Seed`, each `S<n>` to the next on `Satisfied`, the last to `Done`,
/// and every one to `Failed` on `Unsatisfied` and `CommandError`. Every step
/// but the last runs `step`, a `value_predicate` that emits `Satisfied`.
fn chain(states: usize) -> Vec<(String, String)> {
    let profile = "kind: agent-profile\nschema_version: 1\nname: chain\nmachine: machine.yaml\n\
                   tools: [tools.yaml]\ntool_declarations: [declarations.yaml]\n";
    let selection = "kind: tool-selection\nschema_version: 1\ntools: [step]\n";
    let declarations = "kind: tool-declaration\nschema_version: 1\nunit: chain-tools\ntools:\n\
         \x20 - name: step\n    type: builtin\n    init: value_predicate\n    category: word\n\
         \x20   visibility: internal\n    description: Compare two literals.\n\
         \x20   signature: {input: builtin.Message, emits: [\
         {signal: Satisfied, message: builtin.Message<builtin.Text>}, \
         {signal: Unsatisfied, message: builtin.Message<builtin.Text>}, \
         {signal: CommandError, message: builtin.Message<builtin.Text>}]}\n\
         \x20   config: {left: \"1\", op: eq, right: \"1\", operand_type: string, \
         satisfied: Satisfied, unsatisfied: Unsatisfied}\n";
    let mut machine = format!(
        "kind: machine\nschema_version: 1\nname: chain\npurpose: A long chain.\n\
         initial_state: Idle\nbudget: {{command_timeout: 1m, max_iterations: {}}}\nstates:\n\
         \x20 - {{name: Idle, meaning: Working.}}\n",
        states + 10
    );
    for state in 1..=states {
        let _ = writeln!(machine, "  - {{name: S{state}, meaning: Working.}}");
    }
    machine.push_str(
        "  - {name: Done, run_status: succeeded, meaning: The work was done.}\n\
         \x20 - {name: Failed, run_status: failed, meaning: It was not.}\n\
         terminal_states: [Done, Failed]\n\
         signals: [{name: Seed, trigger: It came.}, {name: Satisfied, trigger: It came.}, \
         {name: Unsatisfied, trigger: It came.}, {name: CommandError, trigger: It came.}]\n\
         transitions:\n\
         \x20 - {state: Idle, signal: Seed, next: S1, action: step}\n",
    );
    for state in 1..=states {
        let (next, action) = if state == states {
            ("Done".to_owned(), String::new())
        } else {
            (format!("S{}", state + 1), ", action: step".to_owned())
        };
        let _ = writeln!(
            machine,
            "  - {{state: S{state}, signal: Satisfied, next: {next}{action}}}\n  \
             - {{state: S{state}, signal: Unsatisfied, next: Failed}}\n  \
             - {{state: S{state}, signal: CommandError, next: Failed}}"
        );
    }
    [
        ("profile.yaml", profile),
        ("tools.yaml", selection),
        ("declarations.yaml", declarations),
        ("machine.yaml", &machine),
    ]
    .into_iter()
    .map(|(path, text)| (path.to_owned(), text.to_owned()))
    .collect()
}

/// Returns the fastest of [`RUNS`] loads and checks of a chain of `states`,
/// each of which must find the set clean.
fn fastest(states: usize) -> Duration {
    let files = chain(states);
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let mut fastest = Duration::MAX;
    for _ in 0..RUNS {
        let started = Instant::now();
        let verdict = check_texts(&files);
        fastest = fastest.min(started.elapsed());
        if let Err(refusal) = verdict {
            let findings = &refusal.findings()[..refusal.findings().len().min(3)];
            panic!(
                "a chain of {states} states is refused: {findings:#?}, {} unresolved",
                refusal.unresolved().len()
            );
        }
    }
    fastest
}

#[test]
fn a_chain_five_times_as_long_loads_in_about_five_times_the_time() {
    let short = fastest(SHORT);
    let long = fastest(LONG);
    let times = long.as_secs_f64() / short.as_secs_f64();
    assert!(
        times <= MOST,
        "a chain of {LONG} states took {long:?}, {times:.1} times the {short:?} of one of \
         {SHORT}; loading grows in proportion to the states when it takes about five"
    );
}
