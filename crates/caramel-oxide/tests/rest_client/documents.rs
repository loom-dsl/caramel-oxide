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

//! The profile both programs run: one tool over the vendored REST definition.

use std::collections::BTreeMap;
use std::fs;

use caramel_oxide::check::{self, Agent, Checked};
use caramel_oxide::engine::json::Value;
use caramel_oxide::model::Loading;
use caramel_oxide_test_support::loading::gather;

/// What agent-kernel did in each case, by the case's name.
pub const RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/rest_client/recorded.json"
);

/// The repository's root.
pub const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Every signal an operation of the unit raises.
const SIGNALS: [&str; 10] = [
    "GitHubRead",
    "GitHubCreated",
    "GitHubWritten",
    "GitHubMissing",
    "GitHubUnauthorized",
    "GitHubForbidden",
    "GitHubRejected",
    "GitHubUnavailable",
    "GitHubRefused",
    "CommandError",
];

/// Returns .sdlc-workflows/units/github.yaml, which reads its parameters from the
/// run's request here.
pub fn vendored() -> String {
    let path = format!("{ROOT}/.sdlc-workflows/units/github.yaml");
    let text = fs::read_to_string(path).expect("the unit is vendored");
    text.replace("$from(request)", "$from(seed)")
}

/// What the tests read of an operation of the unit.
pub struct Operation {
    pub path: String,
    /// Its first status of success.
    pub status: u16,
}

impl Operation {
    /// Whether a value of this parameter stands in the path.
    pub fn has_in_its_path(&self, parameter: &str) -> bool {
        self.path.contains(&format!("{{{parameter}}}"))
    }
}

/// Returns the operations of the unit by their names.
pub fn operations() -> BTreeMap<String, Operation> {
    let agent = agent(&vendored(), "get_user");
    let clients = agent.rest.iter().flat_map(|definition| &definition.clients);
    let operations = clients.flat_map(|client| &client.value.operations);
    let operations = operations.map(|operation| {
        let operation = &operation.value;
        let path = operation.path.as_ref().expect("a path");
        let success = operation.success.as_ref().expect("a success");
        let status = u16::try_from(success.value.status[0].value);
        let read = Operation {
            path: path.value.clone(),
            status: status.expect("a status"),
        };
        (operation.name.value.clone(), read)
    });
    operations.collect()
}

pub fn config(operation: &str) -> Value {
    Value::from_iter([("rest_ref", "github"), ("operation", operation)])
}

/// Returns the agent of a profile with one tool, which calls `operation`.
pub fn agent(definition: &str, operation: &str) -> Agent {
    checked(definition, operation).get().clone()
}

/// Returns that agent as an engine takes it.
pub fn checked(definition: &str, operation: &str) -> Checked<Agent> {
    let mut loading = Loading::new();
    loading.name_file("profile.yaml");
    let set = gather(loading, &documents(definition, operation));
    let set = check::check(set).unwrap_or_else(|refusal| panic!("{operation}: {refusal:#?}"));
    set.agent("profile.yaml").expect("an agent")
}

/// Returns the files of a profile whose machine calls `operation` once, prints
/// the step's output, and ends in a state with the name of its signal.
pub fn documents(definition: &str, operation: &str) -> [(&'static str, String); 6] {
    let document = |kind: &str, fields: &str| format!("kind: {kind}\nschema_version: 1\n{fields}");
    let profile = "name: probe\nmachine: machine.yaml\ntools: [selection.yaml]\n\
                   tool_declarations: [tools.yaml]\nrest_definitions: [rest.yaml]\n";
    let rest = "unit: probe-rest\nrest: {}\nexpand:\n  - {fragment: github.yaml}\n";
    [
        ("profile.yaml", document("agent-profile", profile)),
        ("machine.yaml", document("machine", &machine())),
        ("selection.yaml", document("tool-selection", "tools: [g]\n")),
        (
            "tools.yaml",
            document("tool-declaration", &tools(operation)),
        ),
        ("rest.yaml", document("rest-definition", rest)),
        ("github.yaml", definition.to_owned()),
    ]
}

fn tools(operation: &str) -> String {
    let emits = SIGNALS.map(|signal| {
        let body = match signal {
            "CommandError" => "Text",
            _ => "Object",
        };
        format!("        - {{signal: {signal}, message: builtin.Message<builtin.{body}>}}\n")
    });
    format!(
        "unit: probe\ntools:\n  - name: g\n    type: builtin\n    init: rest_client_invoke\n    \
         visibility: internal\n    category: boundary\n    description: Calls the operation.\n    \
         config: {}\n    signature:\n      input: builtin.Message\n      emits:\n{}",
        config(operation),
        emits.concat()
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
        "name: probe\npurpose: Calls one operation.\nexternal_labels: [seed]\n\
         initial_state: Start\nbudget: {{command_timeout: 1m, max_iterations: 9}}\n\
         states:\n  - {{name: Start}}\n  - {{name: Called}}\n{states}terminal_states: [{names}]\n\
         signals:\n  - {{name: Seed}}\n{signals}transitions:\n  \
         - {{state: Start, signal: Seed, next: Called, action: g, summary: true}}\n{ends}"
    )
}
