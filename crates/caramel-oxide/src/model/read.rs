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

//! The reader: the mapping's walk over the spanned tree, and its refusals.
//!
//! Every read names the statement that fixes the form it reads, so a node of
//! the wrong form is refused under that statement, at that node's span and
//! path. An alias is passed over without a second finding: R-INTRO-005
//! already refuses it where it is written.
//!
//! A scalar that references a parameter is open: its text is decided only
//! where the template or fragment is used, with the parameter bound. The
//! reader refuses nothing at an open scalar, and a read that depends on one
//! asks [`Reader::is_open`] first, so a document loaded on its own is refused
//! only for what is wrong whatever its parameters are.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::finding::{Finding, NodePath, Statement};
use crate::syntax::{self, Content, Entry, Node, ScalarStyle, Span};

use super::located::{Located, Scalar, ScalarKind, Value};

/// How YAML names the tag of a scalar that is text whatever it looks like.
const TEXT_TAG: &str = "tag:yaml.org,2002:str";

/// The mapping's state: the document's file, whether it is read with its
/// parameters bound, the findings so far, and the spans of the scalars a
/// parameter leaves open.
pub(super) struct Reader {
    file: Arc<str>,
    bound: bool,
    findings: Vec<Finding>,
    open: BTreeSet<Span>,
}

/// A mapping being read, with its file and path.
pub(super) struct Fields<'n> {
    pub(super) node: &'n Node,
    pub(super) path: NodePath,
    file: Arc<str>,
    entries: &'n [Entry],
}

/// One entry of a mapping being read; its path names the value.
pub(super) struct Field<'n> {
    pub(super) key: &'n Node,
    pub(super) value: &'n Node,
    pub(super) path: NodePath,
    file: Arc<str>,
}

impl Reader {
    pub(super) fn new(file: &str) -> Self {
        Self {
            file: Arc::from(file),
            bound: false,
            findings: Vec::new(),
            open: BTreeSet::new(),
        }
    }

    /// Returns a reader of a document whose parameters are bound.
    pub(super) fn of_bound(file: &str) -> Self {
        Self {
            bound: true,
            ..Self::new(file)
        }
    }

    /// Reports whether the document is a template or a fragment with its
    /// parameters bound, a part of the document that uses it.
    pub(super) fn is_bound(&self) -> bool {
        self.bound
    }

    pub(super) fn file(&self) -> &str {
        &self.file
    }

    /// Returns `value` located at `node`, whose path is `path`.
    pub(super) fn located<T>(&self, node: &Node, path: &NodePath, value: T) -> Located<T> {
        Located::new(value, &self.file, node.span(), path.clone())
    }

    /// Returns `node`, whose path is `path`, as the value it was written as.
    pub(super) fn written(&self, node: &Node, path: &NodePath) -> Located<Value> {
        value(&self.file, node, path)
    }

    /// Leaves the scalar at `span` open: a parameter decides its text.
    pub(super) fn leave_open(&mut self, span: Span) {
        self.open.insert(span);
    }

    /// Reports whether a parameter decides some scalar of `node`.
    pub(super) fn is_open(&self, node: &Node) -> bool {
        match node.content() {
            Content::Scalar(_) => self.open.contains(&node.span()),
            Content::Sequence(items) => items.iter().any(|item| self.is_open(item)),
            Content::Mapping(entries) => entries.iter().any(|entry| self.is_open(entry.value())),
            Content::Alias(_) => false,
        }
    }

    /// Reports whether a parameter decides the value at `key`, in part or
    /// whole.
    pub(super) fn is_open_at(&self, fields: &Fields<'_>, key: &str) -> bool {
        fields
            .get(key)
            .is_some_and(|field| self.is_open(field.value))
    }

    /// Records a finding of `statement` at `span` and `node`, unless a
    /// parameter decides the scalar there.
    pub(super) fn refuse(
        &mut self,
        statement: Statement,
        span: Span,
        node: &NodePath,
        message: String,
    ) {
        if !self.open.contains(&span) {
            self.refuse_outright(statement, span, node, message);
        }
    }

