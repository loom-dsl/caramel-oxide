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

//! Whether a message fits the type a tool declares for it: the one a step
//! leaves, and the one it receives (R-TOOL-003, srd023-the-run R4.3, R4.8).

use thiserror::Error;

use crate::check::{Types, body, message};
use crate::model::{JsonType, Schema, Shape, Tool, ToolKind, TypeRef, Union};

use super::go;
use super::json::{self, Value};

/// The builtin type of a text.
const TEXT: &str = "builtin.Text";
/// The builtin type of a message that carries nothing.
const EMPTY: &str = "builtin.Empty";

/// How many references a value is held through, so that a type that names itself
/// comes to an end.
const MAX_REFERENCES: usize = 8;

/// Why a message does not fit its type. A path names a field or an element by
/// its name or number, separated by dots.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
enum Misfit {
    #[error("the body is not JSON")]
    NotJson,
    #[error("{} is {found} where {expected} is expected", place(.path))]
    Type {
        path: Vec<String>,
        found: &'static str,
        expected: &'static str,
    },
    #[error("{} is required and missing", place(.path))]
    Missing { path: Vec<String> },
    #[error("{} is {value}, not one of {values}", place(.path))]
    Value {
        path: Vec<String>,
        value: String,
        values: String,
    },
    #[error("{} is {value}, which names no variant of the union", place(.path))]
    Variant { path: Vec<String>, value: String },
}

fn place(path: &[String]) -> String {
    if path.is_empty() {
        "the value".to_owned()
    } else {
        path.join(".")
    }
}

/// Returns why the `output` a step of `tool` left with `signal` is no message
/// of the type the tool declares for it, or `None` when it is one. A tool that
/// declares none, as a REST tool may, sends what it sends, and a text is any
/// output.
pub(super) fn sent(tool: &Tool, signal: &str, output: &[u8], types: &Types<'_>) -> Option<String> {
    let shape = types.named(body(message(tool, signal)?)?)?;
    if is(shape, JsonType::String) {
        return None;
    }
    let fits = match json::parse(output) {
        Some(value) => Check { types }.shape(shape, &value, &mut Vec::new(), &[]),
        None => Err(Misfit::NotJson),
    };
    let misfit = fits.err()?;
    let name = &tool.name.value;
    Some(format!(
        "tool {name} sent a {signal} message that does not conform to its type: {misfit}"
    ))
}

/// Returns why the `message` that arrived with `signal` does not fit the input
/// of `tool`, or `None` when it does. A field the tool reads from a step by a
/// `source` need not be in the message, and an input that requires no other
/// field accepts any message. So does a tool for a message without fields,
/// whose own reading of it then says what is missing.
pub(super) fn received(
    tool: &Tool,
    signal: &str,
    message: &[u8],
    types: &Types<'_>,
) -> Option<String> {
    let input = &tool.signature.as_ref()?.value.input.as_ref()?.value;
    let shape = types.named(body(input)?)?;
    let sourced = sourced(tool);
    let needs = |field: &str| !sourced.contains(&field);
    if !shape.required.iter().any(|field| needs(&field.value)) {
        return None;
    }
    let value = json::parse(message).filter(Value::is_object)?;
    let misfit = Check { types }
        .shape(shape, &value, &mut Vec::new(), &sourced)
        .err()?;
    let name = &tool.name.value;
    Some(format!(
        "tool {name} receives a {signal} message that does not fit its input: {misfit} (R-TOOL-003)"
    ))
}

/// Returns why the `arguments` a model gave `tool` do not fit its input, or
/// `None` when they do (srd023-the-run R9.4). A text takes any, since every
/// output is one, and an input that carries nothing takes any object.
pub(super) fn given(tool: &Tool, arguments: &str, types: &Types<'_>) -> Option<String> {
    let input = &tool.signature.as_ref()?.value.input.as_ref()?.value;
    let value = json::parse(arguments);
    let shape = match body(input).filter(|body| !is_builtin(body, EMPTY)) {
        Some(body) => Some(types.named(body)?),
        None => None,
    };
    let fits = match (value, shape) {
        (None, _) => Err(Misfit::NotJson),
        (Some(_), Some(shape)) if is(shape, JsonType::String) => Ok(()),
        (Some(value), Some(shape)) => Check { types }.shape(shape, &value, &mut Vec::new(), &[]),
        (Some(value), None) => typed(&value, JsonType::Object, &[]),
    };
    Some(fits.err()?.to_string())
}

fn is_builtin(reference: &TypeRef, builtin: &str) -> bool {
    matches!(reference, TypeRef::Named { name, .. } if name == builtin)
}

