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

//! Selectors, which read the output of an earlier step (R-MACH-009). The one
//! reading of their text and of their path, which the check component and the
//! engine share.

use std::fmt;

/// How a selector opens.
pub(super) const OPEN: &str = "$from(";

/// The path, or the end of one, that names a whole body.
const WHOLE: &str = "$";

/// The envelope's fields (R-TOOL-001), which a path's first segment names.
const BODY: &str = "body";
const SOURCE: &str = "source";
const REQUEST_ID: &str = "request_id";

/// A selector, `$from(label).path` or `$from(label:Signal).path` (R-MACH-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    /// The label of the step it reads.
    pub label: String,
    /// The signal it narrows the read to.
    pub signal: Option<String>,
    /// The field path into that step's output.
    pub path: Vec<String>,
}

/// What a selector's path reads of a step's message (srd023-the-run R3.3,
/// R3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part<'p> {
    /// The whole body.
    Whole,
    /// The envelope's `source`.
    Source,
    /// The envelope's `request_id`.
    RequestId,
    /// A field of the body, by its segments.
    Field(&'p [String]),
}

impl Selector {
    /// Parses a selector, or returns `None` when `text` is not one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let rest = text.strip_prefix(OPEN)?;
        let (inside, path) = rest.split_once(')')?;
        let (label, signal) = match inside.split_once(':') {
            Some((label, signal)) => (label, Some(signal)),
            None => (inside, None),
        };
        if !is_label(label) || signal.is_some_and(|signal| !is_label(signal)) {
            return None;
        }
        let path: Vec<String> = path
            .strip_prefix('.')?
            .split('.')
            .map(str::to_owned)
            .collect();
        if path.iter().any(String::is_empty) {
            return None;
        }
        Some(Self {
            label: label.to_owned(),
            signal: signal.map(str::to_owned),
            path,
        })
    }

    /// Returns what the path reads. A first segment `body` names the message's
    /// body, and the two other fields of the envelope are only a whole path.
    pub(crate) fn part(&self) -> Part<'_> {
        let is = |segment: &String, name| segment == name;
        match self.path.as_slice() {
            [only] if is(only, WHOLE) || is(only, BODY) => Part::Whole,
            [only] if is(only, SOURCE) => Part::Source,
            [only] if is(only, REQUEST_ID) => Part::RequestId,
            [first, only] if is(first, BODY) && is(only, WHOLE) => Part::Whole,
            [first, rest @ ..] if is(first, BODY) => Part::Field(rest),
            path => Part::Field(path),
        }
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{OPEN}{}", self.label)?;
        if let Some(signal) = &self.signal {
            write!(f, ":{signal}")?;
        }
        write!(f, ").{}", self.path.join("."))
    }
}

/// Returns the number of the array's element that a path's segment names, which
/// is counted from 0, or `None` when the segment can only name a field.
pub(crate) fn element(segment: &str) -> Option<usize> {
    // `usize` also reads `+0`, which is no element's number.
    let digits = segment.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| segment.parse().ok())?
}

/// Reports whether `text` is a label: non-empty, with no dot, parenthesis,
/// or white space.
pub(super) fn is_label(text: &str) -> bool {
    !text.is_empty()
        && !text
            .chars()
            .any(|c| c == '.' || c == '(' || c == ')' || c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selectors_parse_their_label_signal_and_path() {
        let text = "$from(plan:Planned).body.steps";
        let parsed = Selector::parse(text).expect("a selector");
        assert_eq!(parsed.label, "plan");
        assert_eq!(parsed.signal.as_deref(), Some("Planned"));
        assert_eq!(parsed.path, ["body", "steps"]);
        assert_eq!(parsed.to_string(), text);
        for text in [
            "pods",
            "$from(plan)",
            "$from(a.b).x",
            "$from().x",
            "$from(a).x..y",
        ] {
            assert!(Selector::parse(text).is_none(), "refuses {text:?}");
        }
    }

    #[test]
    fn a_path_names_the_envelope_or_a_field_of_the_body() {
        let path = |text: &str| Selector::parse(&format!("$from(a).{text}")).expect("a selector");
        for (text, want) in [
            ("$", Part::Whole),
            ("body", Part::Whole),
            ("body.$", Part::Whole),
            ("source", Part::Source),
            ("request_id", Part::RequestId),
            ("x.y", Part::Field(&["x".to_owned(), "y".to_owned()])),
            ("body.x", Part::Field(&["x".to_owned()])),
            ("body.body", Part::Field(&["body".to_owned()])),
            ("body.source", Part::Field(&["source".to_owned()])),
            (
                "source.x",
                Part::Field(&["source".to_owned(), "x".to_owned()]),
            ),
        ] {
            assert_eq!(path(text).part(), want, "{text}");
        }
    }

    #[test]
    fn an_element_is_named_by_digits_alone() {
        for (segment, want) in [("0", Some(0)), ("00", Some(0)), ("12", Some(12))] {
            assert_eq!(element(segment), want, "{segment}");
        }
        for segment in ["", "+0", "-1", "a", "1a", "99999999999999999999999"] {
            assert_eq!(element(segment), None, "{segment}");
        }
    }
}
