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

//! The commands in an install of the test's own, with scripts in the place of the
//! programs (st038-a-published-release R3.2). What puts a repository on the list and
//! takes it off is tested in tests/moves.rs, and the commands as a person starts
//! them in the crate's tests/commands.rs.

use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use caramel_oxide_chooser::log::{Begun, Chooser, Exit, append};
use caramel_oxide_chooser::{Engine, INHERITED, INHERITED_BEFORE, NAMED, Prefix};
use tempfile::TempDir;

use super::starts::Since;
use super::status;

mod moves;

const GO: &str = "agent-kernel version v0.1 (commit a, built b)";
const RUST: &str = "caramel-oxide version 0.20261206.0 (commit c)";

const TPM: &str = "git@github.com:mesh-intelligence/tpm.git";

/// An install as the installer leaves it over the Go engine: the choosing program
/// under the name `agent-kernel`, the Go engine as `air-apparent`, and caramel-oxide
/// and its release in the install's directory.
struct Home {
    dir: TempDir,
    prefix: Prefix,
    /// A checkout of mesh-intelligence/tpm.
    checkout: PathBuf,
}

impl Home {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("a directory");
        let root = dir.path().canonicalize().expect("it is there");
        let prefix = Prefix::new(root.join("prefix"));
        fs::create_dir_all(prefix.path().join("bin")).expect("make bin");
        fs::create_dir_all(prefix.share()).expect("make share");
        // It has the words of the program and fails when somebody starts it.
        let program = format!("# {}\ntouch \"$0.started\"; exit 1", crate::PREFIX);
        script(&prefix.program(), &program);
        script(&prefix.engine(Engine::AirApparent), &format!("echo '{GO}'"));
        let says = format!(
            "case $1 in --version) echo '{RUST}' ;; *) {} ;; esac",
            moves::LOADS
        );
        script(&prefix.engine(Engine::CaramelOxide), &says);
        fs::write(prefix.release(), format!("{RUST}\n")).expect("write the release");
        let checkout = repository(&root.join("checkout"), TPM);
        Self {
            dir,
            prefix,
            checkout,
        }
    }

    fn status(&self, directory: &Path) -> String {
        self.status_with(directory, None, "", "")
    }

    /// The status where the environment has a variable.
    fn status_with(
        &self,
        directory: &Path,
        since: Option<&Since>,
        name: &str,
        value: &str,
    ) -> String {
        let variable = |asked: &str| (asked == name).then(|| OsString::from(value));
        let said = status::of(&self.prefix, directory, since, variable);
        said.expect("it says where the install stands")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir
            .path()
            .canonicalize()
            .expect("it is there")
            .join(name)
    }
}

fn script(path: &Path, text: &str) {
    fs::write(path, format!("#!/bin/sh\n{text}\n")).expect("write a program");
    fs::set_permissions(path, Permissions::from_mode(0o755)).expect("make it one");
}

/// Makes a repository with the remote `origin`, with no hook, signing, or identity
/// of the machine's own configuration taking part.
fn repository(path: &Path, origin: &str) -> PathBuf {
    fs::create_dir_all(path).expect("make a directory");
    git(path, &["init", "--quiet"]);
    git(path, &["remote", "add", "origin", origin]);
    git(path, &["commit", "--quiet", "--allow-empty", "-m", "one"]);
    path.to_owned()
}

fn git(directory: &Path, arguments: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@localhost"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(arguments)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("HOME", "/nonexistent")
        .current_dir(directory)
        .status()
        .expect("git runs");
    assert!(
        status.success(),
        "git {arguments:?} in {}",
        directory.display()
    );
}

