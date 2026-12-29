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

//! The schema of a `parse_structured`, and the faults of a value that it does
//! not accept (srd024-the-tool-kinds R13.2, R13.3).
//!
//! A schema holds the keywords of R13.2 alone, in the order the declaration
//! writes them. A fault is at a place of the value, a JSON pointer, and the
//! faults of `allOf` and `contains` are under theirs. Those of `properties`,
//! `items`, `additionalProperties`, and `then` stand at their own places, in
//! the order of the keywords, and of the fields' names.

use std::fmt::Write as _;

use thiserror::Error;

use crate::model::{ScalarKind, Value as Declared};

use super::super::go;
use super::super::json::{self, Value};
use super::pattern::Pattern;

/// Why a schema is refused when the profile is loaded. The place is a JSON
/// pointer into the schema.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchemaError {
    /// A keyword is not one of R13.2.
    #[error("keyword {keyword:?} at {place:?} is none that caramel-oxide holds a value to")]
    Keyword {
        /// Where it is.
        place: String,
        /// The keyword.
        keyword: String,
    },
    /// A keyword's value is none that draft 2020-12 allows.
    #[error("keyword {keyword:?} at {place:?} has a value that draft 2020-12 does not allow")]
    Value {
        /// Where it is.
        place: String,
        /// The keyword.
        keyword: String,
    },
    /// A schema is no object and no boolean.
    #[error("the schema at {0:?} is no object and no boolean")]
    Schema(String),
    /// A pattern is none that Go reads.
    #[error("pattern {pattern:?} at {place:?} is no regular expression of Go: {reason}")]
    Pattern {
        /// Where it is.
        place: String,
        /// The pattern.
        pattern: String,
        /// Why, in the words of the crate that reads it.
        reason: String,
    },
}

/// A schema, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Schema {
    /// `true`, which holds every value, or `false`, which holds none.
    Always(bool),
    /// An object of keywords, in their order.
    Keywords(Vec<Keyword>),
}

/// A keyword of R13.2 with its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Keyword {
    Type(Vec<String>),
    /// The schemas of the fields, in the order of their names.
    Properties(Vec<(String, Schema)>),
    Required(Vec<String>),
    Items(Box<Schema>),
    AdditionalProperties(Box<Schema>),
    MinLength(u64),
    MaxLength(u64),
    Pattern(Pattern),
    Const(Value),
    Enum(Vec<Value>),
    /// The bound, a number.
    Minimum(Value),
    /// The bound, a number.
    Maximum(Value),
    MinItems(u64),
    MaxItems(u64),
    Contains(Box<Schema>),
    AllOf(Vec<Schema>),
    If(Box<Schema>),
    Then(Box<Schema>),
    /// `title` and `description`, which hold nothing to.
    Note,
}

/// The names of the types of JSON Schema, in the order air-apparent lists
/// them in a fault whatever order the schema gives.
const TYPES: [&str; 7] = [
    "null", "boolean", "number", "integer", "string", "array", "object",
];

/// A value that the schema does not accept, at a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Fault {
    place: String,
    text: String,
    /// The faults that cause it, for `allOf` and `contains`.
    causes: Vec<Fault>,
}

impl Schema {
    /// Reads the schema that a declaration writes at `place`.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with it.
    pub(super) fn new(declared: &Declared, place: &str) -> Result<Self, SchemaError> {
        if let Some(always) = declared.boolean() {
            return Ok(Self::Always(always));
        }
        let Declared::Mapping(entries) = declared else {
            return Err(SchemaError::Schema(place.to_owned()));
        };
        let keywords = entries.iter().map(|(name, value)| {
            let place = format!("{place}/{}", pointer(&name.value));
            Keyword::new(&name.value, &value.value, &place)
        });
        Ok(Self::Keywords(keywords.collect::<Result<_, _>>()?))
    }

    /// Returns the faults of `value`, which is at `place`.
    pub(super) fn faults(&self, value: &Value, place: &str) -> Vec<Fault> {
        match self {
            Self::Always(true) => Vec::new(),
            Self::Always(false) => vec![Fault::new(place, "false schema".to_owned())],
            Self::Keywords(keywords) => keywords
                .iter()
                .flat_map(|keyword| keyword.faults(keywords, value, place))
                .collect(),
        }
    }
}

