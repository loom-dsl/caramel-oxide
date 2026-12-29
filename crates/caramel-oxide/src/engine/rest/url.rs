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

//! The URL of a request: the host it goes to, and how a value is written in its
//! path and its query (srd024-the-tool-kinds R5.2).

use std::fmt::Write as _;

/// What a path keeps beside letters and digits.
const PATH_KEPT: &[u8] = b"-_.~$&+:=@";
/// What a query keeps beside letters and digits.
const QUERY_KEPT: &[u8] = b"-_.~";
/// What a declared path may hold beside letters and digits (RFC 3986, section
/// 3.3), with the `%` that begins an escape.
const PATH_DECLARED: &[u8] = b"-._~!$&'()*+,;=:@%/";
/// The segments that stand for a place in a path and not for a name.
const DOTS: [&str; 2] = [".", ".."];
const SCHEMES: [&str; 2] = ["http", "https"];

/// The scheme, the host, and the port of a `base_url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Base {
    pub(super) scheme: String,
    /// The host, an IPv6 address without its brackets.
    pub(super) host: String,
    /// The port, when the URL names one.
    pub(super) port: Option<u16>,
    /// All three as they are written, with no slash at the end.
    pub(super) origin: String,
}

impl Base {
    /// Reads a `base_url`, or returns `None` when it is more or less than the
    /// URL of a host. An operation's path begins at the host's root, so a path
    /// here would be lost.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let origin = text.strip_suffix('/').unwrap_or(text);
        let (scheme, authority) = origin.split_once("://")?;
        if !SCHEMES.contains(&scheme) {
            return None;
        }
        let (host, port) = if let Some(address) = authority.strip_prefix('[') {
            let (address, port) = address.split_once(']')?;
            let is_address = |b: u8| b.is_ascii_hexdigit() || matches!(b, b':' | b'.');
            (address.bytes().all(is_address).then_some(address)?, port)
        } else {
            let end = authority.find(':').unwrap_or(authority.len());
            let (host, port) = authority.split_at(end);
            let is_name = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_');
            (host.bytes().all(is_name).then_some(host)?, port)
        };
        let port = match port {
            "" => None,
            port => Some(port.strip_prefix(':')?.parse().ok()?),
        };
        (!host.is_empty()).then(|| Self {
            scheme: scheme.to_owned(),
            host: host.to_owned(),
            port,
            origin: origin.to_owned(),
        })
    }

    /// Writes the scheme, the host, and the port, also when the URL names none, as a
    /// step's output has them (srd024-the-tool-kinds R5.9).
    pub(super) fn authority(&self) -> String {
        let Self { scheme, host, .. } = self;
        let host = host.to_ascii_lowercase();
        let port = self.port.unwrap_or_else(|| port_of(scheme));
        if host.contains(':') {
            format!("{scheme}://[{host}]:{port}")
        } else {
            format!("{scheme}://{host}:{port}")
        }
    }
}

/// The port that a URL of the scheme means when it names none.
pub(super) fn port_of(scheme: &str) -> u16 {
    if scheme == "https" { 443 } else { 80 }
}

/// Says whether a path can stand in a URL as it is written. A library for URLs
/// resolves `%2e%2e` as it does `..`, and agent-kernel v0.20261203.0 sends it.
pub(super) fn is_path(path: &str) -> bool {
    let mut bytes = path.bytes();
    let escapes_dots = |segment: &str| {
        let plain = segment.replace("%2e", ".").replace("%2E", ".");
        plain != segment && is_dots(&plain)
    };
    path.starts_with('/')
        && !path.starts_with("//")
        && bytes.all(|b| b.is_ascii_alphanumeric() || PATH_DECLARED.contains(&b))
        && !path.split('/').any(escapes_dots)
}

/// Writes a value as one segment of a path, so a slash in it is no separator.
pub(super) fn segment(value: &str) -> String {
    escaped(value, PATH_KEPT)
}

/// Writes a name or a value of a query.
pub(super) fn query(value: &str) -> String {
    escaped(value, QUERY_KEPT).replace("%20", "+")
}

/// Says whether a value is `.` or `..`, which would lead a request to another
/// resource than the declared one: the label `..` of a repository would lead to
/// the repository itself. A slash in a value is written as `%2F`, so no value is
/// more than one segment.
pub(super) fn is_dots(value: &str) -> bool {
    DOTS.contains(&value)
}

/// Resolves the segments `.` and `..` of a declared path, as RFC 3986, section
/// 5.2.4, does.
pub(super) fn without_dots(path: &str) -> String {
    let mut kept = Vec::new();
    let mut segments = path.split('/').skip(1).peekable();
    while let Some(segment) = segments.next() {
        match segment {
            "." => {}
            ".." => {
                kept.pop();
            }
            segment => {
                kept.push(segment);
                continue;
            }
        }
        if segments.peek().is_none() {
            kept.push("");
        }
    }
    format!("/{}", kept.join("/"))
}

