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

//! The core's REST client beside agent-kernel's, over each operation of the
//! vendored .sdlc-workflows/units/github.yaml (srd024-the-tool-kinds R5).
//!
//! [`cases`](mod@cases) holds what each step reads and how its server answers, and
//! recorded.json what agent-kernel sent and how the step ended. The tests hold
//! the core to the record and run no program. Another release of sdlc-manager or
//! agent-kernel, or another case, needs another record:
//!
//! ```text
//! cargo test -p caramel-oxide --test rest_client -- --ignored record
//! ```

mod cases;
mod documents;
#[path = "../go_engine/mod.rs"]
mod go_engine;
mod program;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::net::TcpListener;
use std::time::Duration;

use caramel_oxide::engine::Engine;
use caramel_oxide::engine::json::{self, Value};
use caramel_oxide::engine::log::{Decided, StepLog};
use caramel_oxide::engine::rest::{Network, Redirects, RestAnswer, RestEnd, RestRequest, RestTool};

use cases::{ADDRESS, Case, PATH_VALUES, Reply, cases, origin, recorded};
use documents::{RECORD, agent, checked, config, operations, vendored};
use go_engine::go_engine;

/// How many operations the vendored unit has, so one that reads as empty is no
/// pass.
const OPERATIONS: usize = 26;

/// A field every entry of the record has, and null where there is nothing.
const SENT: &str = "sent";

