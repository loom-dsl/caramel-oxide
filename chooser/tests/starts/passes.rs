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

//! What goes through between the caller and the engine, and what the log keeps of
//! it (st030-tpm-starts-the-rust-engine R1.1, R1.3).

use std::fs::{self, File};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use caramel_oxide_chooser::Engine;
use caramel_oxide_chooser::log::{Chooser, Exit, time};
use serde_json::Value;

use super::home::{Home, ended, facts, run, send, text, until};

#[test]
fn the_arguments_the_streams_and_the_exit_status_are_the_engines() {
    let script = r#"
for argument; do printf '<%s>' "$argument"; done
cat
echo "$TOLD in $PWD" >&2
exit 2
"#;
    let home = Home::new(script);
    let place = home.directory("a place");
    let arguments = [
        "--profile=a b/profile.yaml",
        "",
        "--request",
        "*",
        "--",
        "--version",
        "$HOME",
    ];
    let input = home.path("input");
    fs::write(&input, "from the input\n").expect("write the input");
    let mut command = home.command(&place);
    command.args(arguments).env("TOLD", "told");
    let output = run(command.stdin(File::open(&input).expect("open the input")));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        text(&output.stdout),
        "<--profile=a b/profile.yaml><><--request><*><--><--version><$HOME>from the input\n"
    );
    let told = format!("told in {}\n", place.display());
    assert_eq!(text(&output.stderr), told);
    let want = (Engine::AirApparent, Chooser::Repository, Exit::Status(2));
    assert_eq!(facts(&home.only_start()), want);
}

#[test]
fn both_outputs_in_one_file_keep_their_order() {
    let home = Home::new("for i in 1 2 3; do echo $i; echo -$i >&2; done");
    let path = home.path("both");
    let both = File::create(&path).expect("create the file");
    let again = both.try_clone().expect("the same file");
    let mut command = home.command(&home.path(""));
    let status = command.stdout(both).stderr(again).status();
    assert!(status.expect("the program runs").success());
    let written = fs::read_to_string(&path).expect("read the file");
    assert_eq!(written, "1\n-1\n2\n-2\n3\n-3\n");
}

#[test]
fn an_engine_that_a_signal_ends_ends_the_program_by_it() {
    let home = Home::new("kill -\"$1\" $$");
    for signal in [15, 9, 13, 2] {
        let mut command = home.command(&home.path(""));
        let output = run(command.arg(signal.to_string()));
        assert_eq!(output.status.signal(), Some(signal), "{output:?}");
        let last = home.starts().pop().expect("a start");
        assert_eq!(last.exit, Exit::Signal(signal));
    }
}

/// Writes down its process and, once, the signal that is its argument, and exits
/// with 7 then. It ends with the test too, if that should fail.
const CATCHES: &str = r#"
trap "echo '$1' > \"$HOME/got\"; exit 7" "$1"
echo "$$" > "$HOME/process"
while [ -d "$HOME" ]; do sleep 0.01; done
"#;

/// Sends `signal` to a program, or to its whole group as a terminal does, and
/// returns whether the engine got it.
///
/// A signal can come before the program listens for any, which it does a moment
/// after the engine is there. It ends the program then, as it would end an engine
/// at that moment.
fn reaches_the_engine(signal: &str, to_the_group: bool) -> bool {
    let home = Home::new(CATCHES);
    let mut command = home.command(&home.path(""));
    command.env("HOME", home.path("")).arg(signal);
    let program = command.process_group(0).spawn();
    let program = program.expect("the program runs");
    home.wait_for("process");
    let group = if to_the_group { "-" } else { "" };
    assert!(send(signal, &format!("{group}{}", program.id())));
    let status = ended(program);
    if status.signal().is_some() {
        return false;
    }
    assert_eq!(status.code(), Some(7), "{signal}");
    assert_eq!(home.wait_for("got"), signal);
    assert_eq!(home.only_start().exit, Exit::Status(7));
    true
}

#[test]
fn a_signal_to_the_program_reaches_the_engine() {
    for signal in ["HUP", "INT", "QUIT", "TERM", "USR1", "USR2"] {
        until(&format!("the engine gets SIG{signal}"), || {
            reaches_the_engine(signal, false).then_some(())
        });
    }
}

#[test]
fn a_signal_from_the_terminal_ends_the_engine_as_it_would_without_the_program() {
    until("the engine gets SIGINT", || {
        reaches_the_engine("INT", true).then_some(())
    });
}

#[test]
fn a_signal_that_the_caller_ignores_is_ignored() {
    let home = Home::new("kill -HUP $PPID; kill -HUP $$; echo still here");
    let mut shell = Command::new("/bin/sh");
    home.prepare(&mut shell, &home.path(""));
    let output = run(shell.args(["-c", "trap '' HUP; exec agent-kernel"]));
    assert_eq!(text(&output.stdout), "still here\n", "{output:?}");
    assert_eq!(home.only_start().exit, Exit::Status(0));
}

#[test]
fn an_engine_does_not_outlive_a_program_that_is_killed() {
    let home = Home::new(CATCHES);
    let mut command = home.command(&home.path(""));
    let program = command.env("HOME", home.path("")).arg("TERM").spawn();
    let program = program.expect("the program runs");
    let engine = home.wait_for("process");
    assert!(send("KILL", &program.id().to_string()));
    assert_eq!(ended(program).signal(), Some(9));
    until("the engine has ended", || {
        (!send("0", &engine)).then_some(())
    });
    // Another process writes the line.
    until("the start is in the log", || {
        (!home.starts().is_empty()).then_some(())
    });
    let want = (Engine::AirApparent, Chooser::Repository, Exit::Signal(9));
    assert_eq!(facts(&home.only_start()), want);
}

#[test]
fn the_log_says_when_a_start_was_and_how_long_it_took() {
    let home = Home::new("sleep 0.05");
    let before = SystemTime::now();
    let clock = Instant::now();
    assert!(run(&mut home.command(&home.path(""))).status.success());
    let (after, took) = (SystemTime::now(), clock.elapsed());
    let start = home.only_start();
    let moment = start.begun.time;
    assert!(time(before) <= moment && moment <= time(after), "{moment}");
    let logged = Duration::from_millis(start.milliseconds);
    let least = Duration::from_millis(50);
    assert!(least <= logged && logged <= took, "{logged:?} of {took:?}");
}

#[test]
fn the_log_holds_nothing_of_the_request_the_outputs_or_the_environment() {
    let script = r#"
cat "$4"
cat "$4" >&2
echo "$PRIVATE" | tee /dev/stderr
exit 1
"#;
    let home = Home::new(script);
    let request = home.path("request.json");
    fs::write(&request, "{\"first\": \"of the request\"}").expect("write the request");
    let mut command = home.command(&home.path(""));
    command
        .args(["--profile", "word/profile.yaml", "--request"])
        .arg(&request)
        .arg("--otel-service-name=of the arguments")
        .env("PRIVATE", "of the environment");
    let output = run(&mut command);
    for said in [&output.stdout, &output.stderr] {
        let said = text(said);
        assert!(said.contains("of the request") && said.contains("of the environment"));
    }
    let log = fs::read_to_string(home.prefix.log()).expect("read the log");
    let line: Value = serde_json::from_str(&log).expect("one line");
    let fields: Vec<&String> = line.as_object().expect("an object").keys().collect();
    let want = [
        "chosen_by",
        "directory",
        "engine",
        "milliseconds",
        "profile",
        "status",
        "time",
        "version",
    ];
    assert_eq!(fields, want);
    for private in [" of the ", "request", "PRIVATE"] {
        assert!(!log.contains(private), "{log}");
    }
}
