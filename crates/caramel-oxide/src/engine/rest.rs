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

//! `rest_client_invoke`: the request of a tool that calls a REST operation, and
//! the signal and the output its end gives (srd024-the-tool-kinds R5).
//!
//! The core sends nothing and knows no credential. [`RestTool::request`] builds
//! the whole request from the REST definition and the steps of the run, a host
//! adds the credential and sends it, and [`RestTool::decide`] reads the
//! [`RestEnd`] the host gives back.

mod config;
mod limits;
mod template;
mod url;

use std::collections::BTreeMap;
use std::time::Duration;

use crate::model::RestDefinition;

use super::go;
use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::selector::{ReadError, at};
use super::signal::COMMAND_ERROR;

pub use config::RestConfigError;
pub use limits::{Denied, Network, Redirects};

use config::{Given, Operation};

const CONTENT_TYPE: (&str, &str) = ("Content-Type", "application/json");
/// The path that names a whole answer.
const WHOLE: &str = "$";
/// The field that holds an answer that is no JSON object.
const RAW: &str = "raw";

// The stages at which a request can fail (srd024-the-tool-kinds R5.10).
const REQUEST_RENDERING: &str = "request_rendering";
const AUTH_RESOLUTION: &str = "auth_resolution";
const NETWORK_POLICY: &str = "network_policy";
const NETWORK_IO: &str = "network_io";
const SIZE_LIMIT: &str = "size_limit";
const RESPONSE_MAPPING: &str = "response_mapping";
const STATUS_MAPPING: &str = "status_mapping";

/// The effect of a REST step, which a host performs (srd024-the-tool-kinds
/// R5.1). It holds all that a host needs, and no credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestRequest {
    /// The HTTP method, as it is declared.
    pub method: String,
    /// The URL, whose characters are escaped and whose path has no `.` or `..`.
    /// It is within `network`.
    pub url: String,
    /// The headers the declaration asks for, without the credential's. A host
    /// adds those of its own, such as a `User-Agent`.
    pub headers: Vec<(String, String)>,
    /// The body, or `None` for a request without one.
    pub body: Option<Vec<u8>>,
    /// The environment variable whose value is sent as `Authorization: Bearer
    /// <value>`, or `None` for a request without a credential. An empty or
    /// missing one is [`RestEnd::NoCredential`].
    pub credential: Option<String>,
    /// Where each redirect may lead.
    pub network: Network,
    /// Which redirects are followed.
    pub redirects: Redirects,
    /// How long the exchange may take, its redirects among it.
    pub timeout: Duration,
    /// The most bytes an answer's body may have.
    pub max_response_bytes: usize,
}

/// How a request ended, or why it was not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestEnd {
    /// A server answered.
    Answered(RestAnswer),
    /// The credential's variable is empty or missing.
    NoCredential,
    /// A redirect leads to a URL the network policy does not permit.
    Denied {
        /// The URL it leads to.
        url: String,
        /// What is not permitted of it.
        denied: Denied,
    },
    /// No answer began: there was no connection, it broke, or the time was up.
    NoAnswer {
        /// The host's own words.
        reason: String,
    },
    /// An answer began and broke off, or the time was up before its end.
    BrokenAnswer {
        /// The host's own words.
        reason: String,
    },
    /// The answer's body is longer than it may be.
    TooLong,
}

/// The answer to a request, the last one when the request was redirected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestAnswer {
    /// Its HTTP status.
    pub status: u16,
    /// Its headers in the order they came, one of a name that came twice as
    /// often. A host that decompresses a body leaves out `Content-Encoding` and
    /// `Content-Length`.
    pub headers: Vec<(String, Vec<u8>)>,
    /// Its body.
    pub body: Vec<u8>,
}

/// A `rest_client_invoke` tool, read from its `config` and the profile's REST
/// definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestTool {
    name: String,
    operation: Operation,
}

impl RestTool {
    /// Creates the tool `name` that `config` declares. `rest` are the
    /// definitions of the [`Agent`](crate::check::Agent) it belongs to.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config` or with the operation it names,
    /// which refuses the profile.
    pub fn new(
        name: &str,
        config: &Value,
        rest: &[RestDefinition],
    ) -> Result<Self, RestConfigError> {
        Ok(Self {
            name: name.to_owned(),
            operation: Operation::read(config, rest)?,
        })
    }

    /// Returns the longest of the limits its client has. The machine's
    /// `command_timeout` has to be longer, so it never ends a request
    /// (srd024-the-tool-kinds R5.11).
    pub(super) fn longest(&self) -> Duration {
        self.operation.limits.longest
    }

    /// Builds the request of a step from the steps of `log`.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when the request cannot be built, its URL is
    /// outside the network policy, or its body is too long. Nothing is sent
    /// then.
    pub fn request(&self, log: &StepLog) -> Result<RestRequest, Decided> {
        let Operation { limits, base, .. } = &self.operation;
        let unbuilt = |reason: String| self.failed(REQUEST_RENDERING, &reason);
        let values = self.values(log).map_err(unbuilt)?;
        let path = self.path(&values).map_err(unbuilt)?;
        self.hold(&values).map_err(unbuilt)?;
        self.hold_path(&values).map_err(unbuilt)?;
        let body = self.operation.body.as_ref();
        let body = body.map(|body| body.json(&values).into_bytes());
        // agent-kernel holds a request to the policy before it measures it.
        let permitted = limits.network.permits(&base.scheme, &base.host, base.port);
        permitted.map_err(|denied| self.denied(&denied.to_string()))?;
        if let (Some(body), Some(limit)) = (&body, limits.max_request)
            && body.len() > limit
        {
            let reason = format!("request body exceeds max_request_bytes {limit}");
            return Err(unbuilt(reason));
        }
        let (name, value) = CONTENT_TYPE;
        let headers = body.iter().map(|_| (name.to_owned(), value.to_owned()));
        Ok(RestRequest {
            method: self.operation.method.clone(),
            url: format!("{}{path}{}", base.origin, self.query(&values)),
            headers: headers.collect(),
            body,
            credential: self.operation.credential.clone(),
            network: limits.network.clone(),
            redirects: limits.redirects,
            timeout: limits.timeout,
            max_response_bytes: limits.max_response,
        })
    }

