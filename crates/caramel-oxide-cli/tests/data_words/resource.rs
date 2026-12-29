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

//! `list_resource` and `read_resource` (srd024-the-tool-kinds R12, rows D2 and
//! D3).
//!
//! The test lays out a corpus in a temporary directory, with a file beside it,
//! links in it that lead in and out of it, and the profile of `resource/`. Its
//! first tool prints the case's seed with `cat`, and the word of the case lists
//! or reads the corpus, with the config of writing-manager's corpus-ingest or
//! the case's. `resource_words.json` holds how each case ended on caramel-oxide:
//! the exit status, what the run printed, and the last line of a run that failed
//! or of a profile that was refused. `theirs` holds air-apparent's, where it
//! differs. That is where R12 departs from it: an empty list, a list with
//! `\r\n`, `**` in a pattern, a read without a path, and a config that names no
//! corpus or another mode than `raw`, which caramel-oxide refuses when it loads
//! the profile. The directory is named in full, because air-apparent takes every
//! file for outside where it is relative and the root is the directory above.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use tempfile::TempDir;

use super::go_engine::go_engine;

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");
const RESOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data_words/resource");
const CORE_ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdlc-workflows/agent-core"
);
/// How many cases the file has, so one that reads as empty is no pass.
const CASES: usize = 162;

/// The files of the corpus, and what each holds.
const FILES: [(&str, &[u8]); 27] = [
    ("%2e%2e/x.md", b"enc\n"),
    ("..foo.md", b"# dd\n"),
    (".hidden/h.md", b"h\n"),
    ("UP.MD", b"UP.MD\n"),
    ("Z.md", b"Zed\n"),
    ("a.md", b"# A\n\nalpha <b> & \"q\"\n"),
    ("b21.md", b"yyyyyyyyyyyyyyyyyyyyy"),
    ("bad.yaml", b"yaml: [1, 2\n"),
    ("bigbin.md", b"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzz\x00"),
    ("bin.md", b"a\x00b\n"),
    ("ct/f.MD", b"k: 1\n"),
    ("ct/f.go", b"k: 1\n"),
    ("ct/f.html", b"k: 1\n"),
    ("ct/f.json", b"k: 1\n"),
    ("ct/f.markdown", b"k: 1\n"),
    ("ct/f.yml", b"k: 1\n"),
    ("ct/s.yaml", b"just text\n"),
    ("ctl.md", b"a\x01\x02\x03b\n"),
    ("empty.md", b""),
    ("front.md", b"---\ntitle: T\n---\n# Front\n"),
    ("good.yaml", b"k: v\nn: 1\n"),
    ("latin.md", b"bad \xff\xfe utf8\n"),
    ("noext", b"x\n"),
    ("notes.txt", b"text\n"),
    ("sub/b.md", b"# B\nbeta\n"),
    ("sub/deep/c.md", b"# C\n"),
    ("utf.md", b"caf\xc3\xa9 \xe2\x80\xa8 \t tab\r\nline2\n"),
];

/// The links of the corpus, and their targets. `link-abs.md` is made with the
/// absolute path of `outside.md`.
const LINKS: [(&str, &str); 5] = [
    ("link-in.md", "a.md"),
    ("sub/link-up.md", "../a.md"),
    ("link-out.md", "../outside.md"),
    ("link-txt.md", "notes.txt"),
    ("dangling.md", "nowhere.md"),
];

/// The cases of the file, and the configs they name.
#[derive(Deserialize)]
struct Fixture {
    /// The config of corpus-ingest's tool of each word.
    defaults: BTreeMap<String, String>,
    configs: BTreeMap<String, String>,
    cases: Vec<Case>,
}

