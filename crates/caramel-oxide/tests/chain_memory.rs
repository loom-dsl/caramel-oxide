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

//! What loading keeps for a state (srd018-the-verdict R7.2, AC9): a generated
//! chain of 2,000 states and one of 4,000 each keep under a bound of bytes a
//! state at the largest point of loading, checking, and taking the agent of
//! the profile, and the larger keeps about twice the bytes of the smaller.
//!
//! It counts bytes and not time. The test binary's allocator counts the bytes
//! that are live and the most that ever were, so a slow host or the debug
//! build passes as a fast one does. The most is never reset, so the shorter
//! chain loads first, and each load has to raise it. Each set is held in memory and goes
//! through the core's public [`check_texts`], so the test reads no file.

use std::alloc::System;
use std::fmt::Write as _;

use cap::Cap;
use caramel_oxide::check::check_texts;

/// The system's allocator, counting the bytes it holds (ARCHITECTURE,
/// technology choices).
#[global_allocator]
static ALLOCATOR: Cap<System> = Cap::new(System, usize::MAX);

/// The states of the shorter chain.
const SHORT: usize = 2_000;
/// The states of the longer chain, twice as many.
const LONG: usize = 4_000;

/// The most bytes a state that loading, checking, and taking the agent keep
/// at once, beyond what was live before.
///
/// A chain's state, with its three transitions, kept about 28,000 bytes at
/// the largest point (caramel-oxide#373): room for a fan-out and an
/// expectation in each transition, which the chain's do not have, and a
/// second copy of the machine for the agent. Without them it keeps about
/// 12,000. 16,000 lies between the two.
const BYTES_A_STATE: usize = 16_000;

/// The most times the bytes of the longer chain may be those of the shorter.
const TIMES: f64 = 2.2;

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

/// Returns the most bytes that loading and checking a chain of `states`, and
/// taking its agent, kept at once beyond what was live before.
fn kept(states: usize) -> usize {
    let files = chain(states);
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let before = ALLOCATOR.allocated();
    let most = ALLOCATOR.max_allocated();
    let agent = match check_texts(&files) {
        Ok(set) => set.agent("profile.yaml"),
        Err(refusal) => {
            let findings = &refusal.findings()[..refusal.findings().len().min(3)];
            panic!("a chain of {states} states is refused: {findings:#?}");
        }
    };
    assert!(agent.is_some(), "a chain of {states} states has its agent");
    let raised = ALLOCATOR.max_allocated();
    assert!(
        raised > most,
        "a chain of {states} states raised the most bytes kept"
    );
    raised - before
}

// One test alone, so that no other thread allocates while it counts.
#[test]
fn a_chain_keeps_the_same_bytes_a_state() {
    let short = kept(SHORT);
    let long = kept(LONG);
    for (states, bytes) in [(SHORT, short), (LONG, long)] {
        let a_state = bytes / states;
        assert!(
            a_state <= BYTES_A_STATE,
            "a chain of {states} states kept {bytes} bytes at the most, {a_state} a state; \
             loading keeps at most {BYTES_A_STATE} a state"
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let times = long as f64 / short as f64;
    assert!(
        times <= TIMES,
        "a chain of {LONG} states kept {long} bytes, {times:.2} times the {short} of one of \
         {SHORT}; what loading keeps grows in proportion to the states when it is about twice"
    );
}
