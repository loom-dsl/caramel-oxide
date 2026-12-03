// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What a run with a REST step leaves and what ends it: no credential in any
//! output, no request for a path that leads elsewhere, and a signal
//! (srd024-the-tool-kinds R5.2, R5.5, srd023-the-run R4.9, R7.2).

use std::fs;
use std::io::{ErrorKind, Read};
use std::iter;
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::thread;

use caramel_oxide::engine::json::{self, Value};
use tempfile::TempDir;

use super::cases::{self, CREDENTIAL, Case, PATH_VALUES, cases};
use super::documents::{ROOT, documents, operations};
use super::program::serve;

/// A profile with one REST step, whose server is this host.
struct Word {
    directory: TempDir,
}

impl Word {
    /// Lays down the profile of `case`, with another request when there is one.
    fn new(case: &Case, request: Option<&Value>, server: &TcpListener) -> Self {
        let word = Self {
            directory: TempDir::new().expect("a temporary directory"),
        };
        let port = server.local_addr().expect("an address").port();
        for (name, text) in documents(&cases::at(port, &case.definition()), &case.operation) {
            word.write(name, &text);
        }
        let request = request.map_or_else(|| case.request.clone(), json::json);
        word.write("request", &request);
        word
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.directory.path().join(name), text).expect("it can be written");
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_caramel-oxide"));
        command
            .current_dir(self.directory.path())
            .args(["--profile", "profile.yaml", "--request", "request"])
            .args(["--record", "record", "--core-root"])
            .arg(format!("{ROOT}/.sdlc-manager/agent-core"))
            .env("GH_TOKEN", CREDENTIAL)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Returns everything a run left: its report, its log, and its record.
    fn left_by(&self, done: &Output) -> [String; 3] {
        let record = fs::read_to_string(self.directory.path().join("record"));
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("a text");
        [
            text(&done.stdout),
            text(&done.stderr),
            record.expect("there is a record"),
        ]
    }
}

fn listener() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).expect("a free port")
}

/// Returns the usual case of an operation.
fn usual(operation: &str) -> Case {
    let mut cases = cases().into_iter();
    let case = cases.find(|case| case.operation == operation);
    case.expect("an operation of the unit")
}

/// An answer that holds the credential, the signal of the step, and whether the
/// report shows the place of the credential.
type Echo = (&'static str, &'static str, bool);

const ECHOES: [Echo; 8] = [
    (
        "200 X\r\nContent-Length: 25\r\n\r\n{\"title\":\"a not-a-token\"}",
        "GitHubRead",
        true,
    ),
    (
        "200 X\r\nX-A: not-a-token\r\nContent-Length: 2\r\n\r\n{}",
        "GitHubRead",
        true,
    ),
    (
        "404 X\r\nContent-Length: 11\r\n\r\nnot-a-token",
        "GitHubMissing",
        true,
    ),
    (
        "418 X\r\nContent-Length: 11\r\n\r\nnot-a-token",
        "CommandError",
        false,
    ),
    (
        "307 X\r\nLocation: http://elsewhere/not-a-token\r\n\r\n",
        "GitHubRefused",
        true,
    ),
    (
        "307 X\r\nLocation: http://[not-a-token\r\n\r\n",
        "CommandError",
        true,
    ),
    (
        "200 X\r\nContent-Length: 99\r\n\r\nnot-a-token",
        "CommandError",
        false,
    ),
    ("200 X\r\nnot-a-token\r\n\r\n", "CommandError", false),
];

#[test]
fn no_output_of_a_run_has_the_credential() {
    let case = usual("get_issue");
    for (answer, signal, is_shown) in ECHOES {
        let listener = listener();
        let word = Word::new(&case, None, &listener);
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a connection");
            serve(&stream, format!("HTTP/1.1 {answer}").as_bytes())
        });
        let done = word.command().output().expect("caramel-oxide runs");
        let sent = server.join().expect("a request");
        let bearer = format!("Bearer {CREDENTIAL}");
        assert_eq!(sent["headers"]["authorization"], bearer.as_str());
        let left = word.left_by(&done);
        for left in &left {
            assert!(!left.contains(CREDENTIAL), "{answer}: {left}");
        }
        let [report, log, record] = left;
        assert_eq!(
            report.contains("[redacted]"),
            is_shown,
            "{answer}: {report}"
        );
        let state = format!("final machine state: Ended{signal}\n");
        assert!(log.ends_with(&state), "{answer}: {log}");
        let step = format!(r#""signal":"{signal}""#);
        assert!(record.contains(&step), "{answer}: {record}");
    }
}

