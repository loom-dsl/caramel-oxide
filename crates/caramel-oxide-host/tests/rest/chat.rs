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

//! Requests to a model's provider: what is sent, where a redirect leads, and each
//! way an answer fails (srd024-the-tool-kinds R7.5 to R7.7).

use caramel_oxide::engine::chat::{ChatEnd, ChatRequest};
use caramel_oxide_host::CancellationToken;
use caramel_oxide_host::exec::Interrupted;
use caramel_oxide_host::rest::RestHost;
use caramel_oxide_test_support::http::{Reply, Server, is_untouched, listener, nobody};

use super::{
    HALF, HANG_GUARD, LIMIT, MAX_BODY, NOWHERE, OK, answer, ends, gzip, half, holds, host,
    host_behind, late, lines, redirect, wait_for_the_clients_end,
};

const BODY: &str = r#"{"messages":[]}"#;

fn ask(url: String) -> ChatRequest {
    ChatRequest {
        url,
        body: BODY.as_bytes().to_vec(),
        timeout: HANG_GUARD,
        max_response_bytes: MAX_BODY,
    }
}

async fn asked(host: &RestHost, request: &ChatRequest) -> ChatEnd {
    let end = host.ask(request, &CancellationToken::new()).await;
    end.expect("nothing interrupts it")
}

/// How a request to `url` ends.
async fn end(url: String) -> ChatEnd {
    asked(&host(), &ask(url)).await
}

fn answered(status: u16, body: &[u8]) -> ChatEnd {
    let body = body.to_vec();
    ChatEnd::Answered { status, body }
}

/// Returns the URL that got no answer, and why.
fn none(end: ChatEnd) -> (String, String) {
    match end {
        ChatEnd::NoAnswer { url, reason } => (url, reason),
        end => panic!("{end:?}"),
    }
}

#[tokio::test]
async fn a_model_is_asked_with_one_post() {
    let server = Server::start([ends(OK)]);
    assert_eq!(end(server.url("/api/chat")).await, answered(200, b"{}"));
    let agent = concat!("caramel-oxide/", env!("CARGO_PKG_VERSION"));
    let host = server.address;
    let length = BODY.len();
    // Nothing of the environment goes with it.
    assert_eq!(
        server.requests(),
        [format!(
            "POST /api/chat HTTP/1.1\naccept-encoding: gzip\naccept: */*\n\
             content-length: {length}\ncontent-type: application/json\nhost: {host}\n\
             user-agent: {agent}\n\n{BODY}"
        )]
    );
}

#[tokio::test]
async fn an_answer_counts_with_any_status() {
    for (status, headers, sent, body) in [
        (503, "", &b" down\n"[..], &b" down\n"[..]),
        (404, "", b"", b""),
        // These are no redirects, or lead nowhere.
        (300, "Location: /y\r\n", b"many", b"many"),
        (304, "Location: /y\r\n", b"", b""),
        (302, "", b"gone", b"gone"),
        (
            200,
            "Content-Encoding: gzip\r\n",
            &gzip(b"{\xff}"),
            b"{\xff}",
        ),
    ] {
        let server = Server::start([Reply::Ends(answer(status, headers, sent))]);
        assert_eq!(end(server.url("/x")).await, answered(status, body));
        assert_eq!(lines(&server), ["POST /x"]);
    }
    let longest = [b' '; MAX_BODY];
    let server = Server::start([Reply::Ends(answer(200, "", &longest))]);
    assert_eq!(end(server.url("/x")).await, answered(200, &longest));
}

#[tokio::test]
async fn an_answer_that_cannot_be_read_whole_does_not_count() {
    let zipped = "Content-Encoding: gzip\r\n";
    let too_long = [b' '; MAX_BODY + 1];
    for reply in [
        ends(HALF),
        holds(&format!(
            "HTTP/1.1 200 X\r\n\r\n{}",
            " ".repeat(MAX_BODY + 1)
        )),
        Reply::Ends(answer(500, "", &too_long)),
        Reply::Ends(answer(200, zipped, &gzip(&too_long))),
        Reply::Ends(answer(200, zipped, b"none")),
    ] {
        let server = Server::start([reply]);
        assert_eq!(end(server.url("/x")).await, ChatEnd::Unread);
    }
}

#[tokio::test]
async fn without_an_answer_the_reason_and_the_url_are_the_hosts() {
    let nobody = nobody();
    let closed = format!("http://{}/x", nobody.address);
    let (url, reason) = none(end(closed.clone()).await);
    assert_eq!(url, closed);
    // The URL is told once.
    assert!(!reason.is_empty() && !reason.contains("http"), "{reason}");

    let server = Server::start([ends("what?\r\n\r\n")]);
    let (url, _) = none(end(server.url("/x")).await);
    assert_eq!(url, server.url("/x"));

    let (url, _) = none(end("nowhere".to_owned()).await);
    assert_eq!(url, "nowhere");
}

