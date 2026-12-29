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

//! `parse_structured`: a text read as JSON and held to a schema
//! (srd024-the-tool-kinds R13). The core decides it with no effect.
//!
//! The text is the output of the step that ended last, or what a `$from`
//! selector reads. A value that is no text, a text that is no JSON, and a
//! value that the schema does not accept end the step with the `unparsed`
//! signal and the reason; otherwise it ends with `parsed` and the value, as
//! srd023-the-run R3.7 writes JSON.

mod pattern;
mod schema;

use thiserror::Error;

use crate::model::{Located, Value as Declared};

use super::chat::scan;
use super::config;
use super::go;
use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::selector::{Read, Selector};

use schema::Schema;
pub use schema::SchemaError;

/// The fields a `config` has, all four.
const FIELDS: [&str; 4] = [SOURCE, SCHEMA, PARSED, UNPARSED];
const SOURCE: &str = "source";
const SCHEMA: &str = "schema";
const PARSED: &str = "parsed";
const UNPARSED: &str = "unparsed";

/// The source that is the output of the step that ended last.
const OUTPUT: &str = "$.output";

/// Why a `parse_structured`'s `config` is refused when the profile is loaded
/// (R13.1, R13.2).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StructuredConfigError {
    /// A field is none the tool has.
    #[error("config: unknown field {0:?}")]
    Unknown(String),
    /// The source is neither form.
    #[error("config source must be $.output or a $from(label).path selector")]
    Source,
    /// There is no schema, or an empty one.
    #[error("config requires schema")]
    NoSchema,
    /// The schema is no object.
    #[error("config field \"schema\" is no object")]
    SchemaType,
    /// There is no `parsed` signal.
    #[error("config requires parsed signal")]
    Parsed,
    /// There is no `unparsed` signal.
    #[error("config requires unparsed signal")]
    Unparsed,
    /// The schema has what R13.2 does not.
    #[error("schema: {0}")]
    Schema(#[from] SchemaError),
}

/// A `parse_structured` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseStructured {
    /// The tool's name, which a failed read and the faults name.
    name: String,
    /// `None` for the output of the step that ended last.
    source: Option<Selector>,
    schema: Schema,
    parsed: String,
    unparsed: String,
}

impl ParseStructured {
    /// Creates the tool `name` that `config` declares, which `declared` is as
    /// the declaration writes it, with the order of its keys.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(
        name: &str,
        config: &Value,
        declared: Option<&Located<Declared>>,
    ) -> Result<Self, StructuredConfigError> {
        config::known(config, &FIELDS).map_err(StructuredConfigError::Unknown)?;
        let source = match config::text(config, SOURCE) {
            Some(OUTPUT) => None,
            Some(text) => Some(Selector::labelled(text).ok_or(StructuredConfigError::Source)?),
            None => return Err(StructuredConfigError::Source),
        };
        let schema = match config.get(SCHEMA) {
            None | Some(Value::Null) => return Err(StructuredConfigError::NoSchema),
            Some(Value::Object(fields)) if fields.is_empty() => {
                return Err(StructuredConfigError::NoSchema);
            }
            Some(Value::Object(_)) => declared
                .and_then(|declared| declared.value.get(SCHEMA))
                .ok_or(StructuredConfigError::NoSchema)?,
            Some(_) => return Err(StructuredConfigError::SchemaType),
        };
        let schema = Schema::new(&schema.value, "")?;
        let parsed = config::text(config, PARSED).ok_or(StructuredConfigError::Parsed)?;
        let unparsed = config::text(config, UNPARSED).ok_or(StructuredConfigError::Unparsed)?;
        Ok(Self {
            name: name.to_owned(),
            source,
            schema,
            parsed: parsed.to_owned(),
            unparsed: unparsed.to_owned(),
        })
    }

    /// Decides the step from the steps of `log`.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        let value = match &self.source {
            None => Read::Output(
                log.last()
                    .map(|step| step.output.clone())
                    .unwrap_or_default(),
            ),
            Some(selector) => match selector.read(log) {
                Ok(read) => read,
                Err(error) => return Decided::failed(format!("{}: {error}", self.name)),
            },
        };
        let text = match value {
            Read::Output(bytes) => json::text(&bytes).into_owned(),
            Read::Value(Value::String(text)) => text,
            Read::Value(value) => {
                let kind = go::kind(&value);
                return self.unparsed(format!("selected output is {kind}, want string"));
            }
        };
        if let Some(fault) = scan::fault(&text) {
            return self.unparsed(format!("malformed JSON: {fault}"));
        }
        let Some(value) = json::parse(&text) else {
            return self.unparsed("malformed JSON: unexpected end of JSON input".to_owned());
        };
        let faults = self.schema.faults(&value, "");
        if !faults.is_empty() {
            return self.unparsed(schema::written(&self.name, &faults));
        }
        Decided::json(&self.parsed, json::json(&value))
    }

    fn unparsed(&self, reason: String) -> Decided {
        Decided::raised(&self.unparsed, reason)
    }
}
