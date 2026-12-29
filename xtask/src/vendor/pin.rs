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

//! The text of the vendored specification's pin, written and read here and not
//! with a YAML library: `serde_yaml` is archived, so it left the workspace's lock
//! (ARCHITECTURE `technology_choices`, the vendored pin). The pin has one form, a
//! mapping of its fields with the files a mapping beneath, and this reads that
//! form back and no other YAML.
//!
//! A scalar is plain where YAML reads it back as the same string, and is in
//! double quotes elsewhere, with the escapes JSON and YAML share.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use anyhow::{Context, Result, bail, ensure};

/// The comment the pin opens with.
const HEADER: &str = "\
# Copyright (C) 2026 Petar Djukic
# SPDX-License-Identifier: GPL-3.0-only
#
# Written by `cargo xtask vendor-spec`, which takes v2.0/ from a
# loom-specification checkout at the tag below; `cargo xtask ci` checks every
# vendored file against its SHA-256 here. Re-vendor rather than edit by hand.

";

/// The field that holds the files, a mapping beneath it.
const FILES: &str = "files";

/// What stands before each file's entry under [`FILES`].
const INDENT: &str = "  ";

/// The plain scalars YAML reads as something other than a string.
const KEYWORDS: [&str; 9] = ["null", "true", "false", "yes", "no", "on", "off", "y", "n"];

/// Where the vendored copy came from, and what each of its files hashes to.
#[derive(Debug, PartialEq, Eq)]
pub struct Pin {
    pub repository: String,
    pub tag: String,
    pub commit: String,
    pub directory: String,
    /// Each file's path, as in loom-specification, and its SHA-256 in hex.
    pub files: BTreeMap<String, String>,
}

impl Pin {
    /// Writes the pin's text: its header, then each field in order, and each
    /// file in the order of its path.
    pub fn text(&self) -> String {
        let mut text = HEADER.to_owned();
        for (field, value) in self.scalars() {
            // Writing to a String cannot fail.
            let _ = writeln!(text, "{field}: {}", scalar(value));
        }
        if self.files.is_empty() {
            let _ = writeln!(text, "{FILES}: {{}}");
        } else {
            let _ = writeln!(text, "{FILES}:");
            for (path, hash) in &self.files {
                let _ = writeln!(text, "{INDENT}{}: {}", scalar(path), scalar(hash));
            }
        }
        text
    }

    /// Reads a pin from the text that [`Pin::text`] writes. Lines that are blank
    /// or comments are passed over.
    ///
    /// # Errors
    ///
    /// Returns an error naming the line of anything else, of a field this does
    /// not know or that comes twice, or of a field that is missing.
    pub fn read(text: &str) -> Result<Self> {
        let mut fields = BTreeMap::new();
        let mut files: Option<BTreeMap<String, String>> = None;
        let mut in_files = false;
        for (index, line) in text.lines().enumerate() {
            let line = line.trim_end();
            let content = line.trim_start();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            let at = || format!("line {} of the pin", index + 1);
            if let Some(entry) = line.strip_prefix(INDENT) {
                let Some(files) = files.as_mut().filter(|_| in_files) else {
                    bail!("{}: an entry indented outside {FILES}", at());
                };
                let (path, hash) = entry_of(entry).with_context(at)?;
                let hash = hash.with_context(|| format!("{}: {path} has no hash", at()))?;
                ensure!(
                    files.insert(path.clone(), hash).is_none(),
                    "{}: {path} comes twice",
                    at()
                );
                continue;
            }
            in_files = false;
            if line == format!("{FILES}: {{}}") {
                ensure!(files.is_none(), "{}: {FILES} comes twice", at());
                files = Some(BTreeMap::new());
                continue;
            }
            let (field, value) = entry_of(line).with_context(at)?;
            match value {
                None if field == FILES => {
                    ensure!(files.is_none(), "{}: {FILES} comes twice", at());
                    files = Some(BTreeMap::new());
                    in_files = true;
                }
                None => bail!("{}: {field} has no value", at()),
                Some(_) if field == FILES => bail!("{}: {FILES} is no mapping", at()),
                Some(value) => {
                    ensure!(
                        Self::FIELDS.contains(&field.as_str()),
                        "{}: the pin has no field {field}",
                        at()
                    );
                    ensure!(
                        fields.insert(field.clone(), value).is_none(),
                        "{}: {field} comes twice",
                        at()
                    );
                }
            }
        }
        let mut take = |field: &str| {
            fields
                .remove(field)
                .with_context(|| format!("the pin has no {field}"))
        };
        Ok(Self {
            repository: take("repository")?,
            tag: take("tag")?,
            commit: take("commit")?,
            directory: take("directory")?,
            files: files.with_context(|| format!("the pin has no {FILES}"))?,
        })
    }

