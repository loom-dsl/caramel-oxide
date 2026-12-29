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

//! A JSON value that a model dialect declares, with a slot in each place that a
//! request fills (R-MODEL-007, srd024-the-tool-kinds R7.2, R7.8).

use std::collections::BTreeMap;

use super::super::json::{self, Value};
use super::config::ChatConfigError;

/// What begins and ends a slot, with its name between them.
const SLOT: (&str, &str) = ("{{ params.", " }}");
/// What a text has that is meant to have a slot.
const OPEN: &str = "{{";

/// The value of each slot as JSON, by the slot's name. One may have none.
pub(super) type Values<'v> = [(&'static str, Option<&'v str>)];

/// A part of a declared value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part {
    /// The JSON of a value that stands for itself.
    Literal(String),
    Slot(&'static str),
    List(Vec<Part>),
    /// An object's fields, each with its name as JSON, sorted by name.
    Object(Vec<(String, Part)>),
}

impl Part {
    /// Reads a declared value, which may have `slots`. A text with another slot,
    /// or with one around which other text stands, is refused.
    pub(super) fn parse(value: &Value, slots: &[&'static str]) -> Result<Self, ChatConfigError> {
        Ok(match value {
            Value::String(text) => match slots.iter().find(|slot| named(text) == Some(slot)) {
                Some(slot) => Self::Slot(slot),
                None if text.contains(OPEN) => return Err(ChatConfigError::Slot(text.clone())),
                None => Self::Literal(json::quoted(text)),
            },
            Value::Array(items) => {
                let parts = items.iter().map(|item| Self::parse(item, slots));
                Self::List(parts.collect::<Result<_, _>>()?)
            }
            Value::Object(fields) => {
                let fields: BTreeMap<_, _> = fields.iter().collect();
                let parts = fields
                    .into_iter()
                    .map(|(name, field)| Ok((json::quoted(name), Self::parse(field, slots)?)));
                Self::Object(parts.collect::<Result<_, ChatConfigError>>()?)
            }
            value => Self::Literal(json::exact(value)),
        })
    }

    /// Returns how often `slot` stands in it.
    pub(super) fn places(&self, slot: &str) -> usize {
        match self {
            Self::Literal(_) => 0,
            Self::Slot(named) => usize::from(*named == slot),
            Self::List(parts) => parts.iter().map(|part| part.places(slot)).sum(),
            Self::Object(parts) => parts.iter().map(|(_, part)| part.places(slot)).sum(),
        }
    }

    /// Writes an object with the values in their places. Nothing holds it, so it
    /// is there whatever has no value.
    pub(super) fn filled(&self, values: &Values<'_>) -> String {
        self.json(values).unwrap_or_default()
    }

    /// Writes the JSON with the values in their places, or nothing for a place
    /// without a value, which is then left out of what holds it.
    fn json(&self, values: &Values<'_>) -> Option<String> {
        Some(match self {
            Self::Literal(json) => json.clone(),
            Self::Slot(slot) => {
                let (_, value) = values.iter().find(|(name, _)| name == slot)?;
                (*value)?.to_owned()
            }
            Self::List(parts) => {
                let parts = parts.iter().filter_map(|part| part.json(values));
                format!("[{}]", parts.collect::<Vec<_>>().join(","))
            }
            Self::Object(parts) => {
                let parts = parts
                    .iter()
                    .filter_map(|(name, part)| Some(format!("{name}:{}", part.json(values)?)));
                format!("{{{}}}", parts.collect::<Vec<_>>().join(","))
            }
        })
    }
}

/// Returns the name of the slot that a text is as a whole.
fn named(text: &str) -> Option<&str> {
    let (open, close) = SLOT;
    text.strip_prefix(open)?.strip_suffix(close)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ChatConfigError, Part};

    #[test]
    fn a_slot_takes_its_value_and_one_without_a_value_is_left_out() {
        let declared = json!({
            "z": "{{ params.a }}", "l": ["{{ params.a }}", "{{ params.b }}", 1.50, "<"],
            "b": "{{ params.b }}", "o": {"b": "{{ params.b }}"},
        });
        let part = Part::parse(&declared, &["a", "b"]).expect("a template");
        assert_eq!(["a", "b", "c"].map(|slot| part.places(slot)), [2, 3, 0]);
        let full = part.filled(&[("a", Some("[]")), ("b", Some("9"))]);
        let want = r#"{"b":9,"l":[[],9,1.5,"\u003c"],"o":{"b":9},"z":[]}"#;
        assert_eq!(full, want);
        let empty = part.filled(&[("a", Some("[]")), ("b", None)]);
        let want = r#"{"l":[[],1.5,"\u003c"],"o":{},"z":[]}"#;
        assert_eq!(empty, want);
    }

    #[test]
    fn a_text_with_a_slot_that_nothing_fills_is_refused() {
        for text in [
            "{{ params.b }}",
            "{{params.a}}",
            "a {{ params.a }}",
            "{{ params.a }} {{ params.a }}",
        ] {
            let refused = Part::parse(&json!([text]), &["a"]);
            assert_eq!(refused, Err(ChatConfigError::Slot(text.to_owned())));
        }
    }
}
