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

//! The body of a request to a model: what is taken out of it before it is
//! compared, and where two bodies part (st036-every-word-the-same R1.2).
//!
//! Two bodies are the same when they are the same text, and not when they only
//! mean the same: the order of keys and the way that a number or a character is
//! written count too. A body is JSON, and what differs between two runs of one
//! engine stands in its strings. So a string is read before anything is taken out
//! of it, and the rest of it stays as it was written.

use std::collections::HashMap;
use std::fmt::Write as _;

use serde::de::IgnoredAny;

use super::taken_out::Circumstances;

/// Takes out of bodies what differs between two runs of one engine.
///
/// A conversation is sent again with each turn, so a string that was read once is
/// remembered.
pub struct Cleaner<'a> {
    here: &'a Circumstances,
    strings: HashMap<String, String>,
}

impl<'a> Cleaner<'a> {
    pub fn new(here: &'a Circumstances) -> Self {
        Self {
            here,
            strings: HashMap::new(),
        }
    }

    /// The body without what differs between two runs of one engine. One that is
    /// no JSON is a text like any other.
    pub fn clean(&mut self, body: &str) -> String {
        if !is_json(body) {
            return self.here.take_out(body);
        }
        let mut written = String::with_capacity(body.len());
        let mut rest = body;
        while let Some(begins) = rest.find('"') {
            let (before, string) = rest.split_at(begins + 1);
            let (string, after) = string.split_at(length_of_string(string));
            written.push_str(before);
            let here = self.here;
            written.push_str(
                self.strings
                    .entry(string.to_owned())
                    .or_insert_with(|| clean_string(here, string)),
            );
            written.push('"');
            rest = after.get(1..).unwrap_or_default();
        }
        written.push_str(rest);
        written
    }
}

fn is_json(text: &str) -> bool {
    serde_json::from_str::<IgnoredAny>(text).is_ok()
}

/// How long a string of JSON is, whose first quote was read, up to its last one.
fn length_of_string(text: &str) -> usize {
    let mut escaped = false;
    text.find(|character| {
        let ends = character == '"' && !escaped;
        escaped = character == '\\' && !escaped;
        ends
    })
    .unwrap_or(text.len())
}

/// Takes out of what stands between the quotes of a string.
fn clean_string(here: &Circumstances, string: &str) -> String {
    let mut text = String::with_capacity(string.len());
    // The place in the string of each byte of the text.
    let mut places = Vec::with_capacity(string.len() + 1);
    let mut at = 0;
    while at < string.len() {
        let (character, length) = character(&string[at..]);
        places.resize(places.len() + character.len_utf8(), at);
        text.push(character);
        at += length;
    }
    places.push(string.len());
    here.take_out_spelled(&text, |at, character| {
        &string[places[at]..places[at + character.len_utf8()]]
    })
}

/// The character at the start of a string's rest, and how many bytes it has there.
/// Half of a pair that is not whole reads as the sign for no character.
fn character(string: &str) -> (char, usize) {
    let unit = |at: usize| {
        string
            .get(at..)
            .and_then(|rest| rest.strip_prefix("\\u"))
            .and_then(|digits| u16::from_str_radix(digits.get(..4)?, 16).ok())
    };
    let mut characters = string.chars();
    match (characters.next(), characters.next()) {
        (Some('\\'), Some('u')) => {
            let units = [unit(0), unit("\\u0000".len())];
            let mut read = char::decode_utf16(units.into_iter().map_while(|unit| unit));
            match read.next() {
                Some(Ok(character)) => (character, "\\u0000".len() * character.len_utf16()),
                _ => (
                    char::REPLACEMENT_CHARACTER,
                    "\\u0000".len().min(string.len()),
                ),
            }
        }
        (Some('\\'), Some(escaped)) => {
            let character = match escaped {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                itself => itself,
            };
            (character, 1 + escaped.len_utf8())
        }
        (Some(character), _) => (character, character.len_utf8()),
        (None, _) => (char::REPLACEMENT_CHARACTER, 0),
    }
}

