// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Values and the two forms a value is written in (srd023-the-run R3.7).
//!
//! A word prints these texts, so each one is byte for byte what agent-kernel
//! writes: names sorted, numbers as 64-bit floats in their shortest form.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub use serde_json::Value;

use crate::model;

/// The characters the JSON form escapes beside those JSON itself requires.
const HTML: [char; 3] = ['<', '>', '&'];

/// Parses `text` as one JSON value, or returns `None` when it is not JSON. A
/// byte inside a string that is no UTF-8 is read as [`text`] reads it, and the
/// escape of half a surrogate pair as U+FFFD.
#[must_use]
pub fn parse(text: impl AsRef<[u8]>) -> Option<Value> {
    let text = self::text(text.as_ref());
    let value = serde_json::from_str(&text).ok();
    value.or_else(|| serde_json::from_str(&paired(&text)?).ok())
}

/// Writes each escape that is half a surrogate pair as the one of U+FFFD, which
/// the parser refuses otherwise. A text without any gives none.
fn paired(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    let mut halves = false;
    while let Some(at) = rest.find('\\') {
        let (before, escape) = rest.split_at(at);
        out.push_str(before);
        // Both are ASCII, except for the character after a backslash that is no
        // escape, and then the text is no JSON.
        let length = match unit(escape) {
            None => 2,
            Some(0xD800..0xDC00) if matches!(unit(&escape[6..]), Some(0xDC00..0xE000)) => 12,
            Some(0xD800..0xE000) => {
                out.push_str(r"\ufffd");
                halves = true;
                rest = &escape[6..];
                continue;
            }
            Some(_) => 6,
        };
        out.push_str(escape.get(..length)?);
        rest = &escape[length..];
    }
    halves.then(|| out + rest)
}

/// Returns the code of the `\u` escape that `text` begins with.
fn unit(text: &str) -> Option<u16> {
    let digits = text.strip_prefix(r"\u")?.get(..4)?;
    u16::from_str_radix(digits, 16).ok()
}

/// Returns `bytes` as text, with U+FFFD for each byte that is no UTF-8.
#[must_use]
pub fn text(bytes: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = str::from_utf8(bytes) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        out.push_str(chunk.valid());
        out.extend(chunk.invalid().iter().map(|_| char::REPLACEMENT_CHARACTER));
    }
    Cow::Owned(out)
}

/// Returns a value of a declaration, such as a builtin's `config`, as JSON. A
/// number that JSON cannot hold, such as `.inf`, stays the text it is.
#[must_use]
pub fn declared(value: &model::Value) -> Value {
    match value {
        model::Value::Scalar(scalar) => match scalar.kind {
            model::ScalarKind::Null => Value::Null,
            model::ScalarKind::Boolean => value.boolean().into(),
            model::ScalarKind::Integer | model::ScalarKind::Float => value
                .integer()
                .map(Value::from)
                .or_else(|| parse(&scalar.text))
                .unwrap_or_else(|| scalar.text.as_str().into()),
            model::ScalarKind::Text => scalar.text.as_str().into(),
        },
        model::Value::Sequence(items) => items.iter().map(|item| declared(&item.value)).collect(),
        model::Value::Mapping(entries) => entries
            .iter()
            .map(|(name, item)| (name.value.clone(), declared(&item.value)))
            .collect(),
        // R-INTRO-005 refuses an alias, so no checked declaration has one.
        model::Value::Alias(name) => name.as_str().into(),
    }
}

/// Writes `value` as compact JSON with `<`, `>`, and `&` escaped.
#[must_use]
pub fn json(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value);
    out
}

/// Writes a declared scalar as [`json`] does, with the digits of a whole number
/// as they are. No value that was read has any but a float's.
pub(super) fn exact(value: &Value) -> String {
    match value {
        Value::Number(number) if !number.is_f64() => number.to_string(),
        value => json(value),
    }
}

/// Writes `value` as plain text: a string as itself, null as the empty text,
/// and anything else as its JSON.
#[must_use]
pub fn plain(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => json(value),
    }
}

/// Writes `text` as a JSON string, as [`json`] writes one.
#[must_use]
pub fn quoted(text: &str) -> String {
    let mut out = String::new();
    write_string(&mut out, text, is_escaped);
    out
}

/// Writes `text` as a JSON string in which `<`, `>`, and `&` stand for
/// themselves.
pub(super) fn quoted_openly(text: &str) -> String {
    let mut out = String::new();
    write_string(&mut out, text, is_separator);
    out
}

