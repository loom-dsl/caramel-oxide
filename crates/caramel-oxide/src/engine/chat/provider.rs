// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A provider as its model dialect describes it: the body of a request, and
//! where the answer has its text and its tokens (R-MODEL-007,
//! srd024-the-tool-kinds R7.2, R7.5).
//!
//! The checker holds a dialect to its shape. What is refused here is what a
//! request would have to leave out or an answer could not be read by.

use std::collections::BTreeMap;

use crate::model::{self, Dialect, Located};

use super::super::json::{self, Value};
use super::super::selector::at;
use super::config::ChatConfigError;
use super::{Reply, Tokens, scan};

const OPEN: &str = "{{";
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

/// The values of a request, each as JSON. `num_ctx` may have none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Values {
    pub(super) model: String,
    pub(super) messages: String,
    pub(super) temperature: String,
    pub(super) seed: String,
    pub(super) num_ctx: Option<String>,
}

/// A value of a request, by the name a dialect gives its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Model,
    Messages,
    Temperature,
    Seed,
    NumCtx,
}

/// The text that stands in each place of a body.
const SLOTS: [(&str, Slot); 5] = [
    ("{{ params.model }}", Slot::Model),
    ("{{ params.messages }}", Slot::Messages),
    ("{{ params.temperature }}", Slot::Temperature),
    ("{{ params.seed }}", Slot::Seed),
    ("{{ params.num_ctx }}", Slot::NumCtx),
];

/// A part of a declared body.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    /// The JSON of a value that stands for itself.
    Literal(String),
    Slot(Slot),
    List(Vec<Part>),
    /// An object's fields, each with its name as JSON, sorted by name.
    Object(Vec<(String, Part)>),
}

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
        let mut messages = 0;
        let body = Part::parse(&json::declared(declared), &mut messages)?;
        if messages != 1 {
            return Err(ChatConfigError::Messages);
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
            failures: failures(dialect)?,
        })
    }

    /// Returns the body of a request with these values.
    pub(super) fn body(&self, values: &Values) -> String {
        self.body.json(values).unwrap_or_default()
    }

    /// Reads the body of an answer with the status 200, or returns the text of
    /// the step that fails (R7.5, R7.6).
    pub(super) fn read(&self, body: &[u8]) -> Result<Reply, String> {
        let name = &self.name;
        let body = json::text(body);
        if let Some(fault) = scan::fault(&body) {
            return Err(format!("decode {name} response: {fault}"));
        }
        let body = json::parse(&*body)
            .ok_or_else(|| format!("decode {name} response: a number or the depth is too great"))?;
        let text = at(&body, &self.text)
            .and_then(Value::as_str)
            .unwrap_or_default();
        if self.text_required && text.is_empty() {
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
                    json::kind(other)
                )),
            }
        };
        Ok(Reply {
            text: text.to_owned(),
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

impl Part {
    /// Reads a declared value, and counts the places of the messages. A text
    /// with a slot that is none of a request's values, or with one around
    /// which other text stands, is refused.
    fn parse(value: &Value, messages: &mut usize) -> Result<Self, ChatConfigError> {
        Ok(match value {
            Value::String(text) => {
                let mut slots = SLOTS.into_iter();
                match slots.find(|(written, _)| written == text) {
                    Some((_, slot)) => {
                        *messages += usize::from(slot == Slot::Messages);
                        Self::Slot(slot)
                    }
                    None if text.contains(OPEN) => {
                        return Err(ChatConfigError::Slot(text.clone()));
                    }
                    None => Self::Literal(json::quoted(text)),
                }
            }
            Value::Array(items) => {
                let parts = items.iter().map(|item| Self::parse(item, messages));
                Self::List(parts.collect::<Result<_, _>>()?)
            }
            Value::Object(fields) => {
                let fields: BTreeMap<_, _> = fields.iter().collect();
                let parts = fields
                    .into_iter()
                    .map(|(name, field)| Ok((json::quoted(name), Self::parse(field, messages)?)));
                Self::Object(parts.collect::<Result<_, ChatConfigError>>()?)
            }
            value => Self::Literal(json::exact(value)),
        })
    }

    /// Writes the JSON with the values in their places, or nothing for a place
    /// without a value, which is then left out of what holds it.
    fn json(&self, values: &Values) -> Option<String> {
        Some(match self {
            Self::Literal(json) => json.clone(),
            Self::Slot(Slot::Model) => values.model.clone(),
            Self::Slot(Slot::Messages) => values.messages.clone(),
            Self::Slot(Slot::Temperature) => values.temperature.clone(),
            Self::Slot(Slot::Seed) => values.seed.clone(),
            Self::Slot(Slot::NumCtx) => return values.num_ctx.clone(),
            Self::List(parts) => {
                let parts: Vec<String> =
                    parts.iter().filter_map(|part| part.json(values)).collect();
                format!("[{}]", parts.join(","))
            }
            Self::Object(parts) => {
                let parts = parts.iter();
                let parts: Vec<String> = parts
                    .filter_map(|(name, part)| Some(format!("{name}:{}", part.json(values)?)))
                    .collect();
                format!("{{{}}}", parts.join(","))
            }
        })
    }
}

/// Returns the path that a declared selector reads an answer by.
fn path(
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
    use super::{Provider, Values};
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
        let mut values = Values {
            model: r#""m""#.to_owned(),
            messages: "[]".to_owned(),
            temperature: "0".to_owned(),
            seed: "42".to_owned(),
            num_ctx: Some("9".to_owned()),
        };
        let provider = provider("", "").expect("a provider");
        let body = provider.body(&values);
        assert_eq!(body, r#"{"a":["m",9,1.5,"\u003c"],"o":{"n":9},"z":[]}"#);
        // What has no value is left out.
        values.num_ctx = None;
        let body = provider.body(&values);
        assert_eq!(body, r#"{"a":["m",1.5,"\u003c"],"o":{},"z":[]}"#);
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
            let text = text.to_owned();
            let tokens = Tokens { input: 0, output };
            Ok(Reply { text, tokens })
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
