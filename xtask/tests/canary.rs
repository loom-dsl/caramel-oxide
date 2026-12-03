// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `cargo xtask canary` as a person starts it (st030-tpm-starts-the-rust-engine
//! R1.4). What it does to the files is tested in xtask/src/canary.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use canary::{INHERITED, NAMED, Prefix, is_program};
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
fn canary_does_not_take_this_command_for_its_program() {
    // `cargo xtask compare` has the name agent-kernel where it wraps an engine.
    assert!(!is_program(Path::new(XTASK)).expect("it is there"));
}