    /// Records a finding of `statement` that stands whatever a parameter of
    /// the scalar at `span` is bound to.
    pub(super) fn refuse_outright(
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
                file: Arc::clone(&self.file),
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
            Content::Scalar(written) if scalar(node, written).kind == ScalarKind::Null => {
                self.refuse(statement, node.span(), path, format!("{what} is empty"));
                None
            }
            Content::Scalar(written) => Some(self.located(node, path, written.text().to_owned())),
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
        parsed.map(|number| text.with(number))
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
        let parsed = field.written().value.boolean();
        if parsed.is_none() {
            let message = format!("`{key}` is `{}`, not true or false", text.value);
            self.refuse(statement, text.span, &text.node, message);
        }
        parsed.map(|flag| text.with(flag))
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

    /// Reads each item of the sequence at `key` with `read`, at the item's
    /// node and path; empty when the mapping has none, and refusing a node
    /// that is not a sequence under `statement`.
    pub(super) fn each_at<T>(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
        read: impl FnMut(&mut Self, &Node, &NodePath) -> Option<T>,
    ) -> Vec<T> {
        self.each(fields.get(key), statement, read)
    }

    /// Reads each item of the sequence `field` holds, as
    /// [`Reader::each_at`] does; empty when there is no field.
    pub(super) fn each<T>(
        &mut self,
        field: Option<Field<'_>>,
        statement: Statement,
        mut read: impl FnMut(&mut Self, &Node, &NodePath) -> Option<T>,
    ) -> Vec<T> {
        let Some(field) = field else {
            return Vec::new();
        };
        let what = format!("`{}`", key_text(field.key).unwrap_or_default());
        let Some(items) = self.items(field.value, &field.path, statement, &what) else {
            return Vec::new();
        };
        let mut read_items = Vec::new();
        for (index, item) in items.iter().enumerate() {
            read_items.extend(read(self, item, &field.path.index(index)));
        }
        read_items
    }

    /// Reads each item of the sequence `field` holds as a mapping, refusing
    /// one that is none as `what`, with `read`, and locates what it reads at
    /// the item.
    pub(super) fn entries<T>(
        &mut self,
        field: Option<Field<'_>>,
        statement: Statement,
        what: &str,
        mut read: impl FnMut(&mut Self, &Fields<'_>) -> Option<T>,
    ) -> Vec<Located<T>> {
        self.each(field, statement, |reader, item, path| {
            let entry = reader.fields(item, path, statement, what)?;
            let value = read(reader, &entry)?;
            Some(reader.located(item, path, value))
        })
    }

    /// Reads the sequence of names at `key`, empty when the mapping has none.
    pub(super) fn texts_at(
        &mut self,
        fields: &Fields<'_>,
        key: &str,
        statement: Statement,
    ) -> Vec<Located<String>> {
        let what = format!("an entry of `{key}`");
        self.each_at(fields, key, statement, |reader, item, path| {
            reader.text(item, path, statement, &what)
        })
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
        chosen.map(|(_, choice)| text.with(*choice))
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
        let what = format!("an entry of `{key}` is not a non-negative integer");
        self.each_at(fields, key, statement, |reader, item, path| {
            let number = plain(item).and_then(plain_integer);
            if number.is_none() {
                reader.refuse(statement, item.span(), path, what.clone());
            }
            number.map(|number| reader.located(item, path, number))
        })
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
            .map(|entry| self.field(entry, key))
    }

    /// Reports whether the mapping carries `key`.
    pub(super) fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Returns every entry with its keyname's text, when the key is a scalar.
    pub(super) fn each(&self) -> impl Iterator<Item = (Option<&'n str>, Field<'n>)> + '_ {
        self.entries.iter().map(|entry| {
            let key = key_text(entry.key());
            (key, self.field(entry, key.unwrap_or_default()))
        })
    }

    /// Returns the value at `key` as written, when the mapping has one.
    pub(super) fn written_at(&self, key: &str) -> Option<Located<Value>> {
        self.get(key).map(|field| field.written())
    }

    /// Returns each entry whose keyname is none of `read`, as written: what
    /// the language gives no field here, which an engine may still read.
    pub(super) fn others(&self, read: &[&str]) -> Vec<(Located<String>, Located<Value>)> {
        self.each()
            .filter_map(|(key, field)| {
                let key = key.filter(|key| !read.contains(key))?;
                Some((field.keyed(key.to_owned()), field.written()))
            })
            .collect()
    }

    /// Returns the span of the whole mapping.
    pub(super) fn span(&self) -> Span {
        self.node.span()
    }

    fn field(&self, entry: &'n Entry, key: &str) -> Field<'n> {
        Field {
            key: entry.key(),
            value: entry.value(),
            path: self.path.key(key),
            file: Arc::clone(&self.file),
        }
    }
}

impl Field<'_> {
    /// Returns `value` located at the entry's value.
    pub(super) fn located<T>(&self, value: T) -> Located<T> {
        Located::new(value, &self.file, self.value.span(), self.path.clone())
    }

    /// Returns `value` located at the entry's keyname, whose path names the
    /// value it holds (srd018-the-verdict R2.4).
    pub(super) fn keyed<T>(&self, value: T) -> Located<T> {
        Located::new(value, &self.file, self.key.span(), self.path.clone())
    }

    /// Returns the entry's value as written.
    pub(super) fn written(&self) -> Located<Value> {
        value(&self.file, self.value, &self.path)
    }
}

/// Reads prose no statement gives a form, passing over anything but a scalar.
pub(super) fn prose_at(fields: &Fields<'_>, key: &str) -> Option<Located<String>> {
    let field = fields.get(key)?;
    let text = key_text(field.value)?;
    Some(field.located(text.to_owned()))
}

/// Reads any node of `file` as the value it was written as.
fn value(file: &Arc<str>, node: &Node, path: &NodePath) -> Located<Value> {
    let written = match node.content() {
        Content::Scalar(written) => Value::Scalar(scalar(node, written)),
        Content::Alias(name) => Value::Alias(name.clone()),
        Content::Sequence(items) => Value::Sequence(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| value(file, item, &path.index(index)))
                .collect(),
        ),
        Content::Mapping(entries) => Value::Mapping(
            entries
                .iter()
                .map(|entry| {
                    let key = key_text(entry.key()).unwrap_or_default();
                    let child = path.key(key);
                    let span = entry.key().span();
                    let name = Located::new(key.to_owned(), file, span, child.clone());
                    (name, value(file, entry.value(), &child))
                })
                .collect(),
        ),
    };
    Located::new(written, file, node.span(), path.clone())
}

/// Returns a scalar node's text with what the core schema reads it as: only
/// a plain scalar that no `!!str` tag makes text is of another kind.
fn scalar(node: &Node, written: &syntax::Scalar) -> Scalar {
    let tagged = node.tag().is_some_and(|tag| tag.name() == TEXT_TAG);
    let kind = if written.style() == ScalarStyle::Plain && !tagged {
        ScalarKind::of_plain(written.text())
    } else {
        ScalarKind::Text
    };
    Scalar {
        text: written.text().to_owned(),
        kind,
    }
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
