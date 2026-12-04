// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What the comparison finds in records, with no engine and no suite
//! (st024-two-engines-compared AC2). How the wrapper makes a record is in
//! tests/compare.rs, which runs it.

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::engine::{Engine, Transition};
use super::engines;
use super::pairing::{self, Comparable, Compared, Subject};
use super::record::{Exit, Recording, Request, Run, Started};
use super::suite::Outcome;
use super::table::{self, Table, Tested, Verdict};
use super::taken_out::Circumstances;
use super::wrapper::{Listening, Station};

const TEST_DIRECTORY: &str = "/work/first/TestClose";

/// 2026-12-03T12:00:00Z.
const NOON: u64 = 1_796_299_200;

fn engine(name: &str) -> Engine {
    serde_json::from_value(json!({
        "program": "/engine",
        "version": format!("{name} v1"),
        "dialect": if name == "agent-kernel" { "AgentKernel" } else { "CaramelOxide" },
    }))
    .expect("an engine reads back from its file")
}

fn names() -> [String; 2] {
    ["one".to_owned(), "two".to_owned()]
}

fn here() -> Circumstances {
    let noon = UNIX_EPOCH + Duration::from_secs(NOON);
    Circumstances::new(
        Path::new(TEST_DIRECTORY),
        noon,
        noon + Duration::from_mins(1),
    )
}

fn step(state: &str, signal: &str, next: &str) -> Transition {
    Transition {
        state: state.to_owned(),
        signal: signal.to_owned(),
        next: next.to_owned(),
    }
}

/// A run of `close` that succeeded, on request `request`.
fn run(request: &str) -> Run {
    Run {
        started: Started {
            arguments: [
                "--profile",
                "/home/agents/close/profile.yaml",
                "--directory",
                "/work/first/TestClose/tmp/TestClose123/001",
                "--request",
                "/work/first/TestClose/tmp/request-77.json",
            ]
            .map(str::to_owned)
            .to_vec(),
            directory: "/".to_owned(),
            request: Some(request.to_owned()),
        },
        transitions: Some(vec![
            step("Idle", "Seed", "Word"),
            step("Word", "ToolDone", "Done"),
        ]),
        report: "closed\n#5\n".to_owned(),
        ending: vec![
            "terminal state: succeeded".to_owned(),
            "final machine state: Done".to_owned(),
        ],
        exit: Some(Exit::Status(0)),
        sent: Ok(Vec::new()),
    }
}

/// `close`, and `design`, which has a model.
fn words() -> Vec<String> {
    vec!["close".to_owned(), "design".to_owned()]
}

fn comparable(run: Run) -> Comparable {
    Comparable::new(run, &words(), &here()).expect("the run names a profile")
}

/// The differences between two lists of runs of one test.
fn differences(first: Vec<Run>, second: Vec<Run>) -> Vec<Option<String>> {
    let comparable = |runs: Vec<Run>| runs.into_iter().map(comparable).collect::<Vec<_>>();
    pairing::compare(&comparable(first), &comparable(second), &names())
        .into_iter()
        .map(|compared| compared.difference)
        .collect()
}

#[test]
fn each_kind_of_difference_is_found_and_named() {
    let changed = |change: fn(&mut Run)| {
        let mut other = run("{}");
        change(&mut other);
        differences(vec![run("{}")], vec![other])
    };
    let cases = [
        (
            changed(|run| {
                if let Some(all) = &mut run.transitions {
                    all[1] = step("Word", "ToolFailed", "Refused");
                }
            }),
            "transition 2: `Word on ToolDone to Done` on one, `Word on ToolFailed to Refused` on two",
        ),
        (
            changed(|run| {
                if let Some(all) = &mut run.transitions {
                    all.truncate(1);
                }
            }),
            "transition 2: `Word on ToolDone to Done` on one, `the end of the run` on two",
        ),
        (
            changed(|run| run.transitions = None),
            "the transitions: `2 of them` on one, `none kept` on two",
        ),
        (
            changed(|run| run.report = "closed\n#6\n".to_owned()),
            "line 2 of the report: `#5` on one, `#6` on two",
        ),
        (
            changed(|run| run.report.push('\n')),
            "line 4 of the report: `no line` on one, nothing on two",
        ),
        (
            changed(|run| run.ending[0] = "terminal state: failed".to_owned()),
            "the last lines of standard error: \
             `terminal state: succeeded, final machine state: Done` on one, \
             `terminal state: failed, final machine state: Done` on two",
        ),
        (
            changed(|run| run.exit = Some(Exit::Status(2))),
            "the exit: `status 0` on one, `status 2` on two",
        ),
        (
            changed(|run| run.exit = None),
            "the exit: `status 0` on one, `killed` on two",
        ),
        (
            changed(|run| run.started.request = Some("{\"a\":1}".to_owned())),
            "the request: `{}` on one, `{\"a\":1}` on two",
        ),
    ];
    for (found, want) in cases {
        assert_eq!(found, [Some(want.to_owned())]);
    }
}

