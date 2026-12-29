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

//! Selectors, which read the output of an earlier step (srd023-the-run R3).

use thiserror::Error;

use crate::model;

use super::json::{self, Value};
use super::log::StepLog;

/// What a selector opens with that names its step.
pub(super) const FROM: &str = "$from(";
const PREVIOUS: &str = "$.";
const WHOLE: &str = "$";
/// The envelope's fields that a body may have one of the same name of.
const SOURCE: &str = "source";
const REQUEST_ID: &str = "request_id";
/// The one field of the object that stands for an output that is none.
const OUTPUT: &str = "output";

/// A text that opens as a selector does and is none.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0:?} must be a $from(label).path or $.path selector")]
pub struct Malformed(pub String);

/// Why a selector read nothing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReadError {
    /// No step carries the label.
    #[error("selector {selector:?}: no prior step labeled {label:?}")]
    NoStep {
        /// The selector, as it is written.
        selector: String,
        /// The label it names.
        label: String,
    },
    /// The path leads to nothing.
    #[error("selector {selector:?}: path {path:?} not found in step {label:?} output")]
    NotFound {
        /// The selector, as it is written.
        selector: String,
        /// The path, without the envelope's `body`.
        path: String,
        /// The label of the step that was read.
        label: String,
    },
    /// The path names a field, and the output has none.
    #[error("selector {selector:?}: step {label:?} output is not a JSON object")]
    NotObject {
        /// The selector, as it is written.
        selector: String,
        /// The label of the step that was read.
        label: String,
    },
    /// A `$.path` leads to nothing in the output of the step that ended last.
    #[error("operand {selector:?} did not resolve against the previous result")]
    NotInPrevious {
        /// The selector, as it is written.
        selector: String,
    },
}

impl ReadError {
    /// Says whether the value is absent, which an optional read allows. An
    /// output that is no JSON object is a fault for an optional read too.
    #[must_use]
    pub fn is_absent(&self) -> bool {
        match self {
            Self::NoStep { .. } | Self::NotFound { .. } | Self::NotInPrevious { .. } => true,
            Self::NotObject { .. } => false,
        }
    }
}

/// What a selector read.
#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    /// A whole output, as the bytes it is.
    Output(Vec<u8>),
    /// A value in an output.
    Value(Value),
}

impl Read {
    /// Returns it as plain text (srd023-the-run R3.7), a whole output byte for
    /// byte.
    #[must_use]
    pub fn plain(&self) -> Vec<u8> {
        match self {
            Self::Output(bytes) => bytes.clone(),
            Self::Value(value) => json::plain(value).into_bytes(),
        }
    }

    /// Returns it as a value, a whole output as the text [`json::text`] reads.
    #[must_use]
    pub fn value(&self) -> Value {
        match self {
            Self::Output(bytes) => json::text(bytes).into(),
            Self::Value(value) => value.clone(),
        }
    }
}

/// The step a selector addresses, and what it reads there.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reads {
    Labelled {
        label: String,
        signal: Option<String>,
        part: Part,
    },
    /// A path into the output of the step that ended last.
    Previous(String),
}

/// What a `$from` selector reads of a step's message.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Whole,
    Source,
    Field(String),
}

impl From<model::Part<'_>> for Part {
    fn from(part: model::Part<'_>) -> Self {
        match part {
            model::Part::Whole => Self::Whole,
            model::Part::Source => Self::Source,
            model::Part::RequestId => Self::Field(REQUEST_ID.to_owned()),
            model::Part::Field(path) => Self::Field(path.join(".")),
        }
    }
}

/// A parsed selector: `$from(label).path`, `$from(label:Signal).path`, or
/// `$.path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    text: String,
    reads: Reads,
}

impl Selector {
    /// Parses `text`, or returns `None` when it opens as no selector does and
    /// stands for itself (srd023-the-run R3.5).
    ///
    /// # Errors
    ///
    /// Returns the text when it opens as a selector and is none.
    pub fn parse(text: &str) -> Result<Option<Self>, Malformed> {
        let selector = if text.starts_with(FROM) {
            Self::labelled(text)
        } else if let Some(path) = text.strip_prefix(PREVIOUS) {
            path.split('.').all(|name| !name.is_empty()).then(|| Self {
                text: text.to_owned(),
                reads: Reads::Previous(path.to_owned()),
            })
        } else {
            return Ok(None);
        };
        selector.map(Some).ok_or_else(|| Malformed(text.to_owned()))
    }