/// Where two bodies part.
#[derive(Debug, PartialEq, Eq)]
pub struct Parting {
    /// The way to the value, as `messages.4.content`. It is empty when the bodies
    /// part otherwise than in a value.
    pub place: String,
    /// What stands there in each.
    pub one: String,
    pub other: String,
}

/// Finds where two bodies part that are not the same: at the first value that
/// differs, or else at the first that has another place, or else in what is
/// between the values.
pub fn part(one: &str, other: &str) -> Parting {
    let whole = || Parting {
        place: String::new(),
        one: one.to_owned(),
        other: other.to_owned(),
    };
    if !is_json(one) || !is_json(other) {
        return whole();
    }
    let (values, others) = (values(one), values(other));
    let same = values.iter().zip(&others).take_while(|(a, b)| a == b);
    let at = same.count();
    match (values.get(at), others.get(at)) {
        (None, None) => whole(),
        (Some(value), Some(other)) if value.place == other.place => Parting {
            place: value.place.clone(),
            one: value.written.to_owned(),
            other: other.written.to_owned(),
        },
        (value, other) => {
            let place = |value: Option<&Value>| {
                value.map_or("the end of the body".to_owned(), |value| {
                    value.place.clone()
                })
            };
            Parting {
                place: String::new(),
                one: place(value),
                other: place(other),
            }
        }
    }
}

/// A value of a body that holds no other, or that is empty.
#[derive(Debug, PartialEq, Eq)]
struct Value<'a> {
    place: String,
    written: &'a str,
}

/// What a value lies in, and which one of it comes next.
enum Holder<'a> {
    Array(usize),
    /// The key is none until it is read.
    Object(Option<&'a str>),
}

/// The values of a body, which is JSON, in the order they are written in.
fn values(body: &str) -> Vec<Value<'_>> {
    let mut values = Vec::new();
    let mut holders: Vec<Holder> = Vec::new();
    let mut rest = body;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\r', '\n', ':']);
        let Some(first) = rest.chars().next() else {
            return values;
        };
        let length = match first {
            '"' => length_of_string(&rest[1..]) + 2,
            '{' | '[' if is_empty(rest) => rest.find(['}', ']']).map_or(rest.len(), |at| at + 1),
            '{' | '[' | '}' | ']' | ',' => 1,
            _ => rest
                .find([',', '}', ']', ' ', '\t', '\r', '\n'])
                .unwrap_or(rest.len()),
        };
        let (token, after) = rest.split_at(length.min(rest.len()));
        rest = after;
        match (token, holders.last_mut()) {
            ("{", _) => holders.push(Holder::Object(None)),
            ("[", _) => holders.push(Holder::Array(0)),
            ("}" | "]", _) => drop(holders.pop()),
            (",", Some(Holder::Array(index))) => *index += 1,
            (",", Some(Holder::Object(key))) => *key = None,
            (_, Some(Holder::Object(key @ None))) => *key = Some(token.trim_matches('"')),
            _ => values.push(Value {
                place: place(&holders),
                written: token,
            }),
        }
    }
}

/// Whether an object or an array at the start of a text has nothing in it.
fn is_empty(text: &str) -> bool {
    text[1..].trim_start().starts_with(['}', ']'])
}

