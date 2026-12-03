// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What `caramel-oxide` sends for each operation and how the step ends, beside
//! agent-kernel (st026-the-rest-client AC1, AC2).

use std::net::TcpListener;
use std::process::Command;
use std::thread;

use caramel_oxide::engine::json::{self, Value};

use super::cases::{self, Case, cases, recorded};
use super::documents::operations;
use super::program;

pub const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");
pub const AGENT_KERNEL: &str = "agent-kernel";

/// How many servers there are at a time. A debug build takes a moment to check
/// the unit for each run.
const SERVERS: usize = 8;

/// The stages whose reason is in the host's own words, which are not compared
/// (srd024-the-tool-kinds R5.11).
const IN_ITS_OWN_WORDS: [&str; 2] = ["network_io", "response_mapping"];

#[test]
fn each_case_is_sent_and_ends_as_agent_kernel_recorded_it() {
    let recorded = recorded();
    let problems = each(&cases(), |cases, listener| {
        let port = listener.local_addr().expect("an address").port();
        let ours = program::run(CARAMEL_OXIDE, listener, cases);
        let wanted = cases.iter().map(|case| {
            let want = cases::at(port, &json::json(&recorded[&case.name]));
            json::parse(want).expect("an entry of the record")
        });
        differences(ours, wanted)
    });
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn each_operation_is_the_same_on_both_programs() {
    if !is_there() {
        return;
    }
    // A usual request and an awkward one for each operation come first.
    let cases = &cases()[..2 * operations().len()];
    let problems = each(cases, |cases, listener| {
        let ours = program::run(CARAMEL_OXIDE, listener, cases);
        let theirs = program::run(AGENT_KERNEL, listener, cases);
        differences(ours, theirs.into_iter().map(|(_, entry)| entry))
    });
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Whether there is an agent-kernel, and says so when there is none.
pub fn is_there() -> bool {
    let asked = Command::new(AGENT_KERNEL).arg("--version").output();
    let is_there = asked.is_ok_and(|output| output.stdout.starts_with(AGENT_KERNEL.as_bytes()));
    if !is_there {
        eprintln!("skipped: no {AGENT_KERNEL} on the PATH to compare caramel-oxide with");
    }
    is_there
}

/// Takes the cases in parts, each with a server of its own.
fn each(cases: &[Case], part: impl Fn(&[Case], &TcpListener) -> Vec<String> + Sync) -> Vec<String> {
    let part = |cases| {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a free port");
        part(cases, &listener)
    };
    thread::scope(|scope| {
        let parts = cases.chunks(cases.len().div_ceil(SERVERS));
        let parts: Vec<_> = parts.map(|cases| scope.spawn(|| part(cases))).collect();
        let problems = parts.into_iter().map(|part| part.join().expect("no panic"));
        problems.flatten().collect()
    })
}

/// Returns each entry that is not the one `wanted`.
fn differences(ours: Vec<(String, Value)>, wanted: impl Iterator<Item = Value>) -> Vec<String> {
    let both = ours.into_iter().zip(wanted);
    let both = both.map(|((name, ours), wanted)| (name, comparable(ours), comparable(wanted)));
    let different = both.filter(|(_, ours, wanted)| ours != wanted);
    let problems =
        different.map(|(name, ours, wanted)| format!("{name}: {ours}\n  agent-kernel: {wanted}"));
    problems.collect()
}

/// Returns an entry without a reason in the host's own words.
fn comparable(mut entry: Value) -> Value {
    let output = entry["output"].as_str().and_then(json::parse);
    if let Some(mut output) = output
        && IN_ITS_OWN_WORDS
            .iter()
            .any(|stage| output["failure_stage"] == *stage)
    {
        output["message"].take();
        entry["output"] = output;
    }
    entry
}