#[tokio::test]
async fn a_redirect_is_followed_to_any_host() {
    for (status, line) in [
        (301, "GET /y?a=b"),
        (302, "GET /y?a=b"),
        (303, "GET /y?a=b"),
        (307, "POST /y?a=b"),
        (308, "POST /y?a=b"),
    ] {
        let other = Server::start([ends(OK)]);
        let server = Server::start([redirect(status, &other.url("/y?a=b"))]);
        assert_eq!(end(server.url("/x")).await, answered(200, b"{}"));
        let sent = other.requests().concat();
        assert!(sent.starts_with(line), "{status}: {sent}");
        // The method and the body stay together.
        assert_eq!(sent.ends_with(BODY), line.starts_with("POST"), "{sent}");
    }
}

#[tokio::test]
async fn the_tenth_redirect_is_not_followed() {
    let server = Server::start(
        (1..10)
            .map(|n| redirect(307, &format!("/{n}")))
            .chain([ends(OK)]),
    );
    assert_eq!(end(server.url("/0")).await, answered(200, b"{}"));
    assert_eq!(lines(&server).len(), 10);

    let server = Server::start((1..=10).map(|n| redirect(307, &format!("/{n}"))));
    let (url, reason) = none(end(server.url("/0")).await);
    assert_eq!((&*url, &*reason), ("/10", "stopped after 10 redirects"));
    assert_eq!(lines(&server).len(), 10);
}

#[tokio::test]
async fn a_failure_after_a_redirect_names_where_it_led() {
    let nobody = nobody();
    let address = nobody.address;
    let server = Server::start([redirect(307, &format!("http://me:secret@{address}/y"))]);
    let (url, _) = none(end(server.url("/x")).await);
    // A server names no credential, so the one of its Location is left out.
    assert_eq!(url, format!("http://{address}/y"));
}

#[tokio::test]
async fn a_password_in_the_url_is_sent_to_its_host_and_not_shown() {
    let named = |url: String| url.replace("http://", "http://me:secret@");
    // What `me:secret` is as a credential.
    let credential = "authorization: Basic bWU6c2VjcmV0\n";
    let other = Server::start([ends(OK)]);
    let server = Server::start([redirect(307, "/y"), redirect(307, &other.url("/z"))]);
    let request = ask(named(server.url("/x")));
    assert_eq!(asked(&host(), &request).await, answered(200, b"{}"));
    for sent in server.requests() {
        assert!(sent.contains(credential), "{sent}");
    }
    let sent = other.requests().concat();
    assert!(!sent.contains("authorization"), "{sent}");

    let nobody = nobody();
    let address = nobody.address;
    let (url, reason) = none(end(named(format!("http://{address}/x"))).await);
    assert_eq!(url, format!("http://me:***@{address}/x"));
    assert!(!reason.contains("secret"), "{reason}");
}

#[tokio::test]
async fn a_model_behind_a_proxy_is_asked_through_it() {
    let server = Server::start([ends(OK)]);
    let host = host_behind(&[("HTTP_PROXY", &server.url(""))]);
    let end = asked(&host, &ask(NOWHERE.to_owned())).await;
    assert_eq!(end, answered(200, b"{}"));
    assert_eq!(lines(&server), [format!("POST {NOWHERE}")]);

    let host = host_behind(&[("HTTP_PROXY", "socks5://me:secret@h")]);
    let (url, reason) = none(asked(&host, &ask(NOWHERE.to_owned())).await);
    assert_eq!(url, NOWHERE);
    assert_eq!(reason, "HTTP_PROXY is no URL of an HTTP proxy");
}

#[tokio::test]
async fn the_time_limit_is_that_of_the_whole_exchange() {
    let ask = async |url| {
        let request = ChatRequest {
            timeout: LIMIT,
            max_response_bytes: usize::MAX,
            ..ask(url)
        };
        asked(&host(), &request).await
    };
    for (is_redirected, path) in [(false, "/x"), (true, "/y")] {
        let (url, reason) = none(late(is_redirected, b"", ask).await);
        assert!(url.ends_with(path), "{url}");
        assert_eq!(reason, "no answer within 60s");
        let end = late(is_redirected, &half(), ask).await;
        assert_eq!(end, ChatEnd::Unread);
    }
}

#[tokio::test]
async fn an_interrupt_ends_the_question_and_its_connection() {
    for held in ["", HALF] {
        let server = Server::start([holds(held)]);
        let interrupt = CancellationToken::new();
        let cancel = interrupt.clone();
        let request = ask(server.url("/x"));
        let waits = std::thread::spawn(move || {
            server.wait_for_request();
            cancel.cancel();
            server
        });
        let end = host().ask(&request, &interrupt).await;
        assert_eq!(end, Err(Interrupted), "{held}");
        let server = waits.join().expect("a server");
        wait_for_the_clients_end(&server).await;
    }
    let listener = listener();
    let interrupt = CancellationToken::new();
    interrupt.cancel();
    let request = ask(format!("http://{}/x", listener.local_addr().expect("one")));
    let end = host().ask(&request, &interrupt).await;
    assert_eq!(end, Err(Interrupted));
    assert!(is_untouched(&listener));
}
