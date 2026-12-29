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

//! REST requests as real exchanges with a server on this host: the credential,
//! the redirects, the network policy, each way an exchange can end, and the
//! proxies (srd024-the-tool-kinds R5.5 to R5.12). `chat` has the requests to a
//! model's provider (R7.5 to R7.7).

mod chat;

use std::ffi::OsString;
use std::io::{Read, Write};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use caramel_oxide::engine::rest::{Denied, Network, Redirects, RestAnswer, RestEnd, RestRequest};
use caramel_oxide_host::CancellationToken;
use caramel_oxide_host::exec::Interrupted;
use caramel_oxide_host::rest::RestHost;
use caramel_oxide_test_support::http::{HANG_GUARD, Reply, Server, is_untouched, listener, nobody};
use flate2::Compression;
use flate2::write::GzEncoder;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::{join, task, time};

/// How long a test waits before it looks again whether a client has ended a
/// connection.
const BETWEEN_LOOKS: Duration = Duration::from_millis(1);

const VARIABLE: &str = "TOKEN";
/// The value that stands for a credential.
const CREDENTIAL: &str = "not-a-token";

const MAX_BODY: usize = 1000;

const OK: &str = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";

fn host() -> RestHost {
    host_with(&[(VARIABLE, CREDENTIAL)])
}

fn host_with(environment: &[(&str, &str)]) -> RestHost {
    let variable = |&(name, value): &(&str, &str)| (name.into(), OsString::from(value));
    RestHost::new(environment.iter().map(variable))
}

fn get(url: String) -> RestRequest {
    RestRequest {
        method: "GET".to_owned(),
        url,
        headers: Vec::new(),
        body: None,
        credential: Some(VARIABLE.to_owned()),
        network: Network::default(),
        redirects: Redirects::SameHost { requests: 3 },
        timeout: HANG_GUARD,
        max_response_bytes: MAX_BODY,
    }
}

