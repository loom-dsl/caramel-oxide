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

//! The relay between an engine and the suite's stand-in for a model, which keeps
//! each request (st036-every-word-the-same R1.2).
//!
//! The engine must not see that it is there. So each connection of the engine has
//! one to the provider, and every byte goes on as it came. The end of one is the
//! end of the other, and one that was reset resets the other, because an engine
//! words the two in two ways. A provider that answers late is late here, too.
//!
//! Where nothing listens there is no relay ([`Relay::start`]), since a connection
//! to it would be made and then end, and the engine has to see one refused. A
//! provider that goes away while a run is under way is the one thing that looks
//! otherwise: a new connection to it is reset and not refused.

use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use anyhow::{Result, anyhow};
use socket2::SockRef;

use super::record::Request;

/// How long the relay waits before it looks again for a connection. The system
/// has made the connection already, so the engine does not wait.
const LOOKS_AGAIN: Duration = Duration::from_millis(2);

/// What ends the head of a request, and each line of it.
const END_OF_HEAD: &[u8] = b"\r\n\r\n";
const END_OF_LINE: &[u8] = b"\r\n";

/// A relay that takes connections.
pub struct Relay {
    address: SocketAddr,
    over: Arc<AtomicBool>,
    accepting: JoinHandle<io::Result<()>>,
}

impl Relay {
    /// Starts a relay to the address `provider`, which keeps each request in the
    /// directory `sent`. Returns none where nothing listens at the address.
    ///
    /// The connection that shows this serves the engine's first one, so that a
    /// provider that counts its connections counts as without the relay.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory cannot be made, and when there is no
    /// port for the relay.
    pub fn start(provider: &str, sent: PathBuf) -> io::Result<Option<Self>> {
        let Ok(first) = TcpStream::connect(provider) else {
            return Ok(None);
        };
        fs::create_dir_all(&sent)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let over = Arc::new(AtomicBool::new(false));
        let line = Line {
            provider: provider.to_owned(),
            ready: Some(first),
            kept: Arc::new(Kept {
                directory: sent,
                count: AtomicUsize::new(0),
            }),
        };
        let accepting = {
            let over = Arc::clone(&over);
            thread::spawn(move || line.accept(&listener, &over))
        };
        Ok(Some(Self {
            address,
            over,
            accepting,
        }))
    }

    /// Where the engine finds the relay.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Ends the relay once the engine has ended, when all that it sent is kept.
    ///
    /// # Errors
    ///
    /// Returns an error when a request could not be kept.
    pub fn finish(self) -> Result<()> {
        self.over.store(true, Ordering::SeqCst);
        self.accepting
            .join()
            .map_err(|_| anyhow!("the relay to the model ended in a panic"))??;
        Ok(())
    }
}

/// The directory that requests are kept in, in the order they were sent.
struct Kept {
    directory: PathBuf,
    count: AtomicUsize,
}

impl Kept {
    fn keep(&self, request: &Request) -> io::Result<()> {
        let number = self.count.fetch_add(1, Ordering::SeqCst);
        request.write(&self.directory, number)
    }
}

/// The way to the provider.
struct Line {
    provider: String,
    /// A connection that no connection of the engine has yet.
    ready: Option<TcpStream>,
    kept: Arc<Kept>,
}

impl Line {
    /// Takes the engine's connections until the run is over and none is left.
    fn accept(mut self, listener: &TcpListener, over: &AtomicBool) -> io::Result<()> {
        let mut connections = Vec::new();
        loop {
            // Read before the look, so that one after the engine's end finds all.
            let last = over.load(Ordering::SeqCst);
            match listener.accept() {
                Ok((engine, _)) => {
                    // On macOS it waits as the listener does, which is not at all.
                    engine.set_nonblocking(false)?;
                    let provider = match self.ready.take() {
                        Some(ready) => Ok(ready),
                        None => TcpStream::connect(&self.provider),
                    };
                    match provider {
                        Ok(provider) => {
                            connections.push(carry(engine, provider, Arc::clone(&self.kept)));
                        }
                        Err(_) => reset(&engine),
                    }
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock && last => break,
                Err(error) if error.kind() == ErrorKind::WouldBlock => thread::sleep(LOOKS_AGAIN),
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::Interrupted | ErrorKind::ConnectionAborted
                    ) => {}
                Err(error) => return Err(error),
            }
        }
        for connection in connections {
            connection
                .join()
                .map_err(|_| io::Error::other("a connection's thread ended in a panic"))??;
        }
        Ok(())
    }
}

