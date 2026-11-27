// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The reader: the mapping's walk over the spanned tree, and its refusals.
//!
//! Every read names the statement that fixes the form it reads, so a node of
//! the wrong form is refused under that statement, at that node's span and
//! path. An alias is passed over without a second finding: R-INTRO-005
//! already refuses it where it is written.

use crate::finding::{Finding, NodePath, Statement};
use crate::syntax::{Content, Entry, Node, ScalarStyle, Span};

use super::located::{Located, Value};

/// The plain scalars YAML's core schema reads as null.
const NULLS: [&str; 4] = ["~", "null", "Null", "NULL"];

/// The plain scalars YAML's core schema reads as true.
const TRUES: [&str; 3] = ["true", "True", "TRUE"];

/// The plain scalars YAML's core schema reads as false.
const FALSES: [&str; 3] = ["false", "False", "FALSE"];

/// The mapping's state: the document's file and the findings so far.
pub(super) struct Reader {
    file: String,
    findings: Vec<Finding>,
}

/// A mapping being read, with its path.
pub(super) struct Fields<'n> {
    pub(super) node: &'n Node,
    pub(super) path: NodePath,
    entries: &'n [Entry],
}

/// One entry of a mapping being read; its path names the value.
pub(super) struct Field<'n> {
    pub(super) key: &'n Node,
    pub(super) value: &'n Node,
    pub(super) path: NodePath,
}

impl Reader {
    pub(super) fn new(file: &str) -> Self {
        Self {
            file: file.to_owned(),
            findings: Vec::new(),
        }
    }

    pub(super) fn file(&self) -> &str {
        &self.file
    }

    /// Records a finding of `statement` at `span` and `node`.
    pub(super) fn refuse(
        &mut self,
        statement: Statement,
        span: Span,
        node: &NodePath,
        message: String,
    ) {
        let finding = Finding::new(statement, &self.file, span, node.clone(), message);
        self.findings.push(finding);
    }

    /// Returns the findings in R3.3's order, each once (R2.6).
    pub(super) fn finish(mut self) -> Vec<Finding> {
        self.findings.sort();
        self.findings.dedup();
        self.findings
    }

