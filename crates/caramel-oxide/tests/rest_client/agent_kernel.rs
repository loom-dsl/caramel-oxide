// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Runs agent-kernel over each case against a server on this host, and returns
//! what it sent and how its step ended.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use caramel_oxide::engine::json::{self, Value};

use super::cases::{self, ADDRESS, Case, Reply};
use super::documents::{ROOT, documents};

const PROGRAM: &str = "agent-kernel";

/// The headers that depend on the program and not on the declaration.
const OWN: [&str; 5] = [
    "accept-encoding",
    "content-length",
    "host",
    "transfer-encoding",
    "user-agent",
];

/// What begins the line of standard error that names the last state, which has
/// the step's signal in its name.
const ENDED: &str = "final machine state: Ended";

pub fn run(cases: &[Case]) -> Vec<(String, Value)> {
    let listener = TcpListener::bind(ADDRESS).expect("the port is free");
    listener
        .set_nonblocking(true)
        .expect("a listener that can wait");
    let directory = env::temp_dir().join(format!("caramel-oxide-rest-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("a directory for the profiles");
    let entries = cases.iter().map(|case| {
        let entry = run_case(case, &listener, &directory);
        (case.name.clone(), entry)
    });
    let entries = entries.collect();
    fs::remove_dir_all(&directory).expect("the profiles are removed");
    entries
}

fn run_case(case: &Case, listener: &TcpListener, directory: &Path) -> Value {
    for (name, text) in documents(&case.definition(), &case.operation) {
        fs::write(directory.join(name), text).expect("a document is written");
    }
    fs::write(directory.join("request"), &case.request).expect("the request is written");
    let mut child = start(case, directory);
    let mut sent = Value::Null;
    while child.try_wait().expect("a child to wait for").is_none() {
        match listener.accept() {
            Ok((stream, _)) => sent = serve(stream, &case.reply),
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

/// Starts agent-kernel over the profile in `directory`.
fn start(case: &Case, directory: &Path) -> Child {
    Command::new(PROGRAM)
        .arg("--profile")
        .arg(directory.join("profile.yaml"))
        .arg("--core-root")
        .arg(format!("{ROOT}/.sdlc-manager/agent-core"))
        .arg("--directory")
        .arg(directory)
        .arg("--request")
        .arg(directory.join("request"))
        .env("GH_TOKEN", case.credential)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("agent-kernel is on the PATH")
}

/// Reads one request, answers it, and returns it as the record holds it.
fn serve(stream: TcpStream, reply: &Reply) -> Value {
    stream.set_nonblocking(false).expect("a stream that waits");
    let mut reader = BufReader::new(&stream);
    let line = line(&mut reader);
    let mut words = line.split(' ');
    let (method, target) = (words.next(), words.next());
    let mut headers = Vec::new();
    loop {
        let line = self::line(&mut reader);
        let Some((name, value)) = line.split_once(": ") else {
            break;
        };
        headers.push((name.to_ascii_lowercase(), value.to_owned()));
    }
    let body = body(&mut reader, &headers);
    (&stream)
        .write_all(&bytes(reply))
        .expect("an answer is sent");
    headers.retain(|(name, _)| !OWN.contains(&name.as_str()));
    Value::from_iter([
        ("method", Value::from(method)),
        ("target", target.into()),
        ("headers", headers.into_iter().collect()),
        (
            "body",
            body.map_or(Value::Null, |body| json::text(&body).into()),
        ),
    ])
}

/// Returns a line without its end.
fn line(reader: &mut impl BufRead) -> String {
    let mut line = String::new();
    reader.read_line(&mut line).expect("a line of a request");
    line.trim_end().to_owned()
}

/// Returns the body, which agent-kernel sends in chunks, or `None` without one.
fn body(reader: &mut impl BufRead, headers: &[(String, String)]) -> Option<Vec<u8>> {
    if !headers.iter().any(|(name, _)| name == "transfer-encoding") {
        return None;
    }
    let mut body = Vec::new();
    loop {
        let size = usize::from_str_radix(&line(reader), 16).expect("the size of a chunk");
        let mut chunk = vec![0; size];
        reader.read_exact(&mut chunk).expect("a chunk");
        line(reader);
        if size == 0 {
            return Some(body);
        }
        body.extend(chunk);
    }
}

fn bytes(reply: &Reply) -> Vec<u8> {
    match reply {
        Reply::Answer {
            status,
            headers,
            body,
        } => answer(*status, &cases::headers(*status, headers, body), body),
        Reply::Redirect { scheme, host, port } => {
            let location = cases::location(scheme, host, *port);
            let headers = [("Location".to_owned(), location.into_bytes())];
            answer(307, &headers, b"")
        }
        Reply::Half => b"HTTP/1.1 200 X\r\nContent-Length: 9\r\n\r\n{".to_vec(),
        Reply::Nothing => Vec::new(),
    }
}

fn answer(status: u16, headers: &[(String, Vec<u8>)], body: &[u8]) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {status} X\r\n").into_bytes();
    for (name, value) in headers {
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(body);
    out
}