    /// Decides how the step ended from how its request did. `log` is the one
    /// the request was built from, because an output may carry parameters.
    #[must_use]
    pub fn decide(&self, log: &StepLog, end: RestEnd) -> Decided {
        let operation = &self.operation;
        match end {
            RestEnd::Answered(answer) => self.answered(log, answer),
            RestEnd::NoCredential => {
                let variable = operation.credential.as_deref().unwrap_or_default();
                let reason = format!("credential ref {variable:?} is not resolved");
                self.failed(AUTH_RESOLUTION, &reason)
            }
            RestEnd::Denied { url, denied } => {
                let method = word(&operation.method);
                self.denied(&format!("{method} {url:?}: {denied}"))
            }
            RestEnd::NoAnswer { reason } => self.failed(NETWORK_IO, &reason),
            RestEnd::BrokenAnswer { reason } => self.failed(RESPONSE_MAPPING, &reason),
            RestEnd::TooLong => {
                let limit = operation.limits.max_response;
                let reason =
                    format!("REST response exceeds configured max_response_bytes: limit {limit}");
                self.failed(SIZE_LIMIT, &reason)
            }
        }
    }

    fn answered(&self, log: &StepLog, answer: RestAnswer) -> Decided {
        let status = u64::from(answer.status);
        if let Some(Given { signal, code }) = self.operation.statuses.get(&status) {
            return Decided::json(signal, json::json(&self.output(log, answer, code)));
        }
        self.failed(STATUS_MAPPING, &format!("status {status} is not mapped"))
    }

    /// Reads each parameter (srd024-the-tool-kinds R5.2). Of several that
    /// cannot be read, the first by its name is the reason. A `$.path` that
    /// leads to nothing gives no value, and the parameter is not given.
    fn values(&self, log: &StepLog) -> Result<BTreeMap<&str, Value>, String> {
        if self.operation.params.explicit {
            return self.explicit(log);
        }
        let reads = self.operation.params.reads.iter();
        let values = reads.filter_map(|(name, selector)| match selector.read(log) {
            Ok(read) => Some(Ok((name.as_str(), read.value()))),
            Err(ReadError::NotInPrevious { .. }) => None,
            Err(error) => Some(Err(error.to_string())),
        });
        values.collect()
    }

    /// Reads the parameters of an operation without `body_source`: the fields of
    /// the previous output, by their names. Of several fields it does not
    /// declare, the first by its name is the reason, and an output that is no
    /// JSON object gives none.
    fn explicit(&self, log: &StepLog) -> Result<BTreeMap<&str, Value>, String> {
        let output = log.last().and_then(|step| json::parse(&step.output));
        let Some(Value::Object(fields)) = output else {
            return Ok(BTreeMap::new());
        };
        let params = &self.operation.params;
        let declared = params.path.iter().chain(params.query.keys());
        let declared: Vec<&String> = declared.chain(params.types.keys()).collect();
        let fields: BTreeMap<String, Value> = fields.into_iter().collect();
        let values = fields.into_iter().map(|(name, value)| {
            match declared.iter().find(|declared| ***declared == name) {
                Some(declared) => Ok((declared.as_str(), value)),
                None => Err(format!("runtime param {name:?} is not declared")),
            }
        });
        values.collect()
    }

    /// Puts the path parameters in their places (srd024-the-tool-kinds R5.2).
    fn path(&self, values: &BTreeMap<&str, Value>) -> Result<String, String> {
        let mut path = self.operation.path.clone();
        for name in &self.operation.params.path {
            let value = values.get(name.as_str()).filter(|value| !value.is_null());
            let value = value.map(go::bare).unwrap_or_default();
            if value.trim().is_empty() {
                return Err(format!("path param {name:?} is required"));
            }
            path = path.replace(&format!("{{{name}}}"), &url::segment(&value));
        }
        Ok(url::without_dots(&path))
    }

    /// Holds the parameters to `body_schema` (srd024-the-tool-kinds R5.4): each
    /// that it requires is there, then each has its type, then each number is
    /// within its bounds.
    fn hold(&self, values: &BTreeMap<&str, Value>) -> Result<(), String> {
        let params = &self.operation.params;
        let absent = |name: &&String| !values.contains_key(name.as_str());
        if let Some(name) = params.required.iter().find(absent) {
            return Err(format!("body field {name:?} is required"));
        }
        for (name, held) in &params.types {
            if let (Some(held), Some(value)) = (held, values.get(name.as_str()))
                && !json::is_schema_type(value, held)
            {
                return Err(format!("body field {name:?} must be {held}"));
            }
        }
        for (name, bounds) in &params.bounds {
            let Some(Value::Number(value)) = values.get(name.as_str()) else {
                continue;
            };
            let value = json::float(value);
            if let Some(minimum) = &bounds.minimum
                && value < json::float(minimum)
            {
                let minimum = go::bare(&Value::Number(minimum.clone()));
                return Err(format!("body field {name:?} must be at least {minimum}"));
            }
            if let Some(maximum) = &bounds.maximum
                && value > json::float(maximum)
            {
                let maximum = go::bare(&Value::Number(maximum.clone()));
                return Err(format!("body field {name:?} must be at most {maximum}"));
            }
        }
        Ok(())
    }

