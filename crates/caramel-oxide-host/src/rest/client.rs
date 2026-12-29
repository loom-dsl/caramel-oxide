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

//! How a server is reached: with TLS when its URL says so, and directly, or
//! through the proxy that the environment names (srd024-the-tool-kinds R5.6).

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

use reqwest::redirect::Policy;
use reqwest::{Client, NoProxy, Proxy, Url, retry};

use super::reason;

/// GitHub refuses a request that does not say what sends it.
const USER_AGENT: &str = concat!("caramel-oxide/", env!("CARGO_PKG_VERSION"));

/// The most headers of an answer. The client's own limit is 100, and
/// agent-kernel v0.20261203.0 took 2000.
const MAX_HEADERS: usize = 4096;

// The variables about a proxy, each in both its spellings. The first one with a
// value counts.
const HTTP_PROXY: [&str; 2] = ["HTTP_PROXY", "http_proxy"];
const HTTPS_PROXY: [&str; 2] = ["HTTPS_PROXY", "https_proxy"];
const NO_PROXY: [&str; 2] = ["NO_PROXY", "no_proxy"];

/// What stands in `NO_PROXY` for every host.
const EVERY_HOST: &str = "*";
/// This host itself, in the form of `NO_PROXY`. agent-kernel reaches it without
/// a proxy, whatever the environment says.
const THIS_HOST: &str = "localhost,127.0.0.0/8,::1";
const PROXY_SCHEMES: [&str; 2] = ["http", "https"];

/// Creates the client of a command whose environment this is. It does what it is
/// told and no more: it follows no redirect, sends nothing twice, undoes no
/// compression, and keeps no connection for a later request, as agent-kernel
/// keeps none.
///
/// # Errors
///
/// Returns why there is none, in words.
pub(super) fn new(environment: &BTreeMap<OsString, OsString>) -> Result<Client, String> {
    let mut client = Client::builder()
        .user_agent(USER_AGENT)
        .redirect(Policy::none())
        .retry(retry::never())
        .pool_max_idle_per_host(0)
        .http1_max_headers(MAX_HEADERS)
        .no_proxy();
    for proxy in proxies(environment)? {
        client = client.proxy(proxy);
    }
    client.build().map_err(|error| reason(&error))
}

/// Returns the proxies of requests over HTTP and over HTTPS.
fn proxies(environment: &BTreeMap<OsString, OsString>) -> Result<Vec<Proxy>, String> {
    let without = value(environment, NO_PROXY).unwrap_or_default();
    if without.split(',').any(|host| host.trim() == EVERY_HOST) {
        return Ok(Vec::new());
    }
    let without = NoProxy::from_string(&format!("{THIS_HOST},{without}"));
    let mut proxies = Vec::new();
    for (names, over) in [
        (HTTP_PROXY, Proxy::http as fn(Url) -> _),
        (HTTPS_PROXY, Proxy::https),
    ] {
        if let Some(named) = value(environment, names) {
            // A proxy's URL can hold a password, so it is not shown.
            let proxy = url(&named).and_then(|url| over(url).ok());
            let proxy = proxy.ok_or_else(|| format!("{} is no URL of an HTTP proxy", names[0]))?;
            proxies.push(proxy.no_proxy(without.clone()));
        }
    }
    Ok(proxies)
}

/// Reads the URL of a proxy, which may be no more than a host and a port.
fn url(named: &str) -> Option<Url> {
    let whole = format!("http://{named}");
    let url = if named.contains("://") { named } else { &whole };
    let url = Url::parse(url).ok();
    url.filter(|url| PROXY_SCHEMES.contains(&url.scheme()))
}

/// Returns the first of the variables that is not empty.
fn value(environment: &BTreeMap<OsString, OsString>, names: [&str; 2]) -> Option<String> {
    let values = names
        .iter()
        .filter_map(|name| environment.get(OsStr::new(name)));
    let mut values = values.filter(|value| !value.is_empty());
    values
        .next()
        .map(|value| value.to_string_lossy().into_owned())
}