/// Carries one connection both ways. The thread that is returned ends when the
/// engine's side has ended, and says whether its requests are kept.
fn carry(engine: TcpStream, provider: TcpStream, kept: Arc<Kept>) -> JoinHandle<io::Result<()>> {
    let (engine, provider) = (Arc::new(engine), Arc::new(provider));
    {
        let (engine, provider) = (Arc::clone(&engine), Arc::clone(&provider));
        thread::spawn(move || back(&provider, &engine));
    }
    thread::spawn(move || there(&engine, &provider, &kept))
}

/// Passes on what the engine sends, and keeps the requests in it. A request is kept
/// before its last byte goes on, so it is there when the answer comes.
fn there(mut engine: &TcpStream, mut provider: &TcpStream, kept: &Kept) -> io::Result<()> {
    let mut requests = Requests::default();
    let mut chunk = [0; 16 * 1024];
    let (mut keeps, mut passes) = (Ok(()), true);
    loop {
        match engine.read(&mut chunk) {
            Ok(0) => {
                // It is closed already when this fails.
                let _ = provider.shutdown(Shutdown::Write);
                break;
            }
            Ok(length) => {
                let read = &chunk[..length];
                for request in requests.take(read) {
                    keeps = keeps.and_then(|()| kept.keep(&request));
                }
                // A provider that takes no more can still answer, and the way back
                // brings its end. What the engine sends is kept all the same.
                passes = passes && provider.write_all(read).is_ok();
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => {
                reset(provider);
                break;
            }
        }
    }
    if let Some(request) = requests.broken_off() {
        keeps = keeps.and_then(|()| kept.keep(&request));
    }
    keeps
}

/// Passes on what the provider answers.
fn back(mut provider: &TcpStream, mut engine: &TcpStream) {
    if io::copy(&mut provider, &mut engine).is_ok() {
        // It is closed already when this fails.
        let _ = engine.shutdown(Shutdown::Write);
    } else {
        // One of them was reset, and what is left is the other.
        reset(engine);
        reset(provider);
    }
}

/// Makes a connection end with a reset once it is dropped, and wakes a thread that
/// reads from it.
fn reset(connection: &TcpStream) {
    // Both fail only where the connection has ended.
    let _ = SockRef::from(connection).set_linger(Some(Duration::ZERO));
    let _ = connection.shutdown(Shutdown::Read);
}

/// Finds the requests in what a connection carries, which is HTTP/1.1.
#[derive(Default)]
struct Requests {
    /// What came of the request that is not whole yet.
    begun: Vec<u8>,
}

impl Requests {
    /// The requests that are whole with these bytes.
    fn take(&mut self, bytes: &[u8]) -> Vec<Request> {
        self.begun.extend_from_slice(bytes);
        let mut whole = Vec::new();
        while let Some((request, length)) = first_request(&self.begun) {
            whole.push(request);
            self.begun.drain(..length);
        }
        whole
    }

    /// What is left of a request that was broken off.
    fn broken_off(self) -> Option<Request> {
        if self.begun.is_empty() {
            return None;
        }
        let head = find(&self.begun, END_OF_HEAD);
        let body = head.map_or(&[][..], |at| &self.begun[at + END_OF_HEAD.len()..]);
        Some(Request {
            target: format!("a part of {}", target(&self.begun)),
            body: String::from_utf8_lossy(body).into_owned(),
        })
    }
}

/// The request at the start of the bytes, and how long it is there.
fn first_request(bytes: &[u8]) -> Option<(Request, usize)> {
    let head = find(bytes, END_OF_HEAD)?;
    let after = &bytes[head + END_OF_HEAD.len()..];
    let lines = String::from_utf8_lossy(&bytes[..head]).to_ascii_lowercase();
    let field = |name: &str| {
        lines.lines().skip(1).find_map(|line| {
            let (found, value) = line.split_once(':')?;
            (found == name).then(|| value.trim())
        })
    };
    let (body, length) = if field("transfer-encoding").is_some_and(|way| way.ends_with("chunked")) {
        in_chunks(after)?
    } else {
        let length = field("content-length").and_then(|length| length.parse().ok());
        let length = length.unwrap_or(0);
        (after.get(..length)?.to_vec(), length)
    };
    let request = Request {
        target: target(bytes),
        body: String::from_utf8_lossy(&body).into_owned(),
    };
    Some((request, head + END_OF_HEAD.len() + length))
}

/// The method and the path of a request, which its first line has before the
/// version.
fn target(request: &[u8]) -> String {
    let line = &request[..find(request, END_OF_LINE).unwrap_or(request.len())];
    let line = String::from_utf8_lossy(line);
    line.rsplit_once(' ')
        .map_or(&*line, |(target, _)| target)
        .to_owned()
}

/// The body that was sent in chunks, and how long it is with their sizes.
fn in_chunks(bytes: &[u8]) -> Option<(Vec<u8>, usize)> {
    let mut body = Vec::new();
    let mut at = 0;
    loop {
        let line = find(&bytes[at..], END_OF_LINE)?;
        let size = String::from_utf8_lossy(&bytes[at..at + line]).into_owned();
        let size = size.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size, 16).ok()?;
        at += line + END_OF_LINE.len();
        if size == 0 {
            break;
        }
        body.extend_from_slice(bytes.get(at..at + size)?);
        at += size + END_OF_LINE.len();
        if at > bytes.len() {
            return None;
        }
    }
    // The last chunk can have fields after it, and ends with an empty line.
    loop {
        let line = find(&bytes[at..], END_OF_LINE)?;
        at += line + END_OF_LINE.len();
        if line == 0 {
            return Some((body, at));
        }
    }
}

