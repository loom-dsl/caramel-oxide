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

//! Branching machines for the growth tests of srd018-the-verdict R7.1 (AC8),
//! and the bytes that loading and checking one allocates and keeps.

use std::alloc::System;
use std::fmt::Write as _;

use cap::Cap;
use caramel_oxide::check::check_texts;

/// The decisions of the smaller machine.
pub const SHORT: usize = 200;
/// The decisions of the larger machine, twice as many.
pub const LONG: usize = 400;

/// The most times the bytes of the larger machine may be those of the
/// smaller.
///
/// Loading that grows in proportion to the decisions takes about twice the
/// bytes. The label-reach check that wrote out every earlier step where the
/// roads met took 3.5 to 4 times them (caramel-oxide#377), and one that went
/// back along the roads for each read would allocate about four times them in
/// all. 2.5 lies between the two.
pub const TIMES: f64 = 2.5;

/// What the decisions of a machine read. Each test binary reads one form.
#[allow(dead_code, reason = "each test binary builds the machines of one form")]
#[derive(Clone, Copy, Debug)]
pub enum Reads {
    /// Each decision reads `v`, which the step just before it published.
    Newest,
    /// Each decision reads `v` with the signal `Seeded`, with which only the
    /// first step that published it ends: the newest steps end with `Made`.
    Older,
}

/// Returns the files of a machine of `decisions`: from `Idle` a first step
/// publishes `v` and leads to `M0`, whose step `decide` leads to `D1`. Each
/// `D<k>` goes on `Left` to `L<k>` and on `Right` to `R<k>`, each publishing
/// `v` again on the way, and both lead on `Made` to `D<k+1>`, deciding again,
/// or to `Done` after the last. Every step's `CommandError` leads to `Failed`.
/// `decide` reads `v` as `reads` says.
#[must_use]
pub fn branching(decisions: usize, reads: Reads) -> Vec<(String, String)> {
    let (first, seeded, read) = match reads {
        Reads::Newest => ("make_l", "Made", "$from(v).$"),
        Reads::Older => ("seed", "Seeded", "$from(v:Seeded).$"),
    };
    let profile = "kind: agent-profile\nschema_version: 1\nname: branch\nmachine: machine.yaml\n\
                   tools: [tools.yaml]\ntool_declarations: [declarations.yaml]\n";
    let selection =
        "kind: tool-selection\nschema_version: 1\ntools: [seed, make_l, make_r, decide]\n";
    let make = |name: &str, signal: &str, text: &str| {
        format!(
            "  - name: {name}\n    type: builtin\n    init: compose\n    category: word\n\
             \x20   visibility: internal\n    description: Make a value.\n\
             \x20   signature: {{input: builtin.Message, emits: [\
             {{signal: {signal}, message: builtin.Message<builtin.Text>}}, \
             {{signal: CommandError, message: builtin.Message<builtin.Text>}}]}}\n\
             \x20   config: {{signal: {signal}, inputs: {{}}, template: \"{text}\"}}\n"
        )
    };
    let declarations = format!(
        "kind: tool-declaration\nschema_version: 1\nunit: branch-tools\ntools:\n{}{}{}\
         \x20 - name: decide\n    type: builtin\n    init: value_predicate\n    category: word\n\
         \x20   visibility: internal\n    description: Compare a value.\n\
         \x20   signature: {{input: builtin.Message, emits: [\
         {{signal: Left, message: builtin.Message<builtin.Text>}}, \
         {{signal: Right, message: builtin.Message<builtin.Text>}}, \
         {{signal: CommandError, message: builtin.Message<builtin.Text>}}]}}\n\
         \x20   config: {{left: \"{read}\", op: eq, right: \"L\", operand_type: string, \
         satisfied: Left, unsatisfied: Right}}\n",
        make("seed", "Seeded", "L"),
        make("make_l", "Made", "L"),
        make("make_r", "Made", "R"),
    );
    let mut machine = format!(
        "kind: machine\nschema_version: 1\nname: branch\npurpose: A branching machine.\n\
         initial_state: Idle\nbudget: {{command_timeout: 1m, max_iterations: {}}}\nstates:\n\
         \x20 - {{name: Idle, meaning: Working.}}\n  - {{name: M0, meaning: Working.}}\n",
        2 * decisions + 10
    );
    for k in 1..=decisions {
        for state in ["D", "L", "R"] {
            let _ = writeln!(machine, "  - {{name: {state}{k}, meaning: Working.}}");
        }
    }
    let _ = write!(
        machine,
        "  - {{name: Done, run_status: succeeded, meaning: The work was done.}}\n\
         \x20 - {{name: Failed, run_status: failed, meaning: It was not.}}\n\
         terminal_states: [Done, Failed]\n\
         signals: [{{name: Seed, trigger: It came.}}, {{name: Seeded, trigger: It came.}}, \
         {{name: Made, trigger: It came.}}, {{name: Left, trigger: It came.}}, \
         {{name: Right, trigger: It came.}}, {{name: CommandError, trigger: It came.}}]\n\
         transitions:\n\
         \x20 - {{state: Idle, signal: Seed, next: M0, action: {first}, label: v}}\n\
         \x20 - {{state: M0, signal: {seeded}, next: D1, action: decide}}\n\
         \x20 - {{state: M0, signal: CommandError, next: Failed}}\n"
    );
    for k in 1..=decisions {
        let _ = write!(
            machine,
            "  - {{state: D{k}, signal: Left, next: L{k}, action: make_r, label: v}}\n\
             \x20 - {{state: D{k}, signal: Right, next: R{k}, action: make_l, label: v}}\n\
             \x20 - {{state: D{k}, signal: CommandError, next: Failed}}\n"
        );
        let next = if k == decisions {
            "Done".to_owned()
        } else {
            format!("D{}, action: decide", k + 1)
        };
        for side in ["L", "R"] {
            let _ = write!(
                machine,
                "  - {{state: {side}{k}, signal: Made, next: {next}}}\n\
                 \x20 - {{state: {side}{k}, signal: CommandError, next: Failed}}\n"
            );
        }
    }
    [
        ("profile.yaml", profile.to_owned()),
        ("tools.yaml", selection.to_owned()),
        ("declarations.yaml", declarations),
        ("machine.yaml", machine),
    ]
    .into_iter()
    .map(|(path, text)| (path.to_owned(), text))
    .collect()
}

