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

//! What a run prints, how it exits, and what ends it from outside
//! (srd023-the-run R2, R4.9).

use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::iter;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use super::desk::{Desk, Run, ending, run, text};
use super::go_engine::go_engine;

/// Bounds every wait that no test is about.
pub const HANG_GUARD: Duration = Duration::from_mins(5);

#[test]
fn a_run_that_succeeds_prints_its_report_and_exits_0() {
    let desk = Desk::new();
    let done = run(&mut desk.command("echo one", "echo two"));
    done.ended(0, "succeeded", "Done");
    assert_eq!(
        done.stdout, "one\n",
        "the report is the marked step's output"
    );
    let lines: Vec<&str> = done.stderr.lines().collect();
    assert_eq!(lines.len(), 3, "{}", done.stderr);
    let end = " run complete: status=succeeded iterations=2 tokens_in=0 tokens_out=0 duration=";
    assert!(lines[0].contains(end), "{}", done.stderr);
}

#[test]
fn a_run_that_fails_prints_its_report_and_exits_2() {
    let desk = Desk::new();
    let done = run(&mut desk.command("echo one", "echo two; exit 3"));
    done.ended(2, "failed", "Refused");
    assert_eq!(done.stdout, "one\n");
    let last = " run failed at second: One -> Two on Broke: two\n";
    assert!(done.stderr.contains(last), "{}", done.stderr);

    let long = "printf '\\n'; head -c 399 /dev/zero | tr '\\000' x; printf 'é'; exit 1";
    let done = run(&mut desk.command(long, ""));
    let cut = format!(" on Broke: {}...\n", "x".repeat(399));
    assert!(done.stderr.contains(&cut), "{}", done.stderr);
}

#[test]
fn a_default_row_that_parses_ends_a_step_the_same_on_both_programs() {
    const DECLARATIONS: &str = "word/declarations.yaml";
    const TEXT: &str = "signal: Broke, message: builtin.Message<builtin.Text>";
    const SCRIPTS: &str = "signal: Broke, message: builtin.Message<two-scripts-types.Scripts>";
    let desk = Desk::new();
    let declared = desk.read(DECLARATIONS).replace(TEXT, SCRIPTS);
    let parsed = declared.replace("{default: Broke}", "{default: Broke, parse: json}");
    assert_ne!(parsed, declared);
    desk.write(DECLARATIONS, &parsed);
    for program in iter::once(env!("CARGO_BIN_EXE_caramel-oxide")).chain(go_engine()) {
        for (first, report) in [
            ("echo '{\"first\": \"a\"}'; exit 3", "{\"first\": \"a\"}\n"),
            ("echo '{}'; kill -9 $$", "{}\n"),
            (
                "echo no; exit 3",
                "first: exit 3 output is not JSON for Broke (srd023 R8.5)\n",
            ),
            (
                "echo no; kill -9 $$",
                "first: exit -1 output is not JSON for Broke (srd023 R8.5)\n",
            ),
        ] {
            let ours = desk.command(first, "");
            let mut command = Command::new(program);
            command.current_dir(desk.path("")).args(ours.get_args());
            let done = run(&mut command);
            done.ended(2, "failed", "Refused");
            assert_eq!(done.stdout, report, "{program}: {first}");
        }
    }
}

#[test]
fn a_run_without_a_summary_prints_nothing() {
    let desk = Desk::new();
    let done = run(&mut desk.command(":", "echo two"));
    done.ended(0, "succeeded", "Done");
    assert_eq!(done.stdout, "");
}

#[test]
fn a_step_that_the_engine_ends_is_said_with_its_reason() {
    let desk = Desk::new();
    desk.change(
        "word/machine.yaml",
        "command_timeout: 1h",
        "command_timeout: 1s",
    );
    let done = run(&mut desk.command("echo one; sleep 600", ""));
    done.ended(2, "failed", "Refused");
    assert_eq!(done.stdout, "timeout: first\n");
    assert!(
        done.stderr.starts_with("first failed: timeout: first\n"),
        "{}",
        done.stderr
    );
}