    /// Refuses a value that would lead the request to another resource than the
    /// declared one. agent-kernel v0.20261203.0 does not, and both engines do by
    /// the owner's decision (srd024-the-tool-kinds R5.2). Of two such values the
    /// first one in the path is named.
    fn hold_path(&self, values: &BTreeMap<&str, Value>) -> Result<(), String> {
        let mut names: Vec<&String> = self.operation.params.path.iter().collect();
        names.sort_by_key(|name| self.operation.path.find(&format!("{{{name}}}")));
        for name in names {
            let value = values.get(name.as_str()).map(go::bare).unwrap_or_default();
            if url::is_dots(&value) {
                return Err(format!(
                    "path param {name:?} must not hold the path segment {value:?}"
                ));
            }
        }
        Ok(())
    }

    /// Returns the query with the `?` before it, or nothing without one.
    fn query(&self, values: &BTreeMap<&str, Value>) -> String {
        let mut query = String::new();
        for (name, literal) in &self.operation.params.query {
            query.push(if query.is_empty() { '?' } else { '&' });
            let read = || go::bare(values.get(name.as_str()).unwrap_or(&Value::Null));
            let value = literal.clone().unwrap_or_else(read);
            query.push_str(&url::query(name));
            query.push('=');
            query.push_str(&url::query(&value));
        }
        query
    }

    /// Returns the output of an answer with a signal, and with the
    /// `domain_error_code` that stands beside it (srd024-the-tool-kinds R5.9).
    fn output(&self, log: &StepLog, answer: RestAnswer, code: &str) -> Value {
        let operation = &self.operation;
        let body = body(&answer.body);
        let mapped = operation.output.iter().map(|(name, path)| {
            let value = match path.as_str() {
                WHOLE => Some(&body),
                path => at(&body, path),
            };
            (name.clone(), value.cloned().unwrap_or_default())
        });
        let mut output = BTreeMap::from([
            ("mapped", mapped.collect()),
            ("headers", headers(answer.headers)),
            ("status", answer.status.into()),
            ("rest_ref", operation.client.as_str().into()),
            ("operation", operation.name.as_str().into()),
            ("selected_authority", operation.base.authority().into()),
            ("domain_error_code", code.into()),
            ("resource", "".into()),
            ("resource_id", Value::Null),
            ("request_id", Value::Null),
            ("retry_count", 0.into()),
        ]);
        output.insert("body", body);
        if !operation.params.carried.is_empty() {
            let values = self.values(log).unwrap_or_default();
            let carried = values
                .into_iter()
                .filter(|(name, _)| operation.params.carried.contains(*name));
            output.insert("carried", carried.collect());
        }
        output.into_iter().collect()
    }

    /// Returns the end of a step that the network policy ended.
    fn denied(&self, reason: &str) -> Decided {
        self.ended(self.operation.denied.as_deref(), NETWORK_POLICY, reason)
    }

    fn failed(&self, stage: &str, reason: &str) -> Decided {
        self.ended(None, stage, reason)
    }

    /// Returns the end of a step without a mapped status (srd024-the-tool-kinds
    /// R5.10).
    fn ended(&self, signal: Option<&str>, stage: &str, reason: &str) -> Decided {
        let output = Value::from_iter([
            ("failure_stage", stage),
            ("message", reason),
            ("operation", &self.operation.name),
            ("resource", ""),
            ("rest_ref", &self.operation.client),
            ("signal", signal.unwrap_or(COMMAND_ERROR)),
        ]);
        let output = json::json(&output);
        match signal {
            Some(signal) => Decided::json(signal, output),
            None => Decided {
                json: true,
                ..Decided::broken(output, reason)
            },
        }
    }
}

/// Returns an answer's body as the object a path is read from.
fn body(body: &[u8]) -> Value {
    match json::parse(body) {
        Some(read @ (Value::Object(_) | Value::Null)) => read,
        _ if body.is_empty() => Value::Object(serde_json::Map::new()),
        _ => Value::from_iter([(RAW, json::text(body))]),
    }
}

/// Returns the headers by their names in lower case, the values of one that
/// came more than once as a list.
fn headers(headers: Vec<(String, Vec<u8>)>) -> Value {
    let mut named: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for (name, value) in headers {
        let values = named.entry(name.to_ascii_lowercase()).or_default();
        values.push(json::text(&value).into());
    }
    let named = named
        .into_iter()
        .map(|(name, mut values)| match values.len() {
            1 => (name, values.remove(0)),
            _ => (name, values.into()),
        });
    named.collect()
}

