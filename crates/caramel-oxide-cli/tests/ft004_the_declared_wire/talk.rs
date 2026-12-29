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

//! Words with a model on `caramel-oxide`, whose provider is a server on this host
//! (srd023-the-run R9, srd024-the-tool-kinds R7, and st034).
//!
//! The profile and what its model says are those of the core's tests, so a run
//! sends what agent-kernel sent there. Where there is a Go engine, it goes
//! through the same runs.

use std::fs;
use std::io::{ErrorKind, Read};
use std::iter;
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use caramel_oxide::engine::json::{self, Value};
use tempfile::TempDir;

use super::documents::ROOT;
use super::go_engine::go_engine;
use super::operations::CARAMEL_OXIDE;
use super::program::serve;

/// Where the profile is.
pub const TALK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/ft002_the_scripted_run/talk"
);

/// The provider that the profile names.
const PROVIDER: &str = "http://localhost:11434/";

/// What ends the last part of the conversation, in place of its tool `close`, so
/// that the run has something to report.
const DONE: &str = r#"{"tool": "done", "parameters": {"summary": "All is said."}}"#;

/// The profile in a directory of its own, whose provider is this host.
pub struct Talk {
    directory: TempDir,
    provider: TcpListener,
}

/// What a run printed and how it exited.
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Talk {
    pub fn new() -> Self {
        Self::of(TALK)
    }

    /// The profile of `folder` in a directory of its own.
    pub fn of(folder: &str) -> Self {
        let provider = TcpListener::bind(("127.0.0.1", 0)).expect("a free port");
        provider
            .set_nonblocking(true)
            .expect("one that does not wait");
        let address = provider.local_addr().expect("an address");
        let directory = TempDir::new().expect("a temporary directory");
        for file in fs::read_dir(folder).expect("the profile's files") {
            let file = file.expect("a file");
            let text = fs::read_to_string(file.path()).expect("a document");
            let text = text.replace(PROVIDER, &format!("http://{address}/"));
            fs::write(directory.path().join(file.file_name()), text).expect("it can be written");
        }
        Self {
            directory,
            provider,
        }
    }

    /// Puts `to` in the place of `from` in one of the profile's files.
    pub fn edit(&self, file: &str, from: &str, to: &str) {
        let text = self.read(file);
        assert!(text.contains(from), "{file} has no {from}");
        self.write(file, &text.replace(from, to));
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.directory.path().join(file)).expect("it can be read")
    }

    /// Writes a file beside the profile, in the place of one of that name.
    pub fn write(&self, file: &str, text: &str) {
        fs::write(self.directory.path().join(file), text).expect("it can be written");
    }

    /// Runs `program` with a model that gives these answers, and returns what it
    /// sent for them and how it ended.
    pub fn run(&self, program: &str, answers: &[Vec<u8>]) -> (Vec<Value>, Run) {
        let mut running = self.command(program).spawn().expect("it starts");
        let sent = answers.iter().map_while(|answer| {
            let stream = self.asked(&mut running).ok()?;
            Some(serve(&stream, answer))
        });
        let sent = sent.collect();
        let ended = running.wait_with_output().expect("it ends");
        (sent, Run::from(ended))
    }

    /// Returns `program` with the profile, and caramel-oxide with a record.
    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.directory.path())
            .args(["--profile", "profile.yaml", "--directory", "."])
            .arg("--core-root")
            .arg(format!("{ROOT}/.sdlc-workflows/agent-core"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if program == CARAMEL_OXIDE {
            command.args(["--record", "record"]);
        }
        command
    }

    /// Waits for the next question of a run, which ends the test when the run
    /// ends without one.
    pub fn question(&self, running: &mut Child) -> TcpStream {
        let asked = self.asked(running);
        asked.expect("the run asks further")
    }

    /// Waits for the next question of a run, or returns how the run ended without
    /// one.
    pub fn asked(&self, running: &mut Child) -> Result<TcpStream, ExitStatus> {
        loop {
            match self.provider.accept() {
                Ok((stream, _)) => return Ok(stream),
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    if let Some(ended) = running.try_wait().expect("a child to wait for") {
                        return Err(ended);
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("no connection: {error}"),
            }
        }
    }

    fn record(&self) -> String {
        self.read("record")
    }
}

impl From<Output> for Run {
    fn from(output: Output) -> Self {
        let text = |bytes| String::from_utf8(bytes).expect("an output is UTF-8");
        Self {
            code: output.status.code(),
            stdout: text(output.stdout),
            stderr: text(output.stderr),
        }
    }
}

/// The programs to compare.
pub fn programs() -> impl Iterator<Item = &'static str> {
    iter::once(CARAMEL_OXIDE).chain(go_engine())
}

