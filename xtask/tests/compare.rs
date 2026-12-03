// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The wrapper of `cargo xtask compare`, run as the suite runs it: this binary
//! under the name `agent-kernel`, around a small script that stands in for an
//! engine (st024-two-engines-compared R1.1).
//!
//! The deadlines here only end a test that hangs.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const HANGS_AFTER: Duration = Duration::from_mins(1);

const SIGTERM: i32 = 15;
const SIGKILL: i32 = 9;

/// Writes what an engine writes of a run to the file after `--record`, its last
/// argument, and then both outputs in an engine's order.
const RUNS: &str = r#"
for record; do :; done
echo '{"type":"transition","state":"Idle","signal":"Seed","tool":"a","label":null,"next":"Word"}' > "$record"
echo 'a failed: no' >&2
echo 'the report'
echo 'terminal state: failed' >&2
echo 'final machine state: Refused' >&2
"#;

/// One test's directory with a wrapper in it, as the suite's tests have one.
struct Station {
    root: PathBuf,
}

impl Station {
    fn new(name: &str, engine: &str) -> Self {
        Self::with_model(name, engine, "caramel-oxide", engine)
    }

    /// The station of a second run, where `first`, which is the program of that
    /// name, runs the word `design`.
    fn with_model(name: &str, script: &str, first_name: &str, first: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).expect("make bin");
        fs::create_dir_all(root.join("runs")).expect("make runs");
        let engine = |file: &str, name: &str, script: &str| {
            let program = root.join(file);
            fs::write(&program, format!("#!/bin/sh\n{script}")).expect("write the engine");
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
            let dialect = match name {
                "agent-kernel" => "AgentKernel",
                _ => "CaramelOxide",
            };
            json!({"program": program, "version": format!("{name} 0"), "dialect": dialect})
        };
        let engines = json!({
            "engine": engine("engine", "caramel-oxide", script),
            "first": engine("first", first_name, first),
            "with_model": ["design"],
        });
        fs::write(root.join("engines.json"), engines.to_string()).expect("name the engines");
        // As the command places it, whose source says why.
        let (xtask, place) = (env!("CARGO_BIN_EXE_xtask"), root.join("bin/agent-kernel"));
        if cfg!(target_os = "macos") {
            fs::copy(xtask, place).expect("copy the wrapper");
        } else {
            fs::hard_link(xtask, place).expect("link the wrapper");
        }
        Self { root }
    }

    fn wrapper(&self) -> Command {
        Command::new(self.root.join("bin/agent-kernel"))
    }

    fn file(&self, run: &str, name: &str) -> String {
        let path = self.root.join("runs").join(run).join(name);
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    fn json(&self, run: &str, name: &str) -> Value {
        serde_json::from_str(&self.file(run, name)).expect("the file is JSON")
    }

    /// Waits until the engine has written the file, and returns what is in it.
    fn wait_for(&self, name: &str) -> String {
        let path = self.root.join(name);
        until(&format!("{name} is written"), || {
            fs::read_to_string(&path)
                .ok()
                .filter(|text| text.ends_with('\n'))
        })
        .trim()
        .to_owned()
    }
}