impl Keyword {
    /// Reads the keyword `name` with its `value`, at `place` in the schema.
    fn new(name: &str, value: &Declared, place: &str) -> Result<Self, SchemaError> {
        let wrong = || SchemaError::Value {
            place: place.to_owned(),
            keyword: name.to_owned(),
        };
        let schema = |value| Schema::new(value, place).map(Box::new);
        let number = || {
            let number = json::declared(value);
            number.as_f64().map(|_| number).ok_or_else(wrong)
        };
        let count = || count(value).ok_or_else(wrong);
        let texts = || texts(value).ok_or_else(wrong);
        Ok(match name {
            "type" => {
                let mut names = match text(value) {
                    Some(name) => vec![name.to_owned()],
                    None => texts()?,
                };
                if names.is_empty() || !names.iter().all(|name| TYPES.contains(&name.as_str())) {
                    return Err(wrong());
                }
                names.sort_by_key(|name| TYPES.iter().position(|one| one == name));
                Self::Type(names)
            }
            "properties" => {
                let Declared::Mapping(entries) = value else {
                    return Err(wrong());
                };
                let mut fields = entries
                    .iter()
                    .map(|(field, schema)| {
                        let at = format!("{place}/{}", pointer(&field.value));
                        Ok((field.value.clone(), Schema::new(&schema.value, &at)?))
                    })
                    .collect::<Result<Vec<_>, SchemaError>>()?;
                fields.sort_by(|(one, _), (other, _)| one.cmp(other));
                Self::Properties(fields)
            }
            "required" => Self::Required(texts()?),
            "items" => Self::Items(schema(value)?),
            "additionalProperties" => Self::AdditionalProperties(schema(value)?),
            "minLength" => Self::MinLength(count()?),
            "maxLength" => Self::MaxLength(count()?),
            "minItems" => Self::MinItems(count()?),
            "maxItems" => Self::MaxItems(count()?),
            "minimum" => Self::Minimum(number()?),
            "maximum" => Self::Maximum(number()?),
            "pattern" => {
                let text = text(value).ok_or_else(wrong)?;
                Self::Pattern(Pattern::new(text).map_err(|reason| SchemaError::Pattern {
                    place: place.to_owned(),
                    pattern: text.to_owned(),
                    reason,
                })?)
            }
            "const" => Self::Const(json::declared(value)),
            "enum" => match json::declared(value) {
                Value::Array(values) => Self::Enum(values),
                _ => return Err(wrong()),
            },
            "contains" => Self::Contains(schema(value)?),
            "allOf" => {
                let schemas = value
                    .items()
                    .iter()
                    .enumerate()
                    .map(|(at, item)| Schema::new(&item.value, &format!("{place}/{at}")));
                let schemas = schemas.collect::<Result<Vec<_>, _>>()?;
                if schemas.is_empty() || !matches!(value, Declared::Sequence(_)) {
                    return Err(wrong());
                }
                Self::AllOf(schemas)
            }
            "if" => Self::If(schema(value)?),
            "then" => Self::Then(schema(value)?),
            "title" | "description" => {
                text(value).ok_or_else(wrong)?;
                Self::Note
            }
            keyword => {
                return Err(SchemaError::Keyword {
                    place: place
                        .rsplit_once('/')
                        .map_or("", |(above, _)| above)
                        .to_owned(),
                    keyword: keyword.to_owned(),
                });
            }
        })
    }

    /// Returns the faults of `value` at `place` under this keyword, of which
    /// `siblings` are the schema's keywords.
    fn faults(&self, siblings: &[Self], value: &Value, place: &str) -> Vec<Fault> {
        match self {
            Self::Properties(_) | Self::Required(_) | Self::AdditionalProperties(_) => {
                let Value::Object(object) = value else {
                    return Vec::new();
                };
                self.of_object(siblings, object, place)
            }
            Self::Items(_) | Self::Contains(_) | Self::AllOf(_) | Self::Then(_) => {
                self.of_parts(siblings, value, place)
            }
            _ => self
                .of_value(value)
                .map(|text| vec![Fault::new(place, text)])
                .unwrap_or_default(),
        }
    }