#[test]
fn the_status_says_which_engine_answers_and_why() {
    let home = Home::new();
    let tpm = home.checkout.clone();
    let another = repository(&home.path("another"), "https://github.com/a/b");
    let says = |said: &str, directory: &Path, want: &str| {
        let want = format!("- in {}: {want}\n", directory.display());
        assert!(said.contains(&want), "{want} in {said}");
    };
    let said = home.status(&tpm);
    let begins = format!(
        "{} is the choosing program: it starts caramel-oxide for a word of a repository on the \
         list, and air-apparent for any other.\n",
        home.prefix.program().display()
    );
    assert!(said.starts_with(&begins), "{said}");
    for line in [
        format!("- prefix: {}\n", home.prefix.path().display()),
        format!("- release: {RUST}\n"),
        format!("- air-apparent: {GO}\n"),
        format!(
            "- list: {}, not there\n",
            home.prefix.repositories().display()
        ),
        "- on the list: no repository\n".to_owned(),
    ] {
        assert!(said.contains(&line), "{line} in {said}");
    }
    assert!(!said.contains("missing"), "{said}");
    let other =
        "because the repository's origin is mesh-intelligence/tpm, which is not on the list";
    says(&said, &tpm, &format!("{GO}, {other}"));

    let list = home.prefix.repositories();
    fs::write(&list, "[\"mesh-intelligence/tpm\", \"c/d\"]").expect("write a list");
    let said = home.status(&tpm);
    let origin = "because the repository's origin is mesh-intelligence/tpm, which is on the list";
    says(&said, &tpm, &format!("{RUST}, {origin}"));
    let names = format!(
        "- list: {}\n- on the list: c/d, mesh-intelligence/tpm\n",
        list.display()
    );
    assert!(said.contains(&names), "{said}");
    let other = "because the repository's origin is a/b, which is not on the list";
    says(&home.status(&another), &another, &format!("{GO}, {other}"));
    let nowhere = home.path("nowhere");
    fs::create_dir(&nowhere).expect("make a directory");
    let no_repository = "because it is no repository whose origin is on github.com";
    says(
        &home.status(&nowhere),
        &nowhere,
        &format!("{GO}, {no_repository}"),
    );
    for (name, value, engine, why) in [
        (
            NAMED,
            "agent-kernel",
            GO,
            format!("because {NAMED} names it"),
        ),
        (
            NAMED,
            "air-apparent",
            GO,
            format!("because {NAMED} names it"),
        ),
        (
            INHERITED,
            "caramel-oxide",
            RUST,
            format!("because {INHERITED} names it, as for what a word starts"),
        ),
        (
            INHERITED_BEFORE,
            "caramel-oxide",
            RUST,
            format!("because {INHERITED_BEFORE} names it, as for what a word starts"),
        ),
    ] {
        let said = home.status_with(&another, None, name, value);
        says(&said, &another, &format!("{engine}, {why}"));
    }
    let said = home.status_with(&tpm, None, NAMED, "go");
    let refused = format!("no engine, because {NAMED} is `go`, and an engine is ");
    assert!(said.contains(&refused), "{said}");

    fs::write(&list, "[").expect("spoil the list");
    let said = home.status(&another);
    let unread = format!(
        "cannot read the list of the repositories, {}: ",
        list.display()
    );
    assert!(said.contains(&format!("- list: {unread}")), "{said}");
    assert!(
        said.contains(&format!("no engine, because {unread}")),
        "{said}"
    );

    let gone = home.path("gone");
    let error = status::of(&home.prefix, &gone, None, |_| None).expect_err("no directory");
    assert_eq!(error.to_string(), format!("there is no {}", gone.display()));
    let started = home.prefix.program().with_extension("started");
    assert!(!started.exists(), "the program was not started");
}

#[test]
fn the_status_says_what_is_missing() {
    let home = Home::new();
    let tpm = home.checkout.clone();
    let go = home.prefix.engine(Engine::AirApparent);
    fs::remove_file(&go).expect("remove the Go engine");
    fs::remove_file(home.prefix.release()).expect("remove the release");
    let engine = home.prefix.engine(Engine::CaramelOxide);
    fs::remove_file(&engine).expect("remove the engine");
    let said = home.status(&tpm);
    for line in [
        format!(
            "- release: {}, not there\n",
            home.prefix.release().display()
        ),
        format!("- missing: {}\n", engine.display()),
        format!(
            "- air-apparent: {}, not there, so a repository that is not on the list gets no \
             engine\n",
            go.display()
        ),
    ] {
        assert!(said.contains(&line), "{line} in {said}");
    }
    let refused = format!(
        "- in {}: no engine, because the repository of {}, mesh-intelligence/tpm, is not on the \
         list",
        tpm.display(),
        tpm.display()
    );
    assert!(said.contains(&refused), "{said}");
    assert!(
        said.contains("`caramel-oxide-chooser move <checkout>`"),
        "{said}"
    );
}

