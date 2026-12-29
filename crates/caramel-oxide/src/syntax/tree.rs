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

//! The spanned tree the syntax component hands the model.

use saphyr_parser::ScalarStyle as ParserStyle;

use super::event::Event;
use super::span::Span;

/// A parsed YAML text: its first document's root node and the located events
/// of the whole stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    root: Option<Node>,
    events: Vec<Event>,
}

/// One node of the tree, with its span and the properties written on it.
///
/// The span covers the node's properties and its content: an anchored or
/// tagged node starts at its first property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    span: Span,
    // Few nodes have an anchor or a tag, so each is in a box of its own and
    // a node without one keeps no room for it (srd018-the-verdict R7.2).
    anchor: Option<Box<Property>>,
    tag: Option<Box<Property>>,
    content: Content,
}

/// What a node holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// A scalar, as text, with no type resolved.
    Scalar(Scalar),
    /// A sequence's items, in order.
    Sequence(Vec<Node>),
    /// A mapping's entries, in order, every key kept, a repeated one too.
    Mapping(Vec<Entry>),
    /// An alias, by the name of the anchor it refers to; never expanded.
    Alias(String),
}

/// A scalar's text, after quoting, escapes, and folding, and the style it was
/// written in, which the model needs to tell `1` from `"1"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scalar {
    text: String,
    style: ScalarStyle,
}

/// The style a scalar is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarStyle {
    /// Unquoted.
    Plain,
    /// Between single quotes.
    SingleQuoted,
    /// Between double quotes.
    DoubleQuoted,
    /// A literal block, introduced by `|`.
    Literal,
    /// A folded block, introduced by `>`.
    Folded,
}

/// One entry of a mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    key: Node,
    value: Node,
}

/// A node property, an anchor or a tag, with the span of its written form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    name: String,
    span: Span,
}

impl Tree {
    pub(super) fn new(root: Option<Node>, events: Vec<Event>) -> Self {
        Self { root, events }
    }

    /// Returns the root node of the first document, or `None` when the text
    /// holds no document, as an empty or comment-only text does.
    #[must_use]
    pub fn root(&self) -> Option<&Node> {
        self.root.as_ref()
    }

    /// Returns the located events of the whole stream, in source order.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.events
    }
}

impl Node {
    pub(crate) fn new(
        span: Span,
        anchor: Option<Property>,
        tag: Option<Property>,
        content: Content,
    ) -> Self {
        Self {
            span,
            anchor: anchor.map(Box::new),
            tag: tag.map(Box::new),
            content,
        }
    }

    /// Returns the node's span, from its first property or character to just
    /// after its last character.
    #[must_use]
    pub fn span(&self) -> Span {
        self.span
    }

    /// Returns the anchor written on the node, named without its `&`.
    #[must_use]
    pub fn anchor(&self) -> Option<&Property> {
        self.anchor.as_deref()
    }

    /// Returns the tag written on the node, named as YAML resolves it:
    /// `tag:yaml.org,2002:str` for `!!str`, `!local` for `!local`.
    #[must_use]
    pub fn tag(&self) -> Option<&Property> {
        self.tag.as_deref()
    }

    /// Returns what the node holds.
    #[must_use]
    pub fn content(&self) -> &Content {
        &self.content
    }

    /// Returns the node with each scalar value that `replace` answers written
    /// as its answer. Spans, properties, keys, and structure stay, so what a
    /// parameter's substitution changes still points at its source.
    pub(crate) fn with_scalars(&self, replace: &impl Fn(&Scalar) -> Option<Scalar>) -> Self {
        let content = match &self.content {
            Content::Scalar(scalar) => {
                Content::Scalar(replace(scalar).unwrap_or_else(|| scalar.clone()))
            }
            Content::Sequence(items) => Content::Sequence(
                items
                    .iter()
                    .map(|item| item.with_scalars(replace))
                    .collect(),
            ),
            Content::Mapping(entries) => Content::Mapping(
                entries
                    .iter()
                    .map(|entry| Entry {
                        key: entry.key.clone(),
                        value: entry.value.with_scalars(replace),
                    })
                    .collect(),
            ),
            Content::Alias(name) => Content::Alias(name.clone()),
        };
        Self {
            content,
            ..self.clone()
        }
    }
}

impl Scalar {
    pub(crate) fn new(text: String, style: ScalarStyle) -> Self {
        Self { text, style }
    }

    /// Returns the scalar's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the style the scalar was written in.
    #[must_use]
    pub fn style(&self) -> ScalarStyle {
        self.style
    }
}

impl Entry {
    pub(super) fn new(key: Node, value: Node) -> Self {
        Self { key, value }
    }

    /// Returns the entry's key.
    #[must_use]
    pub fn key(&self) -> &Node {
        &self.key
    }

    /// Returns the entry's value; a value left empty is an empty plain scalar.
    #[must_use]
    pub fn value(&self) -> &Node {
        &self.value
    }
}

impl Property {
    pub(super) fn new(name: String, span: Span) -> Self {
        Self { name, span }
    }

    /// Returns the property's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the span of the property as written, sigil included.
    #[must_use]
    pub fn span(&self) -> Span {
        self.span
    }
}

impl From<ParserStyle> for ScalarStyle {
    fn from(style: ParserStyle) -> Self {
        match style {
            ParserStyle::Plain => Self::Plain,
            ParserStyle::SingleQuoted => Self::SingleQuoted,
            ParserStyle::DoubleQuoted => Self::DoubleQuoted,
            ParserStyle::Literal => Self::Literal,
            ParserStyle::Folded => Self::Folded,
        }
    }
}
