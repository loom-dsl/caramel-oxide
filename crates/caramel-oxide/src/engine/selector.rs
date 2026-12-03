// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Selectors, which read the output of an earlier step (srd023-the-run R3).

use thiserror::Error;

use super::json::{self, Value};
use super::log::{LogStep, StepLog};

const FROM: &str = "$from(";
const PREVIOUS: &str = "$.";
const WHOLE: &str = "$";
/// The envelope's fields (R-TOOL-001), which a path's first segment names.
const BODY: &str = "body";
const SOURCE: &str = "source";
const REQUEST_ID: &str = "request_id";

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
}

impl ReadError {
    /// Says whether the value is absent, which an optional read allows. An
    /// output that is no JSON object is a fault for an optional read too.
    #[must_use]
    pub fn is_absent(&self) -> bool {
        match self {
            Self::NoStep { .. } | Self::NotFound { .. } => true,
            Self::NotObject { .. } => false,
        }
    }
}

/// What a selector reads of the step it addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Whole,
    Source,
    RequestId,
    Field(String),
}

/// A parsed selector: `$from(label).path`, `$from(label:Signal).path`, or
/// `$.path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    text: String,
    label: Option<String>,
    signal: Option<String>,
    part: Part,
}

impl Selector {
    /// Parses `text`, or returns `None` when it is no selector and stands for
    /// itself (srd023-the-run R3.5).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (label, signal, path) = if let Some(rest) = text.strip_prefix(FROM) {
            let (address, path) = rest.split_once(").")?;
            let (label, signal) = match address.split_once(':') {
                Some((label, signal)) => (label, Some(signal.to_owned())),
                None => (address, None),
            };
            (Some(label.to_owned()), signal, path)
        } else {
            (None, None, text.strip_prefix(PREVIOUS)?)
        };
        Some(Self {
            text: text.to_owned(),
            label,
            signal,
            part: part(path),
        })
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
    pub fn read(&self, log: &StepLog) -> Result<Value, ReadError> {
        let label = self.label.as_deref();
        let step = match label {
            Some(label) => log.newest(label, self.signal.as_deref()),
            None => log.last(),
        };
        let Some(step) = step else {
            return Err(ReadError::NoStep {
                selector: self.text.clone(),
                label: label.unwrap_or_default().to_owned(),
            });
        };
        match &self.part {
            Part::Whole => Ok(Value::String(step.output.clone())),
            Part::Source => Ok(Value::String(step.source().to_owned())),
            Part::RequestId => Ok(Value::Null),
            Part::Field(path) => self.field(step, label.unwrap_or(step.source()), path),
        }
    }

    fn field(&self, step: &LogStep, label: &str, path: &str) -> Result<Value, ReadError> {
        let Some(body) = json::parse(&step.output).filter(Value::is_object) else {
            return Err(ReadError::NotObject {
                selector: self.text.clone(),
                label: label.to_owned(),
            });
        };
        at(&body, path).cloned().ok_or_else(|| ReadError::NotFound {
            selector: self.text.clone(),
            path: path.to_owned(),
            label: label.to_owned(),
        })
    }
}

/// Returns the value `path` leads to in `value`, its segments separated by dots.
#[must_use]
pub fn at<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.')
        .try_fold(value, |value, segment| match value {
            Value::Object(fields) => fields.get(segment),
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => None,
        })
}

fn part(path: &str) -> Part {
    match path {
        WHOLE | BODY => Part::Whole,
        SOURCE => Part::Source,
        REQUEST_ID => Part::RequestId,
        _ => match path.split_once('.') {
            Some((BODY, WHOLE)) => Part::Whole,
            Some((BODY, rest)) => Part::Field(rest.to_owned()),
            _ => Part::Field(path.to_owned()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::super::log::{LogStep, StepLog};
    use super::Selector;

    fn step(tool: &str, label: Option<&str>, signal: &str, output: &str) -> LogStep {
        LogStep {
            tool: tool.to_owned(),
            label: label.map(str::to_owned),
            signal: signal.to_owned(),
            output: output.to_owned(),
        }
    }

    fn read(log: &StepLog, text: &str) -> String {
        match Selector::parse(text).expect("a selector").read(log) {
            Ok(value) => json::json(&value),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_path_reads_the_message_body_and_body_names_the_envelope() {
        let log = StepLog::new(Some(r#"{"body": {"x": 1}, "x": 2, "a": [7, {"b": null}]}"#));
        for (text, want) in [
            ("$from(seed).x", "2"),
            ("$from(seed).body.x", "2"),
            ("$from(seed).body.body.x", "1"),
            ("$from(seed).a.0", "7"),
            ("$from(seed).a.1.b", "null"),
            ("$from(seed).source", r#""seed""#),
            ("$from(seed).request_id", "null"),
            ("$.x", "2"),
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
        let log = StepLog::new(Some("hello text\n"));
        let object = StepLog::new(Some(r#"{"a": "x"}"#));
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
                &object,
                "$from(seed).a.b",
                r#"selector "$from(seed).a.b": path "a.b" not found in step "seed" output"#,
            ),
            (
                &object,
                "$from(seed).body.z",
                r#"selector "$from(seed).body.z": path "z" not found in step "seed" output"#,
            ),
        ] {
            assert_eq!(read(log, text), want);
        }
    }

    #[test]
    fn a_label_addresses_the_newest_step_by_its_label_or_its_tool() {
        let mut log = StepLog::new(Some(""));
        log.push(step("a", Some("l"), "ToolDone", "one"));
        log.push(step("b", Some("l"), "ToolFailed", "two"));
        for (text, want) in [
            ("$from(l).$", r#""two""#),
            ("$from(l:ToolDone).$", r#""one""#),
            ("$from(a).$", r#""one""#),
            ("$.$", r#""two""#),
        ] {
            assert_eq!(read(&log, text), want, "{text}");
        }
    }

    #[test]
    fn a_text_without_a_selector_stands_for_itself() {
        for text in ["literal", "x $from(seed).v y", "$param(x)", "$instance"] {
            assert_eq!(Selector::parse(text), None, "{text}");
        }
    }
}