/// Returns a method as a word, as `PATCH` is `Patch`.
fn word(method: &str) -> String {
    let (first, rest) = method.split_at_checked(1).unwrap_or((method, ""));
    format!("{first}{}", rest.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use crate::model::{Body, map};

    use super::super::json;
    use super::super::log::{Decided, StepLog};
    use super::{Denied, RestAnswer, RestConfigError, RestEnd, RestRequest, RestTool};

    const LIMITS: &str = "timeout: 5s";
    const PARAMS: &str = "body_source: command_state, path: {p: {}}, query: {q: 1, r: 2}, \
                          body_schema: {required: [b, a], properties: {a: {type: string}, \
                          b: {type: integer}, c: {}}}, ";

    /// The fields of operations that are refused, each with the reason.
    const REFUSED: &[(&str, &str)] = &[
        (
            "params: {body_source: [none]}",
            r#"field "params.body_source" is missing or has another type"#,
        ),
        (
            "params: {body_source: request}",
            r#"field "params.body_source" is missing or has another type"#,
        ),
        (
            "params: [none]",
            r#"field "params" is missing or has another type"#,
        ),
        (
            "params: {body_source: none, path: [p]}",
            r#"field "params.path" is missing or has another type"#,
        ),
        (
            "params: {body_source: none, query: [q]}",
            r#"field "params.query" is missing or has another type"#,
        ),
        (
            "params: {body_source: none, body_schema: [a]}",
            r#"field "params.body_schema" is missing or has another type"#,
        ),
        (
            "params: {body_source: none, input_mapping: [q]}",
            r#"field "params.input_mapping" is missing or has another type"#,
        ),
        (
            "params: {body_source: none, headers: {X-A: {}}}",
            r#"params has an unknown field "headers""#,
        ),
        (
            "params: {body_source: none, query: {q: {type: string}}}",
            r#"query "q" has no value"#,
        ),
        (
            "params: {body_source: none, query: {q: 1}, input_mapping: {q: $from(seed).q}}",
            r#"input_mapping "q" stands beside body_source none"#,
        ),
        (
            "params: {body_source: command_state, query: {q: 1}, input_mapping: {q: $.q}}",
            r#"input_mapping "q" must be a $from(label).path selector"#,
        ),
        (
            "params: {body_source: command_state, query: {q: 1}, input_mapping: {q: value}}",
            r#"input_mapping "q" must be a $from(label).path selector"#,
        ),
        (
            "params: {body_source: command_state, input_mapping: {q: $from(seed).q}}",
            r#"input_mapping "q" names no declared parameter"#,
        ),
        (
            "params: {body_source: command_state, carry_forward: [q]}",
            r#""q" is no declared parameter"#,
        ),
        (
            "params: {body_source: none}, body: {a: 'x{{ params.q }}'}",
            r#""q" is no declared parameter"#,
        ),
        (
            "params: {body_source: none}, body: [1]",
            r#"field "body" is missing or has another type"#,
        ),
        (
            "params: {body_source: none}, response: [output]",
            r#"field "response" is missing or has another type"#,
        ),
        (
            "params: {body_source: none}, response: {output: {a: login}}",
            r#"response output "a" must be a $.path selector"#,
        ),
        (
            "params: {body_source: none}, response: {schema: {}}",
            r#"response has an unknown field "schema""#,
        ),
        (
            "params: {body_source: none}, failures: [{stage: network_io, signal: F}]",
            r#"field "failures.stage" is missing or has another type"#,
        ),
        (
            "params: {body_source: none}, failures: [{stage: network_policy, signal: F}, \
             {stage: network_policy, signal: F}]",
            r#"stage "network_policy" is mapped more than once"#,
        ),
        (
            "params: {body_source: none}, success: {status: [200], signal: S}, \
             failures: [{status: [404, 200], signal: F}]",
            "status 200 is mapped more than once",
        ),
        (
            "params: {body_source: none}, failures: [{status: [404], signal: F, x: 1}]",
            r#"an answer has an unknown field "x""#,
        ),
        (
            "params: {body_source: none}, \
             failures: [{status: [404], signal: F, domain_error_code: [gone]}]",
            r#"field "domain_error_code" is missing or has another type"#,
        ),
        (
            "params: {body_source: none}, base_url_selector: $from(seed).url",
            r#"an operation has an unknown field "base_url_selector""#,
        ),
    ];

    /// Creates the tool `g` over one operation, from the fields of flow mappings.
    fn with(limits: &str, client: &str, operation: &str) -> Result<RestTool, RestConfigError> {
        let text = format!(
            "kind: rest-definition\nschema_version: 1\nrest:\n  version: v1\n  \
             auth: {{a: {{type: bearer, token_ref: TOKEN}}, b: {{type: basic}}, d: [bearer], \
             n: {{type: none}}, nt: {{type: none, token_ref: TOKEN}}, nh: {{type: none, header: X}}, \
             nc: {{type: None}}}}\n  \
             limits: {{l: {{{limits}}}}}\n  clients:\n    c:\n      \
             {{limits_ref: l, {client}, operations: {{o: {{side_effects: [], reversibility: {{}}, \
             {operation}}}}}}}\n"
        );
        let (document, findings) = map("rest.yaml", &text).into_parts();
        assert!(findings.is_empty(), "{findings:#?}\n{text}");
        let Some(Body::Rest(definition)) = document.map(|document| document.body) else {
            panic!("a rest-definition");
        };
        let config = json::parse(r#"{"rest_ref":"c","operation":"o"}"#).expect("JSON");
        RestTool::new("g", &config, &[*definition])
    }

    fn refused(limits: &str, client: &str, operation: &str) -> String {
        let made = with(limits, client, operation);
        made.expect_err("a refusal").to_string()
    }

    fn tool(operation: &str) -> RestTool {
        with(LIMITS, "base_url: http://h:1", operation).expect("a tool")
    }

    /// Returns an operation with `mapping`, and with a body of its parameters.
    fn posted(mapping: &str) -> RestTool {
        tool(&format!(
            "method: POST, path: '/x/{{p}}', params: {{{PARAMS} input_mapping: {{{mapping}}}, \
             carry_forward: [p, q, r]}}, success: {{status: [200], signal: Done}}, \
             body: {{a: '{{{{ params.a }}}}', b: ['{{{{ params.b }}}}'], c: '{{{{ params.c }}}}'}}"
        ))
    }

    fn log(request: &str) -> StepLog {
        StepLog::new(Some(request.as_bytes()))
    }

    /// Returns why a step ended without a request.
    fn unsent(tool: &RestTool, request: &str) -> String {
        let decided = tool.request(&log(request)).expect_err("no request");
        message(&decided)
    }

    fn message(decided: &Decided) -> String {
        let output = json::parse(&decided.output).expect("JSON");
        let field = |name: &str| output[name].as_str().expect("a text").to_owned();
        assert_eq!(field("signal"), "CommandError");
        assert_eq!(decided.signal, None);
        format!("{}: {}", field("failure_stage"), field("message"))
    }

    fn built(tool: &RestTool, request: &str) -> RestRequest {
        tool.request(&log(request)).expect("a request")
    }

    #[test]
    fn a_parameter_stands_in_the_path_the_query_or_the_body() {
        let tool = posted("p: $from(seed).p, q: $from(seed).q, a: $from(seed).$, b: $from(seed).b");
        let request = built(&tool, r#"{"p":"a b","q":null,"b":7.0}"#);
        assert_eq!(request.method, "POST");
        assert_eq!(request.url, "http://h:1/x/a%20b?q=%3Cnil%3E&r=2");
        assert_eq!(
            request.headers,
            [("Content-Type".to_owned(), "application/json".to_owned())]
        );
        let body = request.body.expect("a body");
        assert_eq!(
            json::text(&body),
            r#"{"a":"{\"p\":\"a b\",\"q\":null,\"b\":7.0}","b":[7],"c":null}"#
        );
        assert_eq!(request.credential, None, "the client names no profile");
    }

    #[test]
    fn a_null_declares_what_nothing_does() {
        let nulls = "path: null, query: null, body_schema: null, input_mapping: null";
        assert_eq!(
            tool(&format!(
                "method: GET, path: /x, params: {{body_source: none, {nulls}}}, \
                 response: {{output: null}}"
            )),
            tool("method: GET, path: /x, params: {body_source: none}, response: null")
        );
    }

    #[test]
    fn a_request_without_a_body_names_no_type_of_one() {
        for body in ["", ", body: {}"] {
            let tool = tool(&format!(
                "method: POST, path: /x, params: {{body_source: none}}{body}"
            ));
            let request = built(&tool, "{}");
            assert_eq!((request.body, request.headers), (None, vec![]), "{body}");
        }
    }

    // agent-kernel v0.20261203.0 takes the parameters in no order of its own, so
    // of several faults of one kind any can be the one it names.
    #[test]
    fn of_several_faults_the_first_in_the_order_of_the_parts_is_named() {
        let all = posted("p: $from(seed).p, a: $from(seed).a, b: $from(seed).b");
        for (request, reason) in [
            (
                "",
                r#"selector "$from(seed).a": step "seed" output is not a JSON object"#,
            ),
            (
                "text",
                r#"selector "$from(seed).a": step "seed" output is not a JSON object"#,
            ),
            (
                r#"{"p":null,"a":1}"#,
                r#"selector "$from(seed).b": path "b" not found in step "seed" output"#,
            ),
            (
                r#"{"p":" ","a":1,"b":"x"}"#,
                r#"path param "p" is required"#,
            ),
            (
                r#"{"p":"x","a":1,"b":"x"}"#,
                r#"body field "a" must be string"#,
            ),
            (
                r#"{"p":"x","a":"","b":1.5}"#,
                r#"body field "b" must be integer"#,
            ),
            (
                r#"{"p":"..","a":1,"b":1}"#,
                r#"body field "a" must be string"#,
            ),
            (
                r#"{"p":"..","a":"","b":1}"#,
                r#"path param "p" must not hold the path segment "..""#,
            ),
        ] {
            let want = format!("request_rendering: {reason}");
            assert_eq!(unsent(&all, request), want, "{request}");
        }
        let some = posted("p: $from(seed).p, c: $from(seed).c");
        let reason = r#"request_rendering: body field "b" is required"#;
        assert_eq!(unsent(&some, r#"{"p":"x","c":1}"#), reason);
        let unmapped = posted("a: $from(seed).a");
        let reason = r#"request_rendering: path param "p" is required"#;
        assert_eq!(unsent(&unmapped, r#"{"a":1}"#), reason);
    }

    #[test]
    fn of_two_values_of_dots_the_first_one_in_the_path_is_named() {
        let tool = tool(
            "method: GET, path: '/x/{z}/{a}', params: {body_source: command_state, \
             path: {a: {}, z: {}}, input_mapping: {a: $from(seed).a, z: $from(seed).z}}",
        );
        for (request, reason) in [
            (
                r#"{"a":".","z":".."}"#,
                r#"path param "z" must not hold the path segment "..""#,
            ),
            (
                r#"{"a":".","z":"y"}"#,
                r#"path param "a" must not hold the path segment ".""#,
            ),
        ] {
            assert_eq!(
                unsent(&tool, request),
                format!("request_rendering: {reason}")
            );
        }
        assert_eq!(
            built(&tool, r#"{"a":"../x","z":"..."}"#).url,
            "http://h:1/x/.../..%2Fx"
        );
    }

    #[test]
    fn a_value_of_dots_is_refused_before_the_network_policy() {
        let tool = with(
            "timeout: 5s, network: {hosts: [elsewhere]}",
            "base_url: http://h:1",
            "method: GET, path: '/x/{p}', params: {body_source: command_state, path: {p: {}}, \
             input_mapping: {p: $from(seed).p}}",
        );
        let tool = tool.expect("a tool");
        for (value, reason) in [
            (
                "..",
                r#"request_rendering: path param "p" must not hold the path segment "..""#,
            ),
            ("y", r#"network_policy: host "h" is not allowed"#),
        ] {
            assert_eq!(unsent(&tool, &format!(r#"{{"p":"{value}"}}"#)), reason);
        }
    }

    #[test]
    fn a_body_is_held_to_each_type_json_has() {
        let values = [
            ("null", "null"),
            ("boolean", "true"),
            ("integer", "1e3"),
            ("number", "1.5"),
            ("string", r#""""#),
            ("array", "[]"),
            ("object", "{}"),
        ];
        for (held, _) in values {
            let tool = tool(&format!(
                "method: GET, path: /x, params: {{body_source: command_state, \
                 input_mapping: {{a: $from(seed).a}}, \
                 body_schema: {{properties: {{a: {{type: '{held}'}}}}}}}}"
            ));
            for (kind, value) in values {
                let fits = kind == held || (held == "number" && kind == "integer");
                let request = tool.request(&log(&format!(r#"{{"a":{value}}}"#)));
                assert_eq!(request.is_ok(), fits, "{value} for {held}");
            }
        }
    }

    #[test]
    fn an_output_carries_the_parameters_that_were_read_as_they_were() {
        let tool = posted("p: $from(seed).p, q: $from(seed).q, a: $from(seed).p, b: $from(seed).b");
        let log = log(r#"{"p":"a b","q":{"z":[1e6],"a":null},"b":1}"#);
        let answer = |status| {
            RestEnd::Answered(RestAnswer {
                status,
                headers: vec![],
                body: vec![],
            })
        };
        let decided = tool.decide(&log, answer(200));
        assert_eq!(decided.signal.as_deref(), Some("Done"));
        let output = json::parse(&decided.output).expect("JSON");
        assert_eq!(
            json::json(&output["carried"]),
            r#"{"p":"a b","q":{"a":null,"z":[1000000]}}"#
        );
        assert_eq!(output["selected_authority"], "http://h:1");
        let unmapped = tool.decide(&log, answer(201));
        assert_eq!(
            message(&unmapped),
            "status_mapping: status 201 is not mapped"
        );
    }

    #[test]
    fn an_output_maps_paths_into_the_answer() {
        let tool = tool(
            "method: GET, path: /x, params: {body_source: none}, success: {status: [200], \
             signal: Done}, response: {output: {all: $.$, first: $.a.0.b, absent: $.b.c}}",
        );
        let end = RestEnd::Answered(RestAnswer {
            status: 200,
            headers: vec![],
            body: br#"{"a":[{"b":1}],"b":null}"#.to_vec(),
        });
        let decided = tool.decide(&StepLog::new(None), end);
        let output = json::parse(&decided.output).expect("JSON");
        assert_eq!(
            json::json(&output["mapped"]),
            r#"{"absent":null,"all":{"a":[{"b":1}],"b":null},"first":1}"#
        );
        assert_eq!(output.get("carried"), None, "nothing is carried forward");
    }

    // agent-kernel v0.20261203.0 gave each of these codes.
    #[test]
    fn an_output_has_the_code_that_is_declared_beside_its_status() {
        let tool = tool(
            "method: GET, path: /x, params: {body_source: none}, \
             success: {status: [200], signal: Done}, failures: [\
             {status: [404, 410], signal: Failed, domain_error_code: gone}, \
             {status: [409], signal: Failed, domain_error_code: 1.50}, \
             {status: [500], signal: Failed, domain_error_code: null}]",
        );
        for (status, code) in [
            (200, ""),
            (404, "gone"),
            (410, "gone"),
            (409, "1.50"),
            (500, ""),
        ] {
            let end = RestEnd::Answered(RestAnswer {
                status,
                headers: vec![],
                body: vec![],
            });
            let decided = tool.decide(&StepLog::new(None), end);
            let output = json::parse(&decided.output).expect("JSON");
            assert_eq!(output["domain_error_code"], code, "{status}");
        }
    }

    #[test]
    fn an_end_the_operation_gives_no_signal_is_the_commands_failure() {
        let tool = with(
            LIMITS,
            "auth_ref: a, base_url: 'http://h:1'",
            "method: PATCH, path: /x, params: {body_source: none}",
        );
        let tool = tool.expect("a tool");
        let reason = || "the host's words".to_owned();
        for (end, want) in [
            (
                RestEnd::NoCredential,
                r#"auth_resolution: credential ref "TOKEN" is not resolved"#,
            ),
            (
                RestEnd::Denied {
                    url: "http://i/y".to_owned(),
                    denied: Denied::Host("i".to_owned()),
                },
                r#"network_policy: Patch "http://i/y": host "i" is not allowed"#,
            ),
            (
                RestEnd::NoAnswer { reason: reason() },
                "network_io: the host's words",
            ),
            (
                RestEnd::BrokenAnswer { reason: reason() },
                "response_mapping: the host's words",
            ),
            (
                RestEnd::TooLong,
                "size_limit: REST response exceeds configured max_response_bytes: limit 1048576",
            ),
        ] {
            let decided = tool.decide(&StepLog::new(None), end);
            assert_eq!(message(&decided), want);
        }
    }

    /// What st047-the-rest-client-and-compose-widened adds: auth `none`, the
    /// parameters from the previous result and from the explicit input, the
    /// bounds of a number, and a compensation (srd024-the-tool-kinds R5.2, R5.4,
    /// R5.5, R5.12). `tests/rest_applications` holds them to air-apparent's runs.
    mod rest_applications {
        use super::{LIMITS, RestConfigError, built, refused, tool, unsent, with};
        use crate::engine::json;

        /// The fields of operations that are refused, each with the reason.
        const REFUSED: &[(&str, &str)] = &[
            (
                "params: {query: {q: 1}, input_mapping: {q: $.q}}",
                r#"input_mapping "q" stands without a body_source"#,
            ),
            (
                "params: {body_source: previous_result, query: {q: 1}, \
                 input_mapping: {q: $from(seed).q}}",
                r#"input_mapping selector "$from(seed).q" must use the $. prefix"#,
            ),
            (
                "params: {body_source: previous_result, query: {q: 1}, input_mapping: {q: literal}}",
                r#"input_mapping selector "literal" must use the $. prefix"#,
            ),
            (
                "params: {body_source: previous_result, query: {q: 1}, input_mapping: {q: $.}}",
                r#"input_mapping selector "$." must use the $. prefix"#,
            ),
            (
                "params: {body_source: previous_result, query: {q: 1}, input_mapping: {q: [$.q]}}",
                r#"input_mapping selector "[\"$.q\"]" must use the $. prefix"#,
            ),
            (
                "params: {body_source: none, body_schema: {properties: {n: {minimum: x}}}}",
                r#"body_schema property "n" has a minimum that is no number"#,
            ),
            (
                "params: {body_source: none, body_schema: {properties: {n: {maximum: [1]}}}}",
                r#"body_schema property "n" has a maximum that is no number"#,
            ),
            (
                "params: {body_source: none}, compensation: {operation: undo, reason: r}",
                r#"compensation target "undo" is not defined in the same REST operation scope"#,
            ),
            (
                "params: {body_source: none}, compensation: {operation: o, reason: r, x: 1}",
                r#"compensation has an unknown field "x""#,
            ),
            (
                "params: {body_source: none}, compensation: {reason: r}",
                r#"field "compensation.operation" is missing or has another type"#,
            ),
            (
                "params: {body_source: none}, compensation: {operation: o, reason: [r]}",
                r#"field "compensation.reason" is missing or has another type"#,
            ),
            (
                "params: {body_source: none}, compensation: [o]",
                r#"field "compensation" is missing or has another type"#,
            ),
        ];

        #[test]
        fn the_fields_that_the_applications_have_refuse_as_srd024_states() {
            for (fields, reason) in REFUSED {
                let operation = format!("method: GET, path: /x, {fields}");
                assert_eq!(refused(LIMITS, "base_url: https://h", &operation), *reason);
            }
            let operation = "method: GET, path: /x, params: {body_source: none}";
            // air-apparent passes over the fields beside `none`, and caramel-oxide
            // refuses them.
            for (auth, field) in [("nt", "token_ref"), ("nh", "header")] {
                let fields = format!("base_url: https://h, auth_ref: {auth}");
                assert_eq!(
                    refused(LIMITS, &fields, operation),
                    format!("auth has an unknown field {field:?}")
                );
            }
            assert_eq!(
                with(LIMITS, "base_url: https://h, auth_ref: nc", operation),
                Err(RestConfigError::Field("auth.type"))
            );
        }

        #[test]
        fn auth_none_reads_no_credential() {
            let operation = "method: GET, path: /x, params: {body_source: none}";
            let tool = with(LIMITS, "base_url: http://h:1, auth_ref: n", operation);
            let request = built(&tool.expect("a tool"), "{}");
            assert_eq!(request.credential, None);
            assert!(request.headers.is_empty(), "{:?}", request.headers);
        }

        /// air-apparent v0.20261203.0 read these as srd024-the-tool-kinds R5.2
        /// states them.
        #[test]
        fn the_previous_result_gives_what_its_paths_lead_to() {
            let tool = tool(
                "method: POST, path: '/x/{p}', params: {body_source: previous_result, \
                 path: {p: {}}, body_schema: {required: [n], properties: {n: {type: integer}, \
                 v: {}}}, input_mapping: {p: $.deep.p, n: $.n, v: $.v}}, \
                 body: {n: '{{ params.n }}', v: ['{{ params.v }}']}, \
                 success: {status: [200], signal: Done}",
            );
            let request = built(
                &tool,
                r#"{"deep": {"p": "a b"}, "n": 5, "v": [0.5, 1, 2000]}"#,
            );
            assert_eq!(request.url, "http://h:1/x/a%20b");
            let body = request.body.as_deref().map(json::text);
            assert_eq!(body.as_deref(), Some(r#"{"n":5,"v":[[0.5,1,2000]]}"#));
            let request = built(&tool, r#"{"deep": {"p": "a"}, "n": 5}"#);
            let body = request.body.as_deref().map(json::text);
            assert_eq!(body.as_deref(), Some(r#"{"n":5,"v":[null]}"#));
            for (output, reason) in [
                (
                    r#"{"deep": {"p": "a"}}"#,
                    r#"request_rendering: body field "n" is required"#,
                ),
                (
                    r#"{"deep": {"p": "a"}, "n": null}"#,
                    r#"request_rendering: body field "n" must be integer"#,
                ),
                ("a text", r#"request_rendering: path param "p" is required"#),
            ] {
                assert_eq!(unsent(&tool, output), reason, "{output}");
            }
        }

        #[test]
        fn without_a_body_source_the_previous_output_is_the_parameters() {
            let tool = tool(
                "method: POST, path: '/x/{p}', params: {path: {p: {}}, \
                 body_schema: {properties: {a: {type: string}}}}, body: {a: ['{{ params.a }}']}, \
                 success: {status: [200], signal: Done}",
            );
            let request = built(&tool, r#"{"a": "y", "p": "x"}"#);
            assert_eq!(request.url, "http://h:1/x/x");
            let body = request.body.as_deref().map(json::text);
            assert_eq!(body.as_deref(), Some(r#"{"a":["y"]}"#));
            for (output, reason) in [
                (
                    r#"{"p": "x", "c": 1, "b": 2}"#,
                    r#"request_rendering: runtime param "b" is not declared"#,
                ),
                ("a text", r#"request_rendering: path param "p" is required"#),
            ] {
                assert_eq!(unsent(&tool, output), reason, "{output}");
            }
        }

        /// air-apparent v0.20261203.0 holds no value to `minimum` or `maximum`, and
        /// caramel-oxide does by the owner's decision of 2026-12-06
        /// (srd024-the-tool-kinds R5.4).
        #[test]
        fn a_number_is_held_to_its_bounds_after_each_type() {
            let tool = tool(
                "method: GET, path: /x, params: {body_source: previous_result, body_schema: \
                 {properties: {n: {type: integer, minimum: 1, maximum: 32}, \
                 f: {type: number, minimum: 1.5, maximum: 1e21}, s: {type: string, minimum: 3}}}, \
                 input_mapping: {n: $.n, f: $.f, s: $.s}}",
            );
            for output in [
                r#"{"n": 1}"#,
                r#"{"n": 32, "f": 1.5}"#,
                r#"{"f": 1e21, "s": "a"}"#,
            ] {
                built(&tool, output);
            }
            for (output, reason) in [
                (r#"{"n": 0}"#, r#"body field "n" must be at least 1"#),
                (r#"{"n": -1}"#, r#"body field "n" must be at least 1"#),
                (r#"{"n": 33}"#, r#"body field "n" must be at most 32"#),
                (r#"{"n": 1e300}"#, r#"body field "n" must be at most 32"#),
                (r#"{"n": 1.5}"#, r#"body field "n" must be integer"#),
                (r#"{"f": 1.4}"#, r#"body field "f" must be at least 1.5"#),
                (r#"{"f": 2e21}"#, r#"body field "f" must be at most 1e+21"#),
                (r#"{"n": 0, "s": 1}"#, r#"body field "s" must be string"#),
            ] {
                let reason = format!("request_rendering: {reason}");
                assert_eq!(unsent(&tool, output), reason, "{output}");
            }
        }

        /// Nothing runs a compensation (srd024-the-tool-kinds R5.12).
        #[test]
        fn a_compensation_changes_no_request() {
            let operation = "method: POST, path: /x, params: {body_source: none}, body: {a: 1}";
            let with_one =
                format!("{operation}, compensation: {{operation: o, reason: Undoes it.}}");
            assert_eq!(built(&tool(&with_one), "{}"), built(&tool(operation), "{}"));
        }
    }

    #[test]
    fn a_client_the_engine_cannot_follow_is_refused() {
        let operation = "method: GET, path: /x, params: {body_source: none}";
        let client = |client| refused(LIMITS, client, operation);
        assert_eq!(
            client("base_url: https://h/v3"),
            r#"base_url "https://h/v3" must be http:// or https:// and a host, with no path"#
        );
        assert_eq!(
            client("base_url: https://h, retry_ref: r"),
            r#"a client has an unknown field "retry_ref""#
        );
        assert_eq!(
            client("base_url: https://h, headers: {}"),
            r#"a client has an unknown field "headers""#
        );
        assert_eq!(
            with(LIMITS, "base_url: https://h, auth_ref: b", operation),
            Err(RestConfigError::Field("auth.type"))
        );
        assert_eq!(
            with(LIMITS, "base_url: https://h, auth_ref: d", operation),
            Err(RestConfigError::Field("auth"))
        );
        assert_eq!(
            refused("network: {}", "base_url: https://h", operation),
            r#"field "limits.timeout" is missing or has another type"#
        );
    }

    #[test]
    fn an_operation_the_engine_cannot_follow_is_refused() {
        for (fields, reason) in REFUSED {
            let operation = format!("method: GET, path: /x, {fields}");
            assert_eq!(refused(LIMITS, "base_url: https://h", &operation), *reason);
        }
        let path = "method: GET, path: '/x/{p}?q=1', params: {body_source: none, path: {p: {}}}";
        assert_eq!(
            refused(LIMITS, "base_url: https://h", path),
            r#"path "/x/{p}?q=1" must begin with a slash and be written as in a URL, with no . or .. escaped"#
        );
    }

    #[test]
    fn a_config_names_a_client_and_one_of_its_operations() {
        let made = |config: &str| {
            let config = json::parse(config).expect("JSON");
            RestTool::new("g", &config, &[]).map_err(|error| error.to_string())
        };
        for (config, reason) in [
            (
                r#"["rest_ref"]"#,
                r#"field "config" is missing or has another type"#,
            ),
            (
                r#"{"operation":"o"}"#,
                r#"field "rest_ref" is missing or has another type"#,
            ),
            (
                r#"{"rest_ref":"c"}"#,
                r#"field "operation" is missing or has another type"#,
            ),
            (
                r#"{"rest_ref":"c","operation":"o","x":1}"#,
                r#"config has an unknown field "x""#,
            ),
            (
                r#"{"rest_ref":"c","operation":"o"}"#,
                r#"no REST definition declares the client "c""#,
            ),
        ] {
            assert_eq!(made(config), Err(reason.to_owned()));
        }
    }
}