    /// Reads a mapping, refusing any other node under `statement`.
    pub(super) fn fields<'n>(
        &mut self,
        node: &'n Node,
        path: &NodePath,
        statement: Statement,
        what: &str,
    ) -> Option<Fields<'n>> {
        match node.content() {
            Content::Mapping(entries) => Some(Fields {
                node,
                path: path.clone(),
                entries,
            }),
            Content::Alias(_) => None,
            other => {
                let message = format!("{what} is {}, not a mapping", describe(other));
                self.refuse(statement, node.span(), path, message);
                None
            }
        }
    }

    /// Reads the entry at `key`, refusing its absence under `statement` at
    /// the mapping that lacks it (R2.4).
    pub(super) fn require<'n>(
        &mut self,
        fields: &Fields<'n>,
        key: &str,
        statement: Statement,
        what: &str,
    ) -> Option<Field<'n>> {
        let field = fields.get(key);
        if field.is_none() {
            let message = format!("{what} lacks `{key}`");
            self.refuse(statement, fields.node.span(), &fields.path, message);
        }
        field
    }

    /// Reads a non-empty scalar's text.
    pub(super) fn text(
        &mut self,
        node: &Node,
        path: &NodePath,
        statement: Statement,
        what: &str,
    ) -> Option<Located<String>> {
        match node.content() {
            Content::Scalar(scalar) if is_null(scalar.text(), scalar.style()) => {
                self.refuse(statement, node.span(), path, format!("{what} is empty"));
                None
            }
            Content::Scalar(scalar) => Some(located(node, path, scalar.text().to_owned())),
            Content::Alias(_) => None,
            other => {
                let message = format!("{what} is {}, not a scalar", describe(other));
                self.refuse(statement, node.span(), path, message);
                None
            }
        }
    }

    /// Reads the text at `key` when the mapping has one.
    pub(super) fn text_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Option<Located<String>> {
        let field = fields.get(key)?;
        self.text(field.value, &field.path, statement, &format!("`{key}`"))
    }

    /// Reads the text at `key`, refusing its absence.
    pub(super) fn required_text(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
        what: &str,
    ) -> Option<Located<String>> {
        let field = self.require(fields, key, statement, what)?;
        self.text(field.value, &field.path, statement, &format!("`{key}`"))
    }

    /// Reads the non-negative integer at `key` when the mapping has one.
    pub(super) fn integer_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Option<Located<u64>> {
        let field = fields.get(key)?;
        let text = self.text(field.value, &field.path, statement, &format!("`{key}`"))?;
        let parsed = plain(field.value).and_then(plain_integer);
        if parsed.is_none() {
            let message = format!("`{key}` is `{}`, not a non-negative integer", text.value);
            self.refuse(statement, text.span, &text.node, message);
        }
        parsed.map(|number| Located::new(number, text.span, text.node))
    }

    /// Reads the boolean at `key` when the mapping has one.
    pub(super) fn boolean_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Option<Located<bool>> {
        let field = fields.get(key)?;
        let text = self.text(field.value, &field.path, statement, &format!("`{key}`"))?;
        let parsed = plain(field.value).and_then(|plain| {
            TRUES
                .contains(&plain)
                .then_some(true)
                .or_else(|| FALSES.contains(&plain).then_some(false))
        });
        if parsed.is_none() {
            let message = format!("`{key}` is `{}`, not true or false", text.value);
            self.refuse(statement, text.span, &text.node, message);
        }
        parsed.map(|flag| Located::new(flag, text.span, text.node))
    }

    /// Reads a sequence's items, refusing any other node.
    pub(super) fn items<'n>(
        &mut self,
        node: &'n Node,
        path: &NodePath,
        statement: Statement,
        what: &str,
    ) -> Option<&'n [Node]> {
        match node.content() {
            Content::Sequence(items) => Some(items),
            Content::Alias(_) => None,
            other => {
                let message = format!("{what} is {}, not a sequence", describe(other));
                self.refuse(statement, node.span(), path, message);
                None
            }
        }
    }

    /// Reads the sequence of names at `key`, empty when the mapping has none.
    pub(super) fn texts_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Vec<Located<String>> {
        let Some(field) = fields.get(key) else {
            return Vec::new();
        };
        let what = format!("`{key}`");
        let Some(items) = self.items(field.value, &field.path, statement, &what) else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let path = field.path.index(index);
            names.extend(self.text(item, &path, statement, &format!("an entry of {what}")));
        }
        names
    }

    /// Reads the value at `key` as one of a closed set of words.
    pub(super) fn pick_at<T: Copy>(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
        choices: &[(&str, T)],
    ) -> Option<Located<T>> {
        let text = self.text_at(fields, key, statement)?;
        let chosen = choices.iter().find(|(word, _)| *word == text.value);
        if chosen.is_none() {
            let words: Vec<&str> = choices.iter().map(|(word, _)| *word).collect();
            let message = format!(
                "`{key}` is `{}`, not one of {}",
                text.value,
                words.join(", ")
            );
            self.refuse(statement, text.span, &text.node, message);
        }
        chosen.map(|(_, choice)| Located::new(*choice, text.span, text.node))
    }

    /// Refuses every key of the mapping outside `allowed`, which a statement
    /// says the mapping carries and nothing else.
    pub(super) fn only(
        &mut self,
        fields: &Fields<'_>,
        allowed: &[&str],
        statement: Statement,
        what: &str,
    ) {
        for (key, field) in fields.each() {
            if !key.is_some_and(|key| allowed.contains(&key)) {
                let message = format!(
                    "{what} carries `{}`, and it carries only {}",
                    key.unwrap_or("a key that is not a scalar"),
                    allowed.join(", ")
                );
                self.refuse(statement, field.key.span(), &field.path, message);
            }
        }
    }

    /// Refuses `key` when the mapping carries it.
    pub(super) fn forbid(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
        why: &str,
    ) {
        if let Some(field) = fields.get(key) {
            let message = format!("`{key}` is refused: {why}");
            self.refuse(statement, field.key.span(), &field.path, message);
        }
    }
}

impl Reader {
    /// Reads the positive integer at `key` when the mapping has one.
    pub(super) fn positive_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Option<Located<u64>> {
        let number = self.integer_at(fields, key, statement)?;
        if number.value == 0 {
            let message = format!("`{key}` is 0, and it is a positive integer");
            self.refuse(statement, number.span, &number.node, message);
            return None;
        }
        Some(number)
    }

    /// Reads the sequence of non-negative integers at `key`, empty when the
    /// mapping has none.
    pub(super) fn integers_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Vec<Located<u64>> {
        let Some(field) = fields.get(key) else {
            return Vec::new();
        };
        let what = format!("`{key}`");
        let Some(items) = self.items(field.value, &field.path, statement, &what) else {
            return Vec::new();
        };
        let mut numbers = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let path = field.path.index(index);
            if let Some(number) = plain(item).and_then(plain_integer) {
                numbers.push(Located::new(number, item.span(), path));
            } else {
                let message = format!("an entry of {what} is not a non-negative integer");
                self.refuse(statement, item.span(), &path, message);
            }
        }
        numbers
    }

    /// Reads the text at `key` as a lowercase-kebab name, refusing any other.
    pub(super) fn kebab_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Option<Located<String>> {
        let name = self.text_at(fields, key, statement)?;
        if !is_kebab(&name.value) {
            let message = format!("`{key}` is `{}`, not a lowercase-kebab name", name.value);
            self.refuse(statement, name.span, &name.node, message);
        }
        Some(name)
    }
}

