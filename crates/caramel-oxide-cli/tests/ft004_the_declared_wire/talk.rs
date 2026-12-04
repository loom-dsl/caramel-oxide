// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Words with a model on `caramel-oxide`, whose provider is a server on this host
//! (srd023-the-run R9, srd024-the-tool-kinds R7, and st034).
//!
//! The profile and what its model says are those of the core's tests, so a run
//! sends what agent-kernel sent there. Where there is an agent-kernel, it goes
//! through the same runs.

use std::fs;
use std::io::{ErrorKind, Read};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::Duration;

use caramel_oxide::engine::json::{self, Value};
use tempfile::TempDir;

use super::documents::ROOT;
use super::operations::{AGENT_KERNEL, CARAMEL_OXIDE, is_there};
use super::program::serve;

/// Where the profile is.
const TALK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/ft002_the_scripted_run/talk"
);

/// The provider that the profile names.
const PROVIDER: &str = "http://localhost:11434/";

/// What ends the last part of the conversation, in place of its tool `close`, so
/// that the run has something to report.
const DONE: &str = r#"{"tool": "done", "parameters": {"summary": "All is said."}}"#;

/// The profile in a directory of its own, whose provider is this host.
struct Talk {
    directory: TempDir,
    provider: TcpListener,
}

/// What a run printed and how it exited.
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Talk {
    fn new() -> Self {
        let provider = TcpListener::bind(("127.0.0.1", 0)).expect("a free port");
        provider
            .set_nonblocking(true)
            .expect("one that does not wait");
        let address = provider.local_addr().expect("an address");
        let directory = TempDir::new().expect("a temporary directory");
        for file in fs::read_dir(TALK).expect("the profile's files") {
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

    /// Returns `program` with the profile. Without a flag of its own,
    /// caramel-oxide starts no word that has a model.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.directory.path())
            .args(["--profile", "profile.yaml", "--directory", "."])
            .arg("--core-root")
            .arg(format!("{ROOT}/.sdlc-manager/agent-core"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Returns `program` with whatever it needs to run the profile.
    fn allowed(&self, program: &str) -> Command {
        let mut command = self.command(program);
        if program == CARAMEL_OXIDE {
            command.args(["--allow-model", "--record", "record"]);
        }
        command
    }

    /// Waits for the next question of a run, which ends the test when the run
    /// ends without one.
    fn question(&self, running: &mut Child) -> TcpStream {
        loop {
            match self.provider.accept() {
                Ok((stream, _)) => return stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    let ended = running.try_wait().expect("a child to wait for");
                    assert_eq!(ended, None, "the run asked no further");
                    thread::sleep(Duration::from_millis(1));
                }
                Err(error) => panic!("no connection: {error}"),
            }
        }
    }

    fn record(&self) -> String {
        let record = fs::read_to_string(self.directory.path().join("record"));
        record.expect("there is a record")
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
fn programs() -> &'static [&'static str] {
    &[CARAMEL_OXIDE, AGENT_KERNEL][..if is_there() { 2 } else { 1 }]
}

/// What the model says, one reply after another.
fn replies() -> Vec<String> {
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
fn answer(reply: &str) -> Vec<u8> {
    let reply = json::json(&reply.into());
    let body = format!(
        r#"{{"message":{{"role":"assistant","content":{reply}}},"prompt_eval_count":7,"eval_count":3}}"#
    );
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
        let mut running = talk.allowed(program).spawn().expect("it starts");
        let answered = replies
            .iter()
            .map(|reply| serve(&talk.question(&mut running), &answer(reply)));
        let sent: Vec<Value> = answered.collect();
        let done = Run::from(running.wait_with_output().expect("it ends"));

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
fn a_word_with_a_model_is_refused_without_the_flag() {
    let talk = Talk::new();
    let done = Run::from(talk.command(CARAMEL_OXIDE).output().expect("it runs"));
    assert_eq!((done.code, &*done.stdout), (Some(1), ""), "{}", done.stderr);
    let reason = "Error: talk has a model, and caramel-oxide runs no word with a model yet. ";
    assert!(done.stderr.contains(reason), "{}", done.stderr);
    let connection = talk.provider.accept().expect_err("no connection");
    assert_eq!(connection.kind(), ErrorKind::WouldBlock);

    // The flag is for the comparison with agent-kernel, so the help leaves it out.
    let help = Run::from(
        talk.command(CARAMEL_OXIDE)
            .arg("--help")
            .output()
            .expect("it runs"),
    );
    assert!(help.stdout.contains("--core-root"), "{}", help.stdout);
    assert!(!help.stdout.contains("--allow-model"), "{}", help.stdout);
}

#[test]
fn a_provider_that_fails_ends_the_run_as_its_machine_says() {
    const BODY: &str = "HTTP/1.1 503 X\r\nConnection: close\r\nContent-Length: 6\r\n\r\n busy\n";
    for program in programs() {
        let talk = Talk::new();
        let mut running = talk.allowed(program).spawn().expect("it starts");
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
            let mut running = talk.allowed(program).spawn().expect("it starts");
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
            if *program == CARAMEL_OXIDE {
                let record = talk.record();
                assert!(record.contains(r#""status":"cancelled""#), "{record}");
            }
        }
    }
}