/// Requests to a model with these bodies.
fn sent(bodies: &[&str]) -> Vec<Request> {
    let request = |body: &&str| Request {
        target: "POST /api/chat".to_owned(),
        body: (*body).to_owned(),
    };
    bodies.iter().map(request).collect()
}

#[test]
fn what_a_run_sends_to_its_model_is_compared() {
    let said = |text: &str| format!("{{\"messages\":[{{\"content\":\"{text}\"}}],\"n\":1.0}}");
    let begins = said("begin");
    let in_a_test = |test: &str| said(&format!("in /work/first/TestClose/tmp/TestClose{test}/001"));
    let changed = |one, other| {
        let runs = [one, other].map(|sent| Run { sent, ..run("{}") });
        let [one, other] = runs;
        let found = differences(vec![one], vec![other]);
        found.into_iter().next().expect("one pair")
    };
    let wrong_place = Ok(vec![Request {
        target: "POST /api/generate".to_owned(),
        body: begins.clone(),
    }]);
    let not_kept = |why: &str| Err(why.to_owned());
    let cases = [
        (
            Ok(sent(&[&begins, &in_a_test("7")])),
            Ok(sent(&[&begins, &in_a_test("8")])),
            None,
        ),
        (
            Ok(sent(&[&begins, &said("one")])),
            Ok(sent(&[&begins, &said("two")])),
            Some("request 2: messages.0.content: `\"one\"` on one, `\"two\"` on two"),
        ),
        // The same value, as another number and as another text.
        (
            Ok(sent(&[&begins])),
            Ok(sent(&[&begins.replace("1.0", "1")])),
            Some("request 1: n: `1.0` on one, `1` on two"),
        ),
        (
            Ok(sent(&[&said("\\u003c")])),
            Ok(sent(&[&said("<")])),
            Some("request 1: messages.0.content: `\"\\u003c\"` on one, `\"<\"` on two"),
        ),
        (
            Ok(sent(&[&begins])),
            Ok(sent(&[&begins, &said("one")])),
            Some("the requests to the model: `1 of them` on one, `2 of them` on two"),
        ),
        (
            Ok(sent(&[&begins])),
            wrong_place,
            Some("request 1: `POST /api/chat` on one, `POST /api/generate` on two"),
        ),
        (
            Ok(sent(&[])),
            not_kept("it is gone"),
            Some("the requests to the model: `kept` on one, `not kept, as it is gone` on two"),
        ),
        (
            not_kept("/work/first/TestClose/x is no file"),
            not_kept("/work/first/TestClose/x is no file"),
            Some("the requests to the model: kept on neither engine, as <test>/x is no file"),
        ),
    ];
    for (one, other, want) in cases {
        assert_eq!(changed(one, other).as_deref(), want);
    }
}

#[test]
fn what_a_run_sends_is_told_after_all_else() {
    let mut other = run("{}");
    other.sent = Ok(sent(&["{}"]));
    other.exit = Some(Exit::Status(2));
    let found = differences(vec![run("{}")], vec![other]);
    let want = "the exit: `status 0` on one, `status 2` on two";
    assert_eq!(found, [Some(want.to_owned())]);
}

/// The files of `design` with a model at `provider`, under `directory`.
fn write_design(directory: &Path, provider: &str) -> PathBuf {
    let agent = directory.join("plugin/agents/design");
    fs::create_dir_all(agent.join("llm")).expect("make the directory");
    let header = |kind: &str| format!("kind: {kind}\nschema_version: 1\n");
    for (file, text) in [
        (
            "profile.yaml",
            header("agent-profile")
                + "name: design\nmachine: machine.yaml\ntools: [tools.yaml]\n\
                   tool_declarations: [llm/default.yaml]\n",
        ),
        ("tools.yaml", header("tool-selection") + "tools: [ask]\n"),
        (
            "llm/default.yaml",
            header("tool-declaration")
                + "unit: u\ntools:\n  - name: ask\n    type: builtin\n    init: invoke_llm\n    \
                   config:\n      provider_url: "
                + provider
                + "\n",
        ),
    ] {
        fs::write(agent.join(file), text).expect("write the file");
    }
    agent.join("profile.yaml")
}

