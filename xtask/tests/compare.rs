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
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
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
    fn new(name: &str, script: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("bin")).expect("make bin");
        fs::create_dir_all(root.join("runs")).expect("make runs");
        let program = root.join("engine");
        fs::write(&program, format!("#!/bin/sh\n{script}")).expect("write the engine");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("chmod");
        let engine = json!({
            "program": program,
            "version": "caramel-oxide 0",
            "dialect": "CaramelOxide",
            "takes_model_flag": true,
        });
        fs::write(root.join("engine.json"), engine.to_string()).expect("name the engine");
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

fn is_there(process: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-0", process])
        .stderr(Stdio::null())
        .status()
        .expect("kill runs")
        .success()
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

/// The engine of a word with a model: it reads the address of its provider in the
/// binding beside its profile, asks once for each line of its standard input, and
/// ends with the status that curl has when one fails.
const ASKS: &str = r#"
    flags=$*
    profile=$2
    url=$(sed -n 's/.*provider_url: \([^ ]*\).*/\1/p' "${profile%/*}/llm/default.yaml")
    while read -r body; do
        curl --silent --show-error --noproxy '*' "$url/api/chat" --data "$body" || exit
    done
    echo "$flags" >&2
"#;

/// A model that answers each request with `answer`, once it has told of it.
struct Model {
    address: String,
    asked: mpsc::Receiver<String>,
}

impl Model {
    fn new(answer: impl Fn(TcpStream) + Send + 'static) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
        let address = listener.local_addr().expect("its address").to_string();
        let (tell, asked) = mpsc::channel();
        thread::spawn(move || {
            for connection in listener.incoming() {
                let mut connection = connection.expect("a connection");
                let mut request = String::new();
                let mut chunk = [0; 1024];
                while !request.ends_with('}') {
                    let length = connection.read(&mut chunk).expect("read the request");
                    if length == 0 {
                        break;
                    }
                    request.push_str(&String::from_utf8_lossy(&chunk[..length]));
                }
                // The test can be over.
                if tell.send(request).is_ok() {
                    answer(connection);
                }
            }
        });
        Self { address, asked }
    }

    /// One that answers each request with the same.
    fn answering() -> Self {
        Self::new(|mut connection| {
            let answer = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nyes\n";
            connection.write_all(answer).expect("answer");
        })
    }

    fn was_asked(&self) -> String {
        let asked = self.asked.recv_timeout(HANGS_AFTER);
        asked.expect("the model is asked")
    }
}

/// A word with a model at `provider`, in a directory, and its binding.
struct Design {
    profile: PathBuf,
    binding: PathBuf,
}

impl Design {
    fn new(directory: &Path, provider: &str) -> Self {
        let agent = directory.join("agents/design");
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&agent);
        fs::create_dir_all(agent.join("llm")).expect("make the directory");
        let files = [
            (
                "profile.yaml",
                "kind: agent-profile\nschema_version: 1\nname: design\nmachine: machine.yaml\n\
                 tools: [tools.yaml]\ntool_declarations: [llm/default.yaml]\n"
                    .to_owned(),
            ),
            (
                "tools.yaml",
                "kind: tool-selection\nschema_version: 1\ntools: [ask]\n".to_owned(),
            ),
            (
                "llm/default.yaml",
                format!(
                    "kind: tool-declaration\nschema_version: 1\nunit: u\ntools:\n  - name: ask\n    \
                     type: builtin\n    init: invoke_llm\n    config:\n      \
                     provider_url: http://{provider} # the stand-in\n"
                ),
            ),
        ];
        for (file, text) in files {
            fs::write(agent.join(file), text).expect("write the file");
        }
        Self {
            profile: agent.join("profile.yaml"),
            binding: agent.join("llm/default.yaml"),
        }
    }

    /// What the binding is: its mode, its time, and its text.
    fn state(&self) -> (u32, i64, i64, String) {
        let data = fs::metadata(&self.binding).expect("the binding is there");
        let text = fs::read_to_string(&self.binding).expect("read the binding");
        (data.mode(), data.mtime(), data.mtime_nsec(), text)
    }

    /// Starts the engine of the station, which asks with each line of `bodies`.
    fn start(&self, station: &Station, bodies: &str) -> Child {
        let input = station.root.join("input");
        fs::write(&input, bodies).expect("write the input");
        let mut command = station.wrapper();
        command
            .arg("--profile")
            .arg(&self.profile)
            .stdin(File::open(&input).expect("open the input"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command.spawn().expect("the wrapper starts")
    }

    fn run(&self, station: &Station, bodies: &str) -> Output {
        let child = self.start(station, bodies);
        child.wait_with_output().expect("the wrapper ends")
    }
}

#[test]
fn compare_keeps_what_a_run_sends_to_its_model() {
    let station = Station::new("asks", ASKS);
    let model = Model::answering();
    let design = Design::new(&station.root.join("tmp/TestA1/001"), &model.address);
    let before = design.state();
    let output = design.run(
        &station,
        "{\"turn\": 1}\n{\"turn\": 2, \"a\": \"\\u003c\"}\n",
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"yes\nyes\n");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains(" --allow-model "), "{said}");

    for (number, body) in ["{\"turn\": 1}", "{\"turn\": 2, \"a\": \"\\u003c\"}"]
        .into_iter()
        .enumerate()
    {
        assert!(model.was_asked().ends_with(body), "{body}");
        assert_eq!(
            station.file("000000", &format!("sent/{number:06}")),
            format!("POST /api/chat\n{body}")
        );
    }
    assert!(!station.root.join("runs/000000/sent/000002").exists());
    assert_eq!(design.state(), before, "the binding is put back");
}

#[test]
fn compare_lets_the_engine_see_that_no_model_is_there() {
    /// curl's status for a connection that was refused.
    const REFUSED: i32 = 7;
    let station = Station::new("refuses", ASKS);
    // The port of a client's end is taken and refuses a connection. One that was only
    // given back could be another test's by now, and macOS does not answer at one
    // that is bound and does not listen.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a free port");
    let held = TcpStream::connect(listener.local_addr().expect("its address"));
    let held = held.expect("a connection");
    let address = held.local_addr().expect("its address").to_string();
    let design = Design::new(&station.root.join("tmp"), &address);
    let before = design.state();
    let output = design.run(&station, "{}\n");
    assert_eq!(output.status.code(), Some(REFUSED), "{output:?}");
    assert_eq!(design.state(), before);
    for nothing in ["sent", "not-kept"] {
        let path = station.root.join("runs/000000").join(nothing);
        assert!(!path.exists(), "{}", path.display());
    }
}

#[test]
fn compare_lets_the_engine_see_that_its_model_broke_off() {
    /// curl's status for an answer that is empty.
    const EMPTY: i32 = 52;
    let station = Station::new("breaks-off", ASKS);
    let model = Model::new(drop);
    let design = Design::new(&station.root.join("tmp"), &model.address);
    let output = design.run(&station, "{}\n");
    assert_eq!(output.status.code(), Some(EMPTY), "{output:?}");
    assert_eq!(station.file("000000", "sent/000000"), "POST /api/chat\n{}");
}

#[test]
fn compare_changes_no_binding_but_a_tests_own() {
    let station = Station::new("elsewhere", ASKS);
    let model = Model::answering();
    let release = Path::new(env!("CARGO_TARGET_TMPDIR")).join("elsewhere-release");
    let repository = station.root.join("tmp/program");
    fs::create_dir_all(repository.join(".git")).expect("make a repository");
    for (run, directory, why) in [
        ("000000", &release, "is no file of the test's own"),
        ("000001", &repository, "lies in the repository"),
    ] {
        let design = Design::new(directory, &model.address);
        let before = design.state();
        let output = design.run(&station, "{\"a\": 1}\n");
        assert!(output.status.success(), "{output:?}");
        // It went there, and past the record.
        let asked = model.was_asked();
        assert!(asked.contains(&model.address), "{asked}");
        assert!(!station.root.join("runs").join(run).join("sent").exists());
        let reason = station.file(run, "not-kept");
        assert!(reason.contains(why), "{reason}");
        assert_eq!(design.state(), before);
    }
}

#[test]
fn compare_puts_the_binding_back_after_a_signal() {
    // The engine itself has the connection, as a real one does.
    let engine = format!(
        "echo $$ > \"${{0%/*}}/engine.pid\"\n{}",
        ASKS.replace("curl", "exec curl")
    );
    // The last one ends the wrapper, and the engine has to end with it.
    for (signal, name) in [(SIGTERM, "told"), (SIGKILL, "killed-asking")] {
        let station = Station::new(name, &engine);
        // It holds the connection and answers nothing.
        let (hold, _held) = mpsc::channel();
        let model = Model::new(move |connection| {
            hold.send(connection).expect("the test holds it");
        });
        let design = Design::new(&station.root.join("tmp"), &model.address);
        let before = design.state();
        let child = design.start(&station, "{\"a\": 1}\n");
        let engine = station.wait_for("engine.pid");
        model.was_asked();
        assert_ne!(design.state(), before, "the binding names the relay");
        send(signal, child.id());
        assert_eq!(ended(child).signal(), Some(signal));
        if signal == SIGKILL {
            until("the engine ends with its wrapper", || {
                (!is_there(&engine)).then_some(())
            });
            until("the binding is put back", || {
                (design.state() == before).then_some(())
            });
        }
        assert_eq!(design.state(), before, "the binding is put back");
        assert_eq!(
            station.file("000000", "sent/000000"),
            "POST /api/chat\n{\"a\": 1}"
        );
    }
}

#[test]
fn compare_waits_for_a_model_that_answers_late() {
    let station = Station::new("late", ASKS);
    let (hold, connections) = mpsc::channel();
    let model = Model::new(move |connection| hold.send(connection).expect("the test holds it"));
    let design = Design::new(&station.root.join("tmp"), &model.address);
    let mut child = design.start(&station, "{}\n");
    let mut connection: TcpStream = connections.recv_timeout(HANGS_AFTER).expect("a connection");
    // A part of the answer comes through before the rest of it.
    connection
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nno")
        .expect("begin to answer");
    connection.set_nonblocking(true).expect("look only");
    let error = connection.read(&mut [0; 8]).expect_err("nobody gave up");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    assert!(child.try_wait().expect("look").is_none());
    connection.write_all(b"w\n").expect("answer");
    let output = child.wait_with_output().expect("the wrapper ends");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"now\n");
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
        (!is_there(&engine)).then_some(())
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
