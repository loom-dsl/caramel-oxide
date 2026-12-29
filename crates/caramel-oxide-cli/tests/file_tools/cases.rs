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

//! The cases of cases.json. A case has
//!
//! - `name`, which is its own;
//! - `files`, what is there before the call, by its path from the workspace. The
//!   workspace is the directory `work` in an empty one, so `../out` is beside it.
//!   A file is a text, or an object of `text` or `bytes`, and its `mode` when that
//!   is not 0644. A link is `{"symlink": <target>}`, and a directory is
//!   `{"dir": true}`, with its `mode` when that is not 0755;
//! - `directory`, the value of `--directory`: `.`, or `../<name>` for the absolute
//!   path of what is beside the workspace. Without it that is the absolute path of
//!   the workspace, with no link in it. The program starts in the workspace;
//! - `tool` and `parameters`, the call. They arrive as the run's request;
//! - `rg`, for `find`: `real`, `missing`, or what a script in its place does, an
//!   object of `stdout`, `stderr`, `exit`, and `signal` when it ends by one;
//! - `needs`, which is `["not_root"]` where the superuser gets another result;
//!
//! and what agent-kernel did then:
//!
//! - `signal` and `output`, with which the step ended;
//! - `error`, when there is no output because of it;
//! - `after`, each file that was added or changed, and `after_modes`, the mode of
//!   each of those and of each directory that was made. Nothing else has changed,
//!   and a file that was there is still the same file, with its number;
//! - `rg_args`, the arguments of the script in `rg`'s place, or null when it did
//!   not run.
//!
//! A case in which caramel-oxide departs from it has `departs`, with the `reason`
//! and the same fields for what caramel-oxide does, where they differ.
//!
//! `{workspace}` stands for the path of the workspace, and `{top}` for that of the
//! directory above it. In `bytes` each character is the byte of its number.

use serde_json::{Map, Value};

const CASES: &str = include_str!("cases.json");

/// The fields that say what a program did.
const DID: [&str; 6] = [
    "signal",
    "output",
    "error",
    "after",
    "after_modes",
    "rg_args",
];

#[derive(Debug, Clone)]
pub struct Case {
    pub name: String,
    fields: Value,
}

/// What searches in a case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Search<'a> {
    /// Nothing, because the tool is another one.
    None,
    /// Ripgrep itself.
    Ripgrep,
    /// Nothing, because the `PATH` has no `rg`.
    Missing,
    /// A script that does this.
    Script(&'a Value),
}

pub fn cases() -> Vec<Case> {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("the cases are JSON");
    let cases = cases.into_iter().map(|fields| Case {
        name: fields["name"]
            .as_str()
            .expect("a case has a name")
            .to_owned(),
        fields,
    });
    cases.collect()
}

impl Case {
    pub fn tool(&self) -> &str {
        self.fields["tool"].as_str().expect("a case has a tool")
    }

    pub fn parameters(&self) -> &Value {
        &self.fields["parameters"]
    }

    pub fn directory(&self) -> Option<&str> {
        self.fields["directory"].as_str()
    }

    /// Returns what is there before the call, by its path.
    pub fn files(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.fields["files"].as_object().into_iter().flatten()
    }

    pub fn search(&self) -> Search<'_> {
        match &self.fields["rg"] {
            Value::Null => Search::None,
            Value::String(text) if text == "real" => Search::Ripgrep,
            Value::String(text) if text == "missing" => Search::Missing,
            script => Search::Script(script),
        }
    }

    pub fn needs_another_than_root(&self) -> bool {
        self.fields["needs"][0] == "not_root"
    }

    pub fn departs(&self) -> Option<&Value> {
        self.fields.get("departs")
    }

    /// Returns what agent-kernel did.
    pub fn theirs(&self) -> Value {
        did(|field| self.fields.get(field).cloned())
    }

    /// Returns what caramel-oxide is to do.
    pub fn ours(&self) -> Value {
        let departs = self.departs();
        did(|field| {
            let ours = departs.and_then(|departs| departs.get(field));
            ours.or_else(|| self.fields.get(field)).cloned()
        })
    }
}

/// Returns what a program did, by its fields. One that is not there is null.
pub fn did(field: impl Fn(&str) -> Option<Value>) -> Value {
    let fields = DID.map(|name| (name.to_owned(), field(name).unwrap_or_default()));
    Value::Object(Map::from_iter(fields))
}

/// Returns the bytes of a text, or of an object of `text` or `bytes`.
pub fn bytes(value: &Value) -> Vec<u8> {
    if let Some(text) = value.as_str().or_else(|| value["text"].as_str()) {
        return text.into();
    }
    let bytes = value["bytes"].as_str().expect("a text or bytes").chars();
    bytes
        .map(|c| u8::try_from(u32::from(c)).expect("a byte"))
        .collect()
}

/// Returns bytes as the cases have them.
pub fn value(bytes: &[u8]) -> Value {
    if let Ok(text) = str::from_utf8(bytes) {
        return text.into();
    }
    let bytes: String = bytes.iter().map(|byte| char::from(*byte)).collect();
    Value::from_iter([("bytes", bytes)])
}
