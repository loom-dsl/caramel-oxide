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

//! The four file tools of caramel-oxide beside agent-kernel's: the same calls
//! give the same texts and the same files (srd024-the-tool-kinds R10,
//! st033-the-file-tools R1.4).
//!
//! cases.json holds each call with the files before it, and what
//! agent-kernel v0.20261203.0 did then. Where caramel-oxide departs from it on
//! purpose, the case has what caramel-oxide does too ([`cases`]). Another release
//! of agent-kernel is held to the cases with
//!
//! ```text
//! cargo test -p caramel-oxide-cli --test file_tools -- --ignored
//! ```

mod cases;
mod desk;
#[path = "../../../caramel-oxide/tests/go_engine/mod.rs"]
mod go_engine;

use std::num::NonZero;
use std::path::Path;
use std::process::Command;
use std::thread;

use serde_json::Value;

use cases::{Case, Search, cases};
use desk::Desk;
use go_engine::go_engine;

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");

/// How many cases the file has, so one that reads as empty is no pass.
const CASES: usize = 154;

/// What each departure of R10.2 and R10.7 is marked with, and how many cases
/// have it.
const DEPARTURES: [(&str, usize); 3] = [
    ("a relative workspace is the directory it names", 3),
    ("a link to nothing is followed before a file is made", 2),
    ("a query is a pattern, whatever it begins with", 19),
];

#[test]
fn each_call_does_on_caramel_oxide_what_the_case_says() {
    let problems = differences(Path::new(CARAMEL_OXIDE), Case::ours);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
#[ignore = "runs the Go engine, which has to be on the PATH"]
fn each_call_does_on_agent_kernel_what_the_case_says() {
    let program = go_engine().and_then(desk::on_path);
    let program = program.expect("the Go engine is on the PATH");
    let problems = differences(&program, Case::theirs);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_cases_are_there_and_depart_for_the_three_reasons_alone() {
    let cases = cases();
    assert_eq!(cases.len(), CASES);
    let mut departures = DEPARTURES.map(|(reason, _)| (reason, 0));
    for case in &cases {
        let Some(departs) = case.departs() else {
            continue;
        };
        let reason = departs["reason"].as_str();
        let known = departures
            .iter_mut()
            .find(|(known, _)| Some(*known) == reason);
        known
            .unwrap_or_else(|| panic!("{}: {reason:?}", case.name))
            .1 += 1;
        assert_ne!(case.ours(), case.theirs(), "{} departs", case.name);
    }
    assert_eq!(departures, DEPARTURES);
}

/// Returns what `program` does in each case that is not what is wanted.
fn differences(program: &Path, wanted: impl Fn(&Case) -> Value + Sync) -> Vec<String> {
    let cases = runnable();
    let difference = |case: &Case| {
        let did = Desk::new(case).run(program, case);
        let wanted = wanted(case);
        (did != wanted).then(|| format!("{}\n  did:    {did}\n  wanted: {wanted}", case.name))
    };
    let parts = thread::available_parallelism().map_or(1, NonZero::get);
    let part = |cases: &[Case]| cases.iter().filter_map(difference).collect::<Vec<_>>();
    thread::scope(|scope| {
        let parts = cases.chunks(cases.len().div_ceil(parts));
        let parts: Vec<_> = parts.map(|cases| scope.spawn(|| part(cases))).collect();
        let problems = parts.into_iter().map(|part| part.join().expect("no panic"));
        problems.flatten().collect()
    })
}

/// Returns the cases that this machine can show, and says which it cannot.
fn runnable() -> Vec<Case> {
    let asked = Command::new("rg").arg("--version").output();
    let has_rg = asked.is_ok_and(|output| output.status.success());
    let is_root = desk::is_root();
    let (shown, skipped): (Vec<_>, Vec<_>) = cases().into_iter().partition(|case| {
        (has_rg || case.search() != Search::Ripgrep) && !(is_root && case.needs_another_than_root())
    });
    if !skipped.is_empty() {
        let names: Vec<&str> = skipped.iter().map(|case| &*case.name).collect();
        let why = if has_rg { "the superuser" } else { "no rg" };
        eprintln!("skipped for {why}: {}", names.join("; "));
    }
    shown
}
