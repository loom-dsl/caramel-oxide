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

//! Each flag, and every way to fail before a run (srd023-the-run R1, R2.4,
//! R2.5, R7.3).

use std::fs;
use std::process::Command;

use super::desk::{Desk, MADE, run, text};

/// A script that leaves a file where it ran.
const MAKE: &str = "touch made";

/// The release and the commit that the build of these tests was told, as the
/// build of the program was (srd023-the-run R1.8). An empty value counts as none.
fn told(value: Option<&'static str>) -> Option<&'static str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

#[test]
fn the_version_is_one_line_whatever_else_is_asked_for() {
    let desk = Desk::new();
    // The version is the release's that the build was given, or the crate's with
    // the bracket saying that there is none; what follows names the commit, or
    // says that the build has none.
    let start = match told(option_env!("CARAMEL_OXIDE_RELEASE")) {
        Some(release) => format!("caramel-oxide version {release} ("),
        None => format!(
            "caramel-oxide version {} (no release, ",
            env!("CARGO_PKG_VERSION")
        ),
    };
    let end = match told(option_env!("CARAMEL_OXIDE_COMMIT")) {
        Some(commit) => format!("commit {commit})\n"),
        None => "build of no named commit)\n".to_owned(),
    };
    for arguments in [
        &["--version"][..],
        &["-v"],
        &["--version=true"],
        &["agent-kernel", "--version"],
        &["--version", "--validate-config", "--profile", "none.yaml"],
    ] {
        let done = run(desk.bare().args(arguments));
        let printed = (done.code, &*done.stderr);
        assert_eq!(printed, (Some(0), ""), "{arguments:?}");
        let line = done
            .stdout
            .strip_suffix(&end)
            .and_then(|line| line.strip_prefix(&start));
        assert_eq!(line, Some(""), "{}", done.stdout);
    }
}

#[test]
fn a_wrong_flag_or_none_that_names_the_profile_starts_no_run() {
    let desk = Desk::new();
    for (arguments, reason) in [
        (&[][..], "Error: --profile is required\n"),
        (&["--profile="], "Error: --profile is required\n"),
        (&["--profile"], "a value is required for '--profile"),
        (&["--bogus"], "Error: unexpected argument '--bogus'"),
        (&["--version", "--bogus"], "unexpected argument '--bogus'"),
        (&["--help", "--bogus"], "unexpected argument '--bogus'"),
        (&["--version=perhaps"], "it is neither true nor false"),
    ] {
        run(desk.bare().args(arguments)).is_refused(reason);
    }
}

#[test]
fn a_flag_has_its_value_after_a_space_or_an_equals_sign_and_the_last_one_counts() {
    let desk = Desk::new();
    desk.write("text", "one");
    desk.change(
        "word/machine.yaml",
        "action: second",
        "action: second, label: s",
    );
    for arguments in [
        &[
            "--profile",
            "word/profile.yaml",
            "--request",
            "request.json",
        ][..],
        &["--profile=word/profile.yaml", "--request=request.json"],
        &[
            "agent-kernel",
            "--profile=none.yaml",
            "ignored",
            "--profile=word/profile.yaml",
            "--request=text",
            "--request",
            "request.json",
            "--validate-config=false",
            "--child-agent-binary=none",
            "--",
            "--bogus",
        ],
    ] {
        desk.command("echo one", "");
        let done = run(desk.bare().args(arguments));
        assert_eq!(
            (done.code, &*done.stdout),
            (Some(0), "one\n"),
            "{arguments:?}"
        );
    }
}

#[test]
fn the_core_root_places_the_standard_library() {
    let desk = Desk::new();
    for unit in ["declarations.yaml", "types.yaml"] {
        fs::create_dir_all(desk.path("core/tools/desk")).expect("made");
        let library = desk.path("core/tools/desk").join(unit);
        fs::rename(desk.path("word").join(unit), library).expect("moved");
    }
    let named = "packages: [agent-core-tools]\n\
                 tool_declarations: [\"agent-core-tools:desk/declarations.yaml\"]";
    desk.change(
        "word/profile.yaml",
        "tool_declarations: [declarations.yaml]",
        named,
    );
    let done = run(desk.command("echo one", "").args(["--core-root", "core"]));
    assert_eq!(
        (done.code, &*done.stdout),
        (Some(0), "one\n"),
        "{}",
        done.stderr
    );
    run(&mut desk.command("echo one", "")).is_refused("--core-root <dir> gives");
}

#[test]
fn the_tools_run_in_the_directory_that_is_named() {
    let desk = Desk::new();
    let there = |path: &str| format!("{0}\n{0}\n", text(&desk.path(path)));
    let place = |arguments: &[&str]| {
        fs::create_dir_all(desk.path("word/sub")).expect("made");
        let script = "pwd; echo \"$PWD\"";
        let done = run(desk.command(script, "").args(arguments));
        assert_eq!(done.code, Some(0), "{}", done.stderr);
        done.stdout
    };
    assert_eq!(place(&[]), there("").replace("/\n", "\n"));
    assert_eq!(place(&["--directory", "word"]), there("word"));
    assert_eq!(place(&["--directory", "./word/../word"]), there("word"));
    assert_eq!(
        place(&["--directory", text(&desk.path("word"))]),
        there("word")
    );

    // The profile's own workspace lies beside it, wherever the command starts.
    desk.change(
        "word/profile.yaml",
        "name: two",
        "directory: sub\nname: two",
    );
    assert_eq!(place(&[]), there("word/sub"));
    assert_eq!(place(&["--directory="]), there("word/sub"));
    assert_eq!(place(&["--directory", "word"]), there("word"));
    desk.change("word/profile.yaml", "directory: sub", "directory: .");
    assert_eq!(place(&[]), there("word"));
}

#[test]
fn a_directory_that_is_not_there_fails_the_first_tool() {
    let desk = Desk::new();
    let done = run(desk.command(MAKE, "").args(["--directory", "none"]));
    done.ended(2, "failed", "Refused");
    assert!(done.stderr.starts_with("first failed: "), "{}", done.stderr);
}

#[test]
fn the_request_is_the_output_of_the_step_seed() {
    let desk = Desk::new();
    desk.write("text", "first: echo\n");
    let mut command = desk.bare();
    command.args(["--profile", "word/profile.yaml"]);
    for (request, reason) in [
        (None, "no prior step labeled \"seed\""),
        (Some("text"), "step \"seed\" output is not a JSON object"),
    ] {
        let mut command = desk.bare();
        command.args(["--profile", "word/profile.yaml"]);
        command.args(request.map(|request| format!("--request={request}")));
        let done = run(&mut command);
        done.ended(2, "failed", "Refused");
        assert!(done.stdout.contains(reason), "{}", done.stdout);
    }
    let reason = "Error: cannot read the request none: ";
    run(command.args(["--request", "none"])).is_refused(reason);
}

#[test]
fn a_check_alone_runs_nothing() {
    let desk = Desk::new();
    let check = ["--validate-config", "--record", "record"];
    let done = run(desk.command(MAKE, "").args(check));
    let line = "config valid: profile word/profile.yaml\n";
    let printed = (done.code, &*done.stdout, &*done.stderr);
    assert_eq!(printed, (Some(0), "", line));
    assert!(!desk.has_made() && !desk.path("record").exists());

    desk.change(
        "word/machine.yaml",
        "command_timeout: 1h",
        "command_timeout: 1",
    );
    let reason = "Error: word/profile.yaml is refused: the machine's budget";
    run(desk.command(MAKE, "").args(check)).is_refused(reason);
}

#[test]
fn a_profile_that_is_refused_starts_no_process() {
    let reads = |file: &str| format!("Error: cannot read {file}: ");
    for (file, from, to, reason) in [
        // A finding of the checker, as `caramel check` renders it.
        ("machine.yaml", "next: Done", "next: Gone", "R-MACH-011"),
        // What the engine does not run. sdlc-manager's suite wants the name of
        // the tool that a machine lacks.
        (
            "machine.yaml",
            "action: second",
            "action: no_such_word",
            "the machine's action no_such_word is no tool of the profile",
        ),
        (
            "machine.yaml",
            "timeout: 1h",
            "timeout: 0s",
            "the machine's budget",
        ),
        (
            "profile.yaml",
            "[tools.yaml]",
            "[none.yaml]",
            "unresolved reference",
        ),
        (
            "profile.yaml",
            "name:",
            "directory: 'gone:w'\nname:",
            "the package gone, which no",
        ),
        (
            "profile.yaml",
            "agent-profile",
            "tool-selection",
            "Error: word/profile.yaml is",
        ),
    ] {
        let desk = Desk::new();
        desk.change(&format!("word/{file}"), from, to);
        run(&mut desk.command(MAKE, "")).is_refused(reason);
        assert!(!desk.has_made(), "{file}: {to}");
    }
    let desk = Desk::new();
    let last = ["--profile", "none.yaml"];
    run(desk.command(MAKE, "").args(last)).is_refused(&reads("none.yaml"));
    let last = ["--profile", "word/machine.yaml"];
    run(desk.command(MAKE, "").args(last)).is_refused("word/machine.yaml is no agent-profile");
    assert!(!desk.has_made());
}

#[test]
fn the_record_grows_with_the_run() {
    let desk = Desk::new();
    let record = ["--record", "record"];
    let done = run(desk.command("cat record", "cp record made").args(record));
    let taken = r#"{"type":"transition","state":"Idle","signal":"Seed","tool":"first","label":null,"next":"One"}"#;
    let ran = r#"{"type":"step","tool":"first","label":null,"signal":"Ran"}"#;
    let second = r#"{"type":"transition","state":"One","signal":"Ran","tool":"second","label":null,"next":"Two"}"#;
    // The file begins with the program that runs, as `--version` names it
    // (srd023-the-run R7.3, st038-a-published-release R1.2).
    let version = run(desk.bare().arg("--version")).stdout;
    let version = serde_json::json!(version.trim_end()).to_string();
    let engine = format!(r#"{{"type":"engine","version":{version}}}"#);
    assert_eq!(done.stdout, format!("{engine}\n{taken}\n"));
    assert_eq!(
        desk.read(MADE),
        format!("{engine}\n{taken}\n{ran}\n{second}\n")
    );
    let whole = desk.read("record");
    assert!(whole.starts_with(&desk.read(MADE)), "{whole}");
    let end = r#"{"type":"end","state":"Done","status":"succeeded","iterations":2}"#;
    assert_eq!(whole.lines().last(), Some(end));
}

#[test]
fn a_record_that_cannot_be_written_starts_no_run() {
    let desk = Desk::new();
    let record = ["--record", "none/record"];
    run(desk.command(MAKE, "").args(record)).is_refused("Error: cannot write none/record: ");
    assert!(!desk.has_made());
}

/// What macOS sets in a program that is linked to its library for certificates
/// (srd023-the-run R1.9).
const SET_BY_MACOS: &str = "__CF_USER_TEXT_ENCODING=";

#[test]
fn a_tool_has_the_environment_of_the_command() {
    let desk = Desk::new();
    let environment = [
        (
            "PATH",
            std::env::var("PATH").expect("the tests have a PATH"),
        ),
        ("PWD", "/stale".to_owned()),
        ("GH_TOKEN", "not-a-token".to_owned()),
        ("EMPTY", String::new()),
        ("TWO", "a\nb".to_owned()),
    ];
    let mut shell = Command::new("sh");
    shell.args(["-c", "env", "sh"]).current_dir(desk.path(""));
    let mut command = desk.command("env", "");
    let [there, here] = [&mut shell, &mut command].map(|command| {
        let done = run(command.env_clear().envs(environment.clone()));
        let mut lines: Vec<String> = done.stdout.lines().map(str::to_owned).collect();
        lines.retain(|line| !line.starts_with(SET_BY_MACOS));
        lines.sort_unstable();
        lines
    });
    assert!(there.len() > environment.len(), "{there:?}");
    assert_eq!(here, there);
}
