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

//! JSON of a provider that goes back to it or to a tool with each number as it
//! was written (srd024-the-tool-kinds R7.10, R7.11).
//!
//! The values of a run have the numbers of a 64-bit float, which would change a
//! long one.

use std::collections::BTreeMap;

use crate::model;

use super::super::{go, json};
use super::scan::{self, Kind};

const NULL: &str = "null";

/// A value with the names of its objects sorted. Of a name that stands twice it
/// has the last value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Written {
    /// Null, a truth value, or a number, as it was written.
    Literal(String),
    Text(String),
    List(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

impl Written {
    /// Reads a text that is JSON.
    pub(super) fn read(text: &str) -> Self {
        let text = text.trim_matches(scan::WHITE);
        match scan::kind(text) {
            Kind::Null | Kind::Bool | Kind::Number => Self::Literal(text.to_owned()),
            Kind::String => Self::Text(scan::unquoted(text)),
            Kind::Array => Self::List(scan::items(text).into_iter().map(Self::read).collect()),
            Kind::Object => {
                let members = scan::members(text).into_iter();
                let members = members.map(|(name, value)| (name, Self::read(value)));
                Self::Object(members.collect())
            }
        }
    }

    /// Returns the value that `path` leads to, its segments separated by dots. A
    /// null is none.
    pub(super) fn at(&self, path: &str) -> Option<&Self> {
        let mut segments = path.split('.');
        let found = segments.try_fold(self, |value, segment| match value {
            Self::Object(fields) => fields.get(segment),
            Self::List(items) => items.get(model::element(segment)?),
            Self::Literal(_) | Self::Text(_) => None,
        });
        found.filter(|value| !value.is_null())
    }

    /// Writes it as JSON without white space, with `<`, `>`, and `&` as
    /// themselves.
    pub(super) fn json(&self) -> String {
        match self {
            Self::Literal(written) => written.clone(),
            Self::Text(text) => json::quoted_openly(text),
            Self::List(items) => {
                let items: Vec<String> = items.iter().map(Self::json).collect();
                format!("[{}]", items.join(","))
            }
            Self::Object(fields) => {
                let fields = fields.iter();
                let fields: Vec<String> = fields
                    .map(|(name, value)| format!("{}:{}", json::quoted_openly(name), value.json()))
                    .collect();
                format!("{{{}}}", fields.join(","))
            }
        }
    }

    /// Writes it as agent-kernel's language prints a value (R6.2): a text as
    /// itself, a number as it was written, and `[a 1 <nil>]` and
    /// `map[key:value]`.
    pub(super) fn bare(&self) -> String {
        match self {
            Self::Literal(_) if self.is_null() => go::NIL.to_owned(),
            Self::Literal(text) | Self::Text(text) => text.clone(),
            Self::List(items) => go::list(items.iter().map(Self::bare)),
            Self::Object(fields) => {
                go::map(fields.iter().map(|(name, value)| (name, value.bare())))
            }
        }
    }

    fn is_null(&self) -> bool {
        matches!(self, Self::Literal(written) if written == NULL)
    }
}

#[cfg(test)]
mod tests {
    use super::Written;

    #[test]
    fn names_are_sorted_and_numbers_stay_as_they_are() {
        for (text, json, bare) in [
            (
                r#" {"b": [1.50, 1E+2, {"z": true, "a": null}], "a": "x", "a": "< \ud83d"} "#,
                "{\"a\":\"<\\u2028\u{fffd}\",\"b\":[1.50,1E+2,{\"a\":null,\"z\":true}]}",
                "map[a:<\u{2028}\u{fffd} b:[1.50 1E+2 map[a:<nil> z:true]]]",
            ),
            (
                "12345678901234567890\n",
                "12345678901234567890",
                "12345678901234567890",
            ),
            ("[ ]", "[]", "[]"),
            ("{}", "{}", "map[]"),
            (r#""a \"b\"""#, r#""a \"b\"""#, r#"a "b""#),
            ("null", "null", "<nil>"),
        ] {
            let written = Written::read(text);
            assert_eq!(written.json(), json, "{text}");
            assert_eq!(written.bare(), bare, "{text}");
        }
    }

    #[test]
    fn a_path_leads_into_objects_and_lists() {
        let written = Written::read(r#"{"a": [{"b": 1}, null, [2, "c"]], "n": null}"#);
        for (path, want) in [
            ("a.0.b", Some("1")),
            ("a.2.1", Some(r#""c""#)),
            ("a.1", None),
            ("a.3", None),
            ("a.b", None),
            ("a.0.b.c", None),
            ("n", None),
            ("x", None),
        ] {
            let found = written.at(path).map(Written::json);
            assert_eq!(found.as_deref(), want, "{path}");
        }
    }
}