fn until<T>(what: &str, mut holds: impl FnMut() -> Option<T>) -> T {
    let started = Instant::now();
    loop {
        if let Some(value) = holds() {
            return value;
        }
        assert!(started.elapsed() < HANGS_AFTER, "waited for: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn send(signal: i32, process: u32) {
    let status = Command::new("/bin/kill")
        .args([format!("-{signal}"), process.to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success(), "the process {process} is there");
}

fn ended(mut child: Child) -> std::process::ExitStatus {
    until("the wrapper ends", || child.try_wait().expect("wait"))
}

#[test]
fn compare_records_a_run_and_passes_it_through() {
    let station = Station::new("passes", &format!("{RUNS}\ncat\nexit 2\n"));
    let request = station.root.join("request.json");
    fs::write(&request, "{\"a\": 1}").expect("write the request");
    let input = station.root.join("input");
    fs::write(&input, "from the input\n").expect("write the input");
    let output = station
        .wrapper()
        .args(["--profile", "agents/close/profile.yaml"])
        .arg(format!("--request={}", request.display()))
        .current_dir(&station.root)
        .stdin(File::open(&input).expect("open the input"))
        .output()
        .expect("the wrapper runs");

    assert_eq!(output.status.code(), Some(2));
    let report = "the report\nfrom the input\n";
    assert_eq!(String::from_utf8_lossy(&output.stdout), report);
    let diagnostics = "a failed: no\nterminal state: failed\nfinal machine state: Refused\n";
    assert_eq!(String::from_utf8_lossy(&output.stderr), diagnostics);

    let started = station.json("000000", "started.json");
    assert_eq!(started["arguments"][1], "agents/close/profile.yaml");
    assert_eq!(
        started["arguments"].as_array().map(Vec::len),
        Some(3),
        "the arguments are the caller's: {started}"
    );
    assert_eq!(started["request"], "{\"a\": 1}");
    assert_eq!(station.file("000000", "stdout"), report);
    assert_eq!(station.file("000000", "stderr"), diagnostics);
    assert!(station.file("000000", "transitions").contains("\"Seed\""));
    assert_eq!(station.json("000000", "ended.json"), json!({"status": 2}));
}

#[test]
fn compare_keeps_the_order_of_both_outputs_in_one_file() {
    let station = Station::new("order", RUNS);
    let path = station.root.join("both");
    // Enough runs that two outputs without an order would show it.
    for _ in 0..20 {
        let both = File::create(&path).expect("create the file");
        let status = station
            .wrapper()
            .stdout(both.try_clone().expect("the same file"))
            .stderr(both)
            .status()
            .expect("the wrapper runs");
        assert!(status.success(), "{status}");
        // The caller reads the file as soon as the wrapper has ended.
        assert_eq!(
            fs::read_to_string(&path).expect("read the file"),
            "a failed: no\nthe report\nterminal state: failed\nfinal machine state: Refused\n"
        );
    }
}

#[test]
fn compare_finds_its_directory_through_a_link_and_with_no_environment() {
    let station = Station::new("linked", RUNS);
    let link = station.root.join("elsewhere");
    fs::create_dir(&link).expect("make a directory");
    let link = link.join("agent-kernel");
    symlink(station.root.join("bin/agent-kernel"), &link).expect("link to the wrapper");
    let status = Command::new(&link)
        .env_clear()
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the wrapper runs");
    assert!(status.success(), "{status}");
    assert_eq!(station.json("000000", "ended.json"), json!({"status": 0}));
}

#[test]
fn compare_records_a_child_that_no_flag_of_the_run_names() {
    // The engine starts the program it was told, as a self_invoke step does, and
    // without the flag, so a grandchild depends on the wrapper too.
    let engine = r#"
        child=
        for argument; do
            [ "$before" = --child-agent-binary ] && child=$argument
            before=$argument
        done
        [ "$2" = last ] || "$child" --profile last
    "#;
    let station = Station::new("a-child", engine);
    let status = station
        .wrapper()
        .args(["--profile", "first"])
        .status()
        .expect("start the wrapper");
    assert!(status.success(), "{status}");
    let profile = |run| station.json(run, "started.json")["arguments"][1].clone();
    assert_eq!([profile("000000"), profile("000001")], ["first", "last"]);
}

/// A word with a model, which starts the model-free word of its own copy of the
/// release twice, from a script and as the engine starts a child, and then ends.
const DESIGN: &str = r#"
    child=agent-kernel
    for argument; do
        case $before in
            --profile) agents=${argument%/design/profile.yaml} ;;
            --child-agent-binary) child=$argument ;;
        esac
        before=$argument
    done
    agent-kernel --profile "$agents/close/profile.yaml" --directory by-a-script
    "$child" --profile "$agents/close/profile.yaml" --directory as-a-child
"#;

#[test]
fn compare_runs_a_word_with_a_model_on_the_first_engine_and_what_it_starts_on_the_second() {
    for first in ["agent-kernel", "caramel-oxide"] {
        // The suite names the program of a child for some runs.
        for named in [false, true] {
            for agents in ["agents", "/work/second/TestA/tmp/TestA1/001/plugin/agents"] {
                let station = Station::with_model("with-a-model", RUNS, first, DESIGN);
                let bin = station.root.join("bin");
                let mut command = station.wrapper();
                command
                    .arg("--profile")
                    .arg(format!("{agents}/design/profile.yaml"))
                    .env("PATH", format!("{}:/usr/bin:/bin", bin.display()));
                if named {
                    command
                        .arg("--child-agent-binary")
                        .arg(bin.join("agent-kernel"));
                }
                let output = command.output().expect("the wrapper runs");
                let case = format!("{first}, {named}, {agents}");
                assert!(output.status.success(), "{case}: {output:?}");

                let on = |run| {
                    let started = station.json(run, "started.json");
                    let profile = started["arguments"][1].as_str().map(str::to_owned);
                    let program = started["engine"]["program"].as_str().map(str::to_owned);
                    (profile.expect("a profile"), program.expect("a program"))
                };
                let want = |word: &str, engine: &str| {
                    let program = station.root.join(engine);
                    let profile = format!("{agents}/{word}/profile.yaml");
                    (profile, program.to_string_lossy().into_owned())
                };
                assert_eq!(on("000000"), want("design", "first"), "{case}");
                assert_eq!(on("000001"), want("close", "engine"), "{case}");
                assert_eq!(on("000002"), want("close", "engine"), "{case}");
                // The second engine's script wrote them.
                for run in ["000001", "000002"] {
                    assert_eq!(station.file(run, "stdout"), "the report\n", "{case}");
                }
            }
        }
    }
}

#[test]
fn compare_passes_a_signal_to_the_engine_and_its_answer_back() {
    let station = Station::new(
        "term",
        "trap 'echo told; exit 3' TERM\necho > ready\nwhile :; do sleep 0.01; done\n",
    );
    let mut child = station
        .wrapper()
        .current_dir(&station.root)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the wrapper starts");
    station.wait_for("ready");
    send(SIGTERM, child.id());
    let mut stdout = child.stdout.take().expect("its output");
    assert_eq!(ended(child).code(), Some(3));
    let mut said = String::new();
    stdout.read_to_string(&mut said).expect("read its output");
    assert_eq!(said, "told\n");
    assert_eq!(station.json("000000", "ended.json"), json!({"status": 3}));
}

#[test]
fn compare_ends_by_the_signal_that_ended_the_engine() {
    let station = Station::new("signal", &format!("{RUNS}\nkill -TERM $$\n"));
    let child = station
        .wrapper()
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the wrapper starts");
    assert_eq!(ended(child).signal(), Some(SIGTERM));
    assert_eq!(station.json("000000", "ended.json"), json!({"signal": 15}));
    assert!(station.file("000000", "transitions").contains("\"Seed\""));
}

#[test]
fn compare_ends_the_engine_when_the_wrapper_is_killed_and_leaves_the_record() {
    let station = Station::new(
        "killed",
        &format!("{RUNS}\necho $$ > engine.pid\nwhile :; do sleep 0.01; done\n"),
    );
    let child = station
        .wrapper()
        .current_dir(&station.root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the wrapper starts");
    let engine = station.wait_for("engine.pid");
    send(SIGKILL, child.id());
    assert_eq!(ended(child).signal(), Some(SIGKILL));
    until("the engine ends with its wrapper", || {
        let there = Command::new("/bin/kill")
            .args(["-0", &engine])
            .stderr(Stdio::null())
            .status()
            .expect("kill runs");
        (!there.success()).then_some(())
    });
    assert!(station.file("000000", "transitions").contains("\"Seed\""));
    assert!(
        !station.root.join("runs/000000/ended.json").exists(),
        "nobody saw how the run ended"
    );
}

#[test]
fn compare_numbers_runs_that_start_side_by_side() {
    let station = Station::new("beside", RUNS);
    let children: Vec<Child> = (0..8)
        .map(|_| {
            station
                .wrapper()
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("the wrapper starts")
        })
        .collect();
    for child in children {
        let status = ended(child);
        assert!(status.success(), "{status}");
    }
    for number in 0..8 {
        station.json(&format!("{number:06}"), "ended.json");
    }
}

/// The command holds its fence before it lays anything down, so this also shows
/// that the fence holds on this machine (st024-two-engines-compared R1.4).
#[cfg(target_os = "macos")]
#[test]
fn compare_refuses_to_lay_the_suite_down_in_a_repository() {
    let station = Station::new("refused", "echo caramel-oxide version 0\n");
    let engine = station.root.join("engine");
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("compare")
        .args([&"--engine".into(), &engine, &"--engine".into(), &engine])
        .arg("--work")
        .arg(station.root.join("work"))
        .output()
        .expect("the command runs");
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{said}");
    assert!(said.contains("lies in the repository"), "{said}");
}
