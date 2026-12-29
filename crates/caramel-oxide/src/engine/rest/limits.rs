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

//! What bounds a request: where it may go, which redirects it follows, how long
//! it may take, and how large it and its answer may be (srd024-the-tool-kinds
//! R5.6, R5.7, R5.11).

use std::time::Duration;

use thiserror::Error;

use super::super::duration;
use super::super::json::Value;
use super::config::{RestConfigError, known, list};

/// The most bytes of an answer under a profile without `max_response_bytes`.
const MAX_RESPONSE: usize = 1_048_576;
/// Where a request may go. The policy holds for the URL of the request and for
/// the one of each redirect, and a list that is empty permits everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Network {
    /// The schemes, such as `https`.
    pub schemes: Vec<String>,
    /// The hosts by name or by address, an IPv6 address without its brackets.
    pub hosts: Vec<String>,
    /// The ports.
    pub ports: Vec<u16>,
}

/// What a network policy does not permit.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Denied {
    /// The URL's scheme.
    #[error("scheme {0:?} is not allowed")]
    Scheme(String),
    /// Its host.
    #[error("host {0:?} is not allowed")]
    Host(String),
    /// Its port, which may be the scheme's own.
    #[error("port \"{0}\" is not allowed")]
    Port(u16),
}

impl Network {
    /// Says whether a request may go to a URL with these parts. `host` is
    /// without the brackets of an IPv6 address, and a URL without a `port` has
    /// that of its scheme.
    ///
    /// # Errors
    ///
    /// Returns the first part the policy does not permit.
    pub fn permits(&self, scheme: &str, host: &str, port: Option<u16>) -> Result<(), Denied> {
        let port = port.unwrap_or_else(|| super::url::port_of(scheme));
        if !self.schemes.is_empty() && !self.schemes.iter().any(|known| known == scheme) {
            return Err(Denied::Scheme(scheme.to_owned()));
        }
        if !self.hosts.is_empty() && !self.hosts.iter().any(|known| known == host) {
            return Err(Denied::Host(host.to_owned()));
        }
        if !self.ports.is_empty() && !self.ports.contains(&port) {
            return Err(Denied::Port(port));
        }
        Ok(())
    }
}

/// Which redirects a host follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redirects {
    /// None. The answer that asks for one counts.
    Never,
    /// One to the host and the port of the request. An answer that leads to
    /// another host counts, when the policy permits that host.
    SameHost {
        /// The most requests that are sent in all. The answer to the last one
        /// counts.
        requests: u64,
    },
}

/// A limits profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Limits {
    pub(super) network: Network,
    pub(super) redirects: Redirects,
    pub(super) timeout: Duration,
    /// The longer one of `timeout` and `read_timeout`.
    pub(super) longest: Duration,
    /// The most bytes of a body, or `None` for any number.
    pub(super) max_request: Option<usize>,
    pub(super) max_response: usize,
}

impl Limits {
    pub(super) fn parse(profile: &Value) -> Result<Self, RestConfigError> {
        // agent-kernel reads a `read_timeout` and bounds nothing with it.
        let fields = [
            "timeout",
            "read_timeout",
            "max_request_bytes",
            "max_response_bytes",
            "redirect",
            "network",
        ];
        known(profile, "limits", &fields)?;
        let time = |value: &Value| value.as_str().and_then(duration::parse);
        let timeout = profile.get("timeout").and_then(time);
        let timeout = timeout.ok_or(RestConfigError::Field("limits.timeout"))?;
        let read = match profile.get("read_timeout") {
            None | Some(Value::Null) => timeout,
            Some(read) => time(read).ok_or(RestConfigError::Field("limits.read_timeout"))?,
        };
        Ok(Self {
            network: network(profile.get("network"))?,
            redirects: redirects(profile.get("redirect"))?,
            timeout,
            longest: read.max(timeout),
            max_request: positive(profile, "max_request_bytes")
                .map_err(|()| RestConfigError::Field("limits.max_request_bytes"))?,
            max_response: positive(profile, "max_response_bytes")
                .map_err(|()| RestConfigError::Field("limits.max_response_bytes"))?
                .unwrap_or(MAX_RESPONSE),
        })
    }
}

/// Returns a number of bytes, when the profile has one that bounds anything.
fn positive(profile: &Value, field: &str) -> Result<Option<usize>, ()> {
    let Some(value) = profile.get(field) else {
        return Ok(None);
    };
    let bytes = value.as_u64().and_then(|bytes| usize::try_from(bytes).ok());
    bytes.filter(|bytes| *bytes > 0).map(Some).ok_or(())
}

fn network(policy: Option<&Value>) -> Result<Network, RestConfigError> {
    let Some(policy) = policy else {
        return Ok(Network::default());
    };
    known(policy, "limits.network", &["schemes", "hosts", "ports"])?;
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let port = |value: &Value| value.as_u64().and_then(|port| u16::try_from(port).ok());
    Ok(Network {
        schemes: list(policy.get("schemes"), text)
            .ok_or(RestConfigError::Field("limits.network.schemes"))?,
        hosts: list(policy.get("hosts"), text)
            .ok_or(RestConfigError::Field("limits.network.hosts"))?,
        ports: list(policy.get("ports"), port)
            .ok_or(RestConfigError::Field("limits.network.ports"))?,
    })
}

