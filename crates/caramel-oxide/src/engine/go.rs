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

//! Go's forms of a value, which agent-kernel writes: `%v`, which writes it bare,
//! `%q`, which quotes a text, and `%T`, which names its type. Every kind of tool
//! writes them here, because a word prints them.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::json::{self, Value};

/// What `%v` writes for null.
pub(super) const NIL: &str = "<nil>";

/// Writes a value as `%v` does (srd024-the-tool-kinds R5.3, R6.2): a text as
/// itself, null as `<nil>`, and a list and an object as [`list`] and [`map`]
/// write them.
pub(super) fn bare(value: &Value) -> String {
    match value {
        Value::Null => NIL.to_owned(),
        Value::Bool(held) => held.to_string(),
        Value::Number(number) => float(json::float(number)),
        Value::String(text) => text.clone(),
        Value::Array(items) => list(items.iter().map(bare)),
        Value::Object(fields) => {
            let fields: BTreeMap<_, _> = fields.iter().collect();
            map(fields.into_iter().map(|(name, field)| (name, bare(field))))
        }
    }
}

/// Writes the items of a list, each as `%v` wrote it, as `%v` does:
/// `[a 1 <nil>]`.
pub(super) fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(" "))
}

/// Writes the fields of an object in the order of their names, each value as
/// `%v` wrote it, as `%v` does: `map[key:value]`.
pub(super) fn map<'a>(fields: impl Iterator<Item = (&'a String, String)>) -> String {
    let fields = fields.map(|(name, value)| format!("{name}:{value}"));
    format!("map[{}]", fields.collect::<Vec<_>>().join(" "))
}

/// Writes a number as `%v` does, with an exponent of two digits or more below
/// 1e-4 and from 1e6 on.
pub(super) fn float(value: f64) -> String {
    let text = format!("{value:e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    match exponent.parse::<i32>() {
        Ok(exponent @ ..-4) => format!("{digits}e-{:02}", exponent.abs()),
        Ok(exponent @ 6..) => format!("{digits}e+{exponent:02}"),
        _ => value.to_string(),
    }
}

/// Returns the type of a value that is no text as `%T` names it
/// (srd024-the-tool-kinds R1.3, R6.2).
pub(super) fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => NIL,
        Value::Bool(_) => "bool",
        Value::Number(_) => "float64",
        Value::String(_) => "string",
        Value::Array(_) => "[]interface {}",
        Value::Object(_) => "map[string]interface {}",
    }
}

/// Writes `text` in quotes as `%q` does: a character a reader does not see, a
/// NUL among them, as its escape, and a byte that is no UTF-8 as `\x` and its
/// digits.
pub(super) fn quoted(text: impl AsRef<[u8]>) -> String {
    let mut out = String::from('"');
    for chunk in text.as_ref().utf8_chunks() {
        for c in chunk.valid().chars() {
            push(&mut out, c, '"');
        }
        for byte in chunk.invalid() {
            // Writing to a String cannot fail.
            let _ = write!(out, "\\x{byte:02x}");
        }
    }
    out.push('"');
    out
}

/// Writes `c` in single quotes as `%q` does.
pub(super) fn quoted_char(c: char) -> String {
    let mut out = String::from('\'');
    push(&mut out, c, '\'');
    out.push('\'');
    out
}

/// Writes `c` as `%q` does between the quotes `quote`.
fn push(out: &mut String, c: char, quote: char) {
    let escape = match c {
        '\\' => "\\\\",
        '\u{7}' => "\\a",
        '\u{8}' => "\\b",
        '\u{c}' => "\\f",
        '\n' => "\\n",
        '\r' => "\\r",
        '\t' => "\\t",
        '\u{b}' => "\\v",
        c if c == quote => {
            out.push('\\');
            return out.push(c);
        }
        c if is_shown(c) => return out.push(c),
        c => {
            let code = u32::from(c);
            // Writing to a String cannot fail.
            let _ = match code {
                0..=0x7f => write!(out, "\\x{code:02x}"),
                0x80..=0xffff => write!(out, "\\u{code:04x}"),
                _ => write!(out, "\\U{code:08x}"),
            };
            return;
        }
    };
    out.push_str(escape);
}

/// Says whether a character is one a reader sees. It is asked after a letter,
/// since the standard library escapes a mark that follows none.
pub(super) fn is_shown(c: char) -> bool {
    let text: String = ['a', c].into_iter().collect();
    matches!(c, '"' | '\'' | '\\') || text.escape_debug().eq(text.chars())
}

#[cfg(test)]
mod tests {
    use super::super::json::{self, Value};
    use super::{bare, quoted};

    fn value(text: &str) -> Value {
        json::parse(text).expect("JSON")
    }

    #[test]
    fn a_value_is_written_bare_as_agent_kernel_writes_it() {
        for (json, text) in [
            ("12", "12"),
            ("-3", "-3"),
            ("-0.0", "-0"),
            ("1.5", "1.5"),
            ("999999", "999999"),
            ("1000000", "1e+06"),
            ("1234567890", "1.23456789e+09"),
            ("1e21", "1e+21"),
            ("1e300", "1e+300"),
            ("0.0001", "0.0001"),
            ("0.00001", "1e-05"),
            ("true", "true"),
            ("null", "<nil>"),
            (r#"["a","b",1,null]"#, "[a b 1 <nil>]"),
            ("[]", "[]"),
            (r#"{"b":1,"a":"x y"}"#, "map[a:x y b:1]"),
            ("{}", "map[]"),
        ] {
            assert_eq!(bare(&value(json)), text, "{json}");
        }
    }

    #[test]
    fn a_text_is_quoted_with_what_a_reader_does_not_see_escaped() {
        for (text, want) in [
            (&b"a 'b'"[..], r#""a 'b'""#),
            (b"\"\\\n\x07\x0b\x01\x7f", r#""\"\\\n\a\v\x01\x7f""#),
            (b"\xff\xc3", r#""\xff\xc3""#),
            (
                "é中\u{301}\u{1f600}\u{a0}\u{200b}\u{e0001}".as_bytes(),
                "\"é中\u{301}\u{1f600}\\u00a0\\u200b\\U000e0001\"",
            ),
        ] {
            assert_eq!(quoted(text), want);
        }
    }

    /// A NUL is written as its escape, as Go writes it, and not as itself
    /// (caramel-oxide#309).
    #[test]
    fn a_nul_is_quoted_as_its_escape() {
        assert_eq!(quoted("a\0b"), r#""a\x00b""#);
    }
}
