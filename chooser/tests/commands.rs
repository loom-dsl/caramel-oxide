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

//! The commands of a person as a person starts them, under the program's own name
//! `caramel-oxide-chooser` (st038-a-published-release R3.2,
//! st042-the-repositories-move). What they do to the files is tested in
//! src/commands.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use caramel_oxide_chooser::{Engine, INHERITED, INHERITED_BEFORE, NAMED, Prefix};
use tempfile::TempDir;

/// An install with the program as `caramel-oxide-chooser`, a script that says it is
/// a choosing program as `agent-kernel`, and a caramel-oxide that loads each word.
fn install() -> (TempDir, Prefix) {
    let dir = tempfile::tempdir().expect("a directory");
    let root = dir.path().canonicalize().expect("it is there");
    let prefix = Prefix::new(root.join("prefix"));
    fs::create_dir_all(prefix.share()).expect("make share");
    fs::create_dir_all(prefix.path().join("bin")).expect("make bin");
    // A copy, for the reason in tests/starts/home.rs.
    let program = env!("CARGO_BIN_EXE_caramel-oxide-chooser");
    fs::copy(program, prefix.chooser()).expect("copy the program");
    script(&prefix.program(), "# the choosing program of caramel-oxide");
    script(
        &prefix.engine(Engine::AirApparent),
        "echo 'agent-kernel version v1'",
    );
    script(
        &prefix.engine(Engine::CaramelOxide),
        "echo 'caramel-oxide version 0.20261206.0 (commit a)'",
    );
    (dir, prefix)
}

fn script(path: &Path, text: &str) {
    fs::write(path, format!("#!/bin/sh\n{text}\n")).expect("write a program");
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(path, mode).expect("make it one");
}

fn chooser(prefix: &Prefix, arguments: &[&str]) -> Output {
    Command::new(prefix.chooser())
        .args(arguments)
        // The tests may run in a word that the program started.
        .env_remove(NAMED)
        .env_remove(INHERITED)
        .env_remove(INHERITED_BEFORE)
        .output()
        .expect("the program runs")
}

/// Makes a checkout of `a/<name>` with these words, without git.
fn checkout(root: &Path, name: &str, words: &[&str]) -> String {
    let checkout = root.join(name);
    for word in words {
        let word = checkout.join(".sprint-weaver/agents").join(word);
        fs::create_dir_all(&word).expect("make a word");
        fs::write(word.join("profile.yaml"), "").expect("write a profile");
    }
    let git = checkout.join(".git");
    fs::create_dir_all(git.join("objects")).expect("make a repository");
    fs::create_dir(git.join("refs")).expect("make its refs");
    fs::write(git.join("HEAD"), "ref: refs/heads/main\n").expect("write its HEAD");
    let origin = format!("[remote \"origin\"]\n\turl = git@github.com:a/{name}.git\n");
    fs::write(git.join("config"), origin).expect("write its configuration");
    checkout.to_str().expect("a text").to_owned()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("a text")
}

#[test]
fn move_and_back_say_by_their_exit_status_that_not_all_is_done() {
    let (dir, prefix) = install();
    let root: PathBuf = dir.path().canonicalize().expect("it is there");
    let (one, empty) = (
        checkout(&root, "one", &["pop"]),
        checkout(&root, "empty", &[]),
    );
    let left = format!(
        "the choosing program of caramel-oxide: not done for 1:\n- {empty}: a/empty has no word in "
    );
    for (arguments, status, out, err) in [
        (vec!["move", &empty, &one], 1, "a/one runs on ", &*left),
        (vec!["move", &one], 0, "a/one was on the list already ", ""),
        (vec!["back", "a/one"], 0, "a/one runs on the Go engine ", ""),
        (
            vec!["back", &one, "one"],
            1,
            "a/one was not on the list.\n",
            "the choosing program of caramel-oxide: not done for 1:\n- one is no checkout ",
        ),
        (
            vec!["back", "--all"],
            0,
            "Every repository runs on the ",
            "",
        ),
    ] {
        let output = chooser(&prefix, &arguments);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let said = text(&output.stdout);
        assert!(said.starts_with(out), "{said}");
        let said = text(&output.stderr);
        assert!(
            said.starts_with(err) && said.is_empty() == err.is_empty(),
            "{said}"
        );
    }
    let list = fs::read_to_string(prefix.repositories()).expect("the list");
    assert_eq!(list, "[]\n");
}

#[test]
fn status_names_the_release_and_the_engine_of_a_directory() {
    let (dir, prefix) = install();
    fs::write(
        prefix.release(),
        "caramel-oxide version 0.20261206.0 (commit a)\n",
    )
    .expect("write the release");
    let directory = dir.path().to_str().expect("a text");
    let output = chooser(&prefix, &["status", "--directory", directory]);
    assert!(output.status.success(), "{output:?}");
    let said = text(&output.stdout);
    let begins = format!("{} is the choosing program: ", prefix.program().display());
    assert!(said.starts_with(&begins), "{said}");
    for line in [
        "- release: caramel-oxide version 0.20261206.0 (commit a)\n",
        "- air-apparent: agent-kernel version v1\n",
        "- on the list: no repository\n",
        ": agent-kernel version v1, because it is no repository whose origin is on github.com\n",
        "holds 0 starts: 0 by a person or a skill, and 0 by a word.\n",
    ] {
        assert!(said.contains(line), "{line} in {said}");
    }
    let since = ["status", "--since", "2026-12-03T14:00:00Z"];
    assert!(chooser(&prefix, &since).status.success());
}

#[test]
fn a_command_line_that_is_no_command_exits_with_2() {
    let (_dir, prefix) = install();
    for arguments in [
        &[][..],
        &["on"],
        &["off"],
        &["move"],
        &["back"],
        &["back", "--all", "a/b"],
        &["status", "--since", "today"],
        &["status", "--prefix", "/tmp"],
    ] {
        let output = chooser(&prefix, arguments);
        assert_eq!(output.status.code(), Some(2), "{arguments:?}: {output:?}");
        assert_eq!(text(&output.stdout), "", "{arguments:?}");
        assert!(!output.stderr.is_empty(), "{arguments:?}");
    }
    assert!(!prefix.repositories().exists(), "nothing was done");
}

#[test]
fn help_names_each_command() {
    let (_dir, prefix) = install();
    let output = chooser(&prefix, &["--help"]);
    assert!(output.status.success(), "{output:?}");
    let said = text(&output.stdout);
    assert!(
        said.starts_with("Moves a repository's words onto caramel-oxide"),
        "{said}"
    );
    for command in ["move", "back", "status"] {
        assert!(
            said.contains(&format!("\n  {command} ")),
            "{command} in {said}"
        );
    }
}