/// Returns the fields an exec tool reads from a step by their `source`.
fn sourced(tool: &Tool) -> Vec<&str> {
    let Some(ToolKind::Exec(exec)) = &tool.kind else {
        return Vec::new();
    };
    let entries = exec.argv.iter().flat_map(|argv| argv.value.items());
    entries
        .filter(|entry| {
            let source = entry.value.get("source");
            source.is_some_and(|source| source.value.text().is_some_and(|text| !text.is_empty()))
        })
        .filter_map(|entry| entry.value.get("field")?.value.text())
        .collect()
}

/// A walk of a value beside its schema, which ends at the first misfit: an
/// object's missing fields by their names, and then its fields by theirs.
struct Check<'t, 's> {
    types: &'t Types<'s>,
}

impl Check<'_, '_> {
    /// Holds `value` to `schema`. A schema without a `type` leaves the shape
    /// open, and its `enum` alone holds.
    fn schema(&self, schema: &Schema, value: &Value, path: &mut Vec<String>) -> Result<(), Misfit> {
        match schema {
            Schema::Union(union) => self.union(union, value, path),
            Schema::Reference(reference) => self.named(reference, value, path),
            Schema::Shape(shape) => self.shape(shape, value, path, &[]),
        }
    }

    /// Holds `value` to the type a reference names. One that names no declared
    /// type, or after several steps still only another, leaves the shape open.
    fn named(
        &self,
        reference: &TypeRef,
        value: &Value,
        path: &mut Vec<String>,
    ) -> Result<(), Misfit> {
        let mut reference = reference.clone();
        for _ in 0..MAX_REFERENCES {
            if is_builtin(&reference, TEXT) {
                return typed(value, JsonType::String, path);
            }
            if is_builtin(&reference, EMPTY) {
                return typed(value, JsonType::Object, path);
            }
            match self.types.instance(&reference) {
                Some(Schema::Reference(next)) => reference = next,
                Some(schema) => return self.schema(&schema, value, path),
                None => break,
            }
        }
        Ok(())
    }

    /// Holds `value` to `shape`, whose fields in `absent` need not be there.
    fn shape(
        &self,
        shape: &Shape,
        value: &Value,
        path: &mut Vec<String>,
        absent: &[&str],
    ) -> Result<(), Misfit> {
        if !shape.values.is_empty() {
            let values: Vec<Value> = shape
                .values
                .iter()
                .map(|value| json::declared(&value.value))
                .collect();
            if !values.iter().any(|allowed| equal(allowed, value)) {
                return Err(Misfit::Value {
                    path: path.clone(),
                    value: go::bare(value),
                    values: go::bare(&values.into()),
                });
            }
        }
        let Some(json_type) = &shape.json_type else {
            return Ok(());
        };
        typed(value, json_type.value, path)?;
        match value {
            Value::Object(fields) => {
                let mut required: Vec<&str> =
                    shape.required.iter().map(|f| f.value.as_str()).collect();
                required.retain(|field| !absent.contains(field) && !fields.contains_key(*field));
                required.sort_unstable();
                if let Some(field) = required.first() {
                    path.push((*field).to_owned());
                    return Err(Misfit::Missing { path: path.clone() });
                }
                let mut properties: Vec<_> = shape.properties.iter().collect();
                properties.sort_by_key(|property| &property.name.value);
                for property in properties {
                    let name = &property.name.value;
                    if let Some(field) = fields.get(name) {
                        self.part(&property.schema.value, field, name.clone(), path)?;
                    }
                }
            }
            Value::Array(items) => {
                let Some(schema) = &shape.items else {
                    return Ok(());
                };
                for (index, item) in items.iter().enumerate() {
                    self.part(&schema.value, item, index.to_string(), path)?;
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
        Ok(())
    }

    fn part(
        &self,
        schema: &Schema,
        value: &Value,
        step: String,
        path: &mut Vec<String>,
    ) -> Result<(), Misfit> {
        path.push(step);
        self.schema(schema, value, path)?;
        path.pop();
        Ok(())
    }

    /// Holds `value` to the variant its discriminator selects (R-TOOL-002).
    fn union(&self, union: &Union, value: &Value, path: &mut Vec<String>) -> Result<(), Misfit> {
        let Some(discriminator) = &union.discriminator else {
            return Ok(());
        };
        let Some(fields) = value.as_object() else {
            return Err(Misfit::Type {
                path: path.clone(),
                found: json::schema_type(value),
                expected: "an object of a union",
            });
        };
        let field = &discriminator.value;
        let Some(selected) = fields.get(field) else {
            path.push(field.clone());
            return Err(Misfit::Missing { path: path.clone() });
        };
        let mut variants = union.variants.iter();
        let variant = variants.find_map(|variant| {
            let shape = self.types.shape(&variant.value)?;
            let values = &self.types.shape(&shape.property(field)?.value)?.values;
            let names = |value| json::declared(value) == *selected;
            values.iter().any(|v| names(&v.value)).then_some(shape)
        });
        if let Some(shape) = variant {
            return self.shape(shape, value, path, &[]);
        }
        path.push(field.clone());
        Err(Misfit::Variant {
            path: path.clone(),
            value: go::bare(selected),
        })
    }
}

/// Holds `value` to a JSON type. Each integer is a number, and a number without
/// a fraction is an integer.
fn typed(value: &Value, expected: JsonType, path: &[String]) -> Result<(), Misfit> {
    let expected = word(expected);
    if json::is_schema_type(value, expected) {
        return Ok(());
    }
    Err(Misfit::Type {
        path: path.to_owned(),
        found: json::schema_type(value),
        expected,
    })
}

fn word(json_type: JsonType) -> &'static str {
    match json_type {
        JsonType::Object => "object",
        JsonType::Array => "array",
        JsonType::String => "string",
        JsonType::Number => json::NUMBER,
        JsonType::Integer => json::INTEGER,
        JsonType::Boolean => "boolean",
    }
}

/// Says whether two values are one, a number by its size and not its spelling.
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        // Exact on purpose: each is the float its digits are nearest to.
        #[allow(clippy::float_cmp)]
        (Value::Number(a), Value::Number(b)) => json::float(a) == json::float(b),
        (a, b) => a == b,
    }
}

