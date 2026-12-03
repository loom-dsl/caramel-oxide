// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `caramel check` over every word of the sdlc-manager release vendored under
//! .sdlc-manager, each profile alone, as the engine checks it before a run.
//!
//! The findings that stand are settled in writing, each in an issue of
//! sdlc-manager. crates/caramel-oxide/tests/vendored_words.rs holds them to
//! their places, and this test holds the command to the statements they cite.

use std::collections::BTreeSet;
use std::fs;

use super::helpers::caramel;

/// The repository's root, which every path here is relative to.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Where the vendored release keeps a directory for each word.
const WORDS: &str = ".sdlc-manager/agents";

/// How many words the release has, so a listing that finds none is no pass.
const COUNT: usize = 88;

/// What every invocation here begins with.
const CHECK: [&str; 5] = [
    "check",
    "--format",
    "json",
    "--core-root",
    ".sdlc-manager/agent-core",
];

/// The statements that findings of the release cite, and the issue that holds
/// those findings.
const SETTLED: [(&str, &str); 3] = [
    ("R-MACH-001", "mesh-intelligence/sdlc-manager#420"),
    ("R-MODEL-005", "mesh-intelligence/sdlc-manager#421"),
    ("R-TOOL-001", "mesh-intelligence/sdlc-manager#422"),
];

#[test]
fn every_word_of_the_release_draws_only_findings_that_are_settled() {
    let words = fs::read_dir(format!("{ROOT}/{WORDS}")).expect("the release is vendored");
    let words: BTreeSet<String> = words
        .map(|word| word.expect("it can be listed").file_name())
        .map(|name| format!("{WORDS}/{}/profile.yaml", name.display()))
        .collect();
    assert_eq!(words.len(), COUNT);
    let mut cited = BTreeSet::new();
    for word in &words {
        let done = caramel(ROOT, &[&CHECK[..], &[word.as_str()]].concat());
        let refused = i32::from(!done.stdout.is_empty());
        assert_eq!((done.code, &*done.stderr), (Some(refused), ""), "{word}");
        for line in done.stdout.lines() {
            let finding: serde_json::Value = serde_json::from_str(line).expect("a finding is JSON");
            let statement = finding["statement"].as_str().expect("it cites a statement");
            let settled = SETTLED.iter().find(|(settled, _)| *settled == statement);
            assert!(settled.is_some(), "{word}: no issue holds {line}");
            cited.insert(statement.to_owned());
        }
    }
    assert_eq!(cited.len(), SETTLED.len(), "an issue is settled: {cited:?}");
}
