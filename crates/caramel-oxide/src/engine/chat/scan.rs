// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The first fault of a text that should be JSON, in agent-kernel's words, and
//! the members of one that is an object (srd024-the-tool-kinds R8.3, R8.4).
//!
//! The words go to the model, which corrects its reply by them, so they are kept
//! byte for byte while the engines are compared. No JSON crate has them, and
//! none tells a name's value as it was written. The scanner holds its place in
//! a list of its own and not on the stack, since a model writes the text.

use std::fmt::Write as _;

/// The most values that may stand inside each other.
const DEPTH: usize = 10_000;
/// How many bytes a `\u` escape has.
const ESCAPE: usize = 6;
const END: &str = "unexpected end of JSON input";

/// What kind of value a JSON text holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

/// Returns the kind of the value that the JSON `text` begins with.
pub(super) fn kind(text: &str) -> Kind {
    match text.trim_start_matches(WHITE).as_bytes().first() {
        Some(b'{') => Kind::Object,
        Some(b'[') => Kind::Array,
        Some(b'"') => Kind::String,
        Some(b't' | b'f') => Kind::Bool,
        Some(b'n') => Kind::Null,
        _ => Kind::Number,
    }
}

/// The characters between the parts of a JSON text.
pub(super) const WHITE: [char; 4] = [' ', '\t', '\r', '\n'];

/// Returns the first fault of `text`, or `None` when it is JSON. A half of a
/// surrogate pair is no fault.
pub(super) fn fault(text: &str) -> Option<String> {
    Scanner::new(text).scan(&mut Vec::new()).err()
}

/// Returns the members of the object that the JSON `text` is, each one's name
/// with its escapes read and its value as it is written, in their order and
/// also those of a name that stands twice. Another value has none.
pub(super) fn members(text: &str) -> Vec<(String, &str)> {
    let spans = spans(text, Kind::Object).into_iter();
    spans
        .map(|[name, from, to]| (unquoted(&text[name..]), &text[from..to]))
        .collect()
}

/// Returns the items of the array that the JSON `text` is, as they are written.
/// Another value has none.
pub(super) fn items(text: &str) -> Vec<&str> {
    let spans = spans(text, Kind::Array).into_iter();
    spans.map(|[_, from, to]| &text[from..to]).collect()
}

/// Returns the places of each value that the JSON `text` of a kind holds itself.
fn spans(text: &str, wanted: Kind) -> Vec<[usize; 3]> {
    let mut spans = Vec::new();
    if kind(text) != wanted || Scanner::new(text).scan(&mut spans).is_err() {
        return Vec::new();
    }
    spans
}

/// Returns the text of the JSON string that `text` begins with. A half of a
/// surrogate pair becomes U+FFFD.
pub(super) fn unquoted(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text.chars();
    rest.next();
    while let Some(c) = rest.next() {
        match c {
            '"' => break,
            '\\' => match rest.next() {
                Some('b') => out.push('\u{8}'),
                Some('f') => out.push('\u{c}'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('u') => {
                    let high = code(&mut rest);
                    let mut ahead = rest.clone();
                    let pair = (ahead.next(), ahead.next()) == (Some('\\'), Some('u'));
                    let low = pair.then(|| code(&mut ahead));
                    let units = [high, low.unwrap_or_default()];
                    let both = low.and_then(|_| char::decode_utf16(units).next()?.ok());
                    match (char::from_u32(high.into()), both) {
                        (Some(c), _) => out.push(c),
                        (None, Some(c)) => {
                            out.push(c);
                            rest = ahead;
                        }
                        (None, None) => out.push(char::REPLACEMENT_CHARACTER),
                    }
                }
                Some(c) => out.push(c),
                None => break,
            },
            c => out.push(c),
        }
    }
    out
}

/// Reads the four digits of an escape.
fn code(rest: &mut std::str::Chars<'_>) -> u16 {
    let digits = rest.by_ref().take(ESCAPE - 2);
    digits.fold(0, |code, digit| {
        code << 4 | u16::try_from(digit.to_digit(16).unwrap_or_default()).unwrap_or_default()
    })
}

/// What has to come next at a place of the text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    /// A value, or the end of the array that has just begun.
    ValueOrEnd,
    Value,
    /// A name, or the end of the object that has just begun.
    NameOrEnd,
    Name,
    /// What follows a value.
    After,
}