fn with_body(method: &str, url: String) -> RestRequest {
    RestRequest {
        method: method.to_owned(),
        headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
        body: Some(br#"{"a":"\u00e9"}"#.to_vec()),
        ..get(url)
    }
}

async fn perform(host: &RestHost, request: &RestRequest) -> RestEnd {
    let end = host.perform(request, &CancellationToken::new()).await;
    end.expect("nothing interrupts it")
}

/// Starts a server that gives `answers` and returns how a GET to it ends.
async fn answered<const N: usize>(answers: [&[u8]; N]) -> RestEnd {
    let server = Server::start(answers.map(|answer| Reply::Ends(answer.to_vec())));
    perform(&host(), &get(server.url("/x"))).await
}

/// Returns an answer with the length of its body.
fn answer(status: u16, headers: &str, body: &[u8]) -> Vec<u8> {
    let length = body.len();
    let head = format!("HTTP/1.1 {status} X\r\n{headers}Content-Length: {length}\r\n\r\n");
    [head.as_bytes(), body].concat()
}

fn ends(answer: &str) -> Reply {
    Reply::Ends(answer.as_bytes().to_vec())
}

fn holds(answer: &str) -> Reply {
    Reply::Holds(answer.as_bytes().to_vec())
}

/// Returns a redirect to `location`, whose body is no one's.
fn redirect(status: u16, location: &str) -> Reply {
    Reply::Ends(answer(
        status,
        &format!("Location: {location}\r\n"),
        b"moved",
    ))
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("a place in memory");
    encoder.finish().expect("a place in memory")
}

fn whole(end: RestEnd) -> RestAnswer {
    match end {
        RestEnd::Answered(answer) => answer,
        end => panic!("{end:?}"),
    }
}

fn status(end: RestEnd) -> u16 {
    whole(end).status
}

fn no_answer(end: RestEnd) -> String {
    match end {
        RestEnd::NoAnswer { reason } => reason,
        end => panic!("{end:?}"),
    }
}

fn broken(end: RestEnd) -> String {
    match end {
        RestEnd::BrokenAnswer { reason } => reason,
        end => panic!("{end:?}"),
    }
}

/// Waits until a client has ended a connection that `server` holds. The client's
/// side of it goes on meanwhile.
async fn wait_for_the_clients_end(server: &Server) {
    let end = async {
        while !server.has_been_left() {
            time::sleep(BETWEEN_LOOKS).await;
        }
    };
    let end = time::timeout(HANG_GUARD, end).await;
    end.expect("the client ends the connection");
}

/// Returns the first line of each request, without the version.
fn lines(server: &Server) -> Vec<String> {
    let requests = server.requests();
    let lines = requests.iter().map(|request| {
        let line = request.lines().next().expect("a line");
        let line = line.strip_suffix(" HTTP/1.1").expect("the version");
        line.to_owned()
    });
    lines.collect()
}

#[tokio::test]
async fn a_request_is_sent_as_it_is_with_the_hosts_own_headers() {
    let server = Server::start([ends(OK), ends(OK)]);
    let path = "/repos/o%20w/a%2Fb/..%2Fx?per_page=100&q=a+b%27";
    perform(&host(), &get(server.url(path))).await;
    perform(&host(), &with_body("PATCH", server.url("/"))).await;
    let agent = concat!("caramel-oxide/", env!("CARGO_PKG_VERSION"));
    let host = server.address;
    assert_eq!(
        server.requests(),
        [
            format!(
                "GET {path} HTTP/1.1\naccept-encoding: gzip\naccept: */*\n\
                 authorization: Bearer {CREDENTIAL}\nhost: {host}\nuser-agent: {agent}\n\n"
            ),
            format!(
                "PATCH / HTTP/1.1\naccept-encoding: gzip\naccept: */*\n\
                 authorization: Bearer {CREDENTIAL}\ncontent-length: 14\n\
                 content-type: application/json\nhost: {host}\nuser-agent: {agent}\n\n\
                 {{\"a\":\"\\u00e9\"}}"
            ),
        ]
    );
}

#[tokio::test]
async fn an_operation_without_a_credential_sends_none() {
    let server = Server::start([ends(OK)]);
    let request = RestRequest {
        credential: None,
        ..get(server.url("/x"))
    };
    assert_eq!(status(perform(&host(), &request).await), 200);
    let sent = server.requests().concat();
    assert!(!sent.contains("authorization"), "{sent}");
}

#[tokio::test]
async fn nothing_is_sent_without_the_credential_an_operation_wants() {
    let listener = listener();
    let request = get(format!("http://{}/x", listener.local_addr().expect("one")));
    for environment in [&[][..], &[(VARIABLE, "")], &[("token", CREDENTIAL)]] {
        let end = perform(&host_with(environment), &request).await;
        assert_eq!(end, RestEnd::NoCredential, "{environment:?}");
    }
    for credential in ["not-a-token\n", "not\r\nX-A: 1", "not\u{1}"] {
        let end = perform(&host_with(&[(VARIABLE, credential)]), &request).await;
        assert_eq!(
            no_answer(end),
            "the credential has a character that no header can hold"
        );
    }
    assert!(is_untouched(&listener));
}

#[tokio::test]
async fn a_credential_that_comes_back_is_taken_out() {
    let back = format!("{{\"a\":\"Bearer {CREDENTIAL}\",\"b\":\"{CREDENTIAL}{CREDENTIAL}\"}}");
    let want = br#"{"a":"Bearer [redacted]","b":"[redacted][redacted]"}"#;
    let plain = answer(200, &format!("X-A: <{CREDENTIAL}>\r\n"), back.as_bytes());
    let got = whole(answered([&plain]).await);
    assert_eq!(got.body, want);
    let header = got.headers.iter().find(|(name, _)| name == "x-a");
    assert_eq!(header.expect("the header").1, b"<[redacted]>");
    let zipped = answer(200, "Content-Encoding: gzip\r\n", &gzip(back.as_bytes()));
    assert_eq!(whole(answered([&zipped]).await).body, want);

    let server = Server::start([redirect(301, &format!("ftp://h/{CREDENTIAL}"))]);
    let request = RestRequest {
        network: Network {
            schemes: vec!["http".to_owned()],
            ..Network::default()
        },
        ..get(server.url("/x"))
    };
    let denied = RestEnd::Denied {
        url: "ftp://h/[redacted]".to_owned(),
        denied: Denied::Scheme("ftp".to_owned()),
    };
    assert_eq!(perform(&host(), &request).await, denied);

    // The blanks around a credential do not reach a server.
    let padded = host_with(&[(VARIABLE, " not-a-token ")]);
    let server = Server::start([Reply::Ends(plain)]);
    assert_eq!(
        whole(perform(&padded, &get(server.url("/x"))).await).body,
        want
    );
    let blank = host_with(&[(VARIABLE, " ")]);
    let server = Server::start([Reply::Ends(answer(200, "", b"{ }"))]);
    let got = perform(&blank, &get(server.url("/x"))).await;
    assert_eq!(whole(got).body, b"{ }");
}

// A credential can have each character that JSON escapes.
#[tokio::test]
async fn a_credential_that_comes_back_escaped_is_taken_out() {
    let credential = r#"/a+b"c\dé😀"#;
    let host = host_with(&[(VARIABLE, credential)]);
    for (back, want) in [
        (r#"{"a":"<\/a+b\"c\\dé😀>"}"#, r#"{"a":"<[redacted]>"}"#),
        (
            r#"["/a\u002bb\u0022c\u005Cd\u00e9\uD83D\ude00\/a\u002Bb\"c\\d\u00E9😀/"]"#,
            r#"["[redacted][redacted]/"]"#,
        ),
        // An escape before it stays whole, so this is still JSON.
        (r#"["\\/a+b\"c\\dé😀\\"]"#, r#"["\\[redacted]\\"]"#),
        // This is no JSON, and its second half is not the credential.
        (r#"\/a+b"c\dé😀 \/a+b\u"c \"#, r#"\[redacted] \/a+b\u"c \"#),
    ] {
        let server = Server::start([Reply::Ends(answer(200, "", back.as_bytes()))]);
        let got = whole(perform(&host, &get(server.url("/x"))).await);
        assert_eq!(String::from_utf8(got.body).expect("a text"), want, "{back}");
    }
}

#[tokio::test]
async fn a_redirect_on_the_same_host_is_followed() {
    for (method, code, sent) in [
        ("GET", 301, "GET"),
        ("GET", 308, "GET"),
        ("HEAD", 301, "HEAD"),
        ("HEAD", 307, "HEAD"),
        ("PATCH", 301, "GET"),
        ("POST", 302, "GET"),
        ("DELETE", 303, "GET"),
        ("POST", 307, "POST"),
        ("PATCH", 308, "PATCH"),
    ] {
        let server = Server::start([redirect(code, "/y?a=b"), ends(OK)]);
        let request = with_body(method, server.url("/x"));
        assert_eq!(status(perform(&host(), &request).await), 200);
        let requests = server.requests();
        let [first, second] = &requests[..] else {
            panic!("{requests:?}");
        };
        // The request stays what it was, with its credential, or it says nothing
        // of a body.
        let mut want = first.replacen(&format!("{method} /x"), &format!("{sent} /y?a=b"), 1);
        if code < 307 {
            want = without_body(&want);
        }
        assert_eq!(*second, want, "{method} {code}");
        assert!(second.contains(CREDENTIAL));
    }
}

fn without_body(request: &str) -> String {
    let (head, _) = request.split_once("\n\n").expect("a head");
    let lines = head.lines().filter(|line| !line.starts_with("content-"));
    format!("{}\n\n", lines.collect::<Vec<_>>().join("\n"))
}

// What agent-kernel v0.20261203.0 sent for each.
#[tokio::test]
async fn a_location_is_read_as_a_url_beside_the_requests_own() {
    for (location, sent) in [
        ("http://{}/y?a=b#c", "/y?a=b"),
        ("HTTP://{}/y", "/y"),
        ("//{}/y", "/y"),
        ("http://{}", "/"),
        ("http://{}?a=b", "/?a=b"),
        ("y", "/a/y"),
        ("../../y", "/y"),
        ("?c=d", "/a/b?c=d"),
        ("#c", "/a/b?q"),
        ("/a b/\u{e9}", "/a%20b/%C3%A9"),
        ("http://me:secret@{}/y", "/y"),
    ] {
        let server = Server::start_with(|address| {
            let location = location.replace("{}", &address.to_string());
            vec![redirect(302, &location), ends(OK)]
        });
        let end = perform(&host(), &get(server.url("/a/b?q"))).await;
        assert_eq!(status(end), 200, "{location}");
        let requests = server.requests();
        let line = format!("GET {sent} HTTP/1.1\n");
        assert!(requests[1].starts_with(&line), "{location}: {requests:?}");
        let bearer = format!("authorization: Bearer {CREDENTIAL}\n");
        assert_eq!(requests[1].matches("authorization").count(), 1);
        assert!(requests[1].contains(&bearer), "{location}");
    }
}

#[tokio::test]
async fn redirects_end_after_as_many_requests_as_the_declaration_says() {
    let moved = || ["/b", "/c", "/d"].map(|location| redirect(301, location));
    for (redirects, sent) in [
        (Redirects::Never, &["GET /a"][..]),
        (Redirects::SameHost { requests: 1 }, &["GET /a"]),
        (Redirects::SameHost { requests: 2 }, &["GET /a", "GET /b"]),
        (
            Redirects::SameHost { requests: 3 },
            &["GET /a", "GET /b", "GET /c"],
        ),
    ] {
        let server = Server::start(moved());
        let request = RestRequest {
            redirects,
            ..get(server.url("/a"))
        };
        let last = whole(perform(&host(), &request).await);
        assert_eq!((last.status, &last.body[..]), (301, &b"moved"[..]));
        assert_eq!(lines(&server), sent, "{redirects:?}");
    }
}

#[tokio::test]
async fn an_answer_that_leads_nowhere_else_counts() {
    for (code, headers) in [
        (300, "Location: /y\r\n"),
        (304, "Location: /y\r\n"),
        (305, "Location: /y\r\n"),
        (200, "Location: /y\r\n"),
        (301, "Location:\r\n"),
        (301, ""),
    ] {
        let server = Server::start([Reply::Ends(answer(code, headers, b""))]);
        let end = perform(&host(), &get(server.url("/x"))).await;
        assert_eq!(status(end), code, "{code} {headers}");
    }
}

// A permitted place that is another host or another port gets no request, and
// so no credential.
#[tokio::test]
async fn a_redirect_to_another_host_is_not_followed() {
    let elsewhere = listener();
    let port = elsewhere.local_addr().expect("an address").port();
    for (host, other) in [
        ("127.0.0.1", Some(port)),
        ("localhost", Some(port)),
        // Another name of the host that the request went to, with its port.
        ("localhost", None),
    ] {
        for scheme in ["http:", ""] {
            let server = Server::start_with(|address| {
                let port = other.unwrap_or(address.port());
                vec![
                    redirect(307, &format!("{scheme}//{host}:{port}/y")),
                    ends(OK),
                ]
            });
            let end = perform(&self::host(), &get(server.url("/x"))).await;
            assert_eq!(status(end), 307, "{scheme}//{host}:{other:?}");
        }
    }
    assert!(is_untouched(&elsewhere));
}

#[tokio::test]
async fn a_redirect_is_held_to_the_network_policy() {
    let host_denied = |host: &str| Denied::Host(host.to_owned());
    for (location, denied) in [
        ("https://127.0.0.1/y", Denied::Scheme("https".to_owned())),
        ("ftp://127.0.0.1/y", Denied::Scheme("ftp".to_owned())),
        ("mailto:a@b", Denied::Scheme("mailto".to_owned())),
        ("http://elsewhere/y", host_denied("elsewhere")),
        ("//elsewhere/y", host_denied("elsewhere")),
        (
            "http://127.0.0.1.elsewhere/",
            host_denied("127.0.0.1.elsewhere"),
        ),
        ("http://127.0.0.1@elsewhere/", host_denied("elsewhere")),
        ("http://[::1]:1/y", host_denied("::1")),
        ("http://127.0.0.1/y", Denied::Port(80)),
        ("http://127.0.0.1:1/y", Denied::Port(1)),
    ] {
        // Also the last answer, whose redirect is one too many.
        for requests in [1, 3] {
            let server = Server::start([redirect(301, location)]);
            let request = RestRequest {
                network: policy(&server),
                redirects: Redirects::SameHost { requests },
                ..get(server.url("/x"))
            };
            let want = RestEnd::Denied {
                url: location.to_owned(),
                denied: denied.clone(),
            };
            assert_eq!(perform(&host(), &request).await, want);
        }
    }
}

/// Returns the policy that permits a server alone.
fn policy(server: &Server) -> Network {
    Network {
        schemes: vec!["http".to_owned()],
        hosts: vec![server.address.ip().to_string()],
        ports: vec![server.address.port()],
    }
}

#[tokio::test]
async fn a_redirect_to_no_url_ends_the_step() {
    let server = Server::start([redirect(301, "http://[::1/y")]);
    let end = perform(&host(), &get(server.url("/x"))).await;
    assert_eq!(
        no_answer(end),
        r#"a redirect to "http://[::1/y": invalid IPv6 address"#
    );
}

#[tokio::test]
async fn an_answer_is_returned_as_it_was_sent() {
    for (answer, status, body) in [
        (OK, 200, "{}"),
        ("HTTP/1.1 204 X\r\n\r\n", 204, ""),
        (
            "HTTP/1.1 404 X\r\nContent-Length: 4\r\n\r\nnone",
            404,
            "none",
        ),
        ("HTTP/1.1 599\r\nContent-Length: 1\r\n\r\nx", 599, "x"),
        // Its end is the end of the connection.
        ("HTTP/1.1 200 X\r\n\r\nto the end", 200, "to the end"),
        ("HTTP/1.0 200 X\r\n\r\nold", 200, "old"),
        (
            "HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\n\r\n\
             2\r\nab\r\n1\r\nc\r\n0\r\nX-Trailer: 1\r\n\r\n",
            200,
            "abc",
        ),
        (
            "HTTP/1.1 103 X\r\nLink: <a>\r\n\r\nHTTP/1.1 201 X\r\nContent-Length: 1\r\n\r\na",
            201,
            "a",
        ),
    ] {
        let got = whole(answered([answer.as_bytes()]).await);
        let got = (got.status, String::from_utf8(got.body).expect("a text"));
        assert_eq!(got, (status, body.to_owned()), "{answer}");
    }
}

#[tokio::test]
async fn every_header_is_returned_with_its_bytes() {
    let mut many =
        b"HTTP/1.1 200 X\r\nX-Twice: 1\r\nx-twice: 2, 3\r\nX-Bytes: \xe9\xff\r\n".to_vec();
    for number in 0..2000 {
        many.extend(format!("X-{number}: {number}\r\n").bytes());
    }
    many.extend(b"X-Empty:\r\nContent-Length: 0\r\n\r\n");
    let headers = whole(answered([&many]).await).headers;
    assert_eq!(headers.len(), 2005);
    let values = |name: &str| -> Vec<&[u8]> {
        let named = headers.iter().filter(|(known, _)| known == name);
        named.map(|(_, value)| &value[..]).collect()
    };
    assert_eq!(values("x-twice"), [&b"1"[..], b"2, 3"]);
    assert_eq!(values("x-bytes"), [b"\xe9\xff"]);
    assert_eq!(values("x-1999"), [b"1999"]);
    assert_eq!(values("x-empty"), [b""]);
    assert_eq!(values("content-length"), [b"0"]);
}

#[tokio::test]
async fn a_header_about_the_connection_alone_is_left_out() {
    let chunks = "2\r\n{}\r\n0\r\n\r\n";
    for (headers, body, left) in [
        ("Transfer-Encoding: chunked", chunks, &[][..]),
        (
            "Trailer: X-T\r\nTransfer-Encoding: Chunked\r\nETag: a",
            chunks,
            &["etag"],
        ),
        (
            "Trailer: X-T\r\nContent-Length: 2",
            "{}",
            &["content-length", "trailer"],
        ),
        ("Connection: close", "{}", &[]),
        ("Connection: x-a, Close\r\nX-A: 1", "{}", &["x-a"]),
        (
            "Connection: keep-alive\r\nKeep-Alive: timeout=5\r\nContent-Length: 2",
            "{}",
            &["connection", "content-length", "keep-alive"],
        ),
    ] {
        let sent = format!("HTTP/1.1 200 X\r\n{headers}\r\n\r\n{body}");
        let got = whole(answered([sent.as_bytes()]).await);
        assert_eq!(got.body, b"{}", "{headers}");
        let mut names: Vec<&str> = got.headers.iter().map(|(name, _)| &name[..]).collect();
        names.sort_unstable();
        assert_eq!(names, left, "{headers}");
    }
}

#[tokio::test]
async fn a_compressed_answer_is_returned_as_what_was_compressed() {
    let text = br#"{"title":"T"}"#;
    let (first, second) = text.split_at(5);
    let members = [gzip(first), gzip(second)].concat();
    for (encoding, body) in [("gzip", gzip(text)), ("GZip", members)] {
        let headers = format!("Content-Encoding: {encoding}\r\nETag: \"a\"\r\n");
        let got = whole(answered([&answer(200, &headers, &body)]).await);
        assert_eq!(got.body, text, "{encoding}");
        let etag = ("etag".to_owned(), b"\"a\"".to_vec());
        assert_eq!(got.headers, [etag], "{encoding}");
    }
    // A chunk for each byte, so that no part of it comes whole.
    let mut chunks = b"HTTP/1.1 200 X\r\nContent-Encoding: gzip\r\n\
                       Transfer-Encoding: chunked\r\n\r\n"
        .to_vec();
    for byte in gzip(text) {
        chunks.extend([b"1\r\n", &[byte][..], b"\r\n"].concat());
    }
    chunks.extend(b"0\r\n\r\n");
    let got = whole(answered([&chunks]).await);
    assert_eq!(got.body, text);
    assert_eq!(got.headers, []);
}

// The host asks for gzip alone, and an answer without a body has nothing that
// was compressed.
#[tokio::test]
async fn an_answer_that_is_not_compressed_keeps_its_headers() {
    for (encoding, body) in [("deflate", &b"{}"[..]), ("x-gzip", b"{}"), ("gzip", b"")] {
        let headers = format!("Content-Encoding: {encoding}\r\n");
        let got = whole(answered([&answer(200, &headers, body)]).await);
        assert_eq!(got.body, body, "{encoding}");
        let names: Vec<&str> = got.headers.iter().map(|(name, _)| &name[..]).collect();
        assert_eq!(names, ["content-encoding", "content-length"], "{encoding}");
    }
}

#[tokio::test]
async fn an_answer_longer_than_its_limit_is_not_taken() {
    let zipped = |bytes: &[u8]| answer(200, "Content-Encoding: gzip\r\n", &gzip(bytes));
    let (at_the_limit, over) = (vec![b'a'; MAX_BODY], vec![b'a'; MAX_BODY + 1]);
    for at_the_limit in [answer(200, "", &at_the_limit), zipped(&at_the_limit)] {
        let got = whole(answered([&at_the_limit]).await);
        assert_eq!(got.body, vec![b'a'; MAX_BODY]);
    }
    // What counts is the length without the compression, the one of a status
    // that is not mapped too, and an answer that is too long and breaks off is
    // too long.
    let broken = b"HTTP/1.1 200 X\r\nContent-Length: 9999\r\n\r\n".to_vec();
    for over in [
        answer(200, "", &over),
        answer(418, "", &over),
        zipped(&over),
        zipped(&vec![b'a'; 10_000_000]),
        [broken, over].concat(),
    ] {
        assert_eq!(answered([&over]).await, RestEnd::TooLong);
    }
}

#[tokio::test]
async fn without_an_answer_the_step_has_none() {
    let nobody = nobody();
    let refuses = get(format!("http://{}/x", nobody.address));
    let reason = no_answer(perform(&host(), &refuses).await);
    assert!(reason.contains("refused"), "{reason}");
    for bytes in [
        &b""[..],
        b"HTTP/1.1 2",
        b"HTTP/1.1 200 X\r\nX-A: 1\r\n",
        b"hello\r\n\r\n",
    ] {
        let reason = no_answer(answered([bytes]).await);
        assert!(reason.contains("http://127.0.0.1:"), "{reason}");
    }
}

#[tokio::test]
async fn an_answer_that_breaks_off_is_no_answer_to_read() {
    let zipped = gzip(b"a text");
    let cut = &zipped[..zipped.len() - 1];
    let mut wrong = zipped.clone();
    wrong[zipped.len() - 8] ^= 1;
    for answer in [
        &b"HTTP/1.1 200 X\r\nContent-Length: 9\r\n\r\n{"[..],
        b"HTTP/1.1 200 X\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nab\r\n",
        &answer(200, "Content-Encoding: gzip\r\n", cut),
        &answer(200, "Content-Encoding: gzip\r\n", &wrong),
        &answer(200, "Content-Encoding: gzip\r\n", b"{}"),
    ] {
        let reason = broken(answered([answer]).await);
        assert_ne!(reason, "", "{}", String::from_utf8_lossy(answer));
    }
}

const HALF: &str = "HTTP/1.1 200 X\r\nContent-Length: 9\r\n\r\n{";

/// The time limit of an exchange, and how long its server takes for each answer,
/// on a clock that stands.
const LIMIT: Duration = Duration::from_mins(1);
const EACH_ANSWER: Duration = Duration::from_secs(1);

/// More bytes than a connection holds. A server has sent them only when its client
/// has read the first ones.
const MORE_THAN_IS_HELD: usize = 64 << 20;

/// Returns the first half of an answer that is longer than a connection holds.
fn half() -> Vec<u8> {
    let length = 2 * MORE_THAN_IS_HELD;
    let mut half = format!("HTTP/1.1 200 X\r\nContent-Length: {length}\r\n\r\n").into_bytes();
    half.resize(half.len() + MORE_THAN_IS_HELD, b' ');
    half
}

/// Returns how the exchange that `ask` has with a URL ends whose server sends
/// `last`, after a redirect when the exchange `is_redirected`, and then no more.
/// Its time limit is [`LIMIT`].
///
/// The clock stands meanwhile, but for the time that the server takes, and then it
/// is at the limit at once. So nothing here depends on how fast the machine is.
async fn late<T>(is_redirected: bool, last: &[u8], ask: impl AsyncFnOnce(String) -> T) -> T {
    time::pause();
    // While this waits, the clock does not go on by itself.
    let (goes_on, stands) = channel::<()>();
    task::spawn_blocking(move || stands.recv());
    let listener = TcpListener::bind(("127.0.0.1", 0)).await;
    let listener = listener.expect("a free port");
    let moved = answer(301, "Location: /y\r\n", b"");
    let answers = [&moved, last];
    let server = async {
        let mut held = None;
        for answer in &answers[usize::from(!is_redirected)..] {
            let (mut stream, _) = listener.accept().await.expect("a connection");
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(stream.read_u8().await.expect("a request"));
            }
            time::advance(EACH_ANSWER).await;
            stream.write_all(answer).await.expect("a client");
            held = Some(stream);
        }
        drop(goes_on);
        held.expect("a connection")
    };
    let url = format!("http://{}/x", listener.local_addr().expect("one"));
    let client = async {
        let start = time::Instant::now();
        let end = ask(url).await;
        let took = start.elapsed();
        time::resume();
        // It is the one limit of all requests.
        assert!(LIMIT <= took && took < LIMIT + EACH_ANSWER, "{took:?}");
        end
    };
    let (end, mut held) = join!(client, server);
    let left = time::timeout(HANG_GUARD, held.read(&mut [0])).await;
    // The client may end the connection with a reset.
    let _ = left.expect("the client ends the connection");
    end
}

/// Returns how such an exchange of a REST request ends.
async fn late_rest(is_redirected: bool, last: &[u8]) -> RestEnd {
    let ask = async |url| {
        let request = RestRequest {
            timeout: LIMIT,
            max_response_bytes: usize::MAX,
            ..get(url)
        };
        perform(&host(), &request).await
    };
    late(is_redirected, last, ask).await
}

#[tokio::test]
async fn the_time_limit_ends_an_exchange_without_an_answer() {
    for is_redirected in [false, true] {
        for begun in ["", "HTTP/1.1 200 X\r\n"] {
            let end = late_rest(is_redirected, begun.as_bytes()).await;
            assert_eq!(no_answer(end), "no answer within 60s");
        }
    }
}

#[tokio::test]
async fn the_time_limit_ends_an_answer_that_does_not() {
    let half = half();
    for is_redirected in [false, true] {
        let end = late_rest(is_redirected, &half).await;
        assert_eq!(broken(end), "no end of the answer within 60s");
    }
}

#[tokio::test]
async fn an_interrupt_ends_the_exchange_and_its_connection() {
    for held in ["", HALF] {
        let server = Server::start([holds(held)]);
        let interrupt = CancellationToken::new();
        let cancel = interrupt.clone();
        let request = get(server.url("/x"));
        let waits = thread::spawn(move || {
            server.wait_for_request();
            cancel.cancel();
            server
        });
        let end = host().perform(&request, &interrupt).await;
        assert_eq!(end, Err(Interrupted), "{held}");
        let server = waits.join().expect("a server");
        wait_for_the_clients_end(&server).await;
    }
}

#[tokio::test]
async fn after_an_interrupt_nothing_is_sent() {
    let listener = listener();
    let interrupt = CancellationToken::new();
    interrupt.cancel();
    let request = get(format!("http://{}/x", listener.local_addr().expect("one")));
    let end = host().perform(&request, &interrupt).await;
    assert_eq!(end, Err(Interrupted));
    assert!(is_untouched(&listener));
}

/// The type of a TLS record that opens a connection.
const HANDSHAKE: u8 = 22;

#[tokio::test]
async fn https_says_nothing_before_its_handshake() {
    let listener = listener();
    let url = format!("https://{}/x", listener.local_addr().expect("one"));
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection");
        let mut first = [0; 1];
        stream.read_exact(&mut first).expect("a byte");
        // No server of TLS answers so.
        stream.write_all(OK.as_bytes()).expect("a client");
        let mut rest = Vec::new();
        // The client may end the connection with a reset.
        let _ = stream.read_to_end(&mut rest);
        (first, rest)
    });
    let reason = no_answer(perform(&host(), &get(url)).await);
    assert_ne!(reason, "");
    let (first, rest) = server.join().expect("a server");
    assert_eq!(first, [HANDSHAKE]);
    let sent = String::from_utf8_lossy(&rest);
    assert!(!sent.contains(CREDENTIAL), "{sent}");
}

/// A name that no system knows (RFC 6761).
const NOWHERE: &str = "http://nowhere.invalid:8204/x";

/// Returns a host whose environment has the credential and these variables.
fn host_behind(variables: &[(&str, &str)]) -> RestHost {
    host_with(&[&[(VARIABLE, CREDENTIAL)], variables].concat())
}

// agent-kernel v0.20261203.0 took each of these.
#[tokio::test]
async fn a_request_goes_through_the_proxy_the_environment_names() {
    for (name, scheme) in [
        ("HTTP_PROXY", "http://"),
        ("http_proxy", "http://"),
        ("HTTP_PROXY", ""),
    ] {
        let server = Server::start([ends(OK)]);
        let proxy = format!("{scheme}{}", server.address);
        let host = host_behind(&[(name, &proxy), ("NO_PROXY", "elsewhere, .b.invalid")]);
        assert_eq!(status(perform(&host, &get(NOWHERE.to_owned())).await), 200);
        assert_eq!(lines(&server), [format!("GET {NOWHERE}")], "{name}");
    }
    let server = Server::start([ends("HTTP/1.1 403 X\r\n\r\n")]);
    let proxy = server.url("");
    let host = host_behind(&[("HTTPS_PROXY", &proxy)]);
    let url = NOWHERE.replace("http:", "https:");
    no_answer(perform(&host, &get(url)).await);
    let sent = server.requests().concat();
    assert!(sent.starts_with("CONNECT nowhere.invalid:8204 HTTP/1.1\n"));
    assert!(!sent.contains(CREDENTIAL), "{sent}");
}

#[tokio::test]
async fn a_request_goes_past_the_proxy_to_what_it_is_not_for() {
    let listener = listener();
    let proxy = format!("http://{}", listener.local_addr().expect("one"));
    for variables in [
        &[
            ("HTTP_PROXY", &proxy[..]),
            ("NO_PROXY", "a, nowhere.invalid"),
        ][..],
        &[("HTTP_PROXY", &proxy), ("no_proxy", ".invalid")],
        &[("HTTP_PROXY", &proxy), ("NO_PROXY", "a,*")],
        &[("HTTPS_PROXY", &proxy)],
        &[("ALL_PROXY", &proxy)],
        &[],
    ] {
        let end = perform(&host_behind(variables), &get(NOWHERE.to_owned())).await;
        let reason = no_answer(end);
        assert!(
            reason.contains("nowhere.invalid"),
            "{variables:?}: {reason}"
        );
    }
    // This host is reached without one.
    let host = host_behind(&[("HTTP_PROXY", &proxy)]);
    let server = Server::start([ends(OK), ends(OK)]);
    for url in [
        server.url("/x"),
        server.url("/x").replace("127.0.0.1", "localhost"),
    ] {
        assert_eq!(status(perform(&host, &get(url)).await), 200);
    }
    assert!(is_untouched(&listener));
}

#[tokio::test]
async fn nothing_is_sent_when_the_proxy_is_none() {
    let listener = listener();
    let address = listener.local_addr().expect("one");
    for proxy in [
        format!("socks5://me:secret@{address}"),
        "http://me:secret@[::1".to_owned(),
    ] {
        let host = host_behind(&[("HTTP_PROXY", &proxy)]);
        let end = perform(&host, &get(format!("http://{address}/x"))).await;
        assert_eq!(no_answer(end), "HTTP_PROXY is no URL of an HTTP proxy");
    }
    assert!(is_untouched(&listener));
}

#[test]
fn a_host_shows_nothing_of_its_environment() {
    let shown = format!("{:?}", host());
    assert_eq!(shown, "RestHost { .. }");
}