fn escaped(value: &str, kept: &[u8]) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || kept.contains(&byte) {
            out.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Base, is_dots, is_path, query, segment, without_dots};

    #[test]
    fn a_base_is_the_url_of_a_host_and_no_more() {
        let read = |text| {
            let base = Base::parse(text)?;
            Some((base.scheme, base.host, base.port, base.origin))
        };
        let base = |scheme: &str, host: &str, port, origin: &str| {
            Some((scheme.to_owned(), host.to_owned(), port, origin.to_owned()))
        };
        assert_eq!(
            read("https://api.github.com"),
            base("https", "api.github.com", None, "https://api.github.com")
        );
        assert_eq!(
            read("http://127.0.0.1:80/"),
            base("http", "127.0.0.1", Some(80), "http://127.0.0.1:80")
        );
        assert_eq!(
            read("http://[::1]:8080"),
            base("http", "::1", Some(8080), "http://[::1]:8080")
        );
        for text in [
            "",
            "api.github.com",
            "https://",
            "ftp://a",
            "https://a/v3",
            "https://a?q",
            "https://me:secret@a",
            "https://a:",
            "https://a:65536",
            "https://[::1",
            "https://[a b]",
            "https://é",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn an_authority_has_the_port_that_the_url_means() {
        for (text, authority) in [
            ("https://api.github.com", "https://api.github.com:443"),
            ("http://api.example.test/", "http://api.example.test:80"),
            ("http://API.Example.test:80", "http://api.example.test:80"),
            (
                "http://api.example.test:8080",
                "http://api.example.test:8080",
            ),
            ("http://[::1]", "http://[::1]:80"),
        ] {
            let base = Base::parse(text).expect("the URL of a host");
            assert_eq!(base.authority(), authority, "{text}");
        }
    }

    #[test]
    fn a_declared_path_begins_at_the_root_and_is_written_as_a_url_is() {
        for path in [
            "/",
            "/user",
            "/repos/x%20y/a:b",
            "/a/../b",
            "/a%2e%2e/%2e%2e%2E",
        ] {
            assert!(is_path(path), "{path}");
        }
        for path in [
            "",
            "user",
            "//host/x",
            "/a b",
            "/a?b=1",
            "/a#b",
            "/é",
            "/{a}",
            "/a/%2e/b",
            "/%2E.",
            "/a/.%2e/b",
            "/a/%2e%2E",
        ] {
            assert!(!is_path(path), "{path}");
        }
    }

    // What agent-kernel v0.20261203.0 sent for each printable ASCII character,
    // and for characters beyond it.
    #[test]
    fn a_value_is_escaped_as_agent_kernel_escapes_it() {
        let ascii: String = (' '..='~').collect();
        assert_eq!(
            segment(&ascii),
            "%20%21%22%23$%25&%27%28%29%2A+%2C-.%2F0123456789:%3B%3C=%3E%3F@\
             ABCDEFGHIJKLMNOPQRSTUVWXYZ%5B%5C%5D%5E_%60abcdefghijklmnopqrstuvwxyz%7B%7C%7D~"
        );
        assert_eq!(segment("\u{1}\t\n\u{7f}"), "%01%09%0A%7F");
        assert_eq!(segment("é漢😀"), "%C3%A9%E6%BC%A2%F0%9F%98%80");
        assert_eq!(
            query("x y/é&=+~*'()!;:@$,\"<>#[]"),
            "x+y%2F%C3%A9%26%3D%2B~%2A%27%28%29%21%3B%3A%40%24%2C%22%3C%3E%23%5B%5D"
        );
    }

    #[test]
    fn one_dot_and_two_are_steps_through_a_path_and_no_names() {
        assert!(is_dots(".") && is_dots(".."));
        for value in ["", "...", "..a", " ..", "../x", "a/..", "%2e%2e"] {
            assert!(!is_dots(value), "{value}");
        }
    }

    #[test]
    fn dots_are_resolved_as_agent_kernel_resolves_them() {
        for (path, sent) in [
            ("/a/r/..", "/a/"),
            ("/a/r/../", "/a/"),
            ("/a/../c", "/c"),
            ("/a/r/.", "/a/r/"),
            ("/a/./c", "/a/c"),
            ("/a/./b/../c", "/a/c"),
            ("/..", "/"),
            ("/../../c", "/c"),
            ("/a/.../c", "/a/.../c"),
            ("/a//b", "/a//b"),
            ("/x/", "/x/"),
            ("/", "/"),
        ] {
            assert_eq!(without_dots(path), sent, "{path}");
        }
    }
}
