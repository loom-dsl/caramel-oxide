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

//! Children as real processes: a small shell script in the engine's place, and
//! every way it can end (srd024-the-tool-kinds R4, srd023-the-run R4.9).

mod support;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use caramel_oxide::check;
use caramel_oxide::engine::child::{ChildEnd, ChildInput, ChildRequest};
use caramel_oxide::engine::exec::StartError;
use caramel_oxide::engine::{Engine, Outcome, Request, Step};
use caramel_oxide::model::gather_texts;
use caramel_oxide_host::CancellationToken;
use caramel_oxide_host::child::ChildHost;
use caramel_oxide_host::exec::{ExecHost, Interrupted};
use support::{HANG_GUARD, Mark, environment, install, interrupted, text_of};
use tempfile::TempDir;

/// The time limits of a test about the time limit: a machine under load may not
/// have started the child within the first.
const LIMITS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(10),
    Duration::from_secs(100),
];

/// The grace of a test about the grace.
const GRACE: Duration = Duration::from_secs(1);

/// A script in the place of the program that runs a child, and the directory
/// that its request is written to.
struct Desk {
    directory: TempDir,
}

impl Desk {
    fn new(script: &str) -> Self {
        let desk = Self {
            directory: TempDir::new().expect("a directory"),
        };
        fs::create_dir(desk.temporary()).expect("a directory for requests");
        install(&desk.program(), &format!("#!/bin/sh\n{script}\n"));
        desk
    }

    fn program(&self) -> PathBuf {
        self.directory.path().join("agent")
    }

    fn temporary(&self) -> PathBuf {
        self.directory.path().join("tmp")
    }

    /// Returns the parent's own environment, with its requests in the desk.
    fn environment(&self) -> Vec<(OsString, OsString)> {
        let temporary = ("TMPDIR".into(), self.temporary().into());
        environment().into_iter().chain([temporary]).collect()
    }

    fn host(&self) -> ChildHost {
        let parent = ExecHost::new("", self.environment());
        ChildHost::new(parent, self.program())
    }

    /// Runs the script as a child whose request is `request`.
    async fn run(&self, request: Option<&str>) -> ChildEnd {
        let request = request.map(|text| ChildInput::Bytes(text.into()));
        run(&self.host(), &child(request, HANG_GUARD)).await
    }

    /// Asserts that no request is left.
    fn is_empty(&self) {
        let left = fs::read_dir(self.temporary()).expect("it can be listed");
        assert_eq!(left.count(), 0);
    }
}

fn child(request: Option<ChildInput>, limit: Duration) -> ChildRequest {
    ChildRequest {
        profile: "/w/child/profile.yaml".to_owned(),
        request,
        limit,
    }
}

async fn run(host: &ChildHost, request: &ChildRequest) -> ChildEnd {
    let interrupt = CancellationToken::new();
    let end = host.perform(request, &interrupt).await;
    end.expect("nothing interrupts it")
}

/// Runs the child of `request` into its time limit, after it has printed
/// something.
async fn run_to_the_limit(host: &ChildHost, request: &ChildRequest) -> ChildEnd {
    for limit in LIMITS {
        let request = ChildRequest {
            limit,
            ..request.clone()
        };
        let end = run(host, &request).await;
        if end != (ChildEnd::TimedOut { output: Vec::new() }) {
            return end;
        }
    }
    panic!("the child does not start");
}

fn exited(status: i32, output: impl Into<Vec<u8>>) -> ChildEnd {
    ChildEnd::Exited {
        status,
        output: output.into(),
    }
}

/// Returns what a child printed that exited with 0.
fn printed(end: ChildEnd) -> String {
    match end {
        ChildEnd::Exited { status: 0, output } => String::from_utf8(output).expect("a text"),
        end => panic!("{end:?}"),
    }
}

