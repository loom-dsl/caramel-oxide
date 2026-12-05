// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `cargo xtask canary` as a person starts it (st030-tpm-starts-the-rust-engine
//! R1.4, st042-the-repositories-move). What it does to the files is tested in
//! xtask/src/canary.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use canary::{Engine, INHERITED, NAMED, Prefix, is_program};
use tempfile::TempDir;

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

/// A prefix with a script in the place of the Go engine.
fn prefix() -> (TempDir, Prefix) {
    let dir = tempfile::tempdir().expect("a directory");
    let prefix = Prefix::new(dir.path().to_owned());
    let program = prefix.program();
    fs::create_dir(dir.path().join("bin")).expect("make bin");
    fs::write(&program, "#!/bin/sh\necho agent-kernel version v1\n").expect("write the engine");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it a program");
    (dir, prefix)
}

fn canary(prefix: &Path, arguments: &[&str]) -> Output {
    Command::new(XTASK)
        .arg("canary")
        .args(arguments)
        .arg("--prefix")
        .arg(prefix)
        // The tests may run in a word that the canary started.
        .env_remove(NAMED)
        .env_remove(INHERITED)
        .output()
        .expect("xtask runs")
}

#[test]
fn canary_status_and_off_succeed_where_the_canary_is_off() {
    let (dir, prefix) = prefix();
    for (arguments, want) in [
        (vec!["status"], "The canary is off: "),
        (vec!["status", "--directory", "/"], "The canary is off: "),
        (
            vec!["off"],
            "The canary is off already, and nothing was changed: ",
        ),
    ] {
        let output = canary(dir.path(), &arguments);
        assert!(output.status.success(), "{output:?}");
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(said.starts_with(want) && said.ends_with(".\n"), "{said}");
        assert!(said.contains("agent-kernel version v1"), "{said}");
    }
    assert!(!prefix.share().exists());
}

#[test]
fn canary_on_refuses_a_commit_that_this_checkout_does_not_have() {
    let (dir, prefix) = prefix();
    let output = canary(dir.path(), &["on", "--commit", &"0".repeat(40)]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains(" has no commit 000000"), "{said}");
    assert!(!prefix.share().exists());
}

#[test]
fn canary_move_and_back_say_by_their_exit_status_that_not_all_is_done() {
    let (dir, prefix) = prefix();
    let program = |path: &Path, text: &str| {
        fs::write(path, format!("#!/bin/sh\n{text}\n")).expect("write a program");
        let mode = fs::Permissions::from_mode(0o755);
        fs::set_permissions(path, mode).expect("make it one");
    };
    program(&prefix.program(), "# the canary of caramel-oxide");
    fs::create_dir_all(prefix.share()).expect("make share");
    // It loads each word.
    program(&prefix.engine(Engine::CaramelOxide), "echo caramel-oxide 1");
    let checkout = |name: &str, words: &[&str]| {
        let checkout = dir.path().join(name);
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
    };
    let (one, empty) = (checkout("one", &["pop"]), checkout("empty", &[]));
    let left = format!("Error: not done for 1:\n- {empty}: a/empty has no word in ");
    for (arguments, status, out, err) in [
        (vec!["move", &empty, &one], 1, "a/one runs on ", &*left),
        (vec!["move", &one], 0, "a/one was on the list already ", ""),
        (vec!["back", "a/one"], 0, "a/one runs on the Go engine ", ""),
        (
            vec!["back", &one, "one"],
            1,
            "a/one was not on the list.\n",
            "Error: not done for 1:\n- one is no checkout ",
        ),
        (
            vec!["back", "--all"],
            0,
            "Every repository runs on the ",
            "",
        ),
    ] {
        let output = canary(dir.path(), &arguments);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(said.starts_with(out), "{said}");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(
            said.starts_with(err) && said.is_empty() == err.is_empty(),
            "{said}"
        );
    }
    let list = fs::read_to_string(prefix.repositories()).expect("the list");
    assert_eq!(list, "[]\n");
}

#[test]
fn canary_does_not_take_this_command_for_its_program() {
    // `cargo xtask compare` has the name agent-kernel where it wraps an engine.
    assert!(!is_program(Path::new(XTASK)).expect("it is there"));
}