    /// The fields that hold one scalar each, in the order they are written.
    const FIELDS: [&str; 4] = ["repository", "tag", "commit", "directory"];

    fn scalars(&self) -> [(&str, &str); 4] {
        let [repository, tag, commit, directory] = Self::FIELDS;
        [
            (repository, &self.repository),
            (tag, &self.tag),
            (commit, &self.commit),
            (directory, &self.directory),
        ]
    }
}

/// Writes `value` plain where YAML reads that back as the same string, and in
/// double quotes elsewhere.
fn scalar(value: &str) -> String {
    if is_plain(value) {
        return value.to_owned();
    }
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for character in value.chars() {
        match character {
            '"' | '\\' => {
                quoted.push('\\');
                quoted.push(character);
            }
            control if control.is_control() => {
                let _ = write!(quoted, "\\u{:04x}", u32::from(control));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// Whether YAML reads `value`, written plain, as the same string: a word of
/// letters, digits, `.`, `/`, and `-` that begins with a letter and is no
/// keyword, or a hexadecimal number with a letter that no decimal one has and
/// that is no binary one of YAML 1.1, as `0b101`.
fn is_plain(value: &str) -> bool {
    let word = value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"./-".contains(&byte));
    let named = value
        .bytes()
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic())
        && !KEYWORDS.contains(&value.to_ascii_lowercase().as_str());
    let hexadecimal = value.bytes().all(|byte| byte.is_ascii_hexdigit())
        && value
            .bytes()
            .any(|byte| matches!(byte.to_ascii_lowercase(), b'a'..=b'd' | b'f'))
        && !value
            .strip_prefix("0b")
            .is_some_and(|digits| digits.bytes().all(|byte| b"01".contains(&byte)));
    word && (named || hexadecimal)
}

/// Reads `key: value`, or `key:` with no value, as [`Pin::text`] writes them.
fn entry_of(line: &str) -> Result<(String, Option<String>)> {
    let (key, rest) = read_scalar(line)?;
    let Some(rest) = rest.strip_prefix(':') else {
        bail!("{key} is not followed by a colon");
    };
    if rest.is_empty() {
        return Ok((key, None));
    }
    let Some(rest) = rest.strip_prefix(' ') else {
        bail!("the colon after {key} is not followed by a space");
    };
    let (value, rest) = read_scalar(rest)?;
    ensure!(rest.is_empty(), "{key}'s value is followed by {rest:?}");
    Ok((key, Some(value)))
}

/// Reads a scalar at the start of `text`, plain or in double quotes, and returns
/// it with what follows it.
fn read_scalar(text: &str) -> Result<(String, &str)> {
    if text.starts_with('"') {
        let mut escaped = false;
        for (index, character) in text.char_indices().skip(1) {
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => {
                    let (quoted, rest) = text.split_at(index + 1);
                    let value = serde_json::from_str(quoted)
                        .with_context(|| format!("{quoted} is not a scalar in double quotes"))?;
                    return Ok((value, rest));
                }
                _ => {}
            }
        }
        bail!("{text} has no closing quote");
    }
    let end = text
        .find(|character: char| !(character.is_ascii_alphanumeric() || "./-".contains(character)))
        .unwrap_or(text.len());
    let (value, rest) = text.split_at(end);
    ensure!(
        is_plain(value),
        "{text:?} begins with no scalar that the pin writes plain"
    );
    Ok((value.to_owned(), rest))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn the_committed_pin_is_read_and_written_back_byte_for_byte() {
        let path = crate::workspace_root()
            .join(super::super::VENDOR_ROOT)
            .join(super::super::PIN_FILE);
        let committed = fs::read_to_string(&path).expect("the pin is committed");
        let pin = Pin::read(&committed).expect("the committed pin reads");
        assert_eq!(pin.tag, "loom-specification/v2.0.0");
        assert_eq!(pin.directory, "v2.0");
        assert_eq!(pin.commit.len(), 40, "{}", pin.commit);
        assert!(pin.files.contains_key("v2.0/language.yaml"), "{pin:?}");
        assert!(pin.files.values().all(|hash| hash.len() == 64), "{pin:?}");
        assert_eq!(pin.text(), committed, "vendor-spec writes the same bytes");
    }

    #[test]
    fn a_pin_reads_back_as_it_was_written_whatever_its_strings() {
        let odd = [
            "0000000000000000000000000000000000000000",
            "1e5",
            "true",
            "No",
            "0b1010",
            "2026-12-05",
            "v2.0/a b.yaml",
            "v2.0/a: b # c.yaml",
            "\"quoted\" \\ and \u{7f}\t\n",
            "v2.0/ünïcode.yaml",
            "",
        ];
        for value in odd {
            let pin = Pin {
                repository: value.to_owned(),
                tag: value.to_owned(),
                commit: value.to_owned(),
                directory: value.to_owned(),
                files: BTreeMap::from([(value.to_owned(), value.to_owned())]),
            };
            let text = pin.text();
            assert_eq!(Pin::read(&text).expect("it reads back"), pin, "{text}");
        }
        let empty = Pin {
            files: BTreeMap::new(),
            ..Pin::read("repository: r\ntag: t\ncommit: c\ndirectory: d\nfiles: {}\n")
                .expect("a pin with no files reads")
        };
        assert_eq!(Pin::read(&empty.text()).expect("it reads back"), empty);
    }

    #[test]
    fn only_strings_are_plain() {
        for plain in [
            "v2.0",
            "v2.0/README.md",
            "00d15d1d378ac",
            "0b0439738c90",
            "mesh-intelligence/x",
        ] {
            assert!(is_plain(plain), "{plain}");
        }
        for quoted in [
            "", "123", "1e5", "0b1010", "null", "Yes", "a b", "a:b", ".inf", "-1",
        ] {
            assert!(!is_plain(quoted), "{quoted}");
        }
    }

    #[test]
    fn a_pin_of_another_form_is_refused() {
        let whole = "repository: r\ntag: t\ncommit: c\ndirectory: d\nfiles:\n  v2.0/a: ab\n";
        Pin::read(whole).expect("the form reads");
        for (name, text) in [
            ("a missing field", whole.replace("tag: t\n", "")),
            ("an unknown field", format!("{whole}other: o\n")),
            ("a field twice", format!("tag: u\n{whole}")),
            ("a file twice", format!("{whole}  v2.0/a: cd\n")),
            (
                "a file outside files",
                whole.replace("files:\n", "") + "files: {}\n",
            ),
            ("a file with no hash", whole.replace(": ab", ":")),
            (
                "files as a scalar",
                whole.replace(":\n  v2.0/a: ab", ": ab"),
            ),
            (
                "a value that is no scalar of the pin",
                whole.replace("c\n", "[c]\n"),
            ),
            ("a value with a comment", whole.replace("c\n", "c # no\n")),
            ("a quote that does not close", whole.replace("c\n", "\"c\n")),
            ("a number", whole.replace("c\n", "12\n")),
            ("no space after the colon", whole.replace("tag: t", "tag:t")),
            ("a deeper indent", whole.replace("  v2.0", "    v2.0")),
        ] {
            assert!(Pin::read(&text).is_err(), "refuses {name}: {text}");
        }
    }
}