    /// Returns the faults of the fields of `object`, at `place`, under a
    /// keyword of an object.
    fn of_object(
        &self,
        siblings: &[Self],
        object: &serde_json::Map<String, Value>,
        place: &str,
    ) -> Vec<Fault> {
        let one = |text: String| vec![Fault::new(place, text)];
        let below = |name: &str| format!("{place}/{}", pointer(name));
        match self {
            Self::Properties(fields) => fields
                .iter()
                .filter_map(|(name, schema)| Some(schema.faults(object.get(name)?, &below(name))))
                .flatten()
                .collect(),
            Self::Required(names) => {
                let missing: Vec<_> = names
                    .iter()
                    .filter(|name| !object.contains_key(name.as_str()))
                    .map(|name| quoted(name))
                    .collect();
                match missing.as_slice() {
                    [] => Vec::new(),
                    [name] => one(format!("missing property {name}")),
                    names => one(format!("missing properties {}", names.join(", "))),
                }
            }
            Self::AdditionalProperties(schema) => {
                let declared = siblings.iter().find_map(|keyword| match keyword {
                    Self::Properties(fields) => Some(fields.as_slice()),
                    _ => None,
                });
                let declared = declared.unwrap_or_default();
                let more = object
                    .iter()
                    .filter(|(name, _)| !declared.iter().any(|(field, _)| field == *name));
                if **schema == Schema::Always(false) {
                    let names: Vec<_> = more.map(|(name, _)| quoted(name)).collect();
                    if names.is_empty() {
                        return Vec::new();
                    }
                    return one(format!(
                        "additional properties {} not allowed",
                        names.join(", ")
                    ));
                }
                more.flat_map(|(name, field)| schema.faults(field, &below(name)))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Returns the faults of `value` at `place` under a keyword that holds
    /// its parts to schemas, or the whole of it to several.
    fn of_parts(&self, siblings: &[Self], value: &Value, place: &str) -> Vec<Fault> {
        let below = |at: usize| format!("{place}/{at}");
        let failed = |text: &str, causes: Vec<Fault>| {
            vec![Fault {
                place: place.to_owned(),
                text: text.to_owned(),
                causes,
            }]
        };
        match (self, value) {
            (Self::Items(schema), Value::Array(items)) => items
                .iter()
                .enumerate()
                .flat_map(|(at, item)| schema.faults(item, &below(at)))
                .collect(),
            (Self::Contains(schema), Value::Array(items)) => {
                let mut causes = Vec::new();
                for (at, item) in items.iter().enumerate() {
                    let faults = schema.faults(item, &below(at));
                    if faults.is_empty() {
                        return Vec::new();
                    }
                    causes.extend(faults);
                }
                failed("no items match contains schema", causes)
            }
            (Self::AllOf(schemas), value) => {
                let causes: Vec<_> = schemas
                    .iter()
                    .flat_map(|schema| schema.faults(value, place))
                    .collect();
                if causes.is_empty() {
                    return Vec::new();
                }
                failed("'allOf' failed", causes)
            }
            (Self::Then(schema), value) => {
                let condition = siblings.iter().find_map(|keyword| match keyword {
                    Self::If(condition) => Some(condition),
                    _ => None,
                });
                match condition {
                    Some(condition) if condition.faults(value, place).is_empty() => {
                        schema.faults(value, place)
                    }
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    /// Returns the fault of `value` under a keyword that holds it alone.
    fn of_value(&self, value: &Value) -> Option<String> {
        let below = |got, want| got < want;
        let above = |got, want| got > want;
        match (self, value) {
            (Self::Type(names), value) => (!names.iter().any(|name| is_of(value, name)))
                .then(|| format!("got {}, want {}", type_of(value), names.join(" or "))),
            (Self::MinLength(least), Value::String(text)) => {
                bound("minLength", text.chars().count(), *least, below)
            }
            (Self::MaxLength(most), Value::String(text)) => {
                bound("maxLength", text.chars().count(), *most, above)
            }
            (Self::MinItems(least), Value::Array(items)) => {
                bound("minItems", items.len(), *least, below)
            }
            (Self::MaxItems(most), Value::Array(items)) => {
                bound("maxItems", items.len(), *most, above)
            }
            (Self::Pattern(pattern), Value::String(text)) => (!pattern.is_found(text)).then(|| {
                let (text, pattern) = (quoted(text), quoted(pattern.text()));
                format!("{text} does not match pattern {pattern}")
            }),
            (Self::Minimum(least), Value::Number(number)) => {
                let (got, least) = (number_of(number), least.as_f64().unwrap_or_default());
                let (shown_got, shown_least) = (json::number(got), json::number(least));
                (got < least).then(|| format!("minimum: got {shown_got}, want {shown_least}"))
            }
            (Self::Maximum(most), Value::Number(number)) => {
                let (got, most) = (number_of(number), most.as_f64().unwrap_or_default());
                let (shown_got, shown_most) = (json::number(got), json::number(most));
                (got > most).then(|| format!("maximum: got {shown_got}, want {shown_most}"))
            }
            (Self::Const(held), value) if !same(held, value) => Some(match held {
                Value::Array(_) | Value::Object(_) => "'const' failed".to_owned(),
                held => format!("value must be {}", shown(held)),
            }),
            (Self::Enum(held), value) if !held.iter().any(|one| same(one, value)) => {
                let composite = held
                    .iter()
                    .any(|one| matches!(one, Value::Array(_) | Value::Object(_)));
                Some(match held.as_slice() {
                    _ if composite => "'enum' failed".to_owned(),
                    [held] => format!("value must be {}", shown(held)),
                    held => {
                        let shown: Vec<_> = held.iter().map(shown).collect();
                        format!("value must be one of {}", shown.join(", "))
                    }
                })
            }
            _ => None,
        }
    }
}

impl Fault {
    fn new(place: &str, text: String) -> Self {
        Self {
            place: place.to_owned(),
            text,
            causes: Vec::new(),
        }
    }
}

/// Writes the faults of a value that the schema of the tool `tool` does not
/// accept, a line each, those that cause one under it (R13.3).
pub(super) fn written(tool: &str, faults: &[Fault]) -> String {
    let mut text = format!(
        "schema validation failed: jsonschema validation failed with \
         'urn:declarative-agents:{tool}#'"
    );
    write_faults(&mut text, faults, 0);
    text
}

fn write_faults(text: &mut String, faults: &[Fault], depth: usize) {
    for fault in faults {
        let indent = "  ".repeat(depth);
        let _ = write!(
            text,
            "\n{indent}- at {}: {}",
            quoted(&fault.place),
            fault.text
        );
        write_faults(text, &fault.causes, depth + 1);
    }
}

/// Returns the fault of a count that `fails` against its bound.
fn bound(keyword: &str, got: usize, want: u64, fails: impl Fn(u64, u64) -> bool) -> Option<String> {
    let got = u64::try_from(got).unwrap_or(u64::MAX);
    fails(got, want).then(|| format!("{keyword}: got {got}, want {want}"))
}

/// Returns a number's value.
fn number_of(number: &serde_json::Number) -> f64 {
    json::float(number)
}

/// Whether `value` is of the type `name`. 1.0 is an integer.
fn is_of(value: &Value, name: &str) -> bool {
    match (name, value) {
        ("integer", Value::Number(number)) => number_of(number).fract() == 0.0,
        (name, value) => type_of(value) == name,
    }
}

/// Returns the name of the type of a value. A whole number is a number.
fn type_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// Whether two values are equal as JSON Schema has it: numbers by their
/// values.
// Two numbers are the same value or not; JSON Schema has no margin.
#[allow(clippy::float_cmp)]
fn same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(one), Value::Number(other)) => number_of(one) == number_of(other),
        (Value::Array(one), Value::Array(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(a, b)| same(a, b))
        }
        (Value::Object(one), Value::Object(other)) => {
            one.len() == other.len()
                && one
                    .iter()
                    .all(|(name, a)| other.get(name).is_some_and(|b| same(a, b)))
        }
        (one, other) => one == other,
    }
}

/// Writes a value of `const` or `enum` in a fault: a text quoted, and a
/// number as srd023-the-run R3.7 writes it, and null as Go's `%v` writes
/// it.
fn shown(value: &Value) -> String {
    match value {
        Value::Null => "<nil>".to_owned(),
        Value::String(text) => quoted(text),
        Value::Number(number) => json::number(number_of(number)),
        value => json::json(value),
    }
}

/// Returns a count of a schema: a whole number not below 0.
// A count that a u64 does not hold is one that no text reaches, so the cast
// may cut it.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn count(value: &Declared) -> Option<u64> {
    let number = json::declared(value).as_f64();
    let number = number.filter(|number| *number >= 0.0 && number.fract() == 0.0);
    number.map(|number| number as u64)
}

/// Returns a list of texts, none twice, as draft 2020-12 has `type` and
/// `required`.
fn texts(value: &Declared) -> Option<Vec<String>> {
    if !matches!(value, Declared::Sequence(_)) {
        return None;
    }
    let items = value
        .items()
        .iter()
        .map(|item| text(&item.value).map(str::to_owned));
    let texts: Vec<_> = items.collect::<Option<_>>()?;
    let once = texts
        .iter()
        .enumerate()
        .all(|(at, one)| !texts[..at].contains(one));
    once.then_some(texts)
}

/// Returns the text of a scalar that YAML reads as text, and nothing for a
/// number, a boolean, or null, which a keyword that wants a text refuses.
fn text(value: &Declared) -> Option<&str> {
    match value {
        Declared::Scalar(scalar) if scalar.kind == ScalarKind::Text => Some(&scalar.text),
        _ => None,
    }
}

/// Quotes a text as a fault does: as Go's `%q` writes it, between `'`, with a
/// `"` as itself and a `'` as `\'`.
fn quoted(text: &str) -> String {
    let inner = go::quoted(text);
    let inner = &inner[1..inner.len() - 1];
    format!("'{}'", inner.replace(r#"\""#, "\"").replace('\'', r"\'"))
}

/// Escapes a name for a JSON pointer.
fn pointer(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}
