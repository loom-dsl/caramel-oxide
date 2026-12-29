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

//! Loading growth for one step that reads N labels (srd018-the-verdict R7.1).

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use caramel_oxide::check::check_texts;

fn gather_machine(labels: usize) -> Vec<(String, String)> {
    let profile = "kind: agent-profile\nschema_version: 1\nname: gather\nmachine: machine.yaml\n\
                   tools: [tools.yaml]\ntool_declarations: [declarations.yaml]\n";
    let selection = "kind: tool-selection\nschema_version: 1\ntools: [make, gather]\n";
    let make = "  - name: make\n    type: builtin\n    init: value_predicate\n    category: word\n\
                \x20   visibility: internal\n    description: Make a value.\n\
                \x20   signature: {input: builtin.Message, emits: [\
                {signal: Satisfied, message: builtin.Message<builtin.Text>}, \
                {signal: Unsatisfied, message: builtin.Message<builtin.Text>}, \
                {signal: CommandError, message: builtin.Message<builtin.Text>}]}\n\
                \x20   config: {left: \"1\", op: eq, right: \"1\", operand_type: string, \
                satisfied: Satisfied, unsatisfied: Unsatisfied}\n";
    let mut inputs = String::new();
    for index in 0..labels {
        let comma = if index == 0 { "" } else { ", " };
        let _ = write!(inputs, "{comma}i{index}: $from(v{index}).$");
    }
    let gather = format!(
        "  - name: gather\n    type: builtin\n    init: compose\n    category: word\n\
         \x20   visibility: internal\n    description: Read every earlier label.\n\
         \x20   signature: {{input: builtin.Message, emits: [\
         {{signal: Satisfied, message: builtin.Message<builtin.Text>}}, \
         {{signal: CommandError, message: builtin.Message<builtin.Text>}}]}}\n\
         \x20   config: {{template: x, inputs: {{{inputs}}}}}\n"
    );
    let declarations = format!(
        "kind: tool-declaration\nschema_version: 1\nunit: gather-tools\ntools:\n{make}{gather}"
    );

    let mut machine = format!(
        "kind: machine\nschema_version: 1\nname: gather\npurpose: Gather labels.\n\
         initial_state: Idle\nbudget: {{command_timeout: 1m, max_iterations: {}}}\n\
         states:\n  - {{name: Idle, meaning: Working.}}\n",
        labels + 20
    );
    for index in 0..labels {
        let _ = writeln!(machine, "  - {{name: S{index}, meaning: Working.}}");
    }
    machine.push_str(
        "  - {name: Gather, meaning: Reading.}\n\
         \x20 - {name: Done, run_status: succeeded, meaning: The work was done.}\n\
         \x20 - {name: Failed, run_status: failed, meaning: It was not.}\n\
         terminal_states: [Done, Failed]\n\
         signals: [{name: Seed, trigger: It came.}, {name: Satisfied, trigger: It came.}, \
         {name: Unsatisfied, trigger: It came.}, {name: Done, trigger: It came.}, \
         {name: CommandError, trigger: It came.}]\n\
         transitions:\n",
    );
    for index in 0..labels {
        let next = if index + 1 == labels {
            "Gather".to_owned()
        } else {
            let next_index = index + 1;
            format!("S{next_index}")
        };
        let state = if index == 0 {
            "Idle".to_owned()
        } else {
            format!("S{index}")
        };
        let signal = if index == 0 { "Seed" } else { "Satisfied" };
        let _ = writeln!(
            machine,
            "  - {{state: {state}, signal: {signal}, next: {next}, action: make, label: v{index}}}\n\
             \x20 - {{state: {state}, signal: CommandError, next: Failed}}"
        );
        if state != "Idle" {
            let _ = writeln!(
                machine,
                "  - {{state: {state}, signal: Unsatisfied, next: Failed}}"
            );
        }
    }
    machine.push_str(
        "  - {state: Gather, signal: Satisfied, next: Done, action: gather}\n\
         \x20 - {state: Gather, signal: Unsatisfied, next: Failed}\n\
         \x20 - {state: Gather, signal: CommandError, next: Failed}\n",
    );

    vec![
        ("profile.yaml".to_owned(), profile.to_owned()),
        ("tools.yaml".to_owned(), selection.to_owned()),
        ("declarations.yaml".to_owned(), declarations),
        ("machine.yaml".to_owned(), machine),
    ]
}

fn elapsed(labels: usize) -> Duration {
    let files = gather_machine(labels);
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let start = Instant::now();
    if let Err(refusal) = check_texts(&files) {
        let findings = &refusal.findings()[..refusal.findings().len().min(3)];
        panic!("a gather machine of {labels} labels is refused: {findings:#?}");
    }
    start.elapsed()
}

#[test]
fn gather_load_grows_over_five_doubling_sizes() {
    let sizes = [256, 512, 1024, 2048, 4096];
    let durations: Vec<_> = sizes.iter().map(|&labels| elapsed(labels)).collect();
    println!(
        "gather_load labels/duration={:?}",
        sizes
            .iter()
            .zip(&durations)
            .map(|(&labels, duration)| (labels, duration.as_micros()))
            .collect::<Vec<_>>()
    );
    for pair in durations.windows(2) {
        let denominator = pair[0].as_nanos().max(1);
        assert!(
            pair[1].as_nanos() <= 3 * denominator,
            "gather load ratios rose past linear at {sizes:?}: {durations:?}"
        );
    }
}
