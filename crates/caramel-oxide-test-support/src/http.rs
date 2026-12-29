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

//! A server on this host that stands in for the one a request goes to: it reads
//! each request whole ([`Request`]) and answers what a test says, byte for byte
//! ([`Server`]). The host's tests and the REST client's of both engines use it.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

/// Bounds every wait for a client, which only a test that hangs reaches.
pub const HANG_GUARD: Duration = Duration::from_mins(5);

/// Returns a listener on a free port of this host.
///
/// # Panics
///
/// Panics when there is none.
#[must_use]
pub fn listener() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).expect("a free port")
}

/// An address that refuses each connection, for as long as this is kept.
///
/// It is that of a client's end of a connection. One that was only given back could
/// be the server of a test beside this one by now, and macOS does not answer at one
/// that is bound and does not listen.
pub struct Nobody {
    /// The address that refuses.
    pub address: SocketAddr,
    _held: (TcpListener, TcpStream),
}

/// Returns an address where nobody listens.
///
/// # Panics
///
/// Panics when no connection can be made on this host.
#[must_use]
pub fn nobody() -> Nobody {
    let listener = listener();
    let held = TcpStream::connect(listener.local_addr().expect("an address"));
    let held = held.expect("a connection");
    Nobody {
        address: held.local_addr().expect("an address"),
        _held: (listener, held),
    }
}

/// Says whether nobody has connected to a server that takes no connection.
///
/// # Panics
///
/// Panics when the listener cannot be made to not wait.
#[must_use]
pub fn is_untouched(listener: &TcpListener) -> bool {
    listener
        .set_nonblocking(true)
        .expect("a listener that does not wait");
    let connection = listener.accept();
    connection.is_err_and(|error| error.kind() == ErrorKind::WouldBlock)
}

/// One request, read whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// Its first line: the method, the target, and the version.
    pub line: String,
    /// Each header's name and value, in the order and the case they came in.
    pub headers: Vec<(String, String)>,
    /// Its body, or `None` when it has neither a length nor chunks. A body in
    /// chunks is put together.
    pub body: Option<Vec<u8>>,
}

impl Request {
    /// Reads one request from `stream`.
    ///
    /// # Panics
    ///
    /// Panics when the stream ends before the request does, or the request is
    /// not one.
    #[must_use]
    pub fn read(stream: &TcpStream) -> Self {
        let mut reader = BufReader::new(stream);
        let line = line(&mut reader);
        let mut headers = Vec::new();
        loop {
            let line = self::line(&mut reader);
            let Some((name, value)) = line.split_once(':') else {
                break;
            };
            let value = value.strip_prefix(' ').unwrap_or(value);
            headers.push((name.to_owned(), value.to_owned()));
        }
        let body = body(&mut reader, &headers);
        Self {
            line,
            headers,
            body,
        }
    }

    /// Returns the value of the header `name`, whatever its case.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut headers = self.headers.iter();
        let found = headers.find(|(known, _)| known.eq_ignore_ascii_case(name));
        found.map(|(_, value)| value.as_str())
    }

    /// Returns the request as text: its line, its headers in the order of their
    /// names, and its body, which is text.
    ///
    /// # Panics
    ///
    /// Panics when the body is not UTF-8.
    #[must_use]
    pub fn text(&self) -> String {
        let mut headers: Vec<String> = self
            .headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect();
        headers.sort_unstable();
        let body = String::from_utf8(self.body.clone().unwrap_or_default()).expect("a text");
        format!("{}\n{}\n\n{body}", self.line, headers.join("\n"))
    }
}

/// Returns a line without its end.
fn line(reader: &mut impl BufRead) -> String {
    let mut line = String::new();
    reader.read_line(&mut line).expect("a line of a request");
    line.trim_end().to_owned()
}

/// Returns the body, or `None` without one. agent-kernel sends it in chunks, and
/// caramel-oxide with its length.
fn body(reader: &mut impl BufRead, headers: &[(String, String)]) -> Option<Vec<u8>> {
    let value = |name: &str| {
        let mut headers = headers.iter();
        headers.find(|(known, _)| known.eq_ignore_ascii_case(name))
    };
    if let Some((_, length)) = value("content-length") {
        let mut body = vec![0; length.trim().parse().expect("a length")];
        reader.read_exact(&mut body).expect("a body");
        return Some(body);
    }
    value("transfer-encoding")?;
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

/// What a server does with one request.
pub enum Reply {
    /// Sends these bytes and ends the connection.
    Ends(Vec<u8>),
    /// Sends these bytes and waits until the client ends the connection.
    Holds(Vec<u8>),
}

/// A server that takes one request from each connection.
pub struct Server {
    /// Where it listens.
    pub address: SocketAddr,
    requests: Receiver<Request>,
    left: Receiver<()>,
}

impl Server {
    /// Starts one that answers with each of `replies` once. After the last one
    /// nothing is listened for any more.
    pub fn start(replies: impl IntoIterator<Item = Reply>) -> Self {
        Self::start_with(|_| replies.into_iter().collect())
    }

    /// Starts one whose replies name its address.
    ///
    /// # Panics
    ///
    /// Panics when there is no free port, and in its own thread when a request
    /// cannot be read.
    pub fn start_with(replies: impl FnOnce(SocketAddr) -> Vec<Reply>) -> Self {
        let listener = listener();
        let address = listener.local_addr().expect("an address");
        let (requested, requests) = channel();
        let (leaves, left) = channel();
        let replies = replies(address);
        thread::spawn(move || {
            for reply in replies {
                let (stream, _) = listener.accept().expect("a connection");
                serve(&stream, reply, &requested, &leaves);
            }
        });
        Self {
            address,
            requests,
            left,
        }
    }

    /// Returns the URL of a path on this server.
    #[must_use]
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// Returns each request that was answered as [`Request::text`] writes it.
    #[must_use]
    pub fn requests(&self) -> Vec<String> {
        self.requests
            .try_iter()
            .map(|request| request.text())
            .collect()
    }

    /// Waits until a request is there.
    ///
    /// # Panics
    ///
    /// Panics when none is there within [`HANG_GUARD`].
    pub fn wait_for_request(&self) {
        let request = self.requests.recv_timeout(HANG_GUARD);
        request.expect("a request");
    }

    /// Says whether a client has ended a connection that the server held.
    #[must_use]
    pub fn has_been_left(&self) -> bool {
        self.left.try_recv().is_ok()
    }
}

fn serve(mut stream: &TcpStream, reply: Reply, requested: &Sender<Request>, left: &Sender<()>) {
    let request = Request::read(stream);
    let (answer, holds) = match reply {
        Reply::Ends(answer) => (answer, false),
        Reply::Holds(answer) => (answer, true),
    };
    // The test may have ended, or may have read all it wants to.
    let _ = requested.send(request);
    let _ = stream.write_all(&answer);
    if holds {
        // A client that ends the connection with bytes unread resets it.
        let _ = stream.read(&mut [0]);
        let _ = left.send(());
    }
}
