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

//! A provider as its model dialect describes it: the body of a request, and
//! where the answer has its text, its tokens, and its native calls (R-MODEL-007,
//! srd024-the-tool-kinds R7.2, R7.5, R7.8).
//!
//! The checker holds a dialect to its shape. What is refused here is what a
//! request would have to leave out or an answer could not be read by.

use std::collections::BTreeMap;

use crate::model::{self, Dialect, Located};

use super::super::go;
use super::super::json::{self, Value};
use super::super::selector::at;
use super::config::ChatConfigError;
use super::native::NativeTools;
use super::template::{Part, Values};
use super::{Reply, Tokens, scan};

/// The auth type of a provider without a credential.
const NONE: &str = "none";
/// What begins a path into an answer.
const ANSWER: &str = "$.";
/// The signals a status can have, which the text of a failed call names.
const SIGNALS: [&str; 3] = [
    "ProviderUnauthorized",
    "ProviderThrottled",
    "ProviderUnavailable",
];

/// The slots of a body.
pub(super) const MODEL: &str = "model";
pub(super) const MESSAGES: &str = "messages";
pub(super) const TEMPERATURE: &str = "temperature";
pub(super) const SEED: &str = "seed";
pub(super) const NUM_CTX: &str = "num_ctx";
pub(super) const TOOLS: &str = "tools";
const SLOTS: [&str; 6] = [MODEL, MESSAGES, TEMPERATURE, SEED, NUM_CTX, TOOLS];

/// A provider that a request can be sent to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Provider {
    pub(super) name: String,
    pub(super) path: String,
    body: Part,
    /// The path of each value in an answer, below `$.`.
    text: String,
    text_required: bool,
    input_tokens: Option<String>,
    output_tokens: Option<String>,
    /// How it takes tools and gives calls, when its model is to use them.
    pub(super) native: Option<NativeTools>,
    /// The signal that a status has.
    failures: BTreeMap<u64, String>,
}

impl Provider {
    /// Reads a dialect.
    pub(super) fn new(dialect: &Dialect) -> Result<Self, ChatConfigError> {
        let missing = ChatConfigError::Dialect;
        let text = |text: &Option<Located<String>>, field| {
            let text = text.as_ref().map(|text| text.value.clone());
            text.filter(|text| !text.is_empty()).ok_or(missing(field))
        };
        let auth = dialect
            .auth
            .as_ref()
            .and_then(|auth| auth.value.get("type"));
        let auth = auth.and_then(|auth| auth.value.text());
        if auth != Some(NONE) {
            return Err(ChatConfigError::Auth(auth.unwrap_or_default().to_owned()));
        }
        let body = dialect.body.as_ref().map(|body| &body.value);
        let Some(declared @ model::Value::Mapping(_)) = body else {
            return Err(missing("body"));
        };
        let body = Part::parse(&json::declared(declared), &SLOTS)?;
        if body.places(MESSAGES) != 1 {
            return Err(ChatConfigError::Messages);
        }
        let native = dialect.native_tools.as_ref();
        if body.places(TOOLS) != usize::from(native.is_some()) {
            return Err(ChatConfigError::Tools);
        }
        let reply = dialect.response.as_ref().ok_or(missing("response"))?;
        let reply = &reply.value;
        Ok(Self {
            name: text(&dialect.provider_name, "provider_name")?,
            path: text(&dialect.path, "path")?,
            body,
            text: path(reply.text.as_ref(), "response.text")?.ok_or(missing("response.text"))?,
            text_required: reply.text_required.as_ref().is_some_and(|at| at.value),
            input_tokens: path(reply.input_tokens.as_ref(), "response.input_tokens")?,
            output_tokens: path(reply.output_tokens.as_ref(), "response.output_tokens")?,
            native: native
                .map(|native| NativeTools::new(&native.value))
                .transpose()?,
            failures: failures(dialect)?,
        })
    }

    /// Returns the body of a request with these values.
    pub(super) fn body(&self, values: &Values<'_>) -> String {
        self.body.filled(values)
    }

