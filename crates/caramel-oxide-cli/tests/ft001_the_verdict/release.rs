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

//! `caramel check` over every word of the sprint-weaver release vendored under
//! .sdlc-workflows, each profile alone, as the engine checks it before a run.

use std::collections::BTreeSet;
use std::fs;

use super::helpers::caramel;

/// The repository's root, which every path here is relative to.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Where the vendored release keeps a directory for each word.
const WORDS: &str = ".sdlc-workflows/agents";

/// How many words the release has, so a listing that finds none is no pass.
const COUNT: usize = 96;

/// What every invocation here begins with.
const CHECK: [&str; 5] = [
    "check",
    "--format",
    "json",
    "--core-root",
    ".sdlc-workflows/agent-core",
];

#[test]
fn every_word_of_the_release_passes() {
    let words = fs::read_dir(format!("{ROOT}/{WORDS}")).expect("the release is vendored");
    let words: BTreeSet<String> = words
        .map(|word| word.expect("it can be listed").file_name())
        .map(|name| format!("{WORDS}/{}/profile.yaml", name.display()))
        .collect();
    assert_eq!(words.len(), COUNT);
    for word in &words {
        let done = caramel(ROOT, &[&CHECK[..], &[word.as_str()]].concat());
        let printed = (done.code, &*done.stdout, &*done.stderr);
        assert_eq!(printed, (Some(0), "", ""), "{word}");
    }
}