fn find(bytes: &[u8], what: &[u8]) -> Option<usize> {
    bytes.windows(what.len()).position(|found| found == what)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use caramel_oxide_test_support::http::nobody;

    use super::*;

    const ENDS_WITHIN: Duration = Duration::from_secs(30);

    fn request(target: &str, body: &str) -> Request {
        Request {
            target: target.to_owned(),
            body: body.to_owned(),
        }
    }

    #[test]
    fn each_request_of_a_connection_is_found_wherever_its_bytes_are_cut() {
        let sent = b"POST /api/chat HTTP/1.1\r\nHost: x\r\ncontent-LENGTH: 7\r\n\r\n{\"a\":1}\
            GET /api/tags HTTP/1.1\r\nHost: x\r\n\r\n\
            POST /b HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\nA;x=y\r\n0123456789\r\n\
            0\r\nTrailer: 1\r\n\r\n\
            POST /c HTTP/1.1\r\nContent-Length: 10\r\n\r\ncut";
        let want = [
            request("POST /api/chat", "{\"a\":1}"),
            request("GET /api/tags", ""),
            request("POST /b", "abc0123456789"),
        ];
        for size in [1, 2, 7, sent.len()] {
            let mut requests = Requests::default();
            let found: Vec<Request> = sent
                .chunks(size)
                .flat_map(|bytes| requests.take(bytes))
                .collect();
            assert_eq!(found, want, "in pieces of {size}");
            assert_eq!(
                requests.broken_off(),
                Some(request("a part of POST /c", "cut"))
            );
        }
        let mut requests = Requests::default();
        assert!(requests.take(b"POST /d HT").is_empty());
        assert_eq!(
            requests.broken_off(),
            Some(request("a part of POST /d", ""))
        );
        assert_eq!(Requests::default().broken_off(), None);
    }

    /// A provider whose first connections `serve` takes, each as it comes, and a
    /// relay to it.
    fn relayed(name: &str, serve: impl Fn(usize, TcpStream) + Send + 'static) -> (Relay, PathBuf) {
        let sent = crate::workspace_root()
            .join("target/compare-fixtures/relays")
            .join(name);
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&sent);
        let provider = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a provider");
        let address = provider.local_addr().expect("its address").to_string();
        let relay = Relay::start(&address, sent.clone()).expect("a relay");
        thread::spawn(move || {
            for (number, connection) in provider.incoming().enumerate() {
                serve(number, connection.expect("a connection"));
            }
        });
        (relay.expect("the provider is there"), sent)
    }

    fn connect(relay: &Relay) -> TcpStream {
        let engine = TcpStream::connect(relay.address()).expect("connect to the relay");
        engine
            .set_read_timeout(Some(ENDS_WITHIN))
            .expect("a deadline");
        engine
    }

    fn read_request(mut connection: &TcpStream) -> String {
        let mut read = Vec::new();
        let mut chunk = [0; 1024];
        while first_request(&read).is_none() {
            let length = connection.read(&mut chunk).expect("read the request");
            assert!(length > 0, "the request ends early");
            read.extend_from_slice(&chunk[..length]);
        }
        String::from_utf8(read).expect("a text")
    }

    fn kept(sent: &Path) -> Vec<Request> {
        Request::read_all(sent).expect("the requests are read")
    }

    const ASKED: &str = "POST /a HTTP/1.1\r\nHost: h\r\nContent-Length: 2\r\n\r\n{}";

    #[test]
    fn every_byte_goes_on_and_each_request_is_kept_before_its_answer() {
        let (relay, sent) = relayed("answers", |number, mut connection| {
            // Two requests on one connection, and then the engine's own end.
            for _ in 0..2 {
                let read = read_request(&connection);
                writeln!(connection, "{number}: {read}").expect("answer");
            }
            let rest = connection.read(&mut [0; 8]).expect("the engine's end");
            assert_eq!(rest, 0);
        });
        for number in 0..2 {
            let mut engine = connect(&relay);
            for turn in 1..=2 {
                engine.write_all(ASKED.as_bytes()).expect("ask");
                let want = format!("{number}: {ASKED}\n");
                let mut answer = vec![0; want.len()];
                engine.read_exact(&mut answer).expect("read the answer");
                assert_eq!(String::from_utf8_lossy(&answer), want);
                assert_eq!(kept(&sent).len(), number * 2 + turn);
            }
        }
        relay.finish().expect("all is kept");
        assert_eq!(kept(&sent), vec![request("POST /a", "{}"); 4]);
    }

    #[test]
    fn a_provider_that_breaks_off_looks_the_same_through_the_relay() {
        let (relay, sent) = relayed("breaks-off", |number, mut connection| {
            read_request(&connection);
            connection.write_all(b"HTTP/1.1 200").expect("begin");
            if number == 1 {
                reset(&connection);
            }
        });
        let mut said = Vec::new();
        let mut closed = connect(&relay);
        closed.write_all(ASKED.as_bytes()).expect("ask");
        closed.read_to_end(&mut said).expect("a plain end");
        assert_eq!(said, b"HTTP/1.1 200");

        let mut broken = connect(&relay);
        broken.write_all(ASKED.as_bytes()).expect("ask");
        let error = broken.read_to_end(&mut said).expect_err("a reset");
        assert_eq!(error.kind(), ErrorKind::ConnectionReset);
        drop((closed, broken));
        relay.finish().expect("all is kept");
        assert_eq!(kept(&sent).len(), 2);
    }

    #[test]
    fn a_run_that_ends_before_the_answer_leaves_what_it_sent() {
        let (held, holds) = std::sync::mpsc::channel();
        let (relay, sent) = relayed("no-answer", move |_, connection| {
            // It answers nothing for as long as the test runs.
            held.send(connection).expect("the test holds it");
        });
        let mut engine = connect(&relay);
        engine.write_all(ASKED.as_bytes()).expect("ask");
        engine
            .write_all(&ASKED.as_bytes()[..9])
            .expect("begin another");
        drop(engine);
        relay.finish().expect("it waits for no answer");
        let want = [request("POST /a", "{}"), request("a part of POST /a", "")];
        assert_eq!(kept(&sent), want);
        drop(holds);
    }

    #[test]
    fn there_is_no_relay_to_where_nothing_listens() {
        let nobody = nobody();
        let address = nobody.address.to_string();
        let sent = crate::workspace_root().join("target/compare-fixtures/relays/nobody");
        let relay = Relay::start(&address, sent.clone()).expect("no error");
        assert!(relay.is_none() && !sent.exists());
    }
}
