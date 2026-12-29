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

//! `rest`: sends the request of a REST tool and says how it ended
//! (srd024-the-tool-kinds R5).
//!
//! [`RestHost::perform`] takes the [`RestRequest`] the core built and gives back
//! the [`RestEnd`] the core decides the step from. `credential` holds the one
//! value that the core never sees, `client` says how a server is reached,
//! `message` what is sent to it and where its redirects lead, and `answer` reads
//! what it answers. `chat` does the same for a step that asks a model, whose
//! provider is another server with other limits (R7).

mod answer;
mod chat;
mod client;
mod credential;
mod message;

use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::iter::successors;
use std::sync::OnceLock;

use caramel_oxide::engine::rest::{RestAnswer, RestEnd, RestRequest};
use reqwest::Client;
use tokio_util::sync::CancellationToken;

use crate::bounds::{Bounds, Stopped};
use crate::exec::Interrupted;

use credential::Credential;
use message::Message;

/// Performs the effects of REST tools, and of those that ask a model.
#[derive(Clone)]
pub struct RestHost {
    environment: BTreeMap<OsString, OsString>,
    /// Made for the first request, because it reads the system's certificates.
    client: OnceLock<Result<Client, String>>,
}

/// What an exchange ends with when no answer counts.
#[derive(Debug)]
enum Unanswered {
    End(RestEnd),
    Interrupted,
}

impl From<RestEnd> for Unanswered {
    fn from(end: RestEnd) -> Self {
        Self::End(end)
    }
}

impl RestHost {
    /// Creates the host of a command's REST tools. `environment` is the
    /// command's own, as [`std::env::vars_os`] gives it. It holds the
    /// credentials, and it can name a proxy.
    pub fn new(environment: impl IntoIterator<Item = (OsString, OsString)>) -> Self {
        Self {
            environment: environment.into_iter().collect(),
            client: OnceLock::new(),
        }
    }

    /// Sends `request` once, follows the redirects it permits, and waits for the
    /// whole answer, for as long as the request's `timeout`.
    ///
    /// The credential goes to the server and is in no end of this. Where the
    /// server sends it back, `[redacted]` stands in its place
    /// (srd024-the-tool-kinds R5.5).
    ///
    /// # Errors
    ///
    /// Returns [`Interrupted`] when `interrupt` is cancelled before the end. The
    /// connection is closed then.
    ///
    /// # Panics
    ///
    /// Panics outside a tokio runtime that has its I/O and its time enabled.
    pub async fn perform(
        &self,
        request: &RestRequest,
        interrupt: &CancellationToken,
    ) -> Result<RestEnd, Interrupted> {
        let credential = match &request.credential {
            None => None,
            Some(variable) => match Credential::read(&self.environment, variable) {
                None => return Ok(RestEnd::NoCredential),
                read => read,
            },
        };
        let bounds = Bounds::new(request.timeout, interrupt);
        let end = match self.exchange(request, credential.as_ref(), &bounds).await {
            Ok(answer) => RestEnd::Answered(answer),
            Err(Unanswered::End(end)) => end,
            Err(Unanswered::Interrupted) => return Err(Interrupted),
        };
        Ok(match credential {
            None => end,
            Some(credential) => credential.redacted(end),
        })
    }

    /// Returns the client of the command, or why there is none.
    fn client(&self) -> Result<&Client, &String> {
        let client = self.client.get_or_init(|| client::new(&self.environment));
        client.as_ref()
    }

    /// Sends the request, and another one for each redirect that is followed,
    /// and returns the answer that counts.
    async fn exchange(
        &self,
        request: &RestRequest,
        credential: Option<&Credential<'_>>,
        bounds: &Bounds<'_>,
    ) -> Result<RestAnswer, Unanswered> {
        let client = self.client().map_err(no_answer)?;
        let message = Message::first(request, credential);
        let mut message = message.map_err(|error| no_answer(reason(&*error)))?;
        let mut sent = 0;
        loop {
            let answer = match bounds.within(client.execute(message.to_send())).await {
                Ok(answer) => answer.map_err(|error| no_answer(reason(&error)))?,
                Err(Stopped::Interrupted) => return Err(Unanswered::Interrupted),
                Err(Stopped::AtLimit) => {
                    let reason = format!("no answer within {:?}", request.timeout);
                    return Err(no_answer(reason).into());
                }
            };
            sent += 1;
            let Some(next) = message.redirected(&answer, request, sent)? else {
                let limit = request.max_response_bytes;
                return answer::read(answer, limit, request.timeout, bounds).await;
            };
            message = next;
        }
    }
}

// The environment holds credentials, and a proxy's URL can hold one.
impl fmt::Debug for RestHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RestHost").finish_non_exhaustive()
    }
}

fn no_answer(reason: impl Into<String>) -> RestEnd {
    RestEnd::NoAnswer {
        reason: reason.into(),
    }
}

/// Returns an error in words, with what caused it.
fn reason(error: &(dyn Error + 'static)) -> String {
    let causes = successors(Some(error), |&error| error.source());
    let causes: Vec<String> = causes.map(ToString::to_string).collect();
    causes.join(": ")
}
