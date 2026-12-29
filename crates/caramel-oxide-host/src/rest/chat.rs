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

//! Asks a model: one request to the provider that the profile names, and its
//! whole answer (srd024-the-tool-kinds R7.5 to R7.7).
//!
//! No network policy holds it, so a redirect may lead to any host. An answer
//! counts only whole, whatever its status.

use caramel_oxide::engine::chat::{ChatEnd, ChatRequest};
use caramel_oxide::engine::rest::RestAnswer;
use reqwest::Response;
use tokio_util::sync::CancellationToken;

use crate::bounds::{Bounds, Stopped};
use crate::exec::Interrupted;

use super::message::{Message, Redirect};
use super::{RestHost, Unanswered, answer, reason};

/// The most requests of one exchange.
const MAX_REQUESTS: u32 = 10;

/// What stands in place of a password.
const HIDDEN: &str = "***";

/// Why no answer counts.
enum Stop {
    End(ChatEnd),
    Interrupted,
}

impl RestHost {
    /// Sends `request` once, follows its redirects, and waits for the whole
    /// answer, for as long as the request's `timeout`.
    ///
    /// # Errors
    ///
    /// Returns [`Interrupted`] when `interrupt` is cancelled before the end. The
    /// connection is closed then.
    ///
    /// # Panics
    ///
    /// Panics outside a tokio runtime that has its I/O and its time enabled.
    pub async fn ask(
        &self,
        request: &ChatRequest,
        interrupt: &CancellationToken,
    ) -> Result<ChatEnd, Interrupted> {
        let bounds = Bounds::new(request.timeout, interrupt);
        let stop = match self.answer(request, &bounds).await {
            Ok(answer) => read(answer, request, &bounds).await,
            Err(stop) => Err(stop),
        };
        match stop {
            Ok(end) | Err(Stop::End(end)) => Ok(end),
            Err(Stop::Interrupted) => Err(Interrupted),
        }
    }

    /// Sends the request, and another one for each redirect, and returns the
    /// answer that is none.
    async fn answer(&self, request: &ChatRequest, bounds: &Bounds<'_>) -> Result<Response, Stop> {
        let mut url = shown(&request.url);
        let client = self.client().map_err(|reason| none(&url, reason))?;
        let message = Message::post(client, &request.url, &request.body);
        let mut message = message.map_err(|error| none(&url, reason(&error.without_url())))?;
        let mut sent = 0;
        loop {
            let answer = match bounds.within(client.execute(message.to_send())).await {
                Ok(Ok(answer)) => answer,
                Ok(Err(error)) => return Err(none(&url, reason(&error.without_url()))),
                Err(Stopped::Interrupted) => return Err(Stop::Interrupted),
                Err(Stopped::AtLimit) => {
                    let reason = format!("no answer within {:?}", request.timeout);
                    return Err(none(&url, reason));
                }
            };
            sent += 1;
            let redirect = message.redirect(&answer);
            let Some(redirect) = redirect.map_err(|reason| none(&url, reason))? else {
                return Ok(answer);
            };
            if sent == MAX_REQUESTS {
                let Redirect { written, .. } = redirect;
                return Err(none(
                    &shown(&written),
                    format!("stopped after {sent} redirects"),
                ));
            }
            message = message.follows(redirect);
            url = shown(message.url().as_str());
        }
    }
}

/// Reads an answer whose headers have come.
async fn read(
    answer: Response,
    request: &ChatRequest,
    bounds: &Bounds<'_>,
) -> Result<ChatEnd, Stop> {
    let limit = request.max_response_bytes;
    match answer::read(answer, limit, request.timeout, bounds).await {
        Ok(RestAnswer { status, body, .. }) => Ok(ChatEnd::Answered { status, body }),
        Err(Unanswered::Interrupted) => Err(Stop::Interrupted),
        // It broke off, it is too long, or it cannot be decompressed.
        Err(Unanswered::End(_)) => Ok(ChatEnd::Unread),
    }
}

fn none(url: &str, reason: impl Into<String>) -> Stop {
    Stop::End(ChatEnd::NoAnswer {
        url: url.to_owned(),
        reason: reason.into(),
    })
}

/// Returns a URL as it is written, with its password hidden.
fn shown(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let named = authority.rsplit_once('@');
    match named.and_then(|(user, host)| Some((user.split_once(':')?.0, host))) {
        Some((user, host)) => {
            let after = &rest[authority.len()..];
            format!("{scheme}://{user}:{HIDDEN}@{host}{after}")
        }
        None => url.to_owned(),
    }
}