fn is(shape: &Shape, json_type: JsonType) -> bool {
    shape.json_type.as_ref().map(|t| t.value) == Some(json_type)
}

#[cfg(test)]
mod tests {
    use crate::check::Types;

    use super::super::tests_support::declared;
    use super::{received, sent};

    /// The types beside the one a case is of.
    const TYPES: [(&str, &str); 3] = [
        (
            "X",
            "{type: object, required: [op], properties: {op: {enum: [x]}, n: {type: integer}}}",
        ),
        ("Y", "{type: object, properties: {op: {enum: [y]}}}"),
        ("Any", "{description: Anything.}"),
    ];

    /// Returns what is wrong with a message of the type `schema`, or nothing.
    fn misfit(schema: &str, message: &str) -> String {
        let fields = "binary: a, signature: {input: builtin.Message, \
                      emits: [{signal: Out, message: builtin.Message<t.M>}]}";
        let mut types = vec![("M", schema)];
        types.extend(TYPES);
        let (tool, types) = declared(fields, &types);
        let reason = sent(&tool, "Out", message.as_bytes(), &Types::of_agent(&types));
        reason.map_or(String::new(), |reason| {
            let before = "tool a sent a Out message that does not conform to its type: ";
            let misfit = reason.strip_prefix(before);
            misfit.unwrap_or_else(|| panic!("{reason}")).to_owned()
        })
    }