fn redirects(rule: Option<&Value>) -> Result<Redirects, RestConfigError> {
    let Some(rule) = rule.filter(|rule| !rule.is_null()) else {
        return Ok(Redirects::Never);
    };
    known(rule, "limits.redirect", &["mode", "max_redirects"])?;
    match rule.get("mode").and_then(Value::as_str) {
        Some("none") => Ok(Redirects::Never),
        Some("same_host") => {
            let requests = rule.get("max_redirects").and_then(Value::as_u64);
            // Without a number agent-kernel follows a loop until its time is up.
            let requests = requests.filter(|requests| *requests > 0);
            let requests = requests.ok_or(RestConfigError::Field("limits.redirect.max_redirects"));
            requests.map(|requests| Redirects::SameHost { requests })
        }
        _ => Err(RestConfigError::Field("limits.redirect.mode")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::json;
    use super::super::config::RestConfigError;
    use super::{Denied, Limits, Network, Redirects};

    fn limits(profile: &str) -> Result<Limits, RestConfigError> {
        Limits::parse(&json::parse(profile).expect("JSON"))
    }

    #[test]
    fn a_profile_without_a_limit_has_the_one_agent_kernel_takes() {
        let least = limits(r#"{"timeout":"1s"}"#).expect("a profile");
        assert_eq!(least.network, Network::default());
        assert_eq!(least.redirects, Redirects::Never);
        assert_eq!(least.max_request, None);
        assert_eq!(least.max_response, 1_048_576);
        for other in [
            r#""redirect":{"mode":"none"}"#,
            r#""redirect":null,"network":null,"read_timeout":null"#,
        ] {
            let profile = format!(r#"{{"timeout":"1s",{other}}}"#);
            assert_eq!(limits(&profile).as_ref(), Ok(&least), "{other}");
        }
    }

    #[test]
    fn a_profile_that_bounds_nothing_or_something_unknown_is_refused() {
        let field = |name| Err(RestConfigError::Field(name));
        for (fields, refused) in [
            ("", field("limits.timeout")),
            (r#""timeout":"soon""#, field("limits.timeout")),
            (
                r#""timeout":"1s","read_timeout":"soon""#,
                field("limits.read_timeout"),
            ),
            (
                r#""timeout":"1s","read_timeout":["1s"]"#,
                field("limits.read_timeout"),
            ),
            (
                r#""timeout":"1s","max_request_bytes":0"#,
                field("limits.max_request_bytes"),
            ),
            (
                r#""timeout":"1s","max_response_bytes":"9""#,
                field("limits.max_response_bytes"),
            ),
            (
                r#""timeout":"1s","redirect":{"mode":"any"}"#,
                field("limits.redirect.mode"),
            ),
            (
                r#""timeout":"1s","redirect":{"mode":"same_host"}"#,
                field("limits.redirect.max_redirects"),
            ),
            (
                r#""timeout":"1s","redirect":["same_host"]"#,
                field("limits.redirect"),
            ),
            (
                r#""timeout":"1s","network":["elsewhere"]"#,
                field("limits.network"),
            ),
            (
                r#""timeout":"1s","network":"elsewhere""#,
                field("limits.network"),
            ),
            (
                r#""timeout":"1s","network":{"ports":["443"]}"#,
                field("limits.network.ports"),
            ),
            (
                r#""timeout":"1s","network":{"cidrs":["10.0.0.0/8"]}"#,
                Err(RestConfigError::Unknown {
                    place: "limits.network",
                    field: "cidrs".to_owned(),
                }),
            ),
        ] {
            assert_eq!(limits(&format!("{{{fields}}}")), refused, "{fields}");
        }
        assert_eq!(limits(r#"["timeout"]"#), field("limits"));
    }

    #[test]
    fn a_policy_names_the_first_part_it_does_not_permit() {
        let policy = Network {
            schemes: vec!["https".to_owned()],
            hosts: vec!["a".to_owned(), "::1".to_owned()],
            ports: vec![443],
        };
        let reason = |scheme, host, port| {
            let denied = policy.permits(scheme, host, port);
            denied.map_err(|denied| denied.to_string())
        };
        assert_eq!(reason("https", "a", None), Ok(()));
        assert_eq!(reason("https", "::1", Some(443)), Ok(()));
        let refused = |reason: &str| Err(reason.to_owned());
        assert_eq!(
            reason("http", "b", Some(1)),
            refused(r#"scheme "http" is not allowed"#)
        );
        assert_eq!(
            reason("https", "b", Some(1)),
            refused(r#"host "b" is not allowed"#)
        );
        assert_eq!(
            reason("https", "a", Some(1)),
            refused(r#"port "1" is not allowed"#)
        );
        let anywhere = Network::default();
        assert_eq!(anywhere.permits("http", "b", Some(1)), Ok(()));
        let ports = Network {
            ports: vec![1],
            ..Network::default()
        };
        assert_eq!(ports.permits("http", "b", None), Err(Denied::Port(80)));
        assert_eq!(ports.permits("https", "b", None), Err(Denied::Port(443)));
    }
}
