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

//! Where each field came from, and the values the model keeps as written.

use std::fmt;
use std::sync::Arc;

use crate::finding::{Finding, NodePath, Statement};
use crate::syntax::Span;

/// The plain scalars YAML's core schema reads as null.
const NULLS: [&str; 5] = ["", "~", "null", "Null", "NULL"];

/// The plain scalars YAML's core schema reads as true.
const TRUES: [&str; 3] = ["true", "True", "TRUE"];

/// The plain scalars YAML's core schema reads as false.
const FALSES: [&str; 3] = ["false", "False", "FALSE"];

/// The plain scalars YAML's core schema reads as a number that is not finite,
/// without their sign.
const NOT_FINITE: [&str; 6] = [".inf", ".Inf", ".INF", ".nan", ".NaN", ".NAN"];

/// A field of the model, with the file, the span, and the node path it was
/// written at, so a finding about it can point at its source
/// (srd018-the-verdict R2.3, R2.4).
///
/// A composed machine and an expanded unit hold fields of several files, and
/// each field names its own.
#[derive(Clone, PartialEq, Eq)]
pub struct Located<T> {
    /// The field's value.
    pub value: T,
    /// The resolved path of the document the field was written in.
    pub file: Arc<str>,
    /// The span of the node the value was read from.
    pub span: Span,
    /// The path from the document's root to that node.
    pub node: NodePath,
}

/// A value the model holds as written because no statement gives it a kind
/// of its own here: a compose argument, a builtin's `config`, an exec tool's
/// `argv`, an expectation's refinement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A scalar.
    Scalar(Scalar),
    /// A sequence's items.
    Sequence(Vec<Located<Value>>),
    /// A mapping's entries, each a keyname and its value.
    Mapping(Vec<(Located<String>, Located<Value>)>),
    /// An alias, which R-INTRO-005 refuses, by its anchor's name.
    Alias(String),
}

/// A scalar's text, and what YAML's core schema reads the text as, which
/// tells `1` from `"1"`.
#[derive(Clone, PartialEq, Eq)]
pub struct Scalar {
    /// The text, after quoting, escapes, and folding.
    pub text: String,
    /// What the core schema reads it as.
    pub kind: ScalarKind,
}

/// What YAML's core schema reads a scalar as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarKind {
    /// Null, an empty plain scalar among them.
    Null,
    /// A boolean.
    Boolean,
    /// An integer: decimal, `0o` octal, or `0x` hexadecimal.
    Integer,
    /// A number that is no integer.
    Float,
    /// Text: every quoted scalar, and a plain one of no other kind.
    Text,
}

impl<T> Located<T> {
    pub(crate) fn new(value: T, file: &Arc<str>, span: Span, node: NodePath) -> Self {
        let file = Arc::clone(file);
        Self {
            value,
            file,
            span,
            node,
        }
    }

    /// Returns `value` located where this field is.
    pub(crate) fn with<U>(&self, value: U) -> Located<U> {
        Located::new(value, &self.file, self.span, self.node.clone())
    }

    /// Builds a finding of `statement` about the field, in the file it was
    /// written in.
    pub(crate) fn finding(&self, statement: Statement, message: String) -> Finding {
        Finding::new(statement, &self.file, self.span, self.node.clone(), message)
    }
}

impl Value {
    /// Returns the text of a scalar.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Scalar(scalar) => Some(&scalar.text),
            _ => None,
        }
    }

    /// Returns the integer a scalar is, when it is one that fits.
    #[must_use]
    pub fn integer(&self) -> Option<i64> {
        match self {
            Self::Scalar(scalar) if scalar.kind == ScalarKind::Integer => integer(&scalar.text),
            _ => None,
        }
    }

    /// Returns the boolean a scalar is, when it is one.
    #[must_use]
    pub fn boolean(&self) -> Option<bool> {
        match self {
            Self::Scalar(scalar) if scalar.kind == ScalarKind::Boolean => {
                Some(TRUES.contains(&scalar.text.as_str()))
            }
            _ => None,
        }
    }

    /// Returns the items of a sequence, none for any other value.
    #[must_use]
    pub fn items(&self) -> &[Located<Value>] {
        match self {
            Self::Sequence(items) => items,
            _ => &[],
        }
    }

    /// Returns the entries of a mapping, none for any other value.
    #[must_use]
    pub fn entries(&self) -> &[(Located<String>, Located<Value>)] {
        match self {
            Self::Mapping(entries) => entries,
            _ => &[],
        }
    }

    /// Returns the value a mapping holds at `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Located<Value>> {
        self.entries()
            .iter()
            .find(|(name, _)| name.value == key)
            .map(|(_, value)| value)
    }
}