/// The place of the scanner in a text.
struct Scanner<'t> {
    bytes: &'t [u8],
    at: usize,
    /// For each value that holds the place, whether it is an object.
    open: Vec<bool>,
}

impl<'t> Scanner<'t> {
    fn new(text: &'t str) -> Self {
        Self {
            bytes: text.as_bytes(),
            at: 0,
            open: Vec::new(),
        }
    }

    /// Goes through the text, and adds the places of each value that the
    /// outermost one holds itself: where its name begins, and where it begins
    /// and ends. An item of an array has no name and begins there.
    fn scan(&mut self, members: &mut Vec<[usize; 3]>) -> Result<(), String> {
        let mut next = Next::Value;
        loop {
            self.white();
            next = match next {
                Next::ValueOrEnd if self.peek() == Some(b']') => self.close(members),
                Next::NameOrEnd if self.peek() == Some(b'}') => self.close(members),
                Next::NameOrEnd | Next::Name => {
                    self.name(members)?;
                    Next::Value
                }
                Next::ValueOrEnd | Next::Value => self.value(members)?,
                Next::After => match (self.open.last(), self.peek()) {
                    (None, None) => return Ok(()),
                    (None, Some(_)) => return Err(self.wrong("after top-level value")),
                    (Some(false), Some(b',')) => {
                        self.at += 1;
                        Next::Value
                    }
                    (Some(true), Some(b',')) => {
                        self.at += 1;
                        Next::Name
                    }
                    (Some(false), Some(b']')) | (Some(true), Some(b'}')) => self.close(members),
                    (Some(false), _) => return Err(self.wrong("after array element")),
                    (Some(true), _) => return Err(self.wrong("after object key:value pair")),
                },
            };
        }
    }

    /// Ends the value that holds the place.
    fn close(&mut self, members: &mut [[usize; 3]]) -> Next {
        self.at += 1;
        self.open.pop();
        self.ended(members);
        Next::After
    }

    /// Notes where a value ends, when the place is in the outermost one again.
    fn ended(&self, members: &mut [[usize; 3]]) {
        if self.open.len() == 1
            && let Some(member) = members.last_mut()
        {
            member[2] = self.at;
        }
    }

    fn name(&mut self, members: &mut Vec<[usize; 3]>) -> Result<(), String> {
        let name = self.at;
        match self.peek() {
            Some(b'"') => self.string()?,
            _ => return Err(self.wrong("looking for beginning of object key string")),
        }
        self.white();
        if self.peek() != Some(b':') {
            return Err(self.wrong("after object key"));
        }
        self.at += 1;
        self.white();
        if self.open.len() == 1 {
            members.push([name, self.at, self.at]);
        }
        Ok(())
    }

    fn value(&mut self, members: &mut Vec<[usize; 3]>) -> Result<Next, String> {
        if self.open == [false] {
            members.push([self.at; 3]);
        }
        match self.peek() {
            Some(c @ (b'{' | b'[')) => {
                self.at += 1;
                if self.open.len() == DEPTH {
                    return Err("exceeded max depth".to_owned());
                }
                self.open.push(c == b'{');
                return Ok(match c {
                    b'{' => Next::NameOrEnd,
                    _ => Next::ValueOrEnd,
                });
            }
            Some(b'"') => self.string()?,
            Some(b't') => self.literal("true")?,
            Some(b'f') => self.literal("false")?,
            Some(b'n') => self.literal("null")?,
            Some(b'-' | b'0'..=b'9') => self.number()?,
            _ => return Err(self.wrong("looking for beginning of value")),
        }
        self.ended(members);
        Ok(Next::After)
    }