    /// Parses a `$from(label).path` selector, or returns `None` when `text` is
    /// any other text, a `$.path` among them.
    #[must_use]
    pub fn labelled(text: &str) -> Option<Self> {
        Some(Self::declared(&model::Selector::parse(text)?))
    }

    /// Parses a `$from(label)` without a path, which reads the step's whole
    /// output as `$from(label).$` does, and keeps it as it is written. It is a
    /// selector in `user_prompt_from` alone (srd024-the-tool-kinds R7.13).
    pub(super) fn whole(text: &str) -> Option<Self> {
        let selector = Self::labelled(&format!("{text}.{WHOLE}"))?;
        Some(Self {
            text: text.to_owned(),
            ..selector
        })
    }

    /// Creates the selector that a declaration holds, as it is written there.
    pub(super) fn declared(selector: &model::Selector) -> Self {
        Self {
            text: selector.to_string(),
            reads: Reads::Labelled {
                label: selector.label.clone(),
                signal: selector.signal.clone(),
                part: selector.part().into(),
            },
        }
    }

    /// Parses a `$.path` selector and returns it with its path, or returns
    /// `None` when `text` is any other text.
    pub(super) fn previous(text: &str) -> Option<(String, Self)> {
        let path = text.strip_prefix(PREVIOUS)?.to_owned();
        Some((path, Self::parse(text).ok()??))
    }

    /// Returns the selector as it is written.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Reads the value from the steps of `log`.
    ///
    /// # Errors
    ///
    /// Returns why there is no value: no such step, no such path, or a field of
    /// an output that is no JSON object.
    pub fn read(&self, log: &StepLog) -> Result<Read, ReadError> {
        self.read_with(log, body)
    }

    /// Reads a predicate's operand, as [`read`](Self::read) does, but for a
    /// `$.path` into an output that is no JSON object. That output is then the
    /// field `output` of one.
    pub(super) fn read_operand(&self, log: &StepLog) -> Result<Read, ReadError> {
        self.read_with(log, |output| {
            body(output).or_else(|| Some(Value::from_iter([(OUTPUT, json::text(output))])))
        })
    }

    fn read_with(
        &self,
        log: &StepLog,
        previous: impl FnOnce(&[u8]) -> Option<Value>,
    ) -> Result<Read, ReadError> {
        match &self.reads {
            Reads::Labelled {
                label,
                signal,
                part,
            } => self.read_step(log, label, signal.as_deref(), part),
            Reads::Previous(path) => {
                let body = log.last().and_then(|step| previous(&step.output));
                let value = match path.as_str() {
                    WHOLE => body,
                    path => body.and_then(|body| at(&body, path).cloned()),
                };
                let selector = self.text.clone();
                value
                    .map(Read::Value)
                    .ok_or(ReadError::NotInPrevious { selector })
            }
        }
    }

    fn read_step(
        &self,
        log: &StepLog,
        label: &str,
        signal: Option<&str>,
        part: &Part,
    ) -> Result<Read, ReadError> {
        let Some(step) = log.newest(label, signal) else {
            return Err(ReadError::NoStep {
                selector: self.text.clone(),
                label: label.to_owned(),
            });
        };
        let path = match part {
            Part::Whole => return Ok(Read::Output(step.output.clone())),
            Part::Source => SOURCE,
            Part::Field(path) => path,
        };
        let body = body(&step.output);
        if let Some(value) = body.as_ref().and_then(|body| at(body, path)) {
            return Ok(Read::Value(value.clone()));
        }
        let selector = self.text.clone();
        let label = label.to_owned();
        match (part, body) {
            // A field of the body goes before the envelope's of its name. The
            // envelope's `request_id` is there in a request-reply exchange
            // alone, so outside one it is a field like any other.
            (Part::Source, _) => Ok(Read::Value(label.into())),
            (_, None) if path != REQUEST_ID => Err(ReadError::NotObject { selector, label }),
            _ => Err(ReadError::NotFound {
                selector,
                path: path.to_owned(),
                label,
            }),
        }
    }
}

