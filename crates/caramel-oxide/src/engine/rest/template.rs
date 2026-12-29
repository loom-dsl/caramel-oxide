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

//! The body of a request, with the parameters' values in their places, and the
//! form a value takes inside a text (srd024-the-tool-kinds R5.3, R5.4).

use std::collections::{BTreeMap, BTreeSet};

use super::super::go;
use super::super::json::{self, Value};

const OPEN: &str = "{{ params.";
const CLOSE: &str = " }}";

/// A part of a declared body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Part {
    /// A value that stands for itself.
    Literal(Value),
    /// A parameter's value, with its type.
    Param(String),
    /// A text around parameters.
    Text(Vec<Piece>),
    /// A list of parts.
    List(Vec<Part>),
    /// An object of parts.
    Object(BTreeMap<String, Part>),
}

/// A piece of a text around parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Piece {
    Literal(String),
    Param(String),
}

impl Part {
    /// Reads a declared value, or returns the name in a slot that no parameter
    /// of `declared` has.
    pub(super) fn parse(value: &Value, declared: &BTreeSet<String>) -> Result<Self, String> {
        Ok(match value {
            Value::String(text) => Self::text(text, declared)?,
            Value::Array(items) => {
                let parts = items.iter().map(|item| Self::parse(item, declared));
                Self::List(parts.collect::<Result<_, _>>()?)
            }
            Value::Object(fields) => {
                let parts = fields
                    .iter()
                    .map(|(name, field)| Ok((name.clone(), Self::parse(field, declared)?)));
                Self::Object(parts.collect::<Result<_, String>>()?)
            }
            Value::Null | Value::Bool(_) | Value::Number(_) => Self::Literal(value.clone()),
        })
    }

    fn text(text: &str, declared: &BTreeSet<String>) -> Result<Self, String> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some((before, (name, after))) = rest
            .split_once(OPEN)
            .and_then(|(before, slot)| Some((before, slot.split_once(CLOSE)?)))
        {
            if !declared.contains(name) {
                return Err(name.to_owned());
            }
            if !before.is_empty() {
                pieces.push(Piece::Literal(before.to_owned()));
            }
            pieces.push(Piece::Param(name.to_owned()));
            rest = after;
        }
        if !rest.is_empty() {
            pieces.push(Piece::Literal(rest.to_owned()));
        }
        Ok(match pieces.as_slice() {
            [Piece::Param(name)] => Self::Param(name.clone()),
            [] | [Piece::Literal(_)] => Self::Literal(text.into()),
            _ => Self::Text(pieces),
        })
    }

    /// Writes the JSON with the parameters' `values` in their places. A parameter
    /// without one is null, and what is put in a text is not searched for slots.
    pub(super) fn json(&self, values: &BTreeMap<&str, Value>) -> String {
        let value = |name: &str| values.get(name).unwrap_or(&Value::Null);
        match self {
            Self::Literal(value) => json::exact(value),
            Self::Param(name) => json::json(value(name)),
            Self::Text(pieces) => {
                let pieces = pieces.iter().map(|piece| match piece {
                    Piece::Literal(text) => text.clone(),
                    Piece::Param(name) => go::bare(value(name)),
                });
                json::quoted(&pieces.collect::<String>())
            }
            Self::List(parts) => {
                let parts: Vec<String> = parts.iter().map(|part| part.json(values)).collect();
                format!("[{}]", parts.join(","))
            }
            Self::Object(parts) => {
                let parts = parts.iter();
                let parts = parts
                    .map(|(name, part)| format!("{}:{}", json::quoted(name), part.json(values)));
                format!("{{{}}}", parts.collect::<Vec<_>>().join(","))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::super::super::json::{self, Value};
    use super::Part;

    fn value(text: &str) -> Value {
        json::parse(text).expect("JSON")
    }

    /// Returns the JSON of a body with the parameters `n`, `s`, `z`, `l`, and
    /// `i`, or the name in a slot that is none of them.
    fn filled(body: &str) -> Result<String, String> {
        let declared = ["n", "s", "z", "l", "i", "unread"].map(str::to_owned);
        let part = Part::parse(&value(body), &BTreeSet::from(declared))?;
        let values = BTreeMap::from([
            ("n", value("1234567")),
            ("s", value(r#""{{ params.n }}<""#)),
            ("z", Value::Null),
            ("i", value("[9007199254740993]")),
            ("l", value(r#"["x",1,null,{"b":true,"a":"c d"}]"#)),
        ]);
        Ok(part.json(&values))
    }

    // Each is what agent-kernel v0.20261203.0 sent, but for the value that holds
    // a slot: it filled that slot too when the body named the parameter.
    #[test]
    fn a_slot_is_the_value_with_its_type_and_a_text_around_slots_is_text() {
        for (body, sent) in [
            (r#"{"a":"{{ params.n }}"}"#, r#"{"a":1234567}"#),
            (r#"{"a":"{{ params.z }}"}"#, r#"{"a":null}"#),
            (r#"{"a":"{{ params.unread }}"}"#, r#"{"a":null}"#),
            (
                r#"{"a":["{{ params.l }}",1,true]}"#,
                r#"{"a":[["x",1,null,{"a":"c d","b":true}],1,true]}"#,
            ),
            (r#"{"a":" {{ params.n }} "}"#, r#"{"a":" 1.234567e+06 "}"#),
            (r#"{"a":"{{{ params.n }}}"}"#, r#"{"a":"{1.234567e+06}"}"#),
            (r#"{"a":"x{{ params.z }}"}"#, r#"{"a":"x\u003cnil\u003e"}"#),
            (
                r#"{"a":"{{ params.s }}{{ params.s }}"}"#,
                r#"{"a":"{{ params.n }}\u003c{{ params.n }}\u003c"}"#,
            ),
            (r#"{"a":"{{params.n}}"}"#, r#"{"a":"{{params.n}}"}"#),
            (r#"{"a":"{{ params.n"}"#, r#"{"a":"{{ params.n"}"#),
            (r#"{"a":""}"#, r#"{"a":""}"#),
            (
                r#"{"a":[9007199254740993,"{{ params.i }}"],"<":-9007199254740993}"#,
                r#"{"\u003c":-9007199254740993,"a":[9007199254740993,[9007199254740992]]}"#,
            ),
            (
                "[18446744073709551615,18446744073709551616]",
                "[18446744073709551615,18446744073709552000]",
            ),
            (
                r#"{"b":{"f":1.0,"e":{}},"a":"$from(seed).x"}"#,
                r#"{"a":"$from(seed).x","b":{"e":{},"f":1}}"#,
            ),
        ] {
            assert_eq!(filled(body).as_deref(), Ok(sent), "{body}");
        }
        assert_eq!(filled(r#"{"a":"{{ params.q }}"}"#), Err("q".to_owned()));
        assert_eq!(filled(r#"["{{ params.n.x }}"]"#), Err("n.x".to_owned()));
    }
}