impl<'n> Fields<'n> {
    /// Returns the first entry whose keyname is `key`.
    pub(super) fn get(&self, key: &str) -> Option<Field<'n>> {
        self.entries
            .iter()
            .find(|entry| key_text(entry.key()) == Some(key))
            .map(|entry| Field {
                key: entry.key(),
                value: entry.value(),
                path: self.path.key(key),
            })
    }

    /// Reports whether the mapping carries `key`.
    pub(super) fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Returns every entry with its keyname's text, when the key is a scalar.
    pub(super) fn each(&self) -> impl Iterator<Item = (Option<&'n str>, Field<'n>)> + '_ {
        self.entries.iter().map(|entry| {
            let key = key_text(entry.key());
            let field = Field {
                key: entry.key(),
                value: entry.value(),
                path: self.path.key(key.unwrap_or_default()),
            };
            (key, field)
        })
    }

    /// Returns the span of the whole mapping.
    pub(super) fn span(&self) -> Span {
        self.node.span()
    }
}

/// Reads prose no statement gives a form, passing over anything but a scalar.
pub(super) fn prose_at(fields: &Fields<'_>, key: &str) -> Option<Located<String>> {
    let field = fields.get(key)?;
    match field.value.content() {
        Content::Scalar(scalar) => {
            Some(located(field.value, &field.path, scalar.text().to_owned()))
        }
        _ => None,
    }
}

/// Reads any node as the value it was written as.
pub(super) fn value(node: &Node, path: &NodePath) -> Located<Value> {
    let value = match node.content() {
        Content::Scalar(scalar) => Value::Scalar(scalar.text().to_owned()),
        Content::Alias(name) => Value::Alias(name.clone()),
        Content::Sequence(items) => Value::Sequence(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| value(item, &path.index(index)))
                .collect(),
        ),
        Content::Mapping(entries) => Value::Mapping(
            entries
                .iter()
                .map(|entry| {
                    let key = key_text(entry.key()).unwrap_or_default();
                    let child = path.key(key);
                    let name = Located::new(key.to_owned(), entry.key().span(), child.clone());
                    (name, value(entry.value(), &child))
                })
                .collect(),
        ),
    };
    located(node, path, value)
}

/// Returns a keyname's text, when the key is a scalar.
pub(super) fn key_text(node: &Node) -> Option<&str> {
    match node.content() {
        Content::Scalar(scalar) => Some(scalar.text()),
        _ => None,
    }
}

/// Returns a plain scalar's text, the only form the core schema resolves.
pub(super) fn plain(node: &Node) -> Option<&str> {
    match node.content() {
        Content::Scalar(scalar) if scalar.style() == ScalarStyle::Plain => Some(scalar.text()),
        _ => None,
    }
}

/// Parses a plain scalar as the core schema's non-negative integer: decimal,
/// `0o` octal, or `0x` hexadecimal.
pub(super) fn plain_integer(text: &str) -> Option<u64> {
    let digits = text.strip_prefix('+').unwrap_or(text);
    if let Some(octal) = digits.strip_prefix("0o") {
        return u64::from_str_radix(octal, 8).ok();
    }
    if let Some(hex) = digits.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16).ok();
    }
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Reports whether `text` is lowercase-kebab: lowercase letters and digits
/// in words joined by single hyphens.
pub(super) fn is_kebab(text: &str) -> bool {
    !text.is_empty()
        && text.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// Names a node's form for a message.
pub(super) fn describe(content: &Content) -> &'static str {
    match content {
        Content::Scalar(_) => "a scalar",
        Content::Sequence(_) => "a sequence",
        Content::Mapping(_) => "a mapping",
        Content::Alias(_) => "an alias",
    }
}

fn located<T>(node: &Node, path: &NodePath, value: T) -> Located<T> {
    Located::new(value, node.span(), path.clone())
}

fn is_null(text: &str, style: ScalarStyle) -> bool {
    style == ScalarStyle::Plain && (text.is_empty() || NULLS.contains(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_names_are_lowercase_words_joined_by_hyphens() {
        for good in ["issue", "ready-issue", "audit2-report"] {
            assert!(is_kebab(good), "accepts {good}");
        }
        for bad in ["", "Ready", "ready_issue", "-x", "x-", "a--b"] {
            assert!(!is_kebab(bad), "refuses {bad:?}");
        }
    }

    #[test]
    fn plain_integers_follow_the_core_schema() {
        let cases = [
            ("0", Some(0)),
            ("255", Some(255)),
            ("+7", Some(7)),
            ("0o17", Some(15)),
            ("0x1F", Some(31)),
            ("-1", None),
            ("1.5", None),
            ("ten", None),
            ("", None),
        ];
        for (text, want) in cases {
            assert_eq!(plain_integer(text), want, "case: {text:?}");
        }
    }
}
