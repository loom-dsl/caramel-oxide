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

//! What is sent to a server: the request the core built, and the one a redirect
//! makes of it (srd024-the-tool-kinds R5.6, R5.7).

use std::error::Error;
use std::fmt::Write as _;

use caramel_oxide::engine::rest::{Redirects, RestEnd, RestRequest};
use reqwest::header::{
    ACCEPT_ENCODING, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue, LOCATION,
};
use reqwest::{Client, Method, Request, Response, StatusCode, Url};

use super::answer::GZIP;
use super::credential::Credential;
use super::{no_answer, reason};

/// What the names of the headers begin with that describe a body.
const OF_THE_BODY: &str = "content-";
const JSON: &str = "application/json";

/// One request of an exchange.
pub(super) struct Message<'a> {
    method: Method,
    url: Url,
    headers: HeaderMap,
    body: Option<&'a [u8]>,
}

/// Where an answer leads.
pub(super) struct Redirect {
    /// The place as the server wrote it.
    pub written: String,
    pub url: Url,
    /// Whether the method and the body stay.
    pub stays: bool,
}

impl<'a> Message<'a> {
    /// Creates the POST of JSON to a URL, whose name and password become a
    /// credential (srd024-the-tool-kinds R7.2).
    ///
    /// # Errors
    ///
    /// Returns why the URL is none, or none that a request can be sent to.
    pub fn post(client: &Client, url: &str, body: &'a [u8]) -> Result<Self, reqwest::Error> {
        let request = client
            .post(url)
            .header(CONTENT_TYPE, JSON)
            .header(ACCEPT_ENCODING, GZIP)
            .build()?;
        Ok(Self {
            method: request.method().clone(),
            url: request.url().clone(),
            headers: request.headers().clone(),
            body: Some(body),
        })
    }

    /// Creates the first one, which is the request as the core built it.
    ///
    /// # Errors
    ///
    /// Returns why HTTP cannot carry a part of it, or its credential.
    pub fn first(
        request: &'a RestRequest,
        credential: Option<&Credential<'_>>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut headers = HeaderMap::new();
        for (name, value) in &request.headers {
            headers.append(HeaderName::try_from(name)?, HeaderValue::try_from(value)?);
        }
        headers.insert(ACCEPT_ENCODING, HeaderValue::from_static(GZIP));
        if let Some(credential) = credential {
            headers.insert(AUTHORIZATION, credential.bearer()?);
        }
        Ok(Self {
            method: Method::from_bytes(request.method.as_bytes())?,
            url: Url::parse(&request.url)?,
            headers,
            body: request.body.as_deref(),
        })
    }

    /// Returns it as the client takes it.
    pub fn to_send(&self) -> Request {
        let mut request = Request::new(self.method.clone(), self.url.clone());
        request.headers_mut().clone_from(&self.headers);
        *request.body_mut() = self.body.map(|body| body.to_vec().into());
        request
    }

    /// Returns the request that `answer` leads to, or `None` when the answer
    /// counts. `sent` is the number of requests so far, this one among them.
    ///
    /// The policy comes before the number and before the host: agent-kernel
    /// v0.20261203.0 also refuses a redirect to elsewhere that it would not
    /// follow, because it is one too many.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when the answer leads to something that is no
    /// URL, or to one outside the network policy.
    pub fn redirected(
        &self,
        answer: &Response,
        request: &RestRequest,
        sent: u64,
    ) -> Result<Option<Self>, RestEnd> {
        let Redirects::SameHost { requests } = request.redirects else {
            return Ok(None);
        };
        let redirect = self.redirect(answer).map_err(no_answer)?;
        let Some(Redirect {
            written,
            url,
            stays,
        }) = redirect
        else {
            return Ok(None);
        };
        let (host, port) = place(&url);
        let permitted = request.network.permits(url.scheme(), &host, port);
        permitted.map_err(|denied| RestEnd::Denied {
            url: written,
            denied,
        })?;
        if sent >= requests || (host, port) != place(&self.url) {
            return Ok(None);
        }
        Ok(Some(self.to(url, stays)))
    }

    /// Returns where `answer` leads, or `None` when it is no redirect.
    ///
    /// # Errors
    ///
    /// Returns why that is no URL, in words.
    pub fn redirect(&self, answer: &Response) -> Result<Option<Redirect>, String> {
        let stays = match answer.status() {
            StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND | StatusCode::SEE_OTHER => false,
            StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT => true,
            _ => return Ok(None),
        };
        let location = answer.headers().get(LOCATION).map(HeaderValue::as_bytes);
        let Some(location) = location.filter(|location| !location.is_empty()) else {
            return Ok(None);
        };
        let written = String::from_utf8_lossy(location).into_owned();
        let url = self.url.join(&ascii(location)).map_err(|error| {
            let error = reason(&error);
            format!("a redirect to {written:?}: {error}")
        })?;
        Ok(Some(Redirect {
            written,
            url,
            stays,
        }))
    }

    /// Returns the request that follows a redirect to any host. A credential
    /// goes to no other one.
    pub fn follows(&self, Redirect { url, stays, .. }: Redirect) -> Self {
        let elsewhere = place(&url) != place(&self.url);
        let mut next = self.to(url, stays);
        if elsewhere {
            next.headers.remove(AUTHORIZATION);
        }
        next
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    /// Returns the request to `url`. Unless the method and the body stay, it has no
    /// body, and it is a GET, or a HEAD after one.
    fn to(&self, mut url: Url, stays: bool) -> Self {
        // A server names no credential. A URL that cannot have one is refused
        // when it is sent.
        let _ = url.set_username("");
        let _ = url.set_password(None);
        let mut headers = self.headers.clone();
        if stays {
            return Self {
                method: self.method.clone(),
                url,
                headers,
                body: self.body,
            };
        }
        let described = |name: &&HeaderName| name.as_str().starts_with(OF_THE_BODY);
        for name in self.headers.keys().filter(described) {
            headers.remove(name);
        }
        let method = match self.method {
            Method::HEAD => Method::HEAD,
            _ => Method::GET,
        };
        Self {
            method,
            url,
            headers,
            body: None,
        }
    }
}

/// Returns the host of a URL, an IPv6 address without its brackets, and the
/// port, which may be the scheme's own.
fn place(url: &Url) -> (String, Option<u16>) {
    let host = url.host_str().unwrap_or_default();
    let host = host.trim_start_matches('[').trim_end_matches(']');
    (host.to_owned(), url.port_or_known_default())
}

/// Returns a header's value with each byte beyond ASCII as `%XX`, which is what
/// it would be in a URL.
fn ascii(value: &[u8]) -> String {
    let mut out = String::with_capacity(value.len());
    for &byte in value {
        if byte.is_ascii() {
            out.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}