#[test]
fn the_status_says_when_agent_kernel_is_an_engine() {
    let home = Home::new();
    let program = home.prefix.program();
    let name = program.display();
    for (text, begins, answer) in [
        (
            format!("echo '{GO}'"),
            format!("{name} is the Go engine, {GO}, in every directory, which an installer of "),
            format!("{GO}, as in every directory, because {name} is no choosing program"),
        ),
        (
            format!("echo '{RUST}'"),
            format!("{name} is {RUST} itself, in every directory, and the list chooses nothing."),
            format!("{RUST}, as in every directory, because {name} is no choosing program"),
        ),
    ] {
        script(&program, &text);
        let said = home.status(&home.checkout);
        assert!(said.starts_with(&begins), "{said}");
        assert!(said.contains(&answer), "{said}");
    }
    fs::remove_file(&program).expect("remove it");
    let said = home.status(&home.checkout);
    assert!(said.starts_with(&format!("There is no {name}. ")), "{said}");
}

/// Writes a start of `word` to the log.
fn start(home: &Home, at: &str, who: Chooser, engine: Engine, word: &str, exit: Exit, took: u64) {
    let begun = Begun {
        time: format!("2026-12-03T{at}Z"),
        engine,
        version: None,
        chosen_by: who,
        profile: Some(format!("/r/.sprint-weaver/agents/{word}/profile.yaml")),
        directory: "/r".to_owned(),
    };
    let start = begun.ended(exit, Duration::from_millis(took));
    append(&home.prefix.log(), &start).expect("write to the log");
}

#[test]
fn the_status_sums_up_the_log() {
    use Chooser::{Person, Repository, Word};
    use Engine::{AirApparent, CaramelOxide};
    use Exit::{Signal, Status};

    let home = Home::new();
    let empty = home.status(&home.checkout);
    assert!(empty.ends_with("holds 0 starts: 0 by a person or a skill, and 0 by a word.\n"));

    let (done, refused) = (Status(0), Status(2));
    let starts = [
        (
            "10:00:00.000",
            Repository,
            CaramelOxide,
            "pop",
            refused,
            900,
        ),
        ("10:00:01.000", Repository, CaramelOxide, "pop", done, 100),
        (
            "10:00:01.500",
            Repository,
            CaramelOxide,
            "pop",
            Signal(15),
            61_005,
        ),
        ("10:00:02.000", Word, CaramelOxide, "corpus-read", done, 10),
        ("10:00:02.001", Word, CaramelOxide, "corpus-read", done, 21),
        ("10:00:03.000", Person, AirApparent, "pop", done, 200),
    ];
    for (at, who, engine, word, exit, took) in starts {
        start(&home, at, who, engine, word, exit, took);
    }
    // A line of the canary's log, which names the Go engine as agent-kernel.
    let canary = r#"{"time":"2026-12-03T10:00:04.000Z","engine":"agent-kernel","version":"agent-kernel version v1","chosen_by":"repository","profile":"/r/.sprint-weaver/agents/pop/profile.yaml","directory":"/r","status":0,"milliseconds":400}"#;
    let mut log = fs::read_to_string(home.prefix.log()).expect("the log");
    log.push_str(canary);
    log.push('\n');
    fs::write(home.prefix.log(), log).expect("write the log");
    let said = home.status(&home.checkout);
    let holds = "holds 7 starts: 5 by a person or a skill, and 2 by a word.\n";
    assert!(said.contains(holds), "{said}");
    let table = "\
| a person | air-apparent | pop | 2 | 0 | 1 | 0.300 s | 0.400 s |
| a person | caramel-oxide | pop | 3 | 2 | 0 | 0.900 s | 61.005 s |
| a word | caramel-oxide | corpus-read | 2 | 0 | 0 | 0.015 s | 0.021 s |
";
    assert!(said.contains(table), "{said}");

    let since: Since = "2026-12-03T10:00:01.5Z".parse().expect("a time");
    let said = home.status_with(&home.checkout, Some(&since), "", "");
    let holds = "holds 5 starts from 2026-12-03T10:00:01.500Z on: 3 by ";
    assert!(said.contains(holds), "{said}");
    assert!(said.contains("| caramel-oxide | pop | 1 | 1 | 0 | 61.005 s | 61.005 s |"));
}

#[test]
fn a_time_to_count_from_is_in_utc() {
    for time in ["2026-12-03T14:00:00Z", "2026-12-03T14:00:00.1234Z"] {
        assert!(time.parse::<Since>().is_ok(), "{time}");
    }
    for no_time in [
        "2026-12-03",
        "2026-12-03T14:00:00",
        "2026-12-03T14:00:00-05:00",
        "2026-12-03 14:00:00Z",
        "2026-12-03T14:00:00.xZ",
    ] {
        assert!(no_time.parse::<Since>().is_err(), "{no_time}");
    }
}