/// Writes a number as JSON does: an exponent only below 1e-6 or from 1e21 on.
#[must_use]
pub fn number(value: f64) -> String {
    let size = value.abs();
    if size != 0.0 && !(1e-6..1e21).contains(&size) {
        let text = format!("{value:e}");
        return if size < 1.0 {
            text
        } else {
            text.replacen('e', "e+", 1)
        };
    }
    value.to_string()
}

/// Writes a JSON number in decimal digits, with no exponent.
pub(crate) fn decimal(number: &serde_json::Number) -> String {
    float(number).to_string()
}

/// Returns a JSON number as the 64-bit float every number of a run is.
pub(crate) fn float(number: &serde_json::Number) -> f64 {
    number.as_f64().unwrap_or(f64::NAN)
}

/// Returns a number without its fraction, as agent-kernel passes one on.
// The cut is what is asked for, and a number past the ends becomes the end.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn whole(number: f64) -> i64 {
    number as i64
}

/// Returns the kind of a value that is no text, by agent-kernel's name for it
/// (srd024-the-tool-kinds R1.3, R6.2).
pub(super) fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "<nil>",
        Value::Bool(_) => "bool",
        Value::Number(_) => "float64",
        Value::String(_) => "string",
        Value::Array(_) => "[]interface {}",
        Value::Object(_) => "map[string]interface {}",
    }
}

/// Writes the JSON text `text` without the white space between its parts. Its
/// names keep their order and its numbers their digits, and only `<`, `>`, `&`,
/// U+2028, and U+2029 are escaped, as [`json`] escapes them.
#[must_use]
pub fn compact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut inside, mut escaped) = (false, false);
    for c in text.chars() {
        match c {
            ' ' | '\t' | '\n' | '\r' if !inside => {}
            c if is_escaped(c) => write_code(&mut out, c),
            c => out.push(c),
        }
        inside ^= c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
    }
    out
}

/// Writes a value as agent-kernel's language prints one (srd024-the-tool-kinds
/// R6.2): `[a 1 <nil>]` and `map[key:value]`.
pub(crate) fn bare(value: &Value) -> String {
    match value {
        Value::Null => "<nil>".to_owned(),
        Value::Bool(held) => held.to_string(),
        Value::Number(number) => exponential(float(number)),
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(bare).collect();
            format!("[{}]", items.join(" "))
        }
        Value::Object(fields) => {
            let fields: BTreeMap<_, _> = fields.iter().collect();
            let fields = fields.iter().map(|(key, value)| (key, bare(value)));
            let fields: Vec<String> = fields
                .map(|(key, value)| format!("{key}:{value}"))
                .collect();
            format!("map[{}]", fields.join(" "))
        }
    }
}

/// Writes a number with an exponent of two digits below 1e-4 or from 1e6 on.
fn exponential(value: f64) -> String {
    let text = format!("{value:e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    match exponent.parse::<i32>() {
        Ok(exponent @ ..-4) => format!("{digits}e-{:02}", exponent.abs()),
        Ok(exponent @ 6..) => format!("{digits}e+{exponent:02}"),
        _ => value.to_string(),
    }
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(held) => out.push_str(if *held { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&number(float(n))),
        Value::String(text) => write_string(out, text, is_escaped),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Object(fields) => {
            // Sorted here, whatever order serde_json's map keeps: a crate that
            // turns on its preserve_order feature must not change a report.
            let mut fields: Vec<_> = fields.iter().collect();
            fields.sort_by_key(|(name, _)| *name);
            out.push('{');
            for (index, (name, item)) in fields.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_string(out, name, is_escaped);
                out.push(':');
                write_value(out, item);
            }
            out.push('}');
        }
    }
}

/// Says whether a character is escaped that JSON lets stand.
fn is_escaped(c: char) -> bool {
    is_separator(c) || HTML.contains(&c)
}

/// Says whether a character is one that only separates lines or paragraphs.
fn is_separator(c: char) -> bool {
    matches!(c, '\u{2028}' | '\u{2029}')
}

fn write_code(out: &mut String, c: char) {
    // Writing to a String cannot fail.
    let _ = write!(out, "\\u{:04x}", u32::from(c));
}