    fn literal(&mut self, word: &str) -> Result<(), String> {
        for c in word.chars() {
            if self.peek().map(char::from) != Some(c) {
                return Err(self.wrong(&format!("in literal {word} (expecting '{c}')")));
            }
            self.at += 1;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<(), String> {
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        // A digit after a 0 is no part of the number.
        if self.peek() == Some(b'0') {
            self.at += 1;
        } else {
            self.digits()?;
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        Ok(())
    }

    /// Passes over the digits that have to stand here.
    fn digits(&mut self) -> Result<(), String> {
        let from = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at == from {
            return Err(self.wrong("in numeric literal"));
        }
        Ok(())
    }

    fn string(&mut self) -> Result<(), String> {
        self.at += 1;
        loop {
            match self.peek() {
                None => return Err(END.to_owned()),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(());
                }
                Some(b'\\') => self.escape()?,
                Some(..b' ') => return Err(self.wrong("in string")),
                Some(_) => self.at += 1,
            }
        }
    }

    /// Passes over an escape, or returns the fault with as much of it as was
    /// read: two bytes, or up to six that begin with `\u`.
    fn escape(&mut self) -> Result<(), String> {
        let rest = &self.bytes[self.at..];
        let length = match rest.get(1) {
            None => return Err(END.to_owned()),
            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => 2,
            Some(b'u') => {
                let what = &rest[..ESCAPE.min(rest.len())];
                if !what[2..].iter().all(u8::is_ascii_hexdigit) {
                    return Err(invalid_escape(what));
                }
                if what.len() < ESCAPE {
                    return Err(END.to_owned());
                }
                ESCAPE
            }
            Some(_) => return Err(invalid_escape(&rest[..2])),
        };
        self.at += length;
        Ok(())
    }

    fn white(&mut self) {
        while self.peek().is_some_and(|c| WHITE.contains(&char::from(c))) {
            self.at += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    /// Returns the fault that the character here is, or that the text ends.
    fn wrong(&self, place: &str) -> String {
        let rest = self.bytes[self.at..].utf8_chunks().next();
        match rest.and_then(|chunk| chunk.valid().chars().next()) {
            None => END.to_owned(),
            Some(c) => format!("invalid character {} {place}", quoted_char(c)),
        }
    }
}

fn invalid_escape(what: &[u8]) -> String {
    let plain = str::from_utf8(what).ok();
    let plain = plain.filter(|text| {
        let shown = |c: char| is_shown(c) && c != ' ' && c != '`' && c != '\u{fffd}';
        text.chars().all(shown)
    });
    match plain {
        Some(text) => format!("invalid escape sequence `{text}` in string"),
        None => format!("invalid escape sequence {} in string", quoted(what)),
    }
}

/// Writes `text` in quotes as Go's `%q` does.
pub(in super::super) fn quoted(text: impl AsRef<[u8]>) -> String {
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

/// Writes `c` in single quotes as Go's `%q` does.
fn quoted_char(c: char) -> String {
    let mut out = String::from('\'');
    push(&mut out, c, '\'');
    out.push('\'');
    out
}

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
fn is_shown(c: char) -> bool {
    let text: String = ['a', c].into_iter().collect();
    matches!(c, '"' | '\'' | '\\') || text.escape_debug().eq(text.chars())
}

#[cfg(test)]
mod tests {
    use super::{DEPTH, fault, items, members, quoted, unquoted};

    /// agent-kernel's word for each, which is the standard library's of its
    /// language (v0.20261203.0). `talk/replies.json` has more of them.
    #[test]
    fn a_fault_is_named_as_agent_kernel_names_it() {
        for (text, want) in [
            ("", "unexpected end of JSON input"),
            (" \n", "unexpected end of JSON input"),
            ("[1, 2", "unexpected end of JSON input"),
            (r#"{"a": "b"#, "unexpected end of JSON input"),
            (r#""\u00"#, "unexpected end of JSON input"),
            ("tr", "unexpected end of JSON input"),
            ("x", "invalid character 'x' looking for beginning of value"),
            (
                "\u{feff}1",
                r"invalid character '\ufeff' looking for beginning of value",
            ),
            ("[,", "invalid character ',' looking for beginning of value"),
            (
                "{a",
                "invalid character 'a' looking for beginning of object key string",
            ),
            (
                r#"{"a": 1,}"#,
                "invalid character '}' looking for beginning of object key string",
            ),
            (r#"{"a"; 1}"#, "invalid character ';' after object key"),
            (
                r#"{"a": 1 "b"}"#,
                r#"invalid character '"' after object key:value pair"#,
            ),
            ("[1 2]", "invalid character '2' after array element"),
            ("[1]]", "invalid character ']' after top-level value"),
            ("01", "invalid character '1' after top-level value"),
            ("-x", "invalid character 'x' in numeric literal"),
            ("1.e", "invalid character 'e' in numeric literal"),
            ("1e+", "unexpected end of JSON input"),
            (
                "trUe",
                "invalid character 'U' in literal true (expecting 'u')",
            ),
            (
                "nul\n",
                r"invalid character '\n' in literal null (expecting 'l')",
            ),
            ("\"a\tb\"", r"invalid character '\t' in string"),
            (
                "'a'",
                r"invalid character '\'' looking for beginning of value",
            ),
            (r#""\q""#, r"invalid escape sequence `\q` in string"),
            (r#""\u12z4""#, r"invalid escape sequence `\u12z4` in string"),
            (r#""\ ""#, r#"invalid escape sequence "\\ " in string"#),
        ] {
            assert_eq!(fault(text).as_deref(), Some(want), "{text:?}");
        }
        for text in [
            " {} ",
            r#"{"a": [1, -0.5e+3, true, null, {"b": "\"é\/\ud83d"}]}"#,
            "0",
        ] {
            assert_eq!(fault(text), None, "{text}");
        }
    }

    #[test]
    fn a_text_may_hold_so_many_values_in_each_other() {
        let nested = |depth| "[".repeat(depth) + &"]".repeat(depth);
        assert_eq!(fault(&nested(DEPTH)), None);
        let deeper = fault(&nested(DEPTH + 1));
        assert_eq!(deeper.as_deref(), Some("exceeded max depth"));
    }

    #[test]
    fn the_members_of_an_object_are_as_they_are_written() {
        let text = r#" {"\u0061" : [1 , {"c": 2}], "b":{} , "a": "\"" } "#;
        let want = [("a", r#"[1 , {"c": 2}]"#), ("b", "{}"), ("a", r#""\"""#)];
        let found = members(text);
        let found: Vec<_> = found
            .iter()
            .map(|(name, value)| (&**name, *value))
            .collect();
        assert_eq!(found, want);
        for text in ["[1]", "{", "null", r#""{}""#] {
            assert_eq!(members(text), []);
        }
    }

    #[test]
    fn the_items_of_an_array_are_as_they_are_written() {
        let text = r#" [ 1.50 , [2, {"a": [3]}],{"b" : [ ]} , "]" , null ] "#;
        let want = [
            "1.50",
            r#"[2, {"a": [3]}]"#,
            r#"{"b" : [ ]}"#,
            r#""]""#,
            "null",
        ];
        assert_eq!(items(text), want);
        for text in ["[ ]", "[1", r#"{"a": [1]}"#, "1", r#""[1]""#] {
            assert_eq!(items(text), [""; 0], "{text}");
        }
    }

    #[test]
    fn half_a_surrogate_pair_is_no_character() {
        for (text, want) in [
            (r#""a\n\t\u00e9\/""#, "a\n\té/"),
            (r#""\ud83d\ude00""#, "\u{1f600}"),
            (r#""\ud83dx""#, "\u{fffd}x"),
            (r#""\ud83d\ud83d\ude00""#, "\u{fffd}\u{1f600}"),
            (r#""\ude00\u0041""#, "\u{fffd}A"),
        ] {
            assert_eq!(unquoted(text), want, "{text}");
        }
    }

    #[test]
    fn a_name_is_quoted_with_what_a_reader_does_not_see_escaped() {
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
}
