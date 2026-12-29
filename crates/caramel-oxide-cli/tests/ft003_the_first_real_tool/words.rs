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

//! The three words that need nothing but exec, on the Go engine and on
//! `caramel-oxide`: backlog-guide, reports-init, and reports-validate
//! (st023-the-first-words-run AC1).
//!
//! They are those of the release vendored under .sdlc-workflows, and the engine is
//! the one that [`go_engine`] finds. Without one the test says so and compares
//! nothing.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::desk::{Desk, run};
use super::go_engine::go_engine;

/// The vendored release.
const RELEASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.sdlc-workflows");

/// A report that breaks nothing under the one name, and is refused under the
/// other.
const REPORT: &str = "status/reports/2026-12-08-po-1.yaml";
const MISNAMED: &str = "elsewhere/broken.yaml";
const REPORT_TEXT: &str = "\
author: po-1
sprint: '2026-12-08'
components: [grader]
blocked-on: []
work:
  - sprint_goal: group/product-owners/po-1#4
    component: grader
    status: on-track
    complete: 'yes'
    problems: none
blockers: []
impact: [the grader scores the first task]
next: [score a second task]
";

/// One request, and how the word ends with it.
struct Case {
    word: &'static str,
    request: &'static str,
    code: i32,
    state: &'static str,
    /// What the report holds.
    report: &'static str,
}

const CASES: [Case; 8] = [
    Case {
        word: "backlog-guide",
        request: r#"{"name": "plan-vs-architecture"}"#,
        code: 0,
        state: "Done",
        report: "architecture",
    },
    Case {
        word: "backlog-guide",
        request: r#"{"name": "no-such-guide"}"#,
        code: 2,
        state: "Refused",
        report: "backlog guide: no guide no-such-guide; name is one of ",
    },
    Case {
        word: "reports-init",
        request: r#"{"dir": "site", "members": "ann=web, bo=core", "reminder": "Friday"}"#,
        code: 0,
        state: "Done",
        report: r#"{"path":"reports.yaml","action":"created"}"#,
    },
    Case {
        word: "reports-init",
        request: r#"{"dir": "site", "reminder": "someday"}"#,
        code: 2,
        state: "Refused",
        report: "reminder_weekday \"someday\" is not a weekday",
    },
    Case {
        word: "reports-init",
        request: r#"{"dir": "site", "members": "ann"}"#,
        code: 2,
        state: "Refused",
        report: "is not username=project",
    },
    Case {
        word: "reports-validate",
        request: "{}",
        code: 0,
        state: "Done",
        report: r#"{"checked":1,"findings":[]}"#,
    },
    Case {
        word: "reports-validate",
        request: r#"{"paths": "elsewhere/broken.yaml"}"#,
        code: 2,
        state: "Findings",
        report: "file name is broken.yaml",
    },
    Case {
        word: "reports-validate",
        request: r#"{"paths": "none.yaml"}"#,
        code: 2,
        state: "Refused",
        report: "reports validate: none.yaml is no file",
    },
];

/// How many words of the vendored release have a model.
const WITH_A_MODEL: usize = 9;

#[test]
fn each_word_with_a_model_is_taken_without_a_switch() {
    let agents = Path::new(RELEASE).join("agents");
    let mut taken = 0;
    for entry in fs::read_dir(&agents).expect("the release has words") {
        let word = entry.expect("it can be listed").path();
        if !asks_a_model(&word) {
            continue;
        }
        let name = word
            .file_name()
            .expect("a word has a name")
            .to_string_lossy();
        let desk = Desk::new();
        symlink(RELEASE, desk.path(".sdlc-workflows")).expect("a link");
        let profile = format!(".sdlc-workflows/agents/{name}/profile.yaml");
        let done = run(desk
            .bare()
            .args(["--profile", &profile])
            .args(["--core-root", ".sdlc-workflows/agent-core"])
            .args(["--directory", ".", "--validate-config"]));
        assert_eq!(done.code, Some(0), "{name}: {}", done.stderr);
        let valid = format!("config valid: profile {profile}\n");
        assert!(done.stderr.ends_with(&valid), "{name}: {}", done.stderr);
        taken += 1;
    }
    assert_eq!(taken, WITH_A_MODEL);
}

/// Whether a file under the word declares the builtin that asks a model.
fn asks_a_model(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    entries
        .map(|entry| entry.expect("it can be listed").path())
        .any(|path| {
            if path.is_dir() {
                return asks_a_model(&path);
            }
            let text = fs::read_to_string(&path).unwrap_or_default();
            text.lines().any(|line| {
                line.trim_start()
                    .trim_start_matches("- ")
                    .contains("init: invoke_llm")
            })
        })
}

#[test]
fn the_three_words_are_the_same_on_both_programs() {
    let Some(go_engine) = go_engine() else {
        return;
    };
    for case in CASES {
        let what = format!("{} with {}", case.word, case.request);
        let [theirs, ours] = on_one_day(|| {
            [go_engine, env!("CARGO_BIN_EXE_caramel-oxide")].map(|program| run_word(program, &case))
        });
        assert_eq!(ours, theirs, "{what}");
        assert_eq!(ours.code, Some(case.code), "{what}: {ours:?}");
        assert!(ours.report.contains(case.report), "{what}: {ours:?}");
        let state = format!("final machine state: {}\n", case.state);
        assert!(ours.ending.ends_with(&state), "{what}: {ours:?}");
    }
}

/// What a word leaves.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: Option<i32>,
    report: String,
    /// The last two lines of standard error.
    ending: String,
    /// Every file under the directory it ran in, with its text.
    files: BTreeMap<String, String>,
}

/// Returns what `both` returns when no day ends meanwhile, because
/// reports-init writes the day into its files.
fn on_one_day<T>(both: impl Fn() -> T) -> T {
    let day = || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        now.expect("it is after 1970").as_secs() / (24 * 60 * 60)
    };
    loop {
        let (before, outcomes) = (day(), both());
        if day() == before {
            return outcomes;
        }
    }
}

/// Runs a word in a directory of its own.
fn run_word(program: &str, case: &Case) -> Outcome {
    let desk = Desk::new();
    symlink(RELEASE, desk.path(".sdlc-workflows")).expect("a link");
    desk.write(REPORT, REPORT_TEXT);
    desk.write(MISNAMED, REPORT_TEXT);
    desk.write("request.json", case.request);
    let profile = format!(".sdlc-workflows/agents/{}/profile.yaml", case.word);
    // No request here needs GitHub, and no credential reaches a word.
    let done = run(Command::new(program)
        .args(["--profile", &profile])
        .args(["--core-root", ".sdlc-workflows/agent-core"])
        .args(["--directory", ".", "--request", "request.json"])
        .current_dir(desk.path(""))
        .env("HOME", desk.path("word"))
        .env("GH_CONFIG_DIR", desk.path("word"))
        .env_remove("GH_TOKEN")
        .env_remove("GITHUB_TOKEN"));
    let mut files = BTreeMap::new();
    gather(&desk.path(""), "", &mut files);
    Outcome {
        code: done.code,
        ending: done.ending(),
        report: done.stdout,
        files,
    }
}

/// Reads every file under `directory`, but follows no link.
fn gather(directory: &Path, below: &str, files: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(directory).expect("it can be listed") {
        let entry = entry.expect("it can be listed");
        let name = format!("{below}/{}", entry.file_name().display());
        let kind = entry.file_type().expect("it has a kind");
        if kind.is_dir() {
            gather(&entry.path(), &name, files);
        } else if kind.is_file() {
            let text = fs::read_to_string(entry.path()).expect("it can be read");
            files.insert(name, text);
        }
    }
}
