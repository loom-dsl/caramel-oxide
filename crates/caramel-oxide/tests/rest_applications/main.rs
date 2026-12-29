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

//! The core's REST client and compose beside air-apparent's, over the
//! applications' own operations (st047-the-rest-client-and-compose-widened R2.2,
//! srd024-the-tool-kinds R5 and R6.1).
//!
//! [`cases`](mod@cases) holds what an exec step prints and how the server
//! answers, and recorded.json what air-apparent v0.20261203.0 sent and how the
//! step ended. The tests hold the core to the record and run no program, and the
//! tests of caramel-oxide-cli hold caramel-oxide to it. Another case needs
//! another record:
//!
//! ```text
//! cargo test -p caramel-oxide --test rest_applications -- --ignored record
//! ```

mod cases;
mod documents;
#[path = "../go_engine/mod.rs"]
mod go_engine;
mod program;

use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;

use caramel_oxide::check::{self, Agent};
use caramel_oxide::engine::compose::Compose;
use caramel_oxide::engine::json::{self, Value};
use caramel_oxide::engine::log::{Decided, LogStep, StepLog};
use caramel_oxide::engine::rest::{RestAnswer, RestEnd, RestRequest, RestTool};
use caramel_oxide::model::Loading;
use caramel_oxide_test_support::loading::gather;

use cases::{Case, PORT, Step, cases, recorded};
use documents::{RECORD, documents};
use go_engine::go_engine;

#[test]
fn rest_applications_record() {
    let recorded = recorded();
    let mut problems = Vec::new();
    for case in cases() {
        let (got, want) = (core(&case), &recorded[case.name]);
        if got != *want {
            problems.push(format!("{}: {got}\n  air-apparent: {want}", case.name));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
#[ignore = "runs air-apparent, and writes recorded.json"]
fn record() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("the port is free");
    let go_engine = go_engine().expect("the Go engine is on the PATH");
    let recorded: Vec<String> = program::run(go_engine, &listener, &cases())
        .iter()
        .map(|(name, entry)| format!("{}: {}", json::quoted(name), json::json(entry)))
        .collect();
    fs::write(RECORD, format!("{{\n{}\n}}\n", recorded.join(",\n")))
        .expect("the record is written");
}

/// Runs the case's step in the core, after an exec step that printed the seed,
/// and returns what it sent and how it ended as the record holds them.
fn core(case: &Case) -> Value {
    let mut log = StepLog::new(None);
    log.push(LogStep {
        tool: "emit".to_owned(),
        label: None,
        signal: "Ran".to_owned(),
        output: case.seed.into(),
    });
    let agent = agent(case);
    let (sent, decided) = match case.step {
        Step::Rest(operation) => {
            let config = Value::from_iter([("rest_ref", "stub"), ("operation", operation)]);
            let tool = RestTool::new("call", &config, &agent.rest);
            let tool = tool.unwrap_or_else(|error| panic!("{}: {error}", case.name));
            match tool.request(&log) {
                Ok(request) => (sent(&request), tool.decide(&log, answered(case))),
                Err(decided) => (Value::Null, decided),
            }
        }
        Step::Compose { template, inputs } => {
            let inputs: BTreeMap<&str, Value> = inputs
                .iter()
                .map(|(name, read)| (*name, (*read).into()))
                .collect();
            let config = Value::from_iter([
                ("template", template.into()),
                ("inputs", Value::from_iter(inputs)),
            ]);
            let compose = Compose::new(&config);
            let compose = compose.unwrap_or_else(|error| panic!("{}: {error}", case.name));
            (Value::Null, compose.decide(&log))
        }
    };
    Value::from_iter([
        ("sent", sent),
        ("signal", signal(&decided).into()),
        ("output", json::text(&decided.output).into()),
    ])
}

/// Returns the agent of the case's profile, which both programs check before
/// they run it.
fn agent(case: &Case) -> Agent {
    let mut loading = Loading::new();
    loading.name_file("profile.yaml");
    let documents = documents(case, PORT, "/nowhere");
    let set = gather(loading, &documents);
    let set = check::check(set).unwrap_or_else(|refusal| panic!("{}: {refusal:#?}", case.name));
    set.agent("profile.yaml").expect("an agent").get().clone()
}

/// Returns a request as the record holds what was sent. No operation of the
/// cases has a credential.
fn sent(request: &RestRequest) -> Value {
    assert_eq!(request.credential, None, "auth none reads no credential");
    let origin = format!("http://127.0.0.1:{PORT}");
    let target = request
        .url
        .strip_prefix(&origin)
        .expect("a URL of the client");
    let headers = request
        .headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), Value::from(value.as_str())));
    let body = request.body.as_deref().map(json::text);
    Value::from_iter([
        ("method", Value::from(request.method.as_str())),
        ("target", target.into()),
        ("headers", headers.collect()),
        ("body", body.map_or(Value::Null, Value::from)),
    ])
}

/// Returns the server's answer to the case's request.
fn answered(case: &Case) -> RestEnd {
    let (status, kind, body) = case.reply.expect("an answer to the request");
    RestEnd::Answered(RestAnswer {
        status,
        headers: program::headers(kind, body),
        body: body.as_bytes().to_vec(),
    })
}

/// Returns the signal a step ended with, as the record names it.
fn signal(decided: &Decided) -> &str {
    decided.signal.as_deref().unwrap_or("CommandError")
}