#[test]
fn both_outputs_in_one_file_end_with_the_two_lines() {
    let desk = Desk::new();
    let file = File::create(desk.path("both")).expect("a file");
    let again = file.try_clone().expect("a second handle");
    let mut command = desk.command("echo one", "exit 1");
    let status = command.stdout(file).stderr(again).status();
    assert_eq!(status.expect("it runs").code(), Some(2));
    let both = desk.read("both");
    let lines: Vec<&str> = both.lines().collect();
    assert!(
        lines[0].contains("run complete: ") && lines[1].contains("run failed at "),
        "{both}"
    );
    let rest = format!("one\n{}", ending("failed", "Refused"));
    assert!(both.ends_with(&rest), "{both}");
}

#[test]
fn a_report_that_cannot_be_written_is_no_success() {
    let desk = Desk::new();
    let read_only = File::open(desk.path("word/profile.yaml")).expect("a file");
    let done = run(desk.command("echo one", "touch made").stdout(read_only));
    done.ended(2, "succeeded", "Done");
    let reason = "Error: cannot write standard output: ";
    assert!(done.stderr.contains(reason), "{}", done.stderr);
    assert!(desk.has_made());
    // Nothing is lost where there is no report.
    let read_only = File::open(desk.path("word/profile.yaml")).expect("a file");
    run(desk.command(":", "").stdout(read_only)).ended(0, "succeeded", "Done");
}

/// What the processes of a script that holds a named pipe write to it. It ends
/// when the last of them has.
pub fn held(desk: &Desk) -> Receiver<String> {
    let made = Command::new("mkfifo").arg(desk.path("held")).status();
    assert!(made.expect("mkfifo runs").success());
    let (path, (tell, heard)) = (desk.path("held"), mpsc::channel());
    thread::spawn(move || {
        let held = BufReader::new(File::open(path).expect("a pipe can be read"));
        for line in held.lines() {
            // The test has failed when nobody hears it.
            let _ = tell.send(line.expect("a line is UTF-8"));
        }
    });
    heard
}

#[test]
fn a_signal_cancels_the_run_and_leaves_no_process() {
    // The script ignores both signals, and so does the process it starts.
    let script = "trap '' INT TERM; exec 3> held; sleep 600 & echo started >&3; echo part; wait";
    for (signal, scripts, state, report) in [
        ("INT", (script, "touch made"), "One", "cancelled: first\n"),
        ("TERM", (script, "touch made"), "One", "cancelled: first\n"),
        ("INT", ("echo one", script), "Two", "one\n"),
        ("TERM", ("echo one", script), "Two", "one\n"),
    ] {
        let desk = Desk::new();
        let heard = held(&desk);
        let running = desk
            .command(scripts.0, scripts.1)
            .args(["--record", "record"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("caramel-oxide starts");
        assert_eq!(heard.recv_timeout(HANG_GUARD).as_deref(), Ok("started"));
        let number = running.id().to_string();
        let sent = Command::new("kill").args(["-s", signal, &number]).status();
        assert!(sent.expect("kill runs").success());
        let done = Run::from(running.wait_with_output().expect("it ends"));
        done.ended(2, "cancelled", state);
        assert_eq!(done.stdout, report, "{signal} in {state}");
        assert!(!done.stderr.contains("run failed at"), "{}", done.stderr);
        assert!(!desk.has_made(), "nothing follows the step");
        let left = heard.recv_timeout(HANG_GUARD);
        assert_eq!(
            left,
            Err(RecvTimeoutError::Disconnected),
            "a process is left"
        );
        let end = format!(r#"{{"type":"end","state":"{state}","status":"cancelled","iterations":"#);
        let record = desk.read("record");
        let last = record.lines().last().expect("the record has an end");
        assert!(last.starts_with(&end), "{record}");
    }
}

#[test]
fn the_program_is_the_same_under_another_name() {
    let desk = Desk::new();
    fs::create_dir(desk.path("bin")).expect("made");
    // A copy, because macOS now and then ends a program whose file gets a link.
    let name = desk.path("bin/agent-kernel");
    fs::copy(env!("CARGO_BIN_EXE_caramel-oxide"), &name).expect("copied");
    let script = "agent-kernel --version";
    let path = std::env::var("PATH").expect("the tests have a PATH");
    let path = format!("{}:{path}", text(&desk.path("bin")));
    let done = run(desk.command(script, "").env("PATH", path));
    // The version line is the program's own, whatever commit it was built from.
    assert_eq!(done.stdout, run(desk.bare().arg("--version")).stdout);
}