    /// Reads the body of an answer with the status 200, or returns the text of
    /// the step that fails (R7.5, R7.6).
    pub(super) fn read(&self, body: &[u8]) -> Result<Reply, String> {
        let name = &self.name;
        let written = json::text(body);
        if let Some(fault) = scan::fault(&written) {
            return Err(format!("decode {name} response: {fault}"));
        }
        let body = json::parse(&*written)
            .ok_or_else(|| format!("decode {name} response: a number or the depth is too great"))?;
        let native = self.native.as_ref();
        let call = native.and_then(|native| native.call(&written));
        let text = at(&body, &self.text)
            .and_then(Value::as_str)
            .unwrap_or_default();
        if self.text_required && text.is_empty() && call.is_none() {
            let path = &self.text;
            return Err(format!(
                "{name} response contains no text at {ANSWER}{path}"
            ));
        }
        let count = |path: &Option<String>| {
            let Some(path) = path else {
                return Ok(0);
            };
            match at(&body, path) {
                None => Ok(0),
                Some(Value::Number(number)) => Ok(json::whole(json::float(number))),
                Some(other) => Err(format!(
                    "{name} usage at {ANSWER}{path} is {}, not a number",
                    go::kind(other)
                )),
            }
        };
        Ok(Reply {
            text: text.to_owned(),
            call,
            tokens: Tokens {
                input: count(&self.input_tokens)?,
                output: count(&self.output_tokens)?,
            },
        })
    }

    /// Returns the signal that the dialect gives a status.
    pub(super) fn signal(&self, status: u16) -> Option<&str> {
        self.failures.get(&status.into()).map(String::as_str)
    }
}

/// Returns the path that a declared selector reads an answer by.
pub(super) fn path(
    declared: Option<&Located<String>>,
    field: &'static str,
) -> Result<Option<String>, ChatConfigError> {
    let Some(declared) = declared.filter(|path| !path.value.is_empty()) else {
        return Ok(None);
    };
    let path = declared.value.strip_prefix(ANSWER);
    let path = path.filter(|path| !path.is_empty());
    match path {
        Some(path) => Ok(Some(path.to_owned())),
        None => Err(ChatConfigError::Dialect(field)),
    }
}

/// Returns the signal of each status that the dialect maps.
fn failures(dialect: &Dialect) -> Result<BTreeMap<u64, String>, ChatConfigError> {
    let wrong = ChatConfigError::Dialect("failures");
    let mut failures = BTreeMap::new();
    for row in &dialect.failures {
        let row = &row.value;
        let signal = row.signal.as_ref().map(|signal| signal.value.as_str());
        let Some(signal) = signal.filter(|signal| SIGNALS.contains(signal)) else {
            return Err(wrong);
        };
        for status in &row.status {
            if failures.insert(status.value, signal.to_owned()).is_some() {
                return Err(wrong);
            }
        }
    }
    if failures.is_empty() {
        return Err(wrong);
    }
    Ok(failures)
}

#[cfg(test)]
mod tests {
    use super::{MESSAGES, MODEL, NUM_CTX, Provider, SEED, TEMPERATURE, TOOLS};
    use crate::engine::chat::{ChatConfigError, Reply, Tokens};
    use crate::model::{Body, map};

    const DIALECT: &str = "kind: llm-configuration
schema_version: 1
unit: d
provider_name: p
path: /v1/chat
auth: {type: none}
body: {z: '{{ params.messages }}', a: ['{{ params.model }}', '{{ params.num_ctx }}', 1.50, <], o: {n: '{{ params.num_ctx }}'}}
response: {text: $.choices.0.text, output_tokens: $.usage.out}
failures:
  - {status: [429], signal: ProviderThrottled}
";