/// The way through the holders, with a dot between two steps.
fn place(holders: &[Holder]) -> String {
    let mut place = String::new();
    for holder in holders {
        if !place.is_empty() {
            place.push('.');
        }
        // A String takes any text.
        let _ = match holder {
            Holder::Array(index) => write!(place, "{index}"),
            Holder::Object(key) => write!(place, "{}", key.unwrap_or_default()),
        };
    }
    place
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::SystemTime;

    use super::*;

    const ID: &str = "0544e1d90c941aecab7941929b4f0af7686ead96";

    fn clean(body: &str) -> String {
        let now = SystemTime::now();
        let here = Circumstances::new(Path::new("/work/first/TestA"), now, now);
        Cleaner::new(&here).clean(body)
    }

    #[test]
    fn a_text_inside_json_is_read_before_anything_is_taken_out_of_it() {
        let cases = [
            // The id begins a line, so it is no rest of a longer word.
            (
                format!(r#"{{"content":"merged\n{ID}\t\"{ID}\""}}"#),
                r#"{"content":"merged\n<commit>\t\"<commit>\""}"#,
            ),
            (
                r#"["\/work\/first\/TestA/x", "\u002fwork/first/TestA"]"#.to_owned(),
                r#"["<test>/x", "<test>"]"#,
            ),
            // A path that ends with a quote inside a string.
            (
                r#"{"a":"{\"path\":\"/work/first/TestA\",\"n\":1}"}"#.to_owned(),
                r#"{"a":"{\"path\":\"<test>\",\"n\":1}"}"#,
            ),
            // No JSON.
            (format!("no JSON {ID} \""), "no JSON <commit> \""),
        ];
        for (body, want) in cases {
            assert_eq!(clean(&body), want, "from {body}");
        }
    }

    #[test]
    fn what_stays_is_written_as_it_was() {
        for body in [
            r#"{ "b": 1.0, "a": 1e2, "c": [ ], "d": {} }"#,
            r#"{"a":"\u003ctool\u003e <tool> \/ / \u00e9 é \ud83d\ude00 😀 \\ \"","b":""}"#,
            "{\"a\":\"one\\\\\",\"b\":\"\\ud83d alone\"}\n",
            "\"\"",
            "",
            "{\"a\": \"cut",
        ] {
            assert_eq!(clean(body), body);
        }
    }

    #[test]
    fn two_bodies_part_at_the_first_value_that_differs() {
        let body = r#"{"messages":[{"role":"system","content":"a"},{"role":"user","content":"<b>"}],"options":{"n":1,"t":0.1},"tools":[]}"#;
        let parted = |from: &str, to: &str| {
            assert!(body.contains(from), "{from}");
            let Parting { place, one, other } = part(body, &body.replacen(from, to, 1));
            [place, one, other]
        };
        let cases = [
            // Another message, and the same one in another spelling.
            (("<b>", "c"), ["messages.1.content", "\"<b>\"", "\"c\""]),
            (
                ("<b>", "\\u003cb>"),
                ["messages.1.content", "\"<b>\"", "\"\\u003cb>\""],
            ),
            (("0.1", "1e-1"), ["options.t", "0.1", "1e-1"]),
            (("[]", "null"), ["tools", "[]", "null"]),
            (("[]", "[ ]"), ["tools", "[]", "[ ]"]),
            // Other keys, another order of them, and a value that is not there.
            (("\"n\"", "\"m\""), ["", "options.n", "options.m"]),
            (
                ("\"n\":1,\"t\":0.1", "\"t\":0.1,\"n\":1"),
                ["", "options.n", "options.t"],
            ),
            ((",\"tools\":[]", ""), ["", "tools", "the end of the body"]),
            (
                (",{\"role\":\"user\",\"content\":\"<b>\"}", ""),
                ["", "messages.1.role", "options.n"],
            ),
        ];
        for ((from, to), want) in cases {
            assert_eq!(parted(from, to), want, "{from} to {to}");
        }
    }

    #[test]
    fn two_bodies_that_part_between_their_values_are_shown_whole() {
        for (one, other) in [
            ("{\"a\":1}", "{\"a\": 1}"),
            ("{\"a\":1}", "{\"a\":1}\n"),
            ("{\"a\":1}", "{\"a\":1"),
        ] {
            let parting = part(one, other);
            assert_eq!(
                [&parting.place, &parting.one, &parting.other],
                ["", one, other]
            );
        }
    }
}
