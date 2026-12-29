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

//! Runs a program over each case against a server on this host, and returns what
//! it sent and how its step ended. The program is air-apparent for the record,
//! and caramel-oxide in the tests of caramel-oxide-cli, which use this file too.

use std::env;
use std::fs;
use std::io::{ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use caramel_oxide::engine::json::{self, Value};
use caramel_oxide_test_support::http::Request;

use super::cases::Case;
use super::documents::{ROOT, SEED, documents};

/// The headers that depend on the program and not on the declaration.
const OWN: [&str; 5] = [
    "accept-encoding",
    "content-length",
    "host",
    "transfer-encoding",
    "user-agent",
];

/// What caramel-oxide's client sends and air-apparent's does not. It says what a
/// request without it says: that any type of answer is welcome (RFC 9110, section
/// 12.5.1).
const ANY_TYPE: (&str, &str) = ("accept", "*/*");

/// What begins the line of standard error that names the last state, which has
/// the step's signal in its name.
const ENDED: &str = "final machine state: Ended";

/// The variables the operations name, which a run leaves unset so that each
/// takes its default.
const VARIABLES: [&str; 6] = [
    "RAG_COLLECTION",
    "ARXIV_QUERY",
    "ARXIV_START",
    "ARXIV_MAX_RESULTS",
    "ARXIV_SORT_BY",
    "ARXIV_SORT_ORDER",
];

/// Runs `program` over each case, one after another, with the server that
/// `listener` is for.
pub fn run(program: &str, listener: &TcpListener, cases: &[Case]) -> Vec<(String, Value)> {
    listener
        .set_nonblocking(true)
        .expect("a listener that can wait");
    let port = listener.local_addr().expect("an address").port();
    let directory = env::temp_dir().join(format!("caramel-oxide-applications-{port}"));
    fs::create_dir_all(&directory).expect("a directory for the profiles");
    let entries = cases.iter().map(|case| {
        let entry = run_case(program, case, listener, port, &directory);
        (case.name.to_owned(), entry)
    });
    let entries = entries.collect();
    fs::remove_dir_all(&directory).expect("the profiles are removed");
    entries
}

fn run_case(
    program: &str,
    case: &Case,
    listener: &TcpListener,
    port: u16,
    directory: &Path,
) -> Value {
    let place = directory.to_str().expect("a directory named in UTF-8");
    for (name, text) in documents(case, port, place) {
        fs::write(directory.join(name), text).expect("a document is written");
    }
    fs::write(directory.join(SEED), case.seed).expect("the seed is written");
    let mut command = Command::new(program);
    command
        .arg("--profile")
        .arg(directory.join("profile.yaml"))
        .arg("--core-root")
        .arg(format!("{ROOT}/.sdlc-workflows/agent-core"))
        .arg("--directory")
        .arg(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for variable in VARIABLES {
        command.env_remove(variable);
    }
    let mut child = command.spawn().expect("the program starts");
    let mut sent = Value::Null;
    while child.try_wait().expect("a child to wait for").is_none() {
        match listener.accept() {
            Ok((stream, _)) => {
                assert!(sent.is_null(), "{}: a second request", case.name);
                let (status, kind, body) = case.reply.expect("an answer to the request");
                sent = serve(&stream, &answer(status, kind, body));
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(1));
            }
            Err(error) => panic!("no connection: {error}"),
        }
    }
    let ended = child.wait_with_output().expect("a child that has ended");
    let errors = json::text(&ended.stderr).into_owned();
    let signal = errors.lines().find_map(|line| line.strip_prefix(ENDED));
    let signal = signal.unwrap_or_else(|| panic!("{}: {errors}", case.name));
    let output = ended.stdout.strip_suffix(b"\n");
    let output = json::text(output.expect("a summary"));
    Value::from_iter([
        ("sent", sent),
        ("signal", signal.into()),
        ("output", output.into()),
    ])
}

/// Reads one request, answers it, and returns it as the record holds it.
fn serve(mut stream: &TcpStream, answer: &[u8]) -> Value {
    stream.set_nonblocking(false).expect("a stream that waits");
    let request = Request::read(stream);
    stream.write_all(answer).expect("an answer is sent");
    let mut words = request.line.split(' ');
    let (method, target) = (words.next(), words.next());
    let mut headers: Vec<(String, String)> = request
        .headers
        .into_iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value))
        .collect();
    headers.retain(|(name, value)| !OWN.contains(&&**name) && (&**name, &**value) != ANY_TYPE);
    Value::from_iter([
        ("method", Value::from(method)),
        ("target", target.into()),
        ("headers", headers.into_iter().collect()),
        (
            "body",
            request
                .body
                .map_or(Value::Null, |body| json::text(&body).into()),
        ),
    ])
}

/// Returns the headers of an answer of the type `kind` with `body`.
pub fn headers(kind: &str, body: &str) -> Vec<(String, Vec<u8>)> {
    vec![
        ("Content-Type".to_owned(), kind.as_bytes().to_vec()),
        (
            "Content-Length".to_owned(),
            body.len().to_string().into_bytes(),
        ),
    ]
}

fn answer(status: u16, kind: &str, body: &str) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {status} X\r\n").into_bytes();
    for (name, value) in headers(kind, body) {
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(&value);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(body.as_bytes());
    out
}
