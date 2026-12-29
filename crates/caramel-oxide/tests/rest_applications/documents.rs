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

//! The profile both programs run for a case: an exec step prints the seed, and
//! the step of the case reads it, over the applications' operations in
//! operations.yaml.

use std::fs;

use super::cases::{Case, Step};

/// What air-apparent did in each case, by the case's name.
pub const RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/rest_applications/recorded.json"
);

/// The operations of the applications that the cases call.
const OPERATIONS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/rest_applications/operations.yaml"
);

/// The repository's root.
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The file the exec step prints, beside the profile.
pub const SEED: &str = "seed";

/// Every signal a step of the cases ends with.
const SIGNALS: [&str; 8] = [
    "CollectionReady",
    "QueryResponded",
    "QueryRejected",
    "ArxivAnswered",
    "DocumentAdded",
    "DocumentDeleted",
    "Composed",
    "CommandError",
];

/// The reversibility of a tool whose operation has a compensation, as
/// corpus-ingest's `chroma_add` declares it.
const COMPENSATABLE: &str = "    reversibility: {classification: compensatable}\n    \
     undo: {strategy: compensating_action, description: Deletes what was added., \
     payload: boundary_compensation, captures: [collection, ids, operation]}\n";

/// The reversibility of a tool that reads or undoes nothing.
const REVERSIBLE: &str = "    reversibility: {classification: reversible}\n    undo: {strategy: noop, description: None.}\n";

/// Returns the configuration of the case's step, as its declaration has it.
pub fn config(case: &Case) -> String {
    match case.step {
        Step::Rest(operation) => format!("{{rest_ref: stub, operation: {operation}}}"),
        Step::Compose { template, inputs } => {
            let inputs = inputs
                .iter()
                .map(|(name, selector)| format!("{name}: {}", quoted(selector)));
            let inputs = inputs.collect::<Vec<_>>().join(", ");
            format!("{{template: {}, inputs: {{{inputs}}}}}", quoted(template))
        }
    }
}

/// Returns the files of the case's profile, with its server on `port` and its
/// seed in `directory`. The machine prints the output of the case's step and
/// ends in a state with the name of its signal.
pub fn documents(case: &Case, port: u16, directory: &str) -> [(&'static str, String); 5] {
    let document = |kind: &str, fields: &str| format!("kind: {kind}\nschema_version: 1\n{fields}");
    let profile = "name: probe\nmachine: machine.yaml\ntools: [selection.yaml]\n\
                   tool_declarations: [tools.yaml]\nrest_definitions: [rest.yaml]\n";
    [
        ("profile.yaml", document("agent-profile", profile)),
        ("machine.yaml", document("machine", &machine())),
        (
            "selection.yaml",
            document("tool-selection", "tools: [emit, call]\n"),
        ),
        (
            "tools.yaml",
            document("tool-declaration", &tools(case, directory)),
        ),
        ("rest.yaml", document("rest-definition", &rest(port))),
    ]
}

fn tools(case: &Case, directory: &str) -> String {
    let emits = SIGNALS.map(|signal| {
        format!("        - {{signal: {signal}, message: builtin.Message<builtin.Text>}}\n")
    });
    let (init, category, reversibility) = match case.step {
        Step::Rest("add_records") => ("rest_client_invoke", "boundary", COMPENSATABLE),
        Step::Rest(_) => ("rest_client_invoke", "boundary", REVERSIBLE),
        Step::Compose { .. } => ("compose", "response", REVERSIBLE),
    };
    let seed = quoted(&format!("{directory}/{SEED}"));
    format!(
        "unit: probe\ntools:\n  - name: emit\n    type: exec\n    binary: cat\n    \
         args: [{seed}]\n    description: Prints the seed.\n    category: boundary\n    \
         visibility: internal\n    signature:\n      input: builtin.Message\n      emits:\n        \
         - {{signal: Ran, message: builtin.Message<builtin.Text>}}\n        \
         - {{signal: Broke, message: builtin.Message<builtin.Text>}}\n        \
         - {{signal: CommandError, message: builtin.Message<builtin.Text>}}\n    \
         outcomes: [{{exit: 0, signal: Ran}}, {{default: Broke}}]\n    \
         side_effects: [{{kind: subprocess, target: cat, description: Prints.}}]\n    \
         reversibility: {{classification: irreversible, requires_confirmation: false}}\n    \
         undo: {{strategy: noop, description: None.}}\n  \
         - name: call\n    type: builtin\n    init: {init}\n    visibility: internal\n    \
         category: {category}\n    description: Runs the case's step.\n    signature:\n      \
         input: builtin.Message\n      emits:\n{}    \
         side_effects: [{{kind: external_api, target: stub.call, state: read_only}}]\n{reversibility}    \
         config: {}\n",
        emits.concat(),
        config(case),
    )
}

fn machine() -> String {
    let each = |line: fn(&str) -> String| SIGNALS.map(line).concat();
    let names = SIGNALS.map(|signal| format!("Ended{signal}")).join(", ");
    let states = each(|signal| format!("  - {{name: Ended{signal}, run_status: succeeded}}\n"));
    let signals = each(|signal| format!("  - {{name: {signal}}}\n"));
    let ends =
        each(|signal| format!("  - {{state: Called, signal: {signal}, next: Ended{signal}}}\n"));
    format!(
        "name: probe\npurpose: Prints a seed and runs one step with it.\n\
         initial_state: Idle\nbudget: {{command_timeout: 1m, max_iterations: 4}}\n\
         states:\n  - {{name: Idle}}\n  - {{name: Seeded}}\n  - {{name: Called}}\n  \
         - {{name: Broken, run_status: failed}}\n{states}terminal_states: [Broken, {names}]\n\
         signals:\n  - {{name: Seed}}\n  - {{name: Ran}}\n  - {{name: Broke}}\n{signals}\
         transitions:\n  - {{state: Idle, signal: Seed, next: Seeded, action: emit}}\n  \
         - {{state: Seeded, signal: Broke, next: Broken}}\n  \
         - {{state: Seeded, signal: CommandError, next: Broken}}\n  \
         - {{state: Seeded, signal: Ran, next: Called, action: call, summary: true}}\n{ends}"
    )
}

/// Returns the REST definition: a client on `port` without a credential, with
/// the applications' operations.
fn rest(port: u16) -> String {
    let operations = fs::read_to_string(OPERATIONS).expect("the operations are there");
    format!(
        "unit: probe-rest\nrest:\n  version: v1\n  auth:\n    none: {{type: none}}\n  \
         limits:\n    stub:\n      timeout: 10s\n      read_timeout: 10s\n      \
         max_request_bytes: 65536\n      max_response_bytes: 65536\n      \
         redirect: {{mode: none}}\n      \
         network: {{schemes: [http], hosts: [127.0.0.1], ports: [{port}]}}\n  \
         clients:\n    stub:\n      base_url: http://127.0.0.1:{port}\n      \
         auth_ref: none\n      limits_ref: stub\n      operations:\n{operations}"
    )
}

/// Returns `text` as a YAML text in double quotes.
fn quoted(text: &str) -> String {
    caramel_oxide::engine::json::quoted(text)
}