/// agent-kernel v0.20261203.0 sends such a request, so no run of it can be beside
/// this one (srd024-the-tool-kinds R5.2).
#[test]
fn a_path_value_of_one_dot_or_two_reaches_no_server() {
    let operations = operations();
    let cases = cases();
    thread::scope(|scope| {
        for (field, parameter) in PATH_VALUES {
            // The first case of each operation is its usual one.
            let mut cases = cases[..operations.len()].iter().filter(|case| {
                let operation = &operations[&case.operation];
                operation.has_in_its_path(parameter)
            });
            let first = cases.next().expect("an operation has it in its path");
            scope.spawn(move || {
                for case in iter::once(first).chain(cases) {
                    for value in [".", ".."] {
                        reaches_no_server(case, field, parameter, value);
                    }
                }
            });
        }
    });
}

fn reaches_no_server(case: &Case, field: &str, parameter: &str, value: &str) {
    let what = format!("{} with {field} {value}", case.operation);
    let listener = listener();
    listener
        .set_nonblocking(true)
        .expect("one that does not wait");
    let mut request = json::parse(&case.request).expect("a request");
    request[field] = value.into();
    let word = Word::new(case, Some(&request), &listener);
    let done = word.command().output().expect("caramel-oxide runs");
    let [report, log, _] = word.left_by(&done);
    let connection = listener.accept().expect_err("no connection");
    assert_eq!(connection.kind(), ErrorKind::WouldBlock, "{what}");
    let report = json::parse(&report).expect("the report is JSON");
    assert_eq!(report["failure_stage"], "request_rendering", "{what}");
    let message = format!("path param {parameter:?} must not hold the path segment {value:?}");
    assert_eq!(report["message"], message.as_str(), "{what}");
    assert!(
        log.ends_with("final machine state: EndedCommandError\n"),
        "{what}: {log}"
    );
}

/// Two variables that name a proxy to other programs and none to the host, and
/// one that names it for other servers than this host.
const NO_PROXIES: [&str; 3] = ["ALL_PROXY", "all_proxy", "HTTP_PROXY"];

#[test]
fn a_server_on_this_host_is_reached_without_a_proxy() {
    let case = usual("get_issue");
    for variable in NO_PROXIES {
        let (listener, proxy) = (listener(), listener());
        proxy.set_nonblocking(true).expect("one that does not wait");
        let word = Word::new(&case, None, &listener);
        thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a connection");
            serve(&stream, b"HTTP/1.1 200 X\r\nContent-Length: 2\r\n\r\n{}")
        });
        let port = proxy.local_addr().expect("an address").port();
        let mut command = word.command();
        command.env(variable, format!("http://127.0.0.1:{port}"));
        let done = command.output().expect("caramel-oxide runs");
        let connection = proxy.accept().expect_err("no connection");
        assert_eq!(connection.kind(), ErrorKind::WouldBlock, "{variable}");
        let [_, log, _] = word.left_by(&done);
        let ending = "final machine state: EndedGitHubRead\n";
        assert!(log.ends_with(ending), "{variable}: {log}");
    }
}

#[test]
fn a_signal_ends_a_request_and_its_connection() {
    let case = usual("create_issue");
    for signal in ["INT", "TERM"] {
        let listener = listener();
        let word = Word::new(&case, None, &listener);
        let running = word.command().spawn().expect("caramel-oxide starts");
        let (mut stream, _) = listener.accept().expect("a connection");
        serve(&stream, b"HTTP/1.1 201 X\r\nContent-Length: 9\r\n\r\n{");
        let number = running.id().to_string();
        let sent = Command::new("kill").args(["-s", signal, &number]).status();
        assert!(sent.expect("kill runs").success());
        // The connection ends, in whichever way.
        let _ = stream.read(&mut [0]);
        let done = running.wait_with_output().expect("it ends");
        assert_eq!(done.status.code(), Some(2), "{signal}");
        let [report, log, record] = word.left_by(&done);
        assert_eq!(report, "cancelled: g\n", "{signal}");
        let ending = "terminal state: cancelled\nfinal machine state: Called\n";
        assert!(log.ends_with(ending), "{signal}: {log}");
        assert!(
            record.contains(r#""status":"cancelled""#),
            "{signal}: {record}"
        );
    }
}
