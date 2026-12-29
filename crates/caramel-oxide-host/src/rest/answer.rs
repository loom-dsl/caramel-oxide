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

//! What a server answers: the status, the headers, and the body up to its limit,
//! decompressed (srd024-the-tool-kinds R5.11).

use std::io::{self, Write};
use std::time::Duration;

use caramel_oxide::engine::rest::{RestAnswer, RestEnd};
use flate2::write::MultiGzDecoder;
use reqwest::Response;
use reqwest::header::{
    CONNECTION, CONTENT_ENCODING, CONTENT_LENGTH, HeaderMap, HeaderName, TRAILER, TRANSFER_ENCODING,
};
use thiserror::Error;

use crate::bounds::{Bounds, Stopped};

use super::{Unanswered, reason};

/// The one compression that is asked for, and undone.
pub(super) const GZIP: &str = "gzip";

/// Reads the rest of an answer whose headers have come: at most `limit` bytes of
/// a body, which `bounds` gives the rest of `timeout`.
pub(super) async fn read(
    mut answer: Response,
    limit: usize,
    timeout: Duration,
    bounds: &Bounds<'_>,
) -> Result<RestAnswer, Unanswered> {
    let mut chunk = next(&mut answer, timeout, bounds).await?;
    // An answer without a body says what it would have been, and stays so.
    let compressed = chunk.is_some() && is_compressed(answer.headers());
    let mut body = Body::new(compressed, limit);
    while let Some(bytes) = chunk {
        body.take(&bytes).map_err(|error| ended(&error))?;
        chunk = next(&mut answer, timeout, bounds).await?;
    }
    let mut left_out = of_the_connection(answer.headers());
    if compressed {
        left_out.extend([CONTENT_ENCODING, CONTENT_LENGTH]);
    }
    let headers = answer.headers().iter();
    let headers = headers.filter(|(name, _)| !left_out.contains(name));
    Ok(RestAnswer {
        status: answer.status().as_u16(),
        headers: headers
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_owned()))
            .collect(),
        body: body.whole().map_err(|error| ended(&error))?,
    })
}

/// Waits for the next bytes of a body, or returns `None` at its end.
async fn next(
    answer: &mut Response,
    timeout: Duration,
    bounds: &Bounds<'_>,
) -> Result<Option<impl AsRef<[u8]> + use<>>, Unanswered> {
    let reason = match bounds.within(answer.chunk()).await {
        Ok(Ok(chunk)) => return Ok(chunk),
        Ok(Err(error)) => reason(&error),
        Err(Stopped::AtLimit) => format!("no end of the answer within {timeout:?}"),
        Err(Stopped::Interrupted) => return Err(Unanswered::Interrupted),
    };
    Err(RestEnd::BrokenAnswer { reason }.into())
}

fn is_compressed(headers: &HeaderMap) -> bool {
    let encoding = headers.get(CONTENT_ENCODING);
    encoding.is_some_and(|encoding| encoding.as_bytes().eq_ignore_ascii_case(GZIP.as_bytes()))
}

/// Returns the headers that say how an answer came over its connection and
/// nothing about the answer. agent-kernel v0.20261203.0 leaves out these, and
/// `Connection` with another value, such as `keep-alive`, stays.
fn of_the_connection(headers: &HeaderMap) -> Vec<HeaderName> {
    let mut names = Vec::new();
    if headers.contains_key(TRANSFER_ENCODING) {
        names.extend([TRANSFER_ENCODING, TRAILER]);
    }
    let values = headers.get_all(CONNECTION).into_iter();
    let mut options = values.flat_map(|value| value.as_bytes().split(|&byte| byte == b','));
    if options.any(|option| option.trim_ascii().eq_ignore_ascii_case(b"close")) {
        names.push(CONNECTION);
    }
    names
}

/// Returns the end of a step whose answer has a body that cannot be taken.
fn ended(error: &io::Error) -> RestEnd {
    match error.get_ref() {
        Some(cause) if cause.is::<TooLong>() => RestEnd::TooLong,
        _ => RestEnd::BrokenAnswer {
            reason: reason(error),
        },
    }
}

/// A body has more bytes than it may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the body is too long")]
struct TooLong;

/// The bytes of a body, as far as they have come.
enum Body {
    Plain(Limited),
    Gzip(Box<MultiGzDecoder<Limited>>),
}

impl Body {
    /// Creates an empty one, which may have `limit` bytes when nothing is
    /// compressed in it any more.
    fn new(compressed: bool, limit: usize) -> Self {
        let bytes = Limited {
            bytes: Vec::new(),
            limit,
        };
        if compressed {
            Self::Gzip(Box::new(MultiGzDecoder::new(bytes)))
        } else {
            Self::Plain(bytes)
        }
    }

    fn take(&mut self, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        match self {
            Self::Plain(body) => body.write_all(bytes.as_ref()),
            Self::Gzip(body) => body.write_all(bytes.as_ref()),
        }
    }

    /// Returns it at its end.
    fn whole(self) -> io::Result<Vec<u8>> {
        match self {
            Self::Plain(body) => Ok(body.bytes),
            Self::Gzip(body) => Ok(body.finish()?.bytes),
        }
    }
}

/// Bytes that take no more than `limit`.
struct Limited {
    bytes: Vec<u8>,
    limit: usize,
}

impl Write for Limited {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.limit - self.bytes.len() {
            return Err(io::Error::other(TooLong));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