impl ScalarKind {
    /// Returns what the core schema reads a plain scalar's `text` as.
    pub(super) fn of_plain(text: &str) -> Self {
        let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
        if NULLS.contains(&text) {
            Self::Null
        } else if TRUES.contains(&text) || FALSES.contains(&text) {
            Self::Boolean
        } else if is_integer(text, unsigned) {
            Self::Integer
        } else if NOT_FINITE.contains(&unsigned) || is_float(unsigned) {
            Self::Float
        } else {
            Self::Text
        }
    }
}

/// Reports whether `text` is an integer of the core schema; only a decimal
/// one takes a sign, and `unsigned` is the text without it.
fn is_integer(text: &str, unsigned: &str) -> bool {
    let digits = |digits: &str, radix| {
        !digits.is_empty() && digits.chars().all(|digit| digit.is_digit(radix))
    };
    text.strip_prefix("0o").is_some_and(|rest| digits(rest, 8))
        || text.strip_prefix("0x").is_some_and(|rest| digits(rest, 16))
        || digits(unsigned, 10)
}

/// Reports whether `text` is a finite number in the core schema's decimal
/// form, which is Rust's own but for the words Rust also reads.
fn is_float(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_digit() || first == '.')
        && text.parse::<f64>().is_ok()
}

fn integer(text: &str) -> Option<i64> {
    if let Some(octal) = text.strip_prefix("0o") {
        return i64::from_str_radix(octal, 8).ok();
    }
    if let Some(hex) = text.strip_prefix("0x") {
        return i64::from_str_radix(hex, 16).ok();
    }
    text.parse().ok()
}

/// Writes the value, then its span as lines and columns and its node path.
/// The file is left out: it is the document's in all but composed structure.
impl<T: fmt::Debug> fmt::Debug for Located<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "{:#?}", self.value)?;
        } else {
            write!(f, "{:?}", self.value)?;
        }
        let (start, end) = (self.span.start(), self.span.end());
        write!(
            f,
            " @ {}:{}-{}:{} {}",
            start.line(),
            start.column(),
            end.line(),
            end.column(),
            self.node
        )
    }
}

/// Writes text quoted, and a scalar of any other kind bare with its kind.
impl fmt::Debug for Scalar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ScalarKind::Text => write!(f, "{:?}", self.text),
            kind => write!(f, "{} as {kind:?}", self.text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_scalars_take_the_core_schema_s_kinds() {
        let cases = [
            ("", ScalarKind::Null),
            ("~", ScalarKind::Null),
            ("TRUE", ScalarKind::Boolean),
            ("yes", ScalarKind::Text),
            ("-12", ScalarKind::Integer),
            ("0o17", ScalarKind::Integer),
            ("0x1F", ScalarKind::Integer),
            ("-0x1F", ScalarKind::Text),
            ("1.5e3", ScalarKind::Float),
            ("-.inf", ScalarKind::Float),
            ("inf", ScalarKind::Text),
            ("1.2.3", ScalarKind::Text),
            ("v1", ScalarKind::Text),
        ];
        for (text, kind) in cases {
            assert_eq!(ScalarKind::of_plain(text), kind, "case: {text:?}");
        }
    }

    #[test]
    fn a_value_answers_as_its_kind_alone() {
        let scalar = |text: &str, kind| {
            Value::Scalar(Scalar {
                text: text.to_owned(),
                kind,
            })
        };
        assert_eq!(scalar("0x10", ScalarKind::Integer).integer(), Some(16));
        assert_eq!(scalar("16", ScalarKind::Text).integer(), None, "quoted");
        assert_eq!(scalar("false", ScalarKind::Boolean).boolean(), Some(false));
        assert_eq!(scalar("false", ScalarKind::Text).text(), Some("false"));
        assert!(scalar("a", ScalarKind::Text).get("a").is_none());
    }
}
