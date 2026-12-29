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

//! A `pattern` of a schema, read as Go reads a regular expression
//! (srd024-the-tool-kinds R13.2).
//!
//! The crate `regex` has the syntax of Go's, which is RE2's, and its own
//! meaning for four escapes: `\d`, `\w`, `\s`, and `\b` are of Unicode there
//! and of ASCII in Go. Each is written out here as the class or the border
//! that Go means before the pattern is built: `\d` as the digits 0 to 9, `\w`
//! as those, the letters a to z and A to Z, and `_`, `\s` as the tab, the
//! newline, the form feed, the carriage return, and the space, and `\b` as
//! the border of such a word. So are their negations. In a set, `[` that opens
//! no class of POSIX, `&`, and `~` stand for themselves in Go and are
//! operators of sets in the crate, so they are escaped. Everything else is
//! the same in both. A pattern is searched for anywhere in a text.

use regex::bytes::Regex;

/// What `\d`, `\w`, and `\s` hold in Go, as the members of a set.
const DIGIT: &str = "0-9";
const WORD: &str = "0-9A-Za-z_";
const SPACE: &str = r"\t\n\f\r ";

/// A pattern, built.
#[derive(Debug, Clone)]
pub(super) struct Pattern {
    /// As the schema writes it.
    text: String,
    regex: Regex,
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Pattern {}

impl Pattern {
    /// Builds the pattern `text`.
    ///
    /// # Errors
    ///
    /// Returns why Go would not read it, in the crate's words.
    pub(super) fn new(text: &str) -> Result<Self, String> {
        let regex = Regex::new(&as_go_means(text)).map_err(|error| error.to_string())?;
        Ok(Self {
            text: text.to_owned(),
            regex,
        })
    }

    /// The pattern as the schema writes it.
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    /// Whether the pattern is found anywhere in `text`.
    pub(super) fn is_found(&self, text: &str) -> bool {
        self.regex.is_match(text.as_bytes())
    }
}

/// Returns the pattern with the escapes whose meaning differs written out as
/// Go means them.
fn as_go_means(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    // Whether the pattern is in a set, and whether a `]` there would be its
    // first member, which stands for itself.
    let mut in_set = false;
    let mut first = false;
    while let Some(c) = chars.next() {
        if c == '\\' {
            let Some(escaped) = chars.next() else {
                out.push(c);
                break;
            };
            match (escaped, in_set) {
                ('b', false) => out.push_str(r"(?-u:\b)"),
                ('B', false) => out.push_str(r"(?-u:\B)"),
                ('d' | 'w' | 's', true) => out.push_str(members(escaped)),
                ('d' | 'w' | 's', false) => {
                    out.push('[');
                    out.push_str(members(escaped));
                    out.push(']');
                }
                ('D' | 'W' | 'S', _) => {
                    out.push_str("[^");
                    out.push_str(members(escaped.to_ascii_lowercase()));
                    out.push(']');
                }
                (escaped, _) => {
                    out.push(c);
                    out.push(escaped);
                }
            }
            first = false;
            continue;
        }
        if !in_set {
            out.push(c);
            if c == '[' {
                in_set = true;
                first = true;
                if chars.next_if_eq(&'^').is_some() {
                    out.push('^');
                }
            }
            continue;
        }
        match c {
            ']' if !first => {
                in_set = false;
                out.push(c);
            }
            '[' if chars.peek() == Some(&':') => {
                // A class of POSIX, as `[:alpha:]`, to its end.
                out.push(c);
                for c in chars.by_ref() {
                    out.push(c);
                    if c == ']' {
                        break;
                    }
                }
            }
            '[' | '&' | '~' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
        first = false;
    }
    out
}

/// Returns the members of Go's set for `\d`, `\w`, or `\s`.
fn members(class: char) -> &'static str {
    match class {
        'd' => DIGIT,
        'w' => WORD,
        _ => SPACE,
    }
}

#[cfg(test)]
mod tests {
    use super::{Pattern, as_go_means};

    fn found(pattern: &str, text: &str) -> bool {
        Pattern::new(pattern).expect("a pattern").is_found(text)
    }

    #[test]
    fn the_four_escapes_are_of_ascii_as_in_go() {
        assert!(found(r"^\d+$", "0129"));
        assert!(!found(r"^\d+$", "٣"));
        assert!(found(r"^\D$", "٣"));
        assert!(!found(r"^\w+$", "é"));
        assert!(found(r"^\w+$", "a_Z9"));
        assert!(!found(r"\s", "\u{a0}\u{2028}\u{b}"));
        assert!(found(r"^\s+$", "\t\n\u{c}\r "));
        assert!(found(r"^[^\s#]", "\u{a0}x"));
        assert!(!found(r"^[^\s#]", " x"));
        assert!(!found(r"\bé", " é") && found(r"\bé", "aé"));
        assert!(found(r"a\b", "aé") && found(r"a\B", "ab") && !found(r"a\B", "aé"));
    }

    #[test]
    fn unicode_stays_where_go_has_it() {
        assert!(found(r"^\p{L}+$", "café"));
        assert!(found(r"(?i)^É$", "é"));
        assert!(found(r"(?s)a.b", "a\nb"));
        assert!(!found(r"a.b", "a\nb"));
        assert!(found(r"^.$", "é"));
    }

    #[test]
    fn a_set_holds_what_go_holds() {
        assert_eq!(as_go_means(r"[a[b&&c~~d]"), r"[a\[b\&\&c\~\~d]");
        assert_eq!(as_go_means(r"[[:alpha:]\d]"), r"[[:alpha:]0-9]");
        assert!(found(r"^[]a]+$", "]a"));
        assert!(found(r"^[a&&b]+$", "&"));
        assert!(Pattern::new(r"(?=x)").is_err());
        assert!(Pattern::new(r"[a-").is_err());
    }
}