/// Returns the message body an output holds, or `None` when it has no fields to
/// read. A null has none either, and reads as a body without any.
fn body(output: &[u8]) -> Option<Value> {
    json::parse(output).filter(|body| body.is_object() || body.is_null())
}

/// Returns the value `path` leads to in `value`, its segments separated by dots.
#[must_use]
pub fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.')
        .try_fold(value, |value, segment| match value {
            Value::Object(fields) => fields.get(segment),
            Value::Array(items) => items.get(model::element(segment)?),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
        })
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::super::log::{LogStep, StepLog};
    use super::{Malformed, Selector};

    fn step(tool: &str, label: Option<&str>, signal: &str, output: &str) -> LogStep {
        LogStep {
            tool: tool.to_owned(),
            label: label.map(str::to_owned),
            signal: signal.to_owned(),
            output: output.into(),
        }
    }

    fn read(log: &StepLog, text: &str) -> String {
        let selector = Selector::parse(text).expect("well formed");
        match selector.expect("a selector").read(log) {
            Ok(read) => json::json(&read.value()),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_path_reads_the_message_body_and_body_names_the_envelope() {
        let log = StepLog::new(Some(
            br#"{"body": {"x": 1}, "x": 2, "a": [7, {"b": null}]}"#,
        ));
        for (text, want) in [
            ("$from(seed).x", "2"),
            ("$from(seed).body.x", "2"),
            ("$from(seed).body.body.x", "1"),
            ("$from(seed).a.0", "7"),
            ("$from(seed).a.1.b", "null"),
            ("$from(seed).a.00", "7"),
            ("$from(seed).source", r#""seed""#),
            ("$.x", "2"),
            ("$.body.x", "1"),
            ("$.a.0", "7"),
        ] {
            assert_eq!(read(&log, text), want, "{text}");
        }
        let whole = read(&log, "$from(seed).$");
        assert_eq!(read(&log, "$from(seed).body"), whole);
        assert_eq!(read(&log, "$from(seed).body.$"), whole);
        assert!(whole.contains(r#"{\"body\": {\"x\": 1}"#), "{whole}");
    }

    #[test]
    fn a_read_that_fails_says_what_agent_kernel_says() {
        let log = StepLog::new(Some(b"hello text\n"));
        let object = StepLog::new(Some(br#"{"a": "x", "l": [1]}"#));
        let null = StepLog::new(Some(b" null\n"));
        for (log, text, want) in [
            (
                &StepLog::new(None),
                "$from(seed).x",
                r#"selector "$from(seed).x": no prior step labeled "seed""#,
            ),
            (
                &log,
                "$from(seed).x",
                r#"selector "$from(seed).x": step "seed" output is not a JSON object"#,
            ),
            (
                &null,
                "$from(seed).x",
                r#"selector "$from(seed).x": path "x" not found in step "seed" output"#,
            ),
            (
                &log,
                "$from(seed).request_id",
                r#"selector "$from(seed).request_id": path "request_id" not found in step "seed" output"#,
            ),
            (
                &log,
                "$.output",
                r#"operand "$.output" did not resolve against the previous result"#,
            ),
            (
                &null,
                "$.output",
                r#"operand "$.output" did not resolve against the previous result"#,
            ),
            (&null, "$.$", "null"),
            (
                &object,
                "$from(seed).a.b",
                r#"selector "$from(seed).a.b": path "a.b" not found in step "seed" output"#,
            ),
            (
                &object,
                "$from(seed).body.z",
                r#"selector "$from(seed).body.z": path "z" not found in step "seed" output"#,
            ),
            (
                &object,
                "$from(seed).l.+0",
                r#"selector "$from(seed).l.+0": path "l.+0" not found in step "seed" output"#,
            ),
            (
                &object,
                "$from(seed).request_id",
                r#"selector "$from(seed).request_id": path "request_id" not found in step "seed" output"#,
            ),
            (
                &object,
                "$.body.a",
                r#"operand "$.body.a" did not resolve against the previous result"#,
            ),
            (
                &log,
                "$.a",
                r#"operand "$.a" did not resolve against the previous result"#,
            ),
        ] {
            assert_eq!(read(log, text), want);
        }
    }

    #[test]
    fn the_request_is_the_step_seed_and_an_empty_one_is_too() {
        for (request, whole, field) in [
            (
                None,
                r#"selector "$from(seed).$": no prior step labeled "seed""#,
                r#"selector "$from(seed).n": no prior step labeled "seed""#,
            ),
            (
                Some(""),
                r#""""#,
                r#"selector "$from(seed).n": step "seed" output is not a JSON object"#,
            ),
            (
                Some("n: 1\n"),
                r#""n: 1\n""#,
                r#"selector "$from(seed).n": step "seed" output is not a JSON object"#,
            ),
            (Some(r#"{"n": 1}"#), r#""{\"n\": 1}""#, "1"),
        ] {
            let log = StepLog::new(request.map(str::as_bytes));
            assert_eq!(read(&log, "$from(seed).$"), whole, "{request:?}");
            assert_eq!(read(&log, "$from(seed).n"), field, "{request:?}");
        }
    }

    #[test]
    fn a_label_addresses_the_newest_step_by_its_label_or_its_tool() {
        let mut log = StepLog::new(Some(b""));
        log.push(step("a", Some("l"), "ToolDone", "one"));
        log.push(step("b", Some("l"), "ToolFailed", r#"{"n": 2}"#));
        for (text, want) in [
            ("$from(l).n", "2"),
            ("$from(l:ToolDone).$", r#""one""#),
            ("$from(a).$", r#""one""#),
            ("$from(a).source", r#""a""#),
            ("$.n", "2"),
            ("$.$", r#"{"n":2}"#),
        ] {
            assert_eq!(read(&log, text), want, "{text}");
        }
    }

    #[test]
    fn a_bound_element_is_read_by_its_name_and_is_never_the_last_step() {
        let mut log = StepLog::new(Some(br#"{"n": 1}"#));
        log.bind(Some(step("it", None, "Seed", r#"{"n": 2}"#)));
        assert_eq!(read(&log, "$from(it).n"), "2");
        assert_eq!(read(&log, "$.n"), "1");
        log.bind(None);
        assert_eq!(
            read(&log, "$from(it).n"),
            r#"selector "$from(it).n": no prior step labeled "it""#
        );
    }

    #[test]
    fn a_body_s_own_field_goes_before_the_envelope_s() {
        let log = StepLog::new(Some(br#"{"source": "s", "request_id": "r"}"#));
        assert_eq!(read(&log, "$from(seed).source"), r#""s""#);
        assert_eq!(read(&log, "$from(seed).request_id"), r#""r""#);
    }

    #[test]
    fn a_whole_output_is_read_byte_for_byte() {
        let log = StepLog::new(Some(b"a\xffb\n"));
        let whole = Selector::labelled("$from(seed).$").expect("a selector");
        let read = whole.read(&log).expect("an output");
        assert_eq!(read.plain(), b"a\xffb\n");
        assert_eq!(read.value(), json::Value::from("a\u{fffd}b\n"));
    }

    #[test]
    fn a_text_without_a_selector_stands_for_itself() {
        for text in ["literal", "x $from(seed).v y", "$param(x)", "$from", "$x"] {
            assert_eq!(Selector::parse(text), Ok(None), "{text}");
        }
    }

    #[test]
    fn a_text_that_opens_as_a_selector_has_to_be_one() {
        for text in [
            "$from(seed)",
            "$from(seed).",
            "$from(seed)..x",
            "$from().x",
            "$from(seed:).x",
            "$from(a b).x",
            "$.",
            "$..x",
            "$.x.",
        ] {
            let refused = Err(Malformed(text.to_owned()));
            assert_eq!(Selector::parse(text), refused, "{text}");
        }
        assert!(Selector::labelled("$.x").is_none());
    }
}