/// What the model says, one reply after another.
pub fn replies() -> Vec<String> {
    let file = fs::read_to_string(format!("{TALK}/conversation.json")).expect("the replies");
    let replies = json::parse(&file).expect("the replies are JSON");
    let replies = replies.as_array().expect("a list").iter();
    let reply = |reply: &Value| reply["reply"].as_str().expect("a text").to_owned();
    let mut replies: Vec<String> = replies.map(reply).collect();
    replies.pop();
    replies.push(DONE.to_owned());
    replies
}

/// The provider's answer with a reply, for 7 tokens and 3.
pub fn answer(reply: &str) -> Vec<u8> {
    let reply = json::json(&reply.into());
    answer_with(&format!(r#"{{"role":"assistant","content":{reply}}}"#))
}

/// The provider's answer with a message, for 7 tokens and 3.
pub fn answer_with(message: &str) -> Vec<u8> {
    let body = format!(r#"{{"message":{message},"prompt_eval_count":7,"eval_count":3}}"#);
    let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close";
    format!("{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len()).into_bytes()
}

#[test]
fn a_word_with_a_model_goes_through_its_conversation() {
    let replies = replies();
    let asked = fs::read_to_string(format!("{TALK}/asked.jsonl")).expect("the requests");
    let mut before: Option<Vec<Value>> = None;
    for program in programs() {
        let talk = Talk::new();
        let answers: Vec<_> = replies.iter().map(|reply| answer(reply)).collect();
        let (sent, done) = talk.run(program, &answers);
        assert_eq!(done.code, Some(0), "{program}: {}", done.stderr);
        assert_eq!(done.stdout, "All is said.\n", "{program}");
        let ending = "terminal state: succeeded\nfinal machine state: Done\n";
        assert!(done.stderr.ends_with(ending), "{program}: {}", done.stderr);
        let counted = " tokens_in=77 tokens_out=33 ";
        assert!(done.stderr.contains(counted), "{program}: {}", done.stderr);

        for sent in &sent {
            assert_eq!(sent["method"], "POST", "{program}");
            assert_eq!(sent["target"], "/api/chat", "{program}");
        }
        // The last request of each part, as it was once recorded.
        for (number, asked) in [8, 10].into_iter().zip(asked.lines()) {
            assert_eq!(sent[number]["body"], asked, "{program}: request {number}");
        }
        if let Some(before) = &before {
            assert_eq!(&sent, before, "{program}");
        } else {
            let record = talk.record();
            assert!(record.contains(r#""tool":"$tool""#), "{record}");
            for said in ["first part", "Echo a text.", "say it", "All is said."] {
                assert!(!record.contains(said), "{said}: {record}");
            }
            before = Some(sent);
        }
    }
}

#[test]
fn a_provider_that_fails_ends_the_run_as_its_machine_says() {
    const BODY: &str = "HTTP/1.1 503 X\r\nConnection: close\r\nContent-Length: 6\r\n\r\n busy\n";
    for program in programs() {
        let talk = Talk::new();
        let mut running = talk.command(program).spawn().expect("it starts");
        serve(&talk.question(&mut running), BODY.as_bytes());
        let done = Run::from(running.wait_with_output().expect("it ends"));
        assert_eq!(done.code, Some(2), "{program}: {}", done.stderr);
        let reason = "ollama /api/chat returned status 503 (ProviderUnavailable): busy\n";
        let step = format!("ask failed: {reason}");
        assert!(done.stderr.starts_with(&step), "{program}: {}", done.stderr);
        let last = format!(" run failed at ask: Begun -> Work on CommandError: {reason}");
        assert!(done.stderr.contains(&last), "{program}: {}", done.stderr);
        let ending = "terminal state: failed\nfinal machine state: Failed\n";
        assert!(done.stderr.ends_with(ending), "{program}: {}", done.stderr);
    }
}

#[test]
fn a_signal_ends_a_question_to_the_model() {
    for program in programs() {
        for signal in ["INT", "TERM"] {
            let talk = Talk::new();
            let mut running = talk.command(program).spawn().expect("it starts");
            serve(&talk.question(&mut running), &answer("Wait."));
            let mut stream = talk.question(&mut running);
            serve(&stream, b"HTTP/1.1 200 X\r\nContent-Length: 9\r\n\r\n{");
            let number = running.id().to_string();
            let sent = Command::new("kill").args(["-s", signal, &number]).status();
            assert!(sent.expect("kill runs").success());
            // The connection ends, in whichever way.
            let _ = stream.read(&mut [0]);
            let done = Run::from(running.wait_with_output().expect("it ends"));
            assert_eq!(done.code, Some(2), "{program}: {signal}: {}", done.stderr);
            assert_eq!(done.stdout, "", "{program}: {signal}");
            let step = "ask failed: cancelled: ask\n";
            assert!(done.stderr.starts_with(step), "{program}: {}", done.stderr);
            let ending = "terminal state: cancelled\nfinal machine state: Work\n";
            assert!(done.stderr.ends_with(ending), "{program}: {}", done.stderr);
            let counted = " tokens_in=7 tokens_out=3 ";
            assert!(done.stderr.contains(counted), "{program}: {}", done.stderr);
            if program == CARAMEL_OXIDE {
                let record = talk.record();
                assert!(record.contains(r#""status":"cancelled""#), "{record}");
            }
        }
    }
}

/// The budget of the profile, and the same with a bound on the whole run.
const UNBOUNDED: &str = "max_consecutive_parse_errors: 3}";
const BOUNDED: &str = "max_consecutive_parse_errors: 3, max_duration: 1500ms}";
/// How long a test waits for what is to come long before, so that it fails and
/// does not hang.
const HANG: Duration = Duration::from_mins(1);

/// Waits for the end of `running`, and ends it after [`HANG`].
pub fn ended(mut running: Child) -> Run {
    let begun = Instant::now();
    while running.try_wait().expect("a child to wait for").is_none() {
        if begun.elapsed() > HANG {
            running.kill().expect("it can be ended");
        }
        thread::sleep(Duration::from_millis(10));
    }
    Run::from(running.wait_with_output().expect("it ends"))
}

/// Reports whether the process `number` is there.
fn is_there(number: &str) -> bool {
    let asked = Command::new("kill")
        .args(["-0", number])
        .stderr(Stdio::null())
        .status();
    asked.expect("kill runs").success()
}

#[test]
fn max_duration_cancels() {
    let mut ends = Vec::new();
    for program in programs() {
        // A model that does not answer.
        let talk = Talk::new();
        talk.edit("machine.yaml", UNBOUNDED, BOUNDED);
        let mut running = talk.command(program).spawn().expect("it starts");
        let mut stream = talk.question(&mut running);
        stream.set_read_timeout(Some(HANG)).expect("a time to wait");
        // The connection ends, in whichever way.
        let _ = stream.read(&mut [0]);
        let asked = ended(running);
        assert_eq!(asked.code, Some(2), "{program}: {}", asked.stderr);
        let step = "ask failed: cancelled: ask\n";
        assert!(
            asked.stderr.starts_with(step),
            "{program}: {}",
            asked.stderr
        );
        let ending = "terminal state: cancelled\nfinal machine state: Work\n";
        assert!(
            asked.stderr.ends_with(ending),
            "{program}: {}",
            asked.stderr
        );
        if program == CARAMEL_OXIDE {
            let record = talk.record();
            assert!(record.contains(r#""status":"cancelled""#), "{record}");
        }

        // A program that does not end, and is ended.
        let talk = Talk::new();
        talk.edit("machine.yaml", UNBOUNDED, BOUNDED);
        let sleeps = "binary: sh\n    args: ['-c', 'echo $$ > pid; exec sleep 60']";
        talk.edit(
            "words.yaml",
            "binary: printf\n    args: ['%s', 'Echo a text.']",
            sleeps,
        );
        let ran = ended(talk.command(program).spawn().expect("it starts"));
        assert_eq!(ran.code, Some(2), "{program}: {}", ran.stderr);
        let step = "start failed: cancelled: start\n";
        assert!(ran.stderr.starts_with(step), "{program}: {}", ran.stderr);
        let ending = "terminal state: cancelled\nfinal machine state: Begun\n";
        assert!(ran.stderr.ends_with(ending), "{program}: {}", ran.stderr);
        let number = talk.read("pid");
        let begun = Instant::now();
        while is_there(number.trim()) {
            assert!(begun.elapsed() < HANG, "{program}: {number} is not ended");
            thread::sleep(Duration::from_millis(10));
        }

        let last = |run: &Run| {
            run.stderr
                .lines()
                .rev()
                .take(2)
                .collect::<Vec<_>>()
                .join("\n")
        };
        ends.push([
            asked.stdout.clone(),
            last(&asked),
            ran.stdout.clone(),
            last(&ran),
        ]);
    }
    // The two engines end alike.
    assert!(ends.windows(2).all(|pair| pair[0] == pair[1]), "{ends:#?}");
}

/// The time of the model's calls in the profile.
const MAX_TIME: &str = "max_time: 20\n";

/// Returns the profile with `times` in the place of each `max_time`.
fn timed(times: &str) -> Talk {
    let talk = Talk::new();
    let times = times.replace('\n', "\n      ");
    talk.edit("model.yaml", MAX_TIME, &format!("{}\n", times.trim_end()));
    talk
}

#[test]
fn llm_timeout_bounds_a_call() {
    for program in programs() {
        // A model that does not answer is given llm_timeout, and not max_time,
        // and asked once.
        let talk = timed("max_time: 50\nllm_timeout: 1");
        let begun = Instant::now();
        let mut running = talk.command(program).spawn().expect("it starts");
        let mut stream = talk.question(&mut running);
        stream.set_read_timeout(Some(HANG)).expect("a time to wait");
        let done = ended(running);
        let took = begun.elapsed();
        assert!(talk.provider.accept().is_err(), "{program}: asked again");
        // The connection ends, in whichever way.
        let _ = stream.read(&mut [0]);
        assert_eq!(done.code, Some(2), "{program}: {}", done.stderr);
        assert!(took >= Duration::from_secs(1), "{program}: {took:?}");
        assert!(took < Duration::from_secs(50), "{program}: {took:?}");
        let step = "ask failed: ollama chat request failed: Post \"http://127.0.0.1:";
        assert!(done.stderr.starts_with(step), "{program}: {}", done.stderr);
        let ending = "terminal state: failed\nfinal machine state: Failed\n";
        assert!(done.stderr.ends_with(ending), "{program}: {}", done.stderr);

        // A model that answers after max_time, and within llm_timeout: the
        // conversation goes on to its next question.
        let talk = timed("max_time: 1\nllm_timeout: 20");
        let mut running = talk.command(program).spawn().expect("it starts");
        let first = talk.question(&mut running);
        thread::sleep(Duration::from_millis(1500));
        serve(&first, &answer("Wait."));
        let next = talk.asked(&mut running);
        running.kill().expect("it can be ended");
        let done = Run::from(running.wait_with_output().expect("it ends"));
        assert!(next.is_ok(), "{program}: {}", done.stderr);
    }

    // Each field is held to whole seconds above 0, below the machine's
    // command_timeout of 1m, and one of the two has to be there.
    let field = |name: &str| {
        format!("tool ask: config field \"{name}\" is missing, empty, or of another type")
    };
    let longer = |own: &str| {
        format!("tool ask may take {own}, and the command_timeout of 1m0s has to be longer")
    };
    let neither = "tool ask: config field \"max_time\" or \"llm_timeout\" has to be there";
    for (times, reason) in [
        ("max_time: 20\nllm_timeout: 0", field("llm_timeout")),
        ("max_time: 20\nllm_timeout: -1", field("llm_timeout")),
        ("max_time: 20\nllm_timeout: 1.5", field("llm_timeout")),
        ("max_time: 20\nllm_timeout: 1s", field("llm_timeout")),
        ("max_time: 20\nllm_timeout: '1'", field("llm_timeout")),
        ("max_time: 20\nllm_timeout: null", field("llm_timeout")),
        ("max_time: 0\nllm_timeout: 5", field("max_time")),
        ("max_time: 20\nllm_timeout: 60", longer("1m0s")),
        ("max_time: 61\nllm_timeout: 1", longer("1m1s")),
        ("llm_timeout: 61", longer("1m1s")),
        ("native_tools: false", neither.to_owned()),
    ] {
        for program in programs() {
            let talk = timed(times);
            let mut running = talk.command(program).spawn().expect("it starts");
            let asked = talk.asked(&mut running);
            assert!(asked.is_err(), "{program}: {times}: asked");
            let done = ended(running);
            assert_eq!(done.code, Some(1), "{program}: {times}: {}", done.stderr);
            if program == CARAMEL_OXIDE {
                let refused = format!("Error: profile.yaml is refused: {reason}\n");
                assert!(done.stderr.contains(&refused), "{times}: {}", done.stderr);
            }
        }
    }
}
