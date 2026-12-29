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

//! `normalize_vector` (srd024-the-tool-kinds R11, row D1).
//!
//! The profile of `vector/` prints a seed with `cat`, and its tool `norm`
//! normalizes the vector at `mapped.embedding` of it, or at the path of the
//! case's `config`. `normalize_vector.json` holds the seed of each case, how the
//! run ended, what it printed, the line of a run that failed, and for a
//! profile that is refused air-apparent's text and caramel-oxide's.

use std::fs;
use std::process::Command;

use serde::Deserialize;
use tempfile::TempDir;

use super::go_engine::go_engine;

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");
const VECTOR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data_words/vector");
const CORE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdlc-workflows/agent-core"
);
/// The config of the profile, which a case may replace.
const CONFIG: &str = "      path: mapped.embedding\n      signal: VectorNormalized\n";
/// How many cases the file has, so one that reads as empty is no pass.
const CASES: usize = 49;

/// One run of the profile.
#[derive(Deserialize)]
struct Case {
    name: String,
    /// The seed's file in `vector/seeds`, without `.json`.
    seed: String,
    /// The lines of the tool's `config`, in the place of [`CONFIG`].
    config: Option<String>,
    code: i32,
    stdout: String,
    /// The line of standard error of a run that failed.
    failed: Option<String>,
    /// The line of standard error of a profile that air-apparent refused.
    theirs: Option<String>,
    /// The same of caramel-oxide.
    ours: Option<String>,
}

/// What a run printed and how it ended.
struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn cases() -> Vec<Case> {
    let text = fs::read_to_string(format!("{VECTOR}/../normalize_vector.json"));
    let cases: Vec<Case> = serde_json::from_str(&text.expect("the cases")).expect("JSON");
    assert_eq!(cases.len(), CASES);
    cases
}

/// Runs `program` over the profile with the case's seed and config.
fn run(program: &str, case: &Case) -> Ran {
    let directory = TempDir::new().expect("a temporary directory");
    for file in [
        "profile.yaml",
        "machine.yaml",
        "tools.yaml",
        "declarations.yaml",
    ] {
        let text = fs::read_to_string(format!("{VECTOR}/{file}")).expect("a document");
        let text = match &case.config {
            Some(config) => text.replace(CONFIG, &format!("{config}\n")),
            None => text,
        };
        fs::write(directory.path().join(file), text).expect("it can be written");
    }
    let seed = fs::read(format!("{VECTOR}/seeds/{}.json", case.seed)).expect("the seed");
    fs::write(directory.path().join("seed.json"), seed).expect("it can be written");
    let output = Command::new(program)
        .current_dir(directory.path())
        .args(["--profile", "profile.yaml", "--directory", "."])
        .args(["--core-root", CORE_ROOT])
        .output()
        .expect("it runs");
    let text = |bytes| String::from_utf8(bytes).expect("UTF-8");
    Ran {
        code: output.status.code(),
        stdout: text(output.stdout),
        stderr: text(output.stderr),
    }
}

/// Returns how each case that `program` runs differs from what it says.
fn differences(program: &str, refused: impl Fn(&Case) -> Option<&String>) -> Vec<String> {
    let mut problems = Vec::new();
    for case in cases() {
        let ran = run(program, &case);
        let name = &case.name;
        if ran.code != Some(case.code) {
            problems.push(format!("{name}: ended {:?}: {}", ran.code, ran.stderr));
            continue;
        }
        if ran.stdout != case.stdout {
            problems.push(format!("{name}: printed {:?}", ran.stdout));
        }
        let lines = case.failed.iter().chain(refused(&case));
        for line in lines.filter(|line| !ran.stderr.lines().any(|said| said.ends_with(*line))) {
            problems.push(format!("{name}: no {line:?} in {}", ran.stderr));
        }
    }
    problems
}

#[test]
fn normalize_vector_cases() {
    let problems = differences(CARAMEL_OXIDE, |case| case.ours.as_ref());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    if let Some(program) = go_engine() {
        let problems = differences(program, |case| case.theirs.as_ref());
        assert!(problems.is_empty(), "{program}: {}", problems.join("\n"));
    }
}
