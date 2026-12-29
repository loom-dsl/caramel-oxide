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

//! `caramel run --script` over the composed machine of the core's own tests,
//! whose record there is the same.

/// The directory of the machine and its profile.
const DESK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/ft002_the_scripted_run/desk"
);

/// The scripts.
const SCRIPTS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/ft002_the_scripted_run/scripts"
);

/// A file that each run can have as its request, which no test reads.
const REQUEST: &str = "profile.yaml";

/// One run of `caramel run`: its exit status and what it wrote to each stream.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// Runs the profile in the machine's directory with a script.
fn run(script: &str, arguments: &[&str]) -> Run {
    let mut command = assert_cmd::cargo::cargo_bin_cmd!("caramel");
    let output = command
        .current_dir(DESK)
        .args(["run", "--script", &path(script)])
        .args(arguments)
        .output()
        .expect("the built caramel binary runs");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).expect("standard output is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("standard error is UTF-8"),
    }
}

fn path(script: &str) -> String {
    format!("{SCRIPTS}/{script}.jsonl")
}

/// Runs the profile with a script and a request.
fn desk(script: &str) -> Run {
    run(script, &["--request", REQUEST, "profile.yaml"])
}

#[test]
fn a_run_that_succeeds_exits_0_and_its_record_is_all_it_writes() {
    let done = desk("sent");
    assert_eq!((done.code, &*done.stderr), (Some(0), ""));
    insta::assert_snapshot!(done.stdout);
    let again = run("sent", &["--request", REQUEST, "./profile.yaml"]);
    assert_eq!(again.stdout, done.stdout);
}

#[test]
fn a_run_that_ends_otherwise_exits_1_with_its_record() {
    let done = desk("damaged");
    assert_eq!((done.code, &*done.stderr), (Some(1), ""));
    let end = "{\"type\":\"end\",\"state\":\"Returned\",\"status\":\"failed\",\"iterations\":1}\n";
    assert!(done.stdout.ends_with(end), "{}", done.stdout);
}

#[test]
fn what_a_run_says_to_its_reader_is_on_standard_error() {
    let done = desk("unfit");
    assert_eq!(done.code, Some(1));
    assert_eq!(
        done.stderr,
        "caramel: look failed: tool look sent a Sound message that does not conform to its type: to is required and missing\n"
    );
}

#[test]
fn a_script_of_another_run_exits_2_with_the_record_up_to_there() {
    for (script, reason, lines) in [
        (
            "short",
            "the results end, and the run waits for one of post",
            5,
        ),
        (
            "long",
            "line 3: the run has ended before this result of post",
            4,
        ),
        (
            "other",
            "line 2: the result is of look, and the run waits for one of post",
            5,
        ),
    ] {
        let done = desk(script);
        assert_eq!(done.code, Some(2), "{script}");
        let reason = format!("caramel: {}: {reason}\n", path(script));
        assert_eq!(done.stderr, reason);
        assert_eq!(done.stdout.lines().count(), lines, "{}", done.stdout);
    }
}

#[test]
fn a_run_that_cannot_start_exits_2_and_writes_no_record() {
    let faulty = format!(
        "{}: line 2: a result has either `exit` or `signal`",
        path("faulty")
    );
    let no_script = format!("cannot read {}: ", path("none"));
    for (script, arguments, reason) in [
        ("faulty", ["--request", REQUEST, "profile.yaml"], &*faulty),
        ("none", ["--request", REQUEST, "profile.yaml"], &*no_script),
        (
            "sent",
            ["--request", "none", "profile.yaml"],
            "cannot read none: ",
        ),
        (
            "sent",
            ["--request", REQUEST, "machine.yaml"],
            "machine.yaml is no agent-profile",
        ),
        (
            "sent",
            ["--request", REQUEST, "none.yaml"],
            "cannot read none.yaml: ",
        ),
    ] {
        let done = run(script, &arguments);
        assert_eq!((done.code, &*done.stdout), (Some(2), ""), "{reason}");
        let reason = format!("caramel: {reason}");
        assert!(done.stderr.starts_with(&reason), "{}", done.stderr);
    }
}

#[test]
fn a_profile_that_the_checker_refuses_does_not_run() {
    let done = run(
        "sent",
        &[
            "../../loom-specification/v2.0/fixtures/specification/machine-transitions/undeclared-next.yaml",
        ],
    );
    assert_eq!((done.code, &*done.stdout), (Some(2), ""));
    assert!(done.stderr.contains("R-MACH-011"), "{}", done.stderr);
}

#[test]
fn a_usage_error_exits_2() {
    let output = assert_cmd::cargo::cargo_bin_cmd!("caramel")
        .args(["run", "profile.yaml"])
        .output()
        .expect("the built caramel binary runs");
    assert_eq!(output.status.code(), Some(2), "a script is required");
}