    #[test]
    fn a_value_has_the_json_type_its_schema_names() {
        for (schema, message, want) in [
            (
                "{type: string}",
                "1",
                "f is integer where string is expected",
            ),
            (
                "{type: string}",
                "null",
                "f is null where string is expected",
            ),
            ("{type: number}", "1", ""),
            (
                "{type: number}",
                r#""1""#,
                "f is string where number is expected",
            ),
            ("{type: integer}", "1.0", ""),
            (
                "{type: integer}",
                "1.5",
                "f is number where integer is expected",
            ),
            (
                "{type: boolean}",
                "[]",
                "f is array where boolean is expected",
            ),
            ("{type: array}", "{}", "f is object where array is expected"),
            (
                "{type: object}",
                "true",
                "f is boolean where object is expected",
            ),
            (
                "{$type: builtin.Text}",
                "1",
                "f is integer where string is expected",
            ),
            ("{$type: builtin.Object}", "1", ""),
            ("{$type: t.Any}", "null", ""),
            ("{description: Anything.}", "[1]", ""),
        ] {
            let schema = format!("{{type: object, properties: {{f: {schema}}}}}");
            let message = format!(r#"{{"f": {message}}}"#);
            assert_eq!(misfit(&schema, &message), want, "{schema}: {message}");
        }
    }

    #[test]
    fn an_enum_holds_the_value_and_comes_before_the_type() {
        for (schema, message, want) in [
            ("{type: string, enum: [a, b]}", r#""b""#, ""),
            (
                "{type: string, enum: [a, b]}",
                r#""c""#,
                "f is c, not one of [a b]",
            ),
            (
                "{type: string, enum: [a, b]}",
                "null",
                "f is <nil>, not one of [a b]",
            ),
            ("{type: integer, enum: [1, 2]}", "2.0", ""),
            (
                "{type: integer, enum: [1, 2]}",
                "3",
                "f is 3, not one of [1 2]",
            ),
            ("{enum: [a, 1]}", "1", ""),
        ] {
            let schema = format!("{{type: object, properties: {{f: {schema}}}}}");
            let message = format!(r#"{{"f": {message}}}"#);
            assert_eq!(misfit(&schema, &message), want, "{schema}: {message}");
        }
    }

    #[test]
    fn the_first_misfit_is_the_one_that_is_named() {
        let schema = "{type: object, required: [b, a], properties: \
                      {d: {type: string}, c: {type: array, items: {type: object, required: [g]}}}}";
        for (message, want) in [
            ("{}", "a is required and missing"),
            (r#"{"a": 1, "d": 1}"#, "b is required and missing"),
            (
                r#"{"a": 1, "b": 1, "d": 1, "c": [{"g": 1}, {}]}"#,
                "c.1.g is required and missing",
            ),
            (
                r#"{"a": 1, "b": 1, "d": 1, "c": []}"#,
                "d is integer where string is expected",
            ),
            (r#"{"a": 1, "b": null, "e": 1}"#, ""),
            ("[]", "the value is array where object is expected"),
            ("no", "the body is not JSON"),
        ] {
            assert_eq!(misfit(schema, message), want, "{message}");
        }
    }

    #[test]
    fn a_union_is_held_to_the_variant_its_field_names() {
        let schema = "{type: object, properties: {f: {oneOf: [{$type: t.X}, {$type: t.Y}], discriminator: op}}}";
        for (value, want) in [
            (r#"{"op": "x", "n": 1}"#, ""),
            (r#"{"op": "y", "n": "any"}"#, ""),
            (
                r#"{"op": "x", "n": "1"}"#,
                "f.n is string where integer is expected",
            ),
            (
                r#"{"op": "z"}"#,
                "f.op is z, which names no variant of the union",
            ),
            ("{}", "f.op is required and missing"),
            ("1", "f is integer where an object of a union is expected"),
        ] {
            let message = format!(r#"{{"f": {value}}}"#);
            assert_eq!(misfit(schema, &message), want, "{message}");
        }
    }

    #[test]
    fn a_text_is_any_output_and_a_message_without_a_type_too() {
        assert_eq!(misfit("{type: string}", "no JSON"), "");
        let fields = "binary: a, signature: {input: builtin.Message, emits: \
                      [{signal: Text, message: builtin.Message<builtin.Text>}, \
                      {signal: Bare, message: builtin.Message}]}";
        let (tool, types) = declared(fields, &TYPES);
        for signal in ["Text", "Bare", "Undeclared"] {
            let reason = sent(&tool, signal, b"no JSON", &Types::of_agent(&types));
            assert_eq!(reason, None, "{signal}");
        }
    }

    #[test]
    fn a_tool_receives_the_fields_it_reads_from_the_message() {
        let schema =
            "{type: object, required: [f, g], properties: {f: {type: string}, g: {type: string}}}";
        let of = |argv: &str, message: &str| {
            let fields = format!(
                "binary: a, argv: [{argv}], signature: {{input: builtin.Message<t.In>, \
                 emits: [{{signal: Out, message: builtin.Message}}]}}"
            );
            let (tool, types) = declared(&fields, &[("In", schema)]);
            let types = Types::of_agent(&types);
            received(&tool, "Seed", message.as_bytes(), &types)
        };
        let both = "{field: f, source: $from(l).f}, {field: g, source: $from(l).g}";
        let one = "{field: f}, {field: g, source: $from(l).g}";
        let missing = "tool a receives a Seed message that does not fit its input: \
                       f is required and missing (R-TOOL-003)";
        for (argv, message, want) in [
            (one, "{}", Some(missing)),
            (one, r#"{"f": "t"}"#, None),
            // A field that a step gives need not be there, and has to fit if it is.
            (
                one,
                r#"{"f": "t", "g": 1}"#,
                Some(
                    "tool a receives a Seed message that does not fit its input: \
                     g is integer where string is expected (R-TOOL-003)",
                ),
            ),
            (both, "{}", None),
            (both, r#"{"g": 1}"#, None),
            // The tool itself says what a message without fields lacks.
            (one, "a text", None),
            (one, "[]", None),
        ] {
            assert_eq!(of(argv, message).as_deref(), want, "{argv}: {message}");
        }
    }
}