/// Runs `script`, an engine that finds the binding as its first argument, in a test
/// of its own, and returns the runs as they are compared. Its model answers each
/// request with nothing.
fn run_of_design(name: &str, script: &str) -> Vec<Comparable> {
    let root = crate::workspace_root()
        .join("target/compare-fixtures/asking")
        .join(name);
    // Best effort: a leftover of an earlier run may not be there.
    let _ = fs::remove_dir_all(&root);
    let model = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a model");
    let address = model.local_addr().expect("its address");
    thread::spawn(move || {
        for connection in model.incoming() {
            let mut connection = connection.expect("a connection");
            let (mut asked, mut chunk) = (Vec::new(), [0; 1024]);
            while !asked.ends_with(b"}") {
                let length = connection.read(&mut chunk).expect("read the request");
                if length == 0 {
                    break;
                }
                asked.extend_from_slice(&chunk[..length]);
            }
            // The engine can have broken off.
            let _ = connection
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    let engine = engine("caramel-oxide");
    // Nothing starts the wrapper here.
    let wrapper = root.with_extension("wrapper");
    fs::create_dir_all(&root).expect("make the directory");
    fs::write(&wrapper, "").expect("write a file");
    let station = Station::lay_down(&root, &wrapper, &engine).expect("a station");
    let profile = write_design(
        &root.join("tmp/TestDesign1/001"),
        &format!("http://{address}"),
    );
    let binding = profile.with_file_name("llm/default.yaml");
    let before = fs::read_to_string(&binding).expect("read the binding");

    let started = Started {
        arguments: vec!["--profile".to_owned(), profile.display().to_string()],
        directory: "/".to_owned(),
        request: None,
    };
    let recording = Recording::begin(&station.runs(), &started, &engine).expect("a record");
    let listening = Listening::begin(&station, &started, &recording).expect("no error");
    let status = Command::new("/bin/sh")
        .arg("-c")
        .arg(format!(
            "url=$(sed -n 's/.*provider_url: //p' \"$0\")\n\
             ask() {{ curl -s --noproxy '*' \"$url/api/chat\" -d \"$1\" || exit; }}\n{script}"
        ))
        .arg(&binding)
        .status()
        .expect("the engine runs");
    assert!(status.success(), "{status}");
    let listening = listening.expect("the model is there");
    listening.end().expect("all is kept");
    recording.end(Exit::Status(0)).expect("end the recording");
    let after = fs::read_to_string(&binding).expect("read the binding");
    assert_eq!(after, before, "the binding is put back");

    let now = SystemTime::now();
    let here = Circumstances::new(&root, now, now);
    Run::read_all(&station.runs())
        .expect("the records are read")
        .into_iter()
        .filter_map(|run| Comparable::new(run, &words(), &here))
        .collect()
}

/// Two engines that differ only in what they send (st036-every-word-the-same AC1).
#[test]
fn two_engines_that_send_the_same_are_the_same_and_no_others() {
    const FIRST: &str = "ask '{\"messages\":[\"begin\"]}'\n";
    let first = run_of_design(
        "first",
        &format!("{FIRST}ask \"{{\\\"messages\\\":[\\\"begin\\\",\\\"$url in $0\\\"]}}\""),
    );
    for (name, second, want) in [
        (
            // Its relay has another port, and its binding lies elsewhere.
            "same",
            "ask \"{\\\"messages\\\":[\\\"begin\\\",\\\"$url in $0\\\"]}\"",
            None,
        ),
        (
            "other-message",
            "ask '{\"messages\":[\"begin\",\"again\"]}'",
            Some(
                "request 2: messages.1: \
                 `\"http://127.0.0.1:<port> in <test>/tmp/TestDesign#/#/plugin/agents/design/llm/default.yaml\"` \
                 on one, `\"again\"` on two",
            ),
        ),
        (
            "fewer",
            ":",
            Some("the requests to the model: `2 of them` on one, `1 of them` on two"),
        ),
    ] {
        let second = run_of_design(name, &format!("{FIRST}{second}"));
        let compared = pairing::compare(&first, &second, &names());
        let [compared] = compared.as_slice() else {
            panic!("{name}: {compared:?}");
        };
        assert_eq!(compared.subject, Subject::Word("design".to_owned()));
        assert_eq!(compared.requests, 2);
        assert_eq!(compared.difference.as_deref(), want, "{name}");
    }
}

#[test]
fn a_check_is_the_same_whether_its_engine_wrote_a_file_for_it_or_none() {
    let checked = |transitions| {
        let mut run = run("{}");
        run.started.arguments.push("--validate-config".to_owned());
        run.transitions = transitions;
        run.ending = vec!["config valid: profile close".to_owned()];
        run
    };
    assert_eq!(
        differences(vec![checked(Some(Vec::new()))], vec![checked(None)]),
        [None]
    );
}

#[test]
fn a_run_that_ended_is_not_the_same_when_no_transition_of_it_was_kept() {
    let lost = || {
        let mut run = run("{}");
        run.transitions = None;
        run
    };
    let want = "the transitions: none kept on either engine, of a run that ended";
    assert_eq!(
        differences(vec![lost()], vec![lost()]),
        [Some(want.to_owned())]
    );
}

#[test]
fn a_difference_far_into_a_long_line_is_shown() {
    let mut other = run("{}");
    let long = "x".repeat(5000);
    let mut one = run("{}");
    one.report = format!("{long}A{long}");
    other.report = format!("{long}B{long}");
    let found = differences(vec![one], vec![other]);
    let found = found[0].as_deref().expect("the reports differ");
    assert!(found.contains("xA") && found.contains("xB"), "{found}");
    assert!(found.len() < 1000, "{} characters", found.len());
}

#[test]
fn runs_in_another_order_are_the_same() {
    // Two runs with one request that did different things, as in a test that
    // goes through a map, and one with another request.
    let mut refused = run("{}");
    refused.report = "refused\n".to_owned();
    refused.exit = Some(Exit::Status(2));
    let other = run("{\"a\":1}");
    assert_eq!(
        differences(
            vec![run("{}"), refused.clone(), other.clone()],
            vec![other, refused, run("{}")],
        ),
        [None, None, None]
    );
}

#[test]
fn a_run_that_differs_goes_to_the_one_most_like_it() {
    let mut refused = run("{}");
    refused.transitions = Some(vec![step("Idle", "Seed", "Refused")]);
    refused.report = "refused\n".to_owned();
    let mut wrong = run("{}");
    wrong.report = "closed\n#6\n".to_owned();
    // `wrong` comes first, and its counterpart second.
    let found = differences(vec![refused.clone(), run("{}")], vec![wrong, refused]);
    assert_eq!(
        found,
        [
            None,
            Some("line 2 of the report: `#5` on one, `#6` on two".to_owned())
        ]
    );
}

#[test]
fn a_run_on_one_engine_alone_is_a_difference() {
    assert_eq!(
        differences(vec![run("{}")], vec![run("{}"), run("{\"a\":1}")]),
        [
            None,
            Some(
                "two was started for it once more than one, with the request `{\"a\":1}`"
                    .to_owned()
            )
        ]
    );
    assert_eq!(
        differences(vec![run("{}")], vec![]),
        [Some(
            "one was started for it once more than two, with the request `{}`".to_owned()
        )]
    );
}

#[test]
fn a_profile_is_a_word_by_its_place_and_its_name() {
    let of = |profile: &str| {
        let mut run = run("{}");
        run.started.arguments[1] = profile.to_owned();
        comparable(run).subject
    };
    let close = Subject::Word("close".to_owned());
    assert_eq!(of("/home/agents/close/profile.yaml"), close);
    assert_eq!(
        of("/work/first/TestClose/tmp/TestClose9/002/plugin/agents/close/profile.yaml"),
        close,
        "a test's own copy of the release"
    );
    assert_eq!(
        of("/work/first/TestClose/tmp/TestClose9/002/profile.yaml"),
        Subject::Profile("<test>/tmp/TestClose#/#/profile.yaml".to_owned())
    );
    assert_eq!(
        of("/home/agents/probe/profile.yaml"),
        Subject::Profile("/home/agents/probe/profile.yaml".to_owned())
    );
    let mut version = run("{}");
    version.started.arguments = vec!["--version".to_owned()];
    assert_eq!(
        Comparable::new(version, &words(), &here()),
        None,
        "each engine answers --version with its own name"
    );
}

#[test]
fn what_differs_between_two_runs_of_one_engine_is_taken_out() {
    let id = "0544e1d90c941aecab7941929b4f0af7686ead96";
    let temporary = std::env::temp_dir();
    let temporary = temporary.to_string_lossy();
    let temporary = temporary.trim_end_matches('/');
    let cases = [
        // The test's directory and the names in it.
        (
            "/work/first/TestClose/tmp/TestCloseeach_case123/004/system".to_owned(),
            "<test>/tmp/TestCloseeach_case#/#/system",
        ),
        (
            "/work/first/TestClose/tmp/TestCloseone,_two12/001, /work/first/TestClose/tmp/rig-77."
                .to_owned(),
            "<test>/tmp/TestCloseone,_two#/#, <test>/tmp/rig-#.",
        ),
        (
            "/work/first/TestClose/tmp/kept/system".to_owned(),
            "<test>/tmp/kept/system",
        ),
        (
            "upgrade-source-work-first-TestClose-src".to_owned(),
            "upgrade-source-<test>-src",
        ),
        (
            "\"/work/first/TestClose/tmp/agent-seed-2864574805.json\"".to_owned(),
            "\"<test>/tmp/agent-seed-#.json\"",
        ),
        (
            "/work/first/TestClose/tmp/tmp.wmIP8SDL19/view.json".to_owned(),
            "<test><mktemp>/view.json",
        ),
        (
            format!("{temporary}/tmp.wmIP8SDL19/view.a1B2c3/x"),
            "<mktemp>/view.<mktemp>/x",
        ),
        (
            "/srv/main-merge-docs.a1B2c3".to_owned(),
            "/srv/main-merge-docs.<mktemp>",
        ),
        ("view.json, stage.yaml".to_owned(), "view.json, stage.yaml"),
        // The times of the test, and no other.
        (
            "\"date\":\"Thu, 03 Dec 2026 12:00:59 GMT\"".to_owned(),
            "\"date\":\"<now>\"",
        ),
        ("at 2026-12-03T12:01:00Z".to_owned(), "at <now>"),
        (
            "at 2026-12-03T11:58:00Z".to_owned(),
            "at 2026-12-03T11:58:00Z",
        ),
        ("due 2026-12-03".to_owned(), "due 2026-12-03"),
        // Commits.
        (format!("merged {id}."), "merged <commit>."),
        ("acme/app@0544e1d".to_owned(), "acme/app@<short commit>"),
        ("acme/app@1234567".to_owned(), "acme/app@<short commit>"),
        (
            "v0.1.0 at 046617991944: pass, {\"commit\":\"1234567\"}".to_owned(),
            "v0.1.0 at <short commit>: pass, {\"commit\":\"<short commit>\"}",
        ),
        (
            "[5-the-week 8492614] The week\n[main (root-commit) 0544e1d] It".to_owned(),
            "[5-the-week <short commit>] The week\n[main (root-commit) <short commit>] It",
        ),
        (
            "[1, 8492614] [\"a 8492614] 8492614] ".to_owned(),
            "[1, 8492614] [\"a 8492614] 8492614] ",
        ),
        ("core/v0.20261203.0".to_owned(), "core/v0.20261203.0"),
        ("1234567 bytes".to_owned(), "1234567 bytes"),
        ("defaced the facade".to_owned(), "defaced the facade"),
        (format!("sha256:{id}{id}"), &format!("sha256:{id}{id}")),
        // Ports of this machine.
        (
            "http://127.0.0.1:61744/repos localhost:8 example.com:8".to_owned(),
            "http://127.0.0.1:<port>/repos localhost:<port> example.com:8",
        ),
        // What jv says, wherever it was cut, and not what comes after it.
        (
            "[\"d.md: fails epic.schema.yaml: schema /h/epic.schema.yaml: ok  instance \
             /work/first/TestClose/tmp/d.yaml: failed at \\\"x\\\": mis\",\"e.md: no id\"]"
                .to_owned(),
            "[\"d.md: fails epic.schema.yaml: schema /h/epic.schema.yaml: ok  instance <jv>\",\
             \"e.md: no id\"]",
        ),
        (
            "d.md: fails epic.schema.yaml: schema /h: ok  instance /d.ya\nnext".to_owned(),
            "d.md: fails epic.schema.yaml: schema /h: ok  instance <jv>\nnext",
        ),
        (
            "the schema is ok  instance /d.yaml".to_owned(),
            "the schema is ok  instance /d.yaml",
        ),
    ]
    .map(|(text, want)| (text, want.to_owned()));
    for (text, want) in cases {
        assert_eq!(here().take_out(&text), want, "from {text}");
    }
}

#[test]
fn the_line_of_a_run_loses_its_time_and_its_duration_and_nothing_else() {
    // As agent-kernel writes it and as caramel-oxide does, and not in mid-line.
    let cases = [
        (
            "refused:\n2026/12/03 07:00:59 run complete: status=failed iterations=1 tokens_in=0 \
             tokens_out=0 duration=1m2.5s\nrest",
            "refused:\n<now> run complete: status=failed iterations=1 tokens_in=0 tokens_out=0 \
             duration=<duration>\nrest",
        ),
        (
            "2026-12-03T12:00:59Z run complete: status=succeeded iterations=2 duration=91.5µs",
            "<now> run complete: status=succeeded iterations=2 duration=<duration>",
        ),
        (
            "2026/12/03 07:00:59 run failed, at 2026/12/03 07:00:59 run complete: status=x \
             duration=3s",
            "2026/12/03 07:00:59 run failed, at 2026/12/03 07:00:59 run complete: status=x \
             duration=3s",
        ),
    ];
    for (text, want) in cases {
        assert_eq!(here().take_out(text), want, "from {text}");
    }
}

#[test]
fn the_transitions_of_both_engines_read_alike() {
    let attribute =
        |key: &str, value: &str| json!({"Key": key, "Value": {"Type": "STRING", "Value": value}});
    let transition = |from: &str, signal: &str, to: &str| {
        json!({"Name": "state.transition", "Attributes": [
            attribute("from_state", from), attribute("signal", signal), attribute("to_state", to),
        ]})
    };
    let trace = [
        json!({"Name": "execute_tool close", "Events": null}),
        json!({"Name": "invoke_agent close", "Events": [
            transition("Idle", "Seed", "Word"),
            transition("Word", "ToolDone", "Done"),
            {"Name": "run.terminal", "Attributes": []},
        ]}),
        json!({"Name": "agent.run", "Events": [{"Name": "init.registry_frozen", "Attributes": []}]}),
        json!({"Resource": [], "ScopeMetrics": []}),
    ]
    .map(|line| format!("{line}\n"))
    .concat();
    // srd023-the-run R7.1 and R7.3.
    let record = [
        json!({"type": "transition", "state": "Idle", "signal": "Seed", "tool": "close", "label": null, "next": "Word"}),
        json!({"type": "step", "tool": "close", "label": null, "signal": "ToolDone"}),
        json!({"type": "transition", "state": "Word", "signal": "ToolDone", "tool": null, "label": null, "next": "Done"}),
        json!({"type": "end", "state": "Done", "status": "succeeded", "iterations": 1}),
    ]
    .map(|line| format!("{line}\n"))
    .concat();
    let want = [
        step("Idle", "Seed", "Word"),
        step("Word", "ToolDone", "Done"),
    ];
    let (kernel, oxide) = (engine("agent-kernel"), engine("caramel-oxide"));
    assert_eq!(kernel.transitions(&trace).expect("a trace reads"), want);
    assert_eq!(oxide.transitions(&record).expect("a record reads"), want);

    // A run that was stopped in the middle of a line.
    let stopped = &record[..record.len() - 10];
    assert_eq!(oxide.transitions(stopped).expect("it reads"), want);
    let broken = oxide.transitions("{\"type\": \"transition\"}\n");
    assert!(
        broken.is_err(),
        "a transition without a state is no transition"
    );
}

#[test]
fn a_run_is_read_in_the_way_of_the_engine_that_made_it() {
    let runs: PathBuf = crate::workspace_root().join("target/compare-fixtures/runs");
    // Best effort: a leftover of an earlier run may not be there.
    let _ = fs::remove_dir_all(&runs);
    fs::create_dir_all(&runs).expect("make the directory");
    let attribute = |key: &str, value: &str| json!({"Key": key, "Value": {"Value": value}});
    let span = json!({"Name": "invoke_agent design", "Events": [{
        "Name": "state.transition",
        "Attributes": [
            attribute("from_state", "Idle"),
            attribute("signal", "Seed"),
            attribute("to_state", "Word"),
        ],
    }]});
    let entry = json!({"type": "transition", "state": "Idle", "signal": "Seed", "next": "Word"});
    for (name, line) in [("agent-kernel", span), ("caramel-oxide", entry)] {
        let recording = Recording::begin(&runs, &Started::default(), &engine(name))
            .expect("begin the recording");
        fs::write(recording.transitions(), format!("{line}\n")).expect("write the transitions");
        recording.end(Exit::Status(0)).expect("end the recording");
    }
    let read = Run::read_all(&runs).expect("both records are read");
    let transitions: Vec<_> = read.into_iter().map(|run| run.transitions).collect();
    let want = Some(vec![step("Idle", "Seed", "Word")]);
    assert_eq!(transitions, [want.clone(), want]);
}

#[test]
fn only_the_lines_that_the_trace_adds_are_no_part_of_a_run() {
    let kernel = engine("agent-kernel");
    let notice = "2026/12/03 07:47:05 telemetry: shutdown complete";
    assert!(kernel.is_notice_of_the_flags(notice));
    assert!(!kernel.is_notice_of_the_flags("2026/12/03 07:47:05 run complete: status=failed"));
    assert!(!kernel.is_notice_of_the_flags("telemetry: shutdown complete"));
    assert!(!engine("caramel-oxide").is_notice_of_the_flags(notice));
}

#[test]
fn a_child_that_the_engine_would_start_itself_goes_through_the_wrapper() {
    let wrapper = Path::new("/work/first/TestClose/bin/agent-kernel");
    let alone = Started::default();
    let named = Started {
        arguments: vec!["--child-agent-binary=/child".to_owned()],
        ..Started::default()
    };
    let oxide = engine("caramel-oxide");
    assert_eq!(
        oxide.child_flags(&alone, wrapper),
        ["--child-agent-binary".as_ref(), wrapper.as_os_str()]
    );
    assert!(oxide.child_flags(&named, wrapper).is_empty());
    // It starts the first one on the PATH, which is the wrapper.
    assert!(
        engine("agent-kernel")
            .child_flags(&alone, wrapper)
            .is_empty()
    );
}

fn tested(name: &str, first: Outcome, second: Outcome, compared: Vec<Compared>) -> Tested {
    Tested {
        name: name.to_owned(),
        first,
        second: Some(second),
        compared,
    }
}

fn compared(word: &str, only_checked: bool, difference: Option<&str>) -> Compared {
    Compared {
        subject: Subject::Word(word.to_owned()),
        only_checked,
        alone: false,
        requests: 2,
        difference: difference.map(str::to_owned),
    }
}

#[test]
fn a_word_is_the_same_only_when_a_run_of_it_was_compared() {
    let passed = || Outcome::Passed;
    let tests = [
        tested(
            "TestA",
            passed(),
            passed(),
            vec![compared("close", false, None), compared("pop", true, None)],
        ),
        tested(
            "TestB",
            passed(),
            passed(),
            vec![
                compared("close", false, None),
                compared("merge", false, None),
                compared("merge", false, Some("the exit")),
                compared("merge", false, Some("another")),
                compared("setup", true, Some("the exit")),
            ],
        ),
    ];
    let judge = |word: &str| table::judge(word, &tests, || "no test".to_owned());
    assert_eq!(
        judge("close"),
        Verdict::Same {
            runs: 2,
            requests: 4
        }
    );
    assert_eq!(
        judge("pop"),
        Verdict::NotRun {
            reason: "no test".to_owned()
        },
        "a check of the profile is no run"
    );
    assert_eq!(
        judge("merge"),
        Verdict::Different {
            runs: 3,
            requests: 6,
            different: 2,
            test: "TestB".to_owned(),
            first: "the exit".to_owned()
        }
    );
    assert!(matches!(judge("setup"), Verdict::Different { runs: 0, .. }));
}

#[test]
fn a_check_that_a_stopped_test_never_came_to_is_no_difference_of_the_word() {
    let check = |status| {
        let mut run = run("{}");
        run.started.arguments.push("--validate-config".to_owned());
        run.exit = Some(Exit::Status(status));
        comparable(run)
    };
    let alone = |run: Comparable| pairing::compare(&[run], &[], &names());
    let judged = |second, others| {
        let same = tested(
            "TestA",
            Outcome::Passed,
            Outcome::Passed,
            vec![compared("close", false, None)],
        );
        let test = tested("TestB", Outcome::Passed, second, others);
        table::judge("close", &[same, test], String::new)
    };
    let failed = || Outcome::Failed("init is refused".to_owned());
    assert_eq!(
        judged(failed(), alone(check(0))),
        Verdict::Same {
            runs: 1,
            requests: 2
        },
        "the test is listed as one that ended otherwise"
    );
    assert!(
        matches!(
            judged(Outcome::Passed, alone(check(0))),
            Verdict::Different { .. }
        ),
        "nothing else would show it"
    );
    assert!(
        matches!(
            judged(failed(), alone(comparable(run("{}")))),
            Verdict::Different { .. }
        ),
        "a run is no check"
    );
    let both = pairing::compare(&[check(0)], &[check(1)], &names());
    assert!(
        matches!(judged(failed(), both), Verdict::Different { .. }),
        "both engines were asked"
    );
}

#[test]
fn the_table_has_a_row_for_each_word_and_the_tests_that_say_nothing() {
    let failed = |reason: &str| Outcome::Failed(reason.to_owned());
    let table = Table {
        release: "sdlc-manager/v1".to_owned(),
        engines: names(),
        took: [Duration::from_secs(61), Duration::from_secs(59)],
        jobs: 2,
        rows: [
            (
                "close",
                Verdict::Same {
                    runs: 2,
                    requests: 0,
                },
            ),
            (
                "merge",
                Verdict::Different {
                    runs: 3,
                    requests: 5,
                    different: 1,
                    test: "TestB".to_owned(),
                    first: "line 1 of the report: `a|b` on one".to_owned(),
                },
            ),
            (
                "pop",
                Verdict::NotRun {
                    reason: "no test".to_owned(),
                },
            ),
        ]
        .into_iter()
        .map(|(word, verdict)| (word.to_owned(), verdict))
        .collect(),
        tested: vec![
            tested("TestA", Outcome::Passed, failed("a_test.go:3: no"), vec![]),
            tested(
                "TestB",
                failed("b_test.go:1: bad"),
                failed("b_test.go:1: bad"),
                vec![],
            ),
            tested(
                "integration:pop",
                Outcome::NotRun("gh is not logged in".to_owned()),
                Outcome::NotRun("gh is not logged in".to_owned()),
                vec![],
            ),
        ],
    };
    assert_eq!(table.different(), 1);
    assert_eq!(table.ended_otherwise().len(), 1);
    let mut text = String::new();
    table.markdown(&mut text).expect("a String takes the text");
    for line in [
        "- one: the suite's tests took 1 min 1 s added up, 2 at a time",
        "- 3 words: 1 the same, 1 different, 1 not run",
        "| close | the same | 2 | 0 |  |",
        "| merge | different | 3 | 5 | TestB, line 1 of the report: `a\\|b` on one (1 of its runs differ) |",
        "| pop | not run | 0 | 0 | no test |",
        "- TestA: passed on one, failed (a_test.go:3: no) on two",
        "- bad (1): TestB",
        "- gh is not logged in (1): integration:pop",
    ] {
        assert!(
            text.lines().any(|found| found == line),
            "{line:?} in\n{text}"
        );
    }
}

#[test]
fn an_engine_is_known_by_what_it_says_of_its_version() {
    let directory: PathBuf = crate::workspace_root().join("target/compare-fixtures/version");
    fs::create_dir_all(&directory).expect("make the directory");
    let says = |name: &str, line: &str| {
        use std::os::unix::fs::PermissionsExt;
        let program = directory.join(name);
        fs::write(&program, format!("#!/bin/sh\necho '{line}'\n")).expect("write the engine");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
        Engine::at(&program)
    };
    let kernel = says("kernel", "agent-kernel version v0.1 (commit c, built b)");
    assert_eq!(kernel.expect("agent-kernel").version, "agent-kernel v0.1");
    let oxide = says("oxide", "caramel-oxide version 0.1.0");
    assert_eq!(oxide.expect("caramel-oxide").version, "caramel-oxide 0.1.0");
    let error = says("other", "bash version 5").expect_err("another program is no engine");
    assert!(error.to_string().contains("bash version 5"), "{error}");
}

#[test]
fn only_a_caramel_oxide_that_knows_it_gets_the_flag_for_a_model() {
    let directory: PathBuf = crate::workspace_root().join("target/compare-fixtures/model-flag");
    fs::create_dir_all(&directory).expect("make the directory");
    let flag = |file: &str, name: &str, knows: &str, given: &[&str]| {
        let program = directory.join(file);
        let script = format!(
            "#!/bin/sh\nfor flag; do case $flag in --version{knows}) ;; *) exit 1 ;; esac; done\n\
             echo '{name} version 1'\n"
        );
        fs::write(&program, script).expect("write the engine");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
        let started = Started {
            arguments: given.iter().map(|&argument| argument.to_owned()).collect(),
            ..Started::default()
        };
        let engine = Engine::at(&program).expect("an engine");
        engine.model_flag(&started)
    };
    let knows = "|--allow-model";
    assert_eq!(
        flag("knows", "caramel-oxide", knows, &["--profile", "p"]),
        Some("--allow-model")
    );
    assert_eq!(
        flag("knows", "caramel-oxide", knows, &["--allow-model"]),
        None
    );
    assert_eq!(flag("does-not", "caramel-oxide", "", &[]), None);
    assert_eq!(flag("kernel", "agent-kernel", knows, &[]), None);
}

#[test]
fn the_time_of_the_fixtures_is_noon() {
    // Holds the calendar of `taken_out` to a date known from `date -u -r`.
    let noon = UNIX_EPOCH + Duration::from_secs(NOON);
    let here = Circumstances::new(Path::new("/x"), noon, noon);
    assert_eq!(here.take_out("20261203T120000Z"), "<now>");
    // 2024-02-29T12:00:00Z.
    let leap = UNIX_EPOCH + Duration::from_hours(474_780);
    let here = Circumstances::new(Path::new("/x"), leap, leap);
    assert_eq!(here.take_out("2024-02-29T12:00:00Z"), "<now>");
    assert!(leap < SystemTime::now());
}

#[test]
fn the_go_engine_itself_is_compared_while_the_canary_is_on() {
    let dir = tempfile::tempdir().expect("a directory");
    let root = dir.path().canonicalize().expect("it is there");
    let prefix = ::canary::Prefix::new(root.join("prefix"));
    let program = |path: &Path, says: &str| {
        fs::create_dir_all(path.parent().expect("a directory")).expect("make it");
        fs::write(path, format!("#!/bin/sh\necho '{says}'\n")).expect("write a program");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it one");
    };
    let aside = prefix.engine(::canary::Engine::AgentKernel);
    program(&aside, "agent-kernel version v1 (commit a, built b)");
    // It would say that it is the Go engine, too.
    let name = prefix.program();
    program(
        &name,
        "agent-kernel version v1 (the canary of caramel-oxide)",
    );
    let other = root.join("caramel-oxide");
    program(&other, "caramel-oxide version 1 (commit c)");
    let link = root.join("link");
    symlink(&name, &link).expect("link to the program");

    let path = || Some(prefix.path().join("bin").into_os_string());
    for named in [
        vec![other.clone()],
        vec![name.clone(), other.clone()],
        vec![link, other.clone()],
    ] {
        let [first, second] = engines(&named, path()).expect("two engines");
        assert_eq!(
            (&first.program, first.version.as_str()),
            (&aside, "agent-kernel v1")
        );
        assert_eq!(second.program, other);
    }
    let [_, second] = engines(&[other.clone(), name.clone()], None).expect("two engines");
    assert_eq!(second.program, aside);

    // With the canary off the engine under the name is the one.
    fs::rename(&aside, &name).expect("put it back");
    let [first, _] = engines(&[other], path()).expect("two engines");
    assert_eq!(first.program, name);
}