/// One run of the profile.
#[derive(Deserialize)]
struct Case {
    name: String,
    /// The word.
    init: String,
    /// What the first step prints. `{corpus}` stands for the corpus's path.
    seed: String,
    /// The name of the config among `configs`, in the place of the default.
    config: Option<String>,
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

fn cases() -> Fixture {
    let text = fs::read_to_string(format!("{RESOURCE}/../resource_words.json"));
    let cases: Fixture = serde_json::from_str(&text.expect("the cases")).expect("JSON");
    assert_eq!(cases.cases.len(), CASES);
    cases
}

/// Lays out the corpus and the file beside it in `top`.
fn lay_out(top: &Path) {
    let corpus = top.join("corpus");
    let made = |path: &Path, content: &[u8]| {
        fs::create_dir_all(path.parent().expect("a directory")).expect("it can be made");
        fs::write(path, content).expect("it can be written");
    };
    for (path, content) in FILES {
        made(&corpus.join(path), content);
    }
    made(&corpus.join("big.md"), &[b'x'; 2000]);
    for (path, before) in [("nul511.md", 511), ("nul512.md", 512)] {
        let mut content = vec![b'a'; before];
        content.push(0);
        made(&corpus.join(path), &content);
    }
    fs::create_dir(corpus.join("dir.md")).expect("it can be made");
    made(&top.join("outside.md"), b"# outside\n");
    for (link, target) in LINKS {
        symlink(target, corpus.join(link)).expect("it can be made");
    }
    symlink(top.join("outside.md"), corpus.join("link-abs.md")).expect("it can be made");
}

/// Runs `program` over the case in `top`.
fn run(program: &str, cases: &Fixture, case: &Case, top: &Path) -> Ended {
    let corpus = top.join("corpus");
    let corpus = corpus.to_str().expect("a path of UTF-8");
    let config = match &case.config {
        Some(name) => &cases.configs[name],
        None => &cases.defaults[&case.init],
    };
    for file in [
        "profile.yaml",
        "machine.yaml",
        "tools.yaml",
        "declarations.yaml",
        "types.yaml",
    ] {
        let text = fs::read_to_string(format!("{RESOURCE}/{file}")).expect("a document");
        let text = text.replace("INIT", &case.init);
        let text = text.replace("CONFIG\n", &config.replace("{corpus}", corpus));
        fs::write(top.join(file), text).expect("it can be written");
    }
    let seed = case.seed.replace("{corpus}", corpus);
    fs::write(top.join("seed"), seed).expect("it can be written");
    let output = Command::new(program)
        .current_dir(top)
        .args(["--profile", "profile.yaml", "--directory", corpus])
        .args(["--core-root", CORE_ROOT])
        .output()
        .expect("it runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let said = |line: &str| {
        let at = line
            .find("run failed at ")
            .or_else(|| line.find("Error: "))?;
        let top = top.to_str().expect("a path of UTF-8");
        Some(line[at..].replace(top, "{tmp}"))
    };
    Ended {
        code: output.status.code().expect("an exit status"),
        stdout: String::from_utf8(output.stdout).expect("UTF-8"),
        line: stderr.lines().rev().find_map(said),
    }
}

/// Returns how each case that `program` runs differs from what `expected`
/// says of it.
fn differences(program: &str, expected: impl Fn(&Case) -> &Ended) -> Vec<String> {
    let directory = TempDir::new().expect("a temporary directory");
    // Without the links above it, as macOS's `/var` is one.
    let top = directory.path().canonicalize().expect("it is there");
    lay_out(&top);
    let cases = cases();
    let mut problems = Vec::new();
    for case in &cases.cases {
        let ended = run(program, &cases, case, &top);
        if ended != *expected(case) {
            problems.push(format!("{}: {ended:?}", case.name));
        }
    }
    problems
}

#[test]
fn resource_words_cases() {
    let problems = differences(CARAMEL_OXIDE, |case| &case.ours);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    if let Some(program) = go_engine() {
        let problems = differences(program, |case| case.theirs.as_ref().unwrap_or(&case.ours));
        assert!(problems.is_empty(), "{program}: {}", problems.join("\n"));
    }
}
