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

//! `normalize_vector`: the vector at a path of the output of the step that
//! ended last, as a flat list (srd024-the-tool-kinds R11). The core decides it
//! with no effect.
//!
//! An embedding is a list of numbers, or a matrix of one row. The step ends
//! with the whole object, the vector at its path as the list of numbers, and
//! every other field kept, written as srd023-the-run R3.7 writes JSON.

use thiserror::Error;

use super::chat::scan::{self, Kind};
use super::config;
use super::go;
use super::json::{self, Value};
use super::log::{Decided, StepLog};

/// The fields a `config` may have.
const FIELDS: [&str; 2] = [PATH, SIGNAL];
const PATH: &str = "path";
const SIGNAL: &str = "signal";

/// Why a `normalize_vector`'s `config` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VectorConfigError {
    /// A field the tool needs is missing, empty, or has another type.
    #[error("config field {0:?} is missing, empty, or of another type")]
    Field(&'static str),
    /// A field is none the tool has.
    #[error("config field {0:?} is none a normalize_vector has")]
    Unknown(String),
    /// The path is no keys joined by dots.
    #[error("config path {0:?} is not a dotted map-key path")]
    Path(String),
}

/// A `normalize_vector` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizeVector {
    /// The tool's name, which each failure begins with.
    name: String,
    /// The path as it is written.
    path: String,
    signal: String,
}

impl NormalizeVector {
    /// Creates the tool `name` that `config` declares.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(name: &str, config: &Value) -> Result<Self, VectorConfigError> {
        config::known(config, &FIELDS).map_err(VectorConfigError::Unknown)?;
        let path = match config.get(PATH) {
            None | Some(Value::Null) => "",
            Some(path) => path.as_str().ok_or(VectorConfigError::Field(PATH))?,
        };
        if path.split('.').any(str::is_empty) {
            return Err(VectorConfigError::Path(path.to_owned()));
        }
        let signal = config::text(config, SIGNAL).ok_or(VectorConfigError::Field(SIGNAL))?;
        Ok(Self {
            name: name.to_owned(),
            path: path.to_owned(),
            signal: signal.to_owned(),
        })
    }

    /// Decides the step from the output of the step that ended last.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        let output = log.last().map_or(&[][..], |step| &step.output);
        match self.normalized(&json::text(output)) {
            Ok(object) => Decided::json(&self.signal, json::json(&object)),
            Err(reason) => Decided::failed(format!("{}: {reason}", self.name)),
        }
    }

    /// Returns the object that `text` is with the vector at the path made flat,
    /// or why it cannot be.
    fn normalized(&self, text: &str) -> Result<Value, String> {
        let decoded = |fault| format!("decode previous result object: {fault}");
        if let Some(fault) = scan::fault(text) {
            return Err(decoded(fault));
        }
        let Some(mut object) = json::parse(text) else {
            return Err(decoded(unreadable(text)));
        };
        if !object.is_object() {
            return Err("previous result is not an object".to_owned());
        }
        let field = format!("field {}", go::quoted(&self.path));
        let mut at = &mut object;
        let mut component = None;
        for key in self.path.split('.') {
            if let Some(component) = component.filter(|_| !at.is_object()) {
                let kind = go::kind(at);
                let component = go::quoted(component);
                return Err(format!(
                    "{field} component {component} resolved to {kind}, want object"
                ));
            }
            at = at
                .get_mut(key)
                .ok_or_else(|| format!("{field} is absent"))?;
            component = Some(key);
        }
        let vector = flat(at).map_err(|reason| format!("{field}: {reason}"))?;
        *at = Value::Array(vector);
        Ok(object)
    }
}

/// Returns the numbers of a vector, or of the one row of a matrix.
fn flat(value: &Value) -> Result<Vec<Value>, String> {
    let Value::Array(items) = value else {
        let kind = go::kind(value);
        return Err(format!(
            "resolved to {kind}, want numeric vector or single-row matrix"
        ));
    };
    let vector = match items.as_slice() {
        [] => return Err("vector is empty".to_owned()),
        [Value::Array(row)] if row.is_empty() => return Err("matrix row is empty".to_owned()),
        [Value::Array(row)] => row,
        [Value::Array(_), ..] => {
            let rows = items.len();
            return Err(format!("matrix has {rows} rows, want exactly one"));
        }
        _ => items,
    };
    let other = vector.iter().position(|member| !member.is_number());
    if let Some(index) = other {
        let kind = go::kind(&vector[index]);
        return Err(format!("vector[{index}] resolved to {kind}, want number"));
    }
    Ok(vector.clone())
}

/// Returns why JSON that has no fault of its own cannot be read: a number past
/// the range of a 64-bit float, named by where it stands.
fn unreadable(text: &str) -> String {
    match too_large(text, &mut Vec::new()) {
        Some((number, at)) => {
            format!("json: cannot unmarshal number {number} into .{at} of type float64")
        }
        None => "json: cannot unmarshal the value into Go value of type interface {}".to_owned(),
    }
}

/// Returns the first number of `text` that a 64-bit float cannot hold, with
/// the keys and indexes of the place it stands at.
fn too_large(text: &str, at: &mut Vec<String>) -> Option<(String, String)> {
    let within: Vec<(String, &str)> = match scan::kind(text) {
        Kind::Object => scan::members(text),
        Kind::Array => {
            let items = scan::items(text).into_iter().enumerate();
            items
                .map(|(index, item)| (index.to_string(), item))
                .collect()
        }
        Kind::Number => {
            let number = text.trim_matches(scan::WHITE);
            let large = number.parse::<f64>().is_ok_and(f64::is_infinite);
            return large.then(|| (number.to_owned(), at.join(".")));
        }
        Kind::Null | Kind::Bool | Kind::String => return None,
    };
    for (key, value) in within {
        at.push(key);
        let found = too_large(value, at);
        at.pop();
        if found.is_some() {
            return found;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{NormalizeVector, VectorConfigError, unreadable};

    #[test]
    fn a_config_is_a_dotted_path_and_a_signal() {
        let tool = |config| NormalizeVector::new("norm", &config);
        assert!(tool(json!({"path": "a.$.0", "signal": "S"})).is_ok());
        let path = |path: &str| Err(VectorConfigError::Path(path.to_owned()));
        for (config, want) in [
            (json!({"signal": "S"}), path("")),
            (json!({"path": "", "signal": "S"}), path("")),
            (json!({"path": "a..b", "signal": "S"}), path("a..b")),
            (json!({"path": "a.b.", "signal": "S"}), path("a.b.")),
            (json!({"path": ".a", "signal": "S"}), path(".a")),
            (
                json!({"path": 5, "signal": "S"}),
                Err(VectorConfigError::Field("path")),
            ),
            (
                json!({"path": "a"}),
                Err(VectorConfigError::Field("signal")),
            ),
            (
                json!({"path": "a", "signal": "S", "foo": 1}),
                Err(VectorConfigError::Unknown("foo".to_owned())),
            ),
        ] {
            assert_eq!(tool(config.clone()), want, "{config}");
        }
    }

    #[test]
    fn a_number_too_large_is_named_by_its_place() {
        let said = unreadable(r#"{"a": 1, "m": {"e": [[2, 1e400]]}}"#);
        let want = "json: cannot unmarshal number 1e400 into .m.e.0.1 of type float64";
        assert_eq!(said, want);
    }
}