/// Writes a JSON string with those characters escaped that JSON requires, and
/// those that `escaped` names.
fn write_string(out: &mut String, text: &str, escaped: impl Fn(char) -> bool) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' || escaped(c) => write_code(out, c),
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::{compact, declared, json, number, parse, plain, text};
    use crate::model::{Body, map};

    #[test]
    fn a_value_is_written_as_json_the_way_agent_kernel_writes_it() {
        for (text, want) in [
            (r#"{"z": 1, "a": "<"}"#, r#"{"a":"\u003c","z":1}"#),
            (r#"{"b": [1.0, {"z": null}]}"#, r#"{"b":[1,{"z":null}]}"#),
            ("12345678901234567890", "12345678901234567000"),
            (r#""é\u2028\u0001\n/""#, r#""é\u2028\u0001\n/""#),
            ("true", "true"),
        ] {
            assert_eq!(
                parse(text).map(|v| json(&v)).as_deref(),
                Some(want),
                "{text}"
            );
        }
    }

    #[test]
    fn a_compact_text_keeps_the_order_and_the_spelling() {
        for (text, want) in [
            (
                "{ \"z\": 1.50,\n\t\"a\" : [ 1e3, null ] }\r\n",
                r#"{"z":1.50,"a":[1e3,null]}"#,
            ),
            (r#"" a \" b \\" "#, r#"" a \" b \\""#),
            (r#"["\\", " "]"#, r#"["\\"," "]"#),
            ("\"<\u{2028}&é\"", r#""\u003c\u2028\u0026é""#),
        ] {
            assert_eq!(compact(text), want, "{text}");
        }
    }

    #[test]
    fn a_value_is_written_as_plain_text_with_a_string_as_itself() {
        for (text, want) in [
            (r#""a<b>&""#, "a<b>&"),
            ("null", ""),
            ("false", "false"),
            ("100000000.5", "100000000.5"),
            (r#"{"b": "<", "a": [1.5]}"#, r#"{"a":[1.5],"b":"\u003c"}"#),
        ] {
            assert_eq!(
                parse(text).map(|v| plain(&v)).as_deref(),
                Some(want),
                "{text}"
            );
        }
    }

    #[test]
    fn a_number_takes_an_exponent_only_at_the_ends_of_the_scale() {
        for (value, want) in [
            (3.0, "3"),
            (-0.5, "-0.5"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.5e22, "1.5e+22"),
            (0.000_001, "0.000001"),
            (1e-7, "1e-7"),
            (0.0, "0"),
        ] {
            assert_eq!(number(value), want);
        }
    }

    #[test]
    fn text_that_is_no_json_has_no_value() {
        assert!(parse("name: x").is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn half_a_surrogate_pair_is_one_replacement_character() {
        for (text, want) in [
            (
                r#"["\ud83d", "\ude00\ud83d"]"#,
                "[\"\u{fffd}\",\"\u{fffd}\u{fffd}\"]",
            ),
            (
                r#""\\ud83d \ud83d\ude00 \uD800\n""#,
                "\"\\\\ud83d \u{1f600} \u{fffd}\\n\"",
            ),
            (r#""\ud83d\ud83d\ude00""#, "\"\u{fffd}\u{1f600}\""),
        ] {
            let value = parse(text).map(|value| json(&value));
            assert_eq!(value.as_deref(), Some(want), "{text}");
        }
        for text in [
            r#""\ud83d"#,
            r#""\ud83d \q""#,
            r#""\ud83d \é""#,
            r#""\ud83d \"#,
            r#""\u+83""#,
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }

    #[test]
    fn each_byte_that_is_no_utf_8_is_one_replacement_character() {
        assert_eq!(
            text(b"a\xff\xfeb\xe2\x82"),
            "a\u{fffd}\u{fffd}b\u{fffd}\u{fffd}"
        );
        let value = parse(b"{\"a\": \"x\xff\"}").expect("JSON");
        assert_eq!(json(&value), "{\"a\":\"x\u{fffd}\"}");
        assert!(parse(b"\xff{}").is_none(), "outside a string");
    }

    #[test]
    fn a_declaration_s_value_keeps_its_kinds() {
        let unit = "kind: tool-declaration\nschema_version: 1\nunit: u\ntools:\n  \
                    - {name: t, type: builtin, init: f, config: {t: \"2\", i: 0x10, f: 1.5, \
                    b: true, n: null, l: [a, .inf]}, signature: {input: builtin.Message, emits: []}}\n";
        let (document, _) = map("u.yaml", unit).into_parts();
        let Some(Body::Declarations(unit)) = document.map(|document| document.body) else {
            panic!("a declaration unit");
        };
        let Some(crate::model::ToolKind::Builtin(tool)) = &unit.tools[0].value.kind else {
            panic!("a builtin");
        };
        let config = tool.config.as_ref().expect("a config");
        assert_eq!(
            json(&declared(&config.value)),
            r#"{"b":true,"f":1.5,"i":16,"l":["a",".inf"],"n":null,"t":"2"}"#
        );
    }
}