#[tokio::test]
async fn a_child_gets_the_arguments_of_its_parent() {
    let desk = Desk::new(r#"for a; do echo "$a"; done"#);
    let program = || desk.program();
    let arguments = async |host: &ChildHost, profile: &str, request: Option<&str>| {
        let request = ChildRequest {
            profile: profile.to_owned(),
            ..child(request.map(|path| ChildInput::At(path.into())), HANG_GUARD)
        };
        let printed = printed(run(host, &request).await);
        printed.lines().map(str::to_owned).collect::<Vec<_>>()
    };
    let bare = desk.host();
    let alone = arguments(&bare, "/w/a/../child.yaml", None).await;
    assert_eq!(alone, ["--profile", "/w/child.yaml"]);
    let here = text_of(&env::current_dir().expect("a directory"));
    let relative = arguments(&bare, "a/../child.yaml", None).await;
    assert_eq!(relative, ["--profile", &format!("{here}/child.yaml")]);
    let full = ChildHost::new(ExecHost::new("./w/", desk.environment()), program())
        .with_core_root(Some("../core/".into()));
    let full = arguments(&full, "/p.yaml", Some("-r quest.json")).await;
    let want = [
        ["--profile", "/p.yaml"],
        ["--core-root", "../core/"],
        ["--request", "-r quest.json"],
        ["--directory", "./w/"],
    ];
    assert_eq!(full, want.concat());
    let workspace = ExecHost::in_profile_workspace(Path::new("w"), desk.environment());
    let named = arguments(&ChildHost::new(workspace, program()), "/p.yaml", None).await;
    let want = ["--profile", "/p.yaml", "--directory", &format!("{here}/w")];
    assert_eq!(named, want);
}

#[tokio::test]
async fn a_child_starts_where_its_parent_did_with_nothing_to_read() {
    let script = r#"pwd -P; echo "$MARKED"; cat; test "$(ps -o pgid= -p $$)" -eq $$ && echo own"#;
    let desk = Desk::new(script);
    let marked = ("MARKED".into(), "a value".into());
    let parent = ExecHost::new("/", desk.environment().into_iter().chain([marked]));
    let host = ChildHost::new(parent, desk.program());
    let here = env::current_dir().expect("a directory").canonicalize();
    let here = text_of(&here.expect("it is there"));
    let end = run(&host, &child(None, HANG_GUARD)).await;
    assert_eq!(printed(end), format!("{here}\na value\nown\n"));
}

#[tokio::test]
async fn a_request_is_a_file_of_its_owner_that_is_gone_after_the_child() {
    let script = r#"printf '%s\n' "$4"; ls -l "$4" | cut -c1-10; cat "$4""#;
    for script in [script.to_owned(), format!("{script}; rm \"$4\"")] {
        let desk = Desk::new(&script);
        let printed = printed(desk.run(Some("{\"a\":\"b\"}\n")).await);
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines[1..], ["-rw-------", r#"{"a":"b"}"#]);
        let begin = format!("{}/agent-seed-", text_of(&desk.temporary()));
        assert!(
            lines[0].starts_with(&begin)
                && Path::new(lines[0]).extension() == Some("json".as_ref()),
            "{printed}"
        );
        desk.is_empty();
    }
}

#[tokio::test]
async fn a_child_ends_with_its_status_and_what_it_printed() {
    let binary = r"printf 'a\377\0b\n\n'; echo unheard >&2";
    for (script, want) in [
        (binary, exited(0, b"a\xff\0b\n\n")),
        ("echo why; exit 2", exited(2, "why\n")),
        (
            "echo cut; kill -9 $$",
            ChildEnd::Broken {
                output: "cut\n".into(),
            },
        ),
        // The process holds the output for longer than it is waited for.
        (
            "echo held; sleep 600 &",
            ChildEnd::Broken {
                output: "held\n".into(),
            },
        ),
    ] {
        let desk = Desk::new(script);
        assert_eq!(desk.run(Some("{}")).await, want, "{script}");
        desk.is_empty();
    }
    let long = "head -c 3000000 /dev/zero | tr '\\000' x";
    assert_eq!(printed(Desk::new(long).run(None).await).len(), 3_000_000);
}

#[tokio::test]
async fn a_child_that_cannot_start_says_why_and_leaves_no_request() {
    let desk = Desk::new("");
    let start = async |program: &str| {
        let host = ChildHost::new(ExecHost::new("", desk.environment()), program);
        let request = child(Some(ChildInput::Bytes(b"{}".to_vec())), HANG_GUARD);
        let end = run(&host, &request).await;
        desk.is_empty();
        end
    };
    let missing = StartError::NotFound {
        program: "no-such-agent".to_owned(),
    };
    assert_eq!(start("no-such-agent").await, ChildEnd::NotStarted(missing));
    let gone = text_of(&desk.directory.path().join("gone"));
    for (program, reason) in [
        (gone, "no such file or directory"),
        (text_of(&desk.temporary()), "permission denied"),
    ] {
        let refused = StartError::Refused {
            path: program.clone(),
            reason: reason.to_owned(),
        };
        assert_eq!(start(&program).await, ChildEnd::NotStarted(refused));
    }
}

#[tokio::test]
async fn a_request_that_cannot_be_written_starts_no_child() {
    let desk = Desk::new("touch \"$0.ran\"");
    fs::remove_dir(desk.temporary()).expect("it is empty");
    let ChildEnd::NoRequest { path, reason } = desk.run(Some("{}")).await else {
        panic!("a child started");
    };
    assert!(
        path.starts_with(&text_of(&desk.temporary())),
        "{path} is in the directory"
    );
    assert_eq!(reason, "no such file or directory");
    assert!(!desk.directory.path().join("agent.ran").exists());
}

/// A script that ends what it has started when it is asked to. Each process has
/// a group of its own, as the programs of an engine do.
fn orderly(mark: &Mark) -> String {
    format!(
        "exec 3> '{}'; set -m; sleep 600 & tool=$!
         trap 'kill -9 $tool; wait; echo bye; exit 2' TERM
         echo so far; echo started >&3; wait",
        mark.path()
    )
}

/// A script that does not end when it is asked to, and neither does what it has
/// started.
fn stubborn(mark: &Mark) -> String {
    format!(
        "exec 3> '{}'; trap '' TERM; sleep 600 & echo so far; echo started >&3; wait; wait",
        mark.path()
    )
}

#[tokio::test]
async fn the_time_limit_ends_a_child_and_what_it_started() {
    for (script, grace, output) in [
        (orderly as fn(&Mark) -> String, HANG_GUARD, "so far\nbye\n"),
        (stubborn, GRACE, "so far\n"),
    ] {
        let mark = Mark::new();
        let desk = Desk::new(&script(&mark));
        let request = child(Some(ChildInput::Bytes(b"{}".to_vec())), HANG_GUARD);
        let end = run_to_the_limit(&desk.host().with_grace(grace), &request).await;
        let output = output.into();
        assert_eq!(end, ChildEnd::TimedOut { output });
        assert!(mark.ended().await.ends_with("started\n"));
        desk.is_empty();
    }
}

#[tokio::test]
async fn an_interrupt_ends_a_child_and_what_it_started() {
    for (script, grace) in [
        (orderly as fn(&Mark) -> String, HANG_GUARD),
        (stubborn, GRACE),
    ] {
        let mut mark = Mark::new();
        let desk = Desk::new(&script(&mark));
        let host = desk.host().with_grace(grace);
        let request = child(Some(ChildInput::Bytes(b"{}".to_vec())), HANG_GUARD);
        let interrupt = CancellationToken::new();
        let end = host.perform(&request, &interrupt);
        let end = interrupted(&mut mark, end, || interrupt.cancel()).await;
        assert_eq!(end, Err(Interrupted));
        assert_eq!(mark.ended().await, "");
        desk.is_empty();
        // After an interrupt no child starts.
        let end = host.perform(&request, &interrupt).await;
        assert_eq!(end, Err(Interrupted));
    }
}

#[tokio::test]
async fn a_dropped_effect_ends_a_child_and_leaves_no_request() {
    let mut mark = Mark::new();
    let desk = Desk::new(&stubborn(&mark));
    let (host, interrupt) = (desk.host(), CancellationToken::new());
    let request = child(Some(ChildInput::Bytes(b"{}".to_vec())), HANG_GUARD);
    tokio::select! {
        end = host.perform(&request, &interrupt) => panic!("{end:?}"),
        () = mark.started() => {}
    }
    assert_eq!(mark.ended().await, "");
    desk.is_empty();
}

/// A parent whose one step is a child, with a terminal state for each way the
/// step ends.
const PARENT: [(&str, &str); 4] = [
    (
        "profile.yaml",
        "kind: agent-profile\nschema_version: 1\nname: parent\nmachine: machine.yaml\n\
         tools: [selection.yaml]\ntool_declarations: [tools.yaml]\n",
    ),
    (
        "machine.yaml",
        "kind: machine
schema_version: 1
name: parent
purpose: Starts a child.
initial_state: Idle
budget: {command_timeout: 11m, max_iterations: 5}
states:
  - Idle
  - Started
  - {name: Done, run_status: succeeded}
  - {name: Refused, run_status: failed}
  - {name: Failed, run_status: failed}
terminal_states: [Done, Refused, Failed]
signals: [Seed, ToolDone, ToolFailed, CommandError]
transitions:
  - {state: Idle, signal: Seed, next: Started, action: child}
  - {state: Started, signal: ToolDone, next: Done}
  - {state: Started, signal: ToolFailed, next: Refused}
  - {state: Started, signal: CommandError, next: Failed}
",
    ),
    (
        "selection.yaml",
        "kind: tool-selection\nschema_version: 1\ntools: [child]\n",
    ),
    (
        "tools.yaml",
        "kind: tool-declaration
schema_version: 1
unit: tools
tools:
  - name: child
    type: builtin
    init: self_invoke
    config: {profile: child.yaml, seed: {parameters: {a: b}}}
    signature:
      input: builtin.Message
      emits:
        - {signal: ToolDone, message: builtin.Message<builtin.Text>}
        - {signal: ToolFailed, message: builtin.Message<builtin.Text>}
        - {signal: CommandError, message: builtin.Message<builtin.Text>}
    side_effects: []
    reversibility: {classification: reversible}
    undo: {strategy: noop}
",
    ),
];

#[tokio::test]
async fn a_child_that_runs_too_long_fails_the_step_of_its_parent() {
    let set = check::check(gather_texts(&PARENT)).expect("the parent is whole");
    let agent = set.agent("profile.yaml").expect("the parent's agent");
    let mut engine = Engine::new(agent, None).expect("an engine");
    let Step::Effect(effect) = engine.next_step() else {
        panic!("the parent starts a child");
    };
    let Request::Child(request) = effect.request else {
        panic!("the parent starts a child");
    };
    // The child's ten minutes are the core's to say, and shorter only here.
    assert_eq!(request.limit, Duration::from_mins(10));
    let desk = Desk::new("echo so far; exec sleep 600");
    let end = run_to_the_limit(&desk.host(), &request).await;
    let given = engine.resume(effect.id, Outcome::Child(end), Duration::ZERO);
    given.expect("the engine waits for the child");
    let Step::Finished(finished) = engine.next_step() else {
        panic!("the run ends with its child");
    };
    assert_eq!(finished.state, "Refused");
    let last = finished.last.expect("a last step");
    assert_eq!(
        (&*last.signal, &*last.output),
        ("ToolFailed", &b"so far\n"[..])
    );
}