/// Returns the bytes that loading and checking a machine of `decisions`
/// allocated in all, and the most it kept at once beyond what was live
/// before, as `counted` counts them. The most is never reset, so each load
/// has to raise it: the smaller machine loads first.
#[must_use]
pub fn bytes(counted: &Cap<System>, decisions: usize, reads: Reads) -> (usize, usize) {
    let files = branching(decisions, reads);
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let (live, total, most) = (
        counted.allocated(),
        counted.total_allocated(),
        counted.max_allocated(),
    );
    if let Err(refusal) = check_texts(&files) {
        let findings = &refusal.findings()[..refusal.findings().len().min(3)];
        panic!("a machine of {decisions} decisions reading {reads:?} is refused: {findings:#?}");
    }
    let raised = counted.max_allocated();
    assert!(
        raised > most,
        "a machine of {decisions} decisions raised the most bytes kept"
    );
    (counted.total_allocated() - total, raised - live)
}

/// Asserts that the machine of [`LONG`] decisions allocates in all, and keeps
/// at the most, no more than [`TIMES`] the bytes of the one of [`SHORT`].
pub fn twice_as_large_takes_about_twice_the_bytes(counted: &Cap<System>, reads: Reads) {
    let short = bytes(counted, SHORT, reads);
    let long = bytes(counted, LONG, reads);
    for (what, short, long) in [("allocated", short.0, long.0), ("kept", short.1, long.1)] {
        #[allow(clippy::cast_precision_loss)]
        let times = long as f64 / short as f64;
        assert!(
            times <= TIMES,
            "reading {reads:?}, a machine of {LONG} decisions {what} {long} bytes, {times:.2} \
             times the {short} of one of {SHORT}; checking grows in proportion to the \
             decisions when it is about twice"
        );
    }
}
