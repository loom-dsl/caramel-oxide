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

//! A word that runs another one in a process of its own, on `caramel-oxide` at
//! both ends, and the same on the Go engine where there is one
//! (srd024-the-tool-kinds R4, st025-predicates-and-children AC2).

use std::fs;
use std::process::{Command, Stdio};

use super::desk::{Desk, Run, run, text};
use super::ends::{HANG_GUARD, held};
use super::go_engine::go_engine;

/// The parent's profile, and its files that a test changes.
const PARENT: &str = "parent/profile.yaml";
const MACHINE: &str = "parent/machine.yaml";
const DECLARATIONS: &str = "parent/declarations.yaml";

/// Returns `caramel-oxide` with the parent's profile, whose request the child
/// gets, and with a directory of its own for that request.
fn parent(desk: &Desk, first: &str, second: &str) -> Command {
    let mut command = desk.command(first, second);
    // The last of two profiles counts.
    with_requests(desk, command.args(["--profile", PARENT]));
    command
}

/// Gives a command the directory `requests` for the requests it writes.
fn with_requests(desk: &Desk, command: &mut Command) {
    fs::create_dir_all(desk.path("requests")).expect("made");
    command.env("TMPDIR", desk.path("requests"));
}

/// Asserts that no request of a child is left.
fn no_request_is_left(desk: &Desk) {
    let left = fs::read_dir(desk.path("requests")).expect("it can be listed");
    assert_eq!(left.count(), 0);
}

#[test]
fn each_way_a_child_ends_is_an_end_of_its_parent() {
    let gone = ["--child-agent-binary", "./gone"];
    for (scripts, flags, end, report, reason) in [
        (
            ("echo one", "echo two"),
            &[][..],
            (0, "succeeded", "Done"),
            "one\n\n",
            "",
        ),
        (
            ("echo one", "exit 3"),
            &[],
            (2, "failed", "Refused"),
            "one\n\n",
            " run failed at child: Idle -> Started on ToolFailed: one\n",
        ),
        (
            ("echo one", "echo two"),
            &gone,
            (2, "failed", "Refused"),
            "",
            ": child: fork/exec ./gone: no such file or directory\n",
        ),
    ] {
        let desk = Desk::new();
        let done = run(parent(&desk, scripts.0, scripts.1).args(flags));
        done.ended(end.0, end.1, end.2);
        assert_eq!(done.stdout, report);
        assert!(done.stderr.contains(reason), "{}", done.stderr);
        // sdlc-manager looks for this line anywhere in what a word says.
        let states = done.stderr.matches("final machine state: ");
        assert_eq!(states.count(), 1, "{}", done.stderr);
        no_request_is_left(&desk);
    }
}

#[test]
fn a_child_runs_where_its_parents_tools_do() {
    let desk = Desk::new();
    fs::create_dir(desk.path("work")).expect("made");
    let done = run(parent(&desk, "pwd", "").args(["--directory", "work"]));
    done.ended(0, "succeeded", "Done");
    assert_eq!(done.stdout, format!("{}\n\n", text(&desk.path("work"))));
}

#[test]
fn a_request_that_cannot_be_written_is_a_command_error() {
    let desk = Desk::new();
    let done = run(parent(&desk, "touch made", "").env("TMPDIR", "none"));
    done.ended(2, "failed", "Failed");
    let reason = "child: write seed request: open none/agent-seed-";
    assert!(done.stdout.starts_with(reason), "{}", done.stdout);
    assert!(!desk.has_made());
}

#[test]
fn a_signal_reaches_the_tools_of_a_child() {
    // The script ignores both signals, and so does the process it starts.
    let script = "trap '' INT TERM; exec 3> held; sleep 600 & echo started >&3; wait";
    for signal in ["INT", "TERM"] {
        let desk = Desk::new();
        let heard = held(&desk);
        let running = parent(&desk, script, "touch made")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("caramel-oxide starts");
        assert_eq!(heard.recv_timeout(HANG_GUARD).as_deref(), Ok("started"));
        let number = running.id().to_string();
        let sent = Command::new("kill").args(["-s", signal, &number]).status();
        assert!(sent.expect("kill runs").success());
        let done = Run::from(running.wait_with_output().expect("it ends"));
        done.ended(2, "cancelled", "Started");
        assert_eq!(done.stdout, "cancelled: child\n");
        assert!(!desk.has_made(), "nothing follows the step");
        assert!(heard.recv_timeout(HANG_GUARD).is_err(), "a process is left");
        no_request_is_left(&desk);
    }
}

#[test]
fn what_is_wrong_with_a_child_refuses_its_parent() {
    let long = "command_timeout: 1h";
    for (file, from, to, reason) in [
        (
            DECLARATIONS,
            "../word/profile.yaml",
            "../gone/profile.yaml",
            "gone/profile.yaml",
        ),
        (
            DECLARATIONS,
            "$from(seed).second",
            "$from(nobody).second",
            "no step on a path to `Idle` on `Seed` publishes `nobody`",
        ),
        (
            "word/machine.yaml",
            "next: Two",
            "next: Three",
            "parent/profile.yaml is refused: it starts a child: ",
        ),
        (
            "word/machine.yaml",
            "max_iterations: 10",
            "max_iterations: 0",
            "max_iterations that bounds a run",
        ),
        (
            DECLARATIONS,
            "../word/profile.yaml",
            "profile.yaml",
            "a child starts the profile it is a child of: ",
        ),
        (
            MACHINE,
            long,
            "command_timeout: 10m",
            "tool child may take 10m0s, and the command_timeout of 10m0s has to be longer",
        ),
    ] {
        let desk = Desk::new();
        desk.change(file, from, to);
        let mut command = parent(&desk, "touch made", "");
        run(&mut command).is_refused(reason);
        run(command.arg("--validate-config")).is_refused(reason);
        assert!(!desk.has_made(), "{reason}");
    }
}

#[test]
fn both_engines_end_a_parent_the_same() {
    let Some(go_engine) = go_engine() else {
        return;
    };
    let whole = "printf 'a\\n\\n'";
    for (first, second, flags) in [
        (whole, "echo two", &[][..]),
        (whole, "exit 3", &[]),
        ("exit 1", "", &[]),
        (r"printf 'a\377b'", "", &[]),
        (whole, "", &["--child-agent-binary", "./gone"]),
        ("pwd", "", &["--directory", "word"]),
        ("pwd", "", &["--directory", "./word/"]),
    ] {
        let [theirs, ours] = [go_engine, env!("CARGO_BIN_EXE_caramel-oxide")].map(|program| {
            let desk = Desk::new();
            let prepared = desk.command(first, second);
            let mut command = Command::new(program);
            command
                .args(prepared.get_args())
                .args(["--profile", PARENT])
                .args(["--child-agent-binary", program]);
            with_requests(&desk, command.args(flags).current_dir(desk.path("")));
            let output = command.output().expect("it runs");
            no_request_is_left(&desk);
            let here = text(&desk.path("")).to_owned();
            let report = String::from_utf8_lossy(&output.stdout).replace(&here, "HERE/");
            let said = String::from_utf8_lossy(&output.stderr).into_owned();
            let ending: Vec<String> = said.lines().rev().take(2).map(str::to_owned).collect();
            (output.status.code(), report, ending)
        });
        assert_eq!(ours, theirs, "{first} and {second} with {flags:?}");
    }
}
