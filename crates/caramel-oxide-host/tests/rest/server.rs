// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A server on this host that answers what a test says, byte for byte.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use tokio::time::{sleep, timeout};

use super::HANG_GUARD;

const BETWEEN_LOOKS: Duration = Duration::from_millis(1);

/// What a server does with one request.
pub enum Reply {
    /// Sends these bytes and ends the connection.
    Ends(Vec<u8>),
    /// Sends these bytes and waits until the client ends the connection.
    Holds(Vec<u8>),
}

/// A server that takes one request from each connection.
pub struct Server {
    pub address: SocketAddr,
    requests: Receiver<Vec<u8>>,
    left: Receiver<()>,
}

impl Server {
    /// Starts one that answers with each of `replies` once. After the last one
    /// nothing is listened for any more.
    pub fn start(replies: impl IntoIterator<Item = Reply>) -> Self {
        Self::start_with(|_| replies.into_iter().collect())
    }

    /// Starts one whose replies name its address.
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
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// Returns each request that was answered, with its headers in the order of
    /// their names.
    pub fn requests(&self) -> Vec<String> {
        let requests = self.requests.try_iter();
        let requests = requests.map(|request| {
            let request = String::from_utf8(request).expect("a text");
            let (head, body) = request.split_once("\r\n\r\n").expect("a head");
            let (line, headers) = head.split_once("\r\n").expect("a line and headers");
            let mut headers: Vec<&str> = headers.lines().collect();
            headers.sort_unstable();
            format!("{line}\n{}\n\n{body}", headers.join("\n"))
        });
        requests.collect()
    }

    /// Waits until a request is there.
    pub fn wait_for_request(&self) {
        let request = self.requests.recv_timeout(HANG_GUARD);
        request.expect("a request");
    }

    /// Waits until a client has ended a connection that the server holds. The
    /// client's side of it goes on meanwhile.
    pub async fn wait_for_the_clients_end(&self) {
        let end = async {
            while self.left.try_recv().is_err() {
                sleep(BETWEEN_LOOKS).await;
            }
        };
        let end = timeout(HANG_GUARD, end).await;
        end.expect("the client ends the connection");
    }
}

pub fn listener() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).expect("a free port")
}

/// An address that refuses each connection, for as long as this is kept.
///
/// It is that of a client's end of a connection. One that was only given back could
/// be the server of a test beside this one by now.
pub struct Nobody {
    pub address: SocketAddr,
    _held: (TcpListener, TcpStream),
}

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
pub fn is_untouched(listener: &TcpListener) -> bool {
    listener
        .set_nonblocking(true)
        .expect("a listener that does not wait");
    let connection = listener.accept();
    connection.is_err_and(|error| error.kind() == ErrorKind::WouldBlock)
}

fn serve(mut stream: &TcpStream, reply: Reply, requested: &Sender<Vec<u8>>, left: &Sender<()>) {
    let request = request(stream);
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

/// Reads a request with its body, whose length it names.
fn request(stream: &TcpStream) -> Vec<u8> {
    let mut reader = BufReader::new(stream);
    let mut request = Vec::new();
    let mut length = 0;
    loop {
        let start = request.len();
        reader.read_until(b'\n', &mut request).expect("a line");
        let line = String::from_utf8_lossy(&request[start..]).to_ascii_lowercase();
        if let Some(value) = line.strip_prefix("content-length:") {
            length = value.trim().parse().expect("a length");
        }
        if line.trim_end().is_empty() {
            break;
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).expect("a body");
    request.extend(body);
    request
}