#[test]
fn the_core_builds_each_request_that_agent_kernel_sends() {
    let recorded = recorded();
    let (mut tools, mut problems) = (Tools::default(), Vec::new());
    for case in cases() {
        let request = tools.of(&case).request(&log(&case));
        // Without a credential agent-kernel sends nothing, and the host has to
        // see that.
        let request = request.ok().filter(|_| !case.credential.is_empty());
        let built = request.map_or(Value::Null, |request| sent(&case, &request));
        let want = &recorded[&case.name][SENT];
        if built != *want {
            problems.push(format!("{}: {built}\n  agent-kernel: {want}", case.name));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The owner decided it on 2026-12-03, and the record has no such case:
/// agent-kernel v0.20261203.0 sent `DELETE /repos/<owner>/<repo>/` for the label
/// `..` (srd024-the-tool-kinds R5.2).
#[test]
fn a_path_value_of_one_dot_or_two_gives_no_request() {
    let mut held = BTreeSet::new();
    let usual = json::parse(&cases()[0].request).expect("a request");
    for (name, operation) in &operations() {
        let agent = agent(&vendored(), name);
        let tool = RestTool::new("g", &config(name), &agent.rest).expect("a tool");
        let request = |field: &str, value: &str| {
            let mut fields = usual.clone();
            fields[field] = value.into();
            tool.request(&StepLog::new(Some(json::json(&fields).as_bytes())))
        };
        for (field, parameter) in PATH_VALUES {
            if !operation.has_in_its_path(parameter) {
                continue;
            }
            held.insert(field);
            for value in [".", ".."] {
                let message =
                    format!("path param {parameter:?} must not hold the path segment {value:?}");
                let output = Value::from_iter([
                    ("failure_stage", "request_rendering"),
                    ("message", &message),
                    ("operation", name),
                    ("resource", ""),
                    ("rest_ref", "github"),
                    ("signal", "CommandError"),
                ]);
                let refused = request(field, value).expect_err("no request");
                let want = ("CommandError".into(), json::json(&output).into());
                assert_eq!(ended(&refused), want, "{name} with {field} {value}");
            }
        }
    }
    let fields = PATH_VALUES.map(|(field, _)| field);
    assert_eq!(held, BTreeSet::from(fields), "each is in some path");
}

#[test]
fn each_end_gives_the_signal_and_the_output_of_agent_kernel() {
    let recorded = recorded();
    let (mut tools, mut problems) = (Tools::default(), Vec::new());
    for case in cases() {
        let want = &recorded[&case.name];
        let (tool, log) = (tools.of(&case), log(&case));
        let decided = match tool.request(&log) {
            Ok(request) => tool.decide(&log, end(&case, &request, want)),
            Err(decided) => decided,
        };
        let got = ended(&decided);
        for (field, value) in [("signal", got.0), ("output", got.1)] {
            if want[field] != value {
                let want = &want[field];
                problems.push(format!("{}: {value}\n  agent-kernel: {want}", case.name));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// agent-kernel v0.20261203.0 refused both, with `operation duration must be
// strictly below command_timeout`. The machine here has one minute.
#[test]
fn a_client_with_a_limit_that_the_machine_would_end_is_refused() {
    let whole = vendored();
    assert_eq!(Engine::new(checked(&whole, "get_user"), None).err(), None);
    for field in ["\n      timeout: 30s", "\n      read_timeout: 30s"] {
        assert!(whole.contains(field), "the unit has {field}");
        let longer = whole.replace(field, &field.replace("30s", "60s"));
        let refused = Engine::new(checked(&longer, "get_user"), None).expect_err("a refusal");
        assert_eq!(
            refused.to_string(),
            "tool g may take 1m0s, and the command_timeout of 1m0s has to be longer"
        );
    }
}

#[test]
fn every_operation_is_built_as_it_is_vendored_and_has_a_usual_and_an_awkward_case() {
    let operations = operations();
    assert_eq!(operations.len(), OPERATIONS);
    let cases = cases();
    for name in operations.keys() {
        let agent = agent(&vendored(), name);
        let tool = RestTool::new("g", &config(name), &agent.rest);
        let request = tool.expect("a tool").request(&log(&cases[0]));
        let request = request.expect("a request");
        assert!(request.url.starts_with("https://api.github.com/"), "{name}");
        assert_eq!(request.credential.as_deref(), Some("GH_TOKEN"), "{name}");
        let network = Network {
            schemes: vec!["https".to_owned()],
            hosts: vec!["api.github.com".to_owned()],
            ports: vec![443],
        };
        assert_eq!(request.network, network, "{name}");
        assert_eq!(request.redirects, Redirects::SameHost { requests: 3 });
        assert_eq!(request.timeout, Duration::from_secs(30));
        assert_eq!(request.max_response_bytes, 8_388_608);
        let its = cases.iter().filter(|case| case.operation == *name);
        assert!(its.count() >= 2, "{name} has its cases");
    }
}

#[test]
#[ignore = "runs the Go engine, and writes recorded.json"]
fn record() {
    let listener = TcpListener::bind(ADDRESS).expect("the port is free");
    let go_engine = go_engine().expect("the Go engine is on the PATH");
    let recorded: Vec<String> = program::run(go_engine, &listener, &cases())
        .iter()
        .map(|(name, entry)| format!("{}: {}", json::quoted(name), json::json(entry)))
        .collect();
    fs::write(RECORD, format!("{{\n{}\n}}\n", recorded.join(",\n")))
        .expect("the record is written");
}

/// The tools of the cases by operation and definition. Each is made once, because
/// the whole unit is checked for it.
#[derive(Default)]
struct Tools(BTreeMap<(String, String), RestTool>);

impl Tools {
    fn of(&mut self, case: &Case) -> &RestTool {
        let key = (case.operation.clone(), case.definition());
        self.0
            .entry(key)
            .or_insert_with_key(|(operation, definition)| {
                let agent = agent(definition, operation);
                let tool = RestTool::new("g", &config(operation), &agent.rest);
                tool.unwrap_or_else(|error| panic!("{}: {error}", case.name))
            })
    }
}

fn log(case: &Case) -> StepLog {
    StepLog::new(Some(case.request.as_bytes()))
}

/// Returns a request as the record holds what was sent: with the credential
/// that a host adds, and without the headers that are a program's own.
fn sent(case: &Case, request: &RestRequest) -> Value {
    let target = request.url.strip_prefix(&origin());
    let mut headers: BTreeMap<String, String> = request
        .headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value.clone()))
        .collect();
    if request.credential.is_some() {
        let value = format!("Bearer {}", case.credential);
        headers.insert("authorization".to_owned(), value);
    }
    let body = request.body.as_deref().map(json::text);
    Value::from_iter([
        ("method", Value::from(request.method.as_str())),
        ("target", target.expect("a URL of the client").into()),
        ("headers", headers.into_iter().collect()),
        ("body", body.map_or(Value::Null, Value::from)),
    ])
}

/// Does what a host does with a request, up to the words that are its own,
/// which are agent-kernel's here.
fn end(case: &Case, request: &RestRequest, recorded: &Value) -> RestEnd {
    if case.credential.is_empty() {
        return RestEnd::NoCredential;
    }
    let reason = || {
        let output = recorded["output"].as_str().and_then(json::parse);
        let message = output.and_then(|output| output["message"].as_str().map(str::to_owned));
        message.expect("a reason")
    };
    match &case.reply {
        Reply::Nothing => RestEnd::NoAnswer { reason: reason() },
        Reply::Half => RestEnd::BrokenAnswer { reason: reason() },
        Reply::Answer { body, .. } if body.len() > request.max_response_bytes => RestEnd::TooLong,
        Reply::Answer {
            status,
            headers,
            body,
        } => RestEnd::Answered(RestAnswer {
            status: *status,
            headers: cases::headers(*status, headers, body),
            body: body.clone(),
        }),
        Reply::Redirect { scheme, host, port } => RestEnd::Denied {
            url: cases::location(scheme, host, *port),
            denied: request
                .network
                .permits(scheme, host, *port)
                .expect_err("a redirect to elsewhere"),
        },
    }
}

/// Returns the signal and the output of a step, as the record holds them.
fn ended(decided: &Decided) -> (Value, Value) {
    assert!(decided.json, "the output of every end is JSON");
    let signal = decided.signal.as_deref().unwrap_or("CommandError");
    (signal.into(), json::text(&decided.output).into())
}