    /// Returns the provider of the dialect with the first text replaced by the
    /// second.
    fn provider(from: &str, to: &str) -> Result<Provider, ChatConfigError> {
        assert!(DIALECT.contains(from), "{from}");
        let (document, _) = map("d.yaml", &DIALECT.replace(from, to)).into_parts();
        let Some(Body::Dialect(dialect)) = document.map(|document| document.body) else {
            panic!("{to} makes no dialect");
        };
        Provider::new(&dialect)
    }

    #[test]
    fn a_request_has_what_the_dialect_gives_it() {
        let provider = provider("", "").expect("a provider");
        let body = |num_ctx| {
            provider.body(&[
                (MODEL, Some(r#""m""#)),
                (MESSAGES, Some("[]")),
                (TEMPERATURE, Some("0")),
                (SEED, Some("42")),
                (NUM_CTX, num_ctx),
                (TOOLS, None),
            ])
        };
        let want = r#"{"a":["m",9,1.5,"\u003c"],"o":{"n":9},"z":[]}"#;
        assert_eq!(body(Some("9")), want);
        // What has no value is left out.
        let want = r#"{"a":["m",1.5,"\u003c"],"o":{},"z":[]}"#;
        assert_eq!(body(None), want);
        assert_eq!(provider.signal(429), Some("ProviderThrottled"));
        assert_eq!(provider.signal(500), None);
    }

    #[test]
    fn a_dialect_that_no_request_can_be_made_of_is_refused() {
        let slot = |text: &str| ChatConfigError::Slot(text.to_owned());
        for (from, to, want) in [
            ("'{{ params.messages }}'", "[]", ChatConfigError::Messages),
            (
                "{{ params.model }}",
                "{{ params.messages }}",
                ChatConfigError::Messages,
            ),
            (
                "{{ params.model }}",
                "a {{ params.model }}",
                slot("a {{ params.model }}"),
            ),
            (
                "{{ params.model }}",
                "{{ params.top }}",
                slot("{{ params.top }}"),
            ),
            (
                "$.choices.0.text",
                "$.",
                ChatConfigError::Dialect("response.text"),
            ),
            (
                "$.choices.0.text",
                "choices",
                ChatConfigError::Dialect("response.text"),
            ),
            (
                "type: none",
                "type: api_key, credential_env: K, header: X-K",
                ChatConfigError::Auth("api_key".to_owned()),
            ),
            (
                "ProviderThrottled",
                "Other",
                ChatConfigError::Dialect("failures"),
            ),
            ("[429]", "[429, 429]", ChatConfigError::Dialect("failures")),
            ("[429]", "[]", ChatConfigError::Dialect("failures")),
        ] {
            assert_eq!(provider(from, to), Err(want), "{to}");
        }
    }

    #[test]
    fn an_answer_is_read_where_the_dialect_says() {
        let read = |required: &str, body: &str| {
            let text = format!("{required}text: $");
            let provider = provider("text: $", &text).expect("a provider");
            provider.read(body.as_bytes())
        };
        let reply = |text: &str, output| {
            Ok(Reply {
                text: text.to_owned(),
                call: None,
                tokens: Tokens { input: 0, output },
            })
        };
        let answer = r#"{"choices": [{"text": "a<\ud83d"}], "usage": {"out": 3.9}}"#;
        assert_eq!(read("", answer), reply("a<\u{fffd}", 3));
        assert_eq!(read("", "[]"), reply("", 0));
        let required = "text_required: true, ";
        let none = "p response contains no text at $.choices.0.text";
        assert_eq!(
            read(required, r#"{"usage": {"out": "3"}}"#),
            Err(none.to_owned())
        );
        assert_eq!(read(required, answer), reply("a<\u{fffd}", 3));
        for (body, want) in [
            (
                r#"{"usage": {"out": "3"}}"#,
                "p usage at $.usage.out is string, not a number",
            ),
            ("", "decode p response: unexpected end of JSON input"),
            (
                "{} 1",
                "decode p response: invalid character '1' after top-level value",
            ),
            (
                "1e999",
                "decode p response: a number or the depth is too great",
            ),
        ] {
            assert_eq!(read("", body), Err(want.to_owned()), "{body}");
        }
    }
}
