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

//! `parse_structured` (srd024-the-tool-kinds R13, row D4).
//!
//! The profile of `structured/` prints a seed, then a second seed or the first
//! again, and its tool `ps` parses the output of the step that ended last, or
//! the one its `source` names, with the case's config. `structured_cases.json`
//! holds the cases of the runs of air-apparent made for row D4, and how each
//! ended on caramel-oxide: the exit status, what the run printed, and the last
//! line of a run that failed or of a profile that was refused. `theirs` holds
//! air-apparent's, where it differs. That is where R13 departs from it: a
//! keyword of JSON Schema beside R13.2's refuses the profile, a schema or a
//! config that air-apparent refuses with Go's words is refused in
//! caramel-oxide's, and the faults of several fields come in the order of
//! their names (R13.3).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use tempfile::TempDir;

use super::go_engine::go_engine;

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");
const STRUCTURED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data_words/structured");
const CORE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdlc-workflows/agent-core"
);
/// How many cases the file has, so one that reads as empty is no pass.
const CASES: usize = 180;

/// The cases of the file.
#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

/// One run of the profile.
#[derive(Deserialize)]
struct Case {
    name: String,
    /// What the first step prints.
    seed: String,
    /// What the second prints, when it is not the seed again.
    seed2: Option<String>,
    /// The lines of the tool's `config`.
    config: String,
    ours: Ended,
    theirs: Option<Ended>,
}

/// How a run ended.
#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Ended {
    code: i32,
    stdout: String,
    /// The last line on standard error that says where the run failed, or why
    /// the profile was refused, without the time before it. `{tmp}` stands for
    /// the temporary directory.
    line: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = fs::read_to_string(format!("{STRUCTURED}/../structured_cases.json"));
    let fixture: Fixture = serde_json::from_str(&text.expect("the cases")).expect("JSON");
    assert_eq!(fixture.cases.len(), CASES);
    fixture.cases
}

/// Runs `program` over the case in `top`.
fn run(program: &str, case: &Case, top: &Path) -> Ended {
    for file in [
        "profile.yaml",
        "machine.yaml",
        "tools.yaml",
        "declarations.yaml",
    ] {
        let text = fs::read_to_string(format!("{STRUCTURED}/{file}")).expect("a document");
        let text = text.replace("CONFIG\n", &case.config);
        fs::write(top.join(file), text).expect("it can be written");
    }
    fs::write(top.join("seed"), &case.seed).expect("it can be written");
    let second = case.seed2.as_ref().unwrap_or(&case.seed);
    fs::write(top.join("seed2"), second).expect("it can be written");
    let top_text = top.to_str().expect("a path of UTF-8");
    let output = Command::new(program)
        .current_dir(top)
        .args(["--profile", "profile.yaml", "--directory", top_text])
        .args(["--core-root", CORE_ROOT])
        .output()
        .expect("it runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let said = |line: &str| {
        let at = line
            .find("run failed at ")
            .or_else(|| line.find("Error: "))?;
        Some(line[at..].replace(top_text, "{tmp}"))
    };
    Ended {
        code: output.status.code().expect("an exit status"),
        stdout: String::from_utf8(output.stdout).expect("UTF-8"),
        line: stderr.lines().rev().find_map(said),
    }
}

/// Returns the lines of what a run printed, sorted: air-apparent gives the
/// faults of several fields in an order that changes from run to run, which
/// R13.3 fixes (k-order and k-nested-multi), so its faults are held to the
/// cases as a set.
fn in_any_order(ended: &Ended) -> Vec<&str> {
    let mut lines: Vec<_> = ended.stdout.lines().collect();
    lines.sort_unstable();
    lines
}

/// Returns how each case that `program` runs differs from what `expected`
/// says of it, in the order of its lines where `ordered` is false.
fn differences(program: &str, ordered: bool, expected: impl Fn(&Case) -> &Ended) -> Vec<String> {
    let directory = TempDir::new().expect("a temporary directory");
    let top = directory.path().canonicalize().expect("it is there");
    let mut problems = Vec::new();
    for case in &cases() {
        let ended = run(program, case, &top);
        let wanted = expected(case);
        let same = if ordered {
            ended == *wanted
        } else {
            (ended.code, &ended.line) == (wanted.code, &wanted.line)
                && in_any_order(&ended) == in_any_order(wanted)
        };
        if !same {
            problems.push(format!("{}: {ended:?}", case.name));
        }
    }
    problems
}

#[test]
fn parse_structured_cases() {
    let problems = differences(CARAMEL_OXIDE, true, |case| &case.ours);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    if let Some(program) = go_engine() {
        let problems = differences(program, false, |case| {
            case.theirs.as_ref().unwrap_or(&case.ours)
        });
        assert!(problems.is_empty(), "{program}: {}", problems.join("\n"));
    }
}
