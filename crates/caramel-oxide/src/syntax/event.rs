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

//! Located events: what YAML's syntax allows and the model judges.

use super::span::Span;

/// A construct the syntax component reports beside the tree, with where it is.
///
/// None of these is an error here. Whether a document may hold one is a
/// statement's question, and the model answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    kind: EventKind,
    span: Span,
}

/// What an event reports, and the span each kind points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    /// A mapping key equal to an earlier key of the same mapping. The span is
    /// the repeated key's. Keys compare by their scalar text, as YAML's
    /// failsafe schema reads them, since no type is resolved here; a key that
    /// is not a scalar is not compared.
    DuplicateKey {
        /// The key's text.
        key: String,
        /// The span of the key's first occurrence in the mapping.
        first: Span,
    },
    /// An anchor, `&name`, on a node. The span is the anchor as written.
    Anchor {
        /// The anchor's name, without its `&`.
        name: String,
    },
    /// An alias, `*name`. The span is the alias as written.
    Alias {
        /// The name of the anchor the alias refers to.
        name: String,
        /// The span of that anchor.
        anchor: Span,
    },
    /// A merge key, `<<` unquoted and untagged in key position. The span is
    /// the key's.
    MergeKey,
    /// A tag on a node. The span is the tag as written.
    Tag {
        /// The tag as YAML resolves it, `tag:yaml.org,2002:str` for `!!str`.
        name: String,
    },
    /// A document after the first in the stream. The span starts and ends
    /// where the document begins (srd018-the-verdict R1.6).
    ExtraDocument,
}

impl Event {
    pub(super) fn new(kind: EventKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Returns what the event reports.
    #[must_use]
    pub fn kind(&self) -> &EventKind {
        &self.kind
    }

    /// Returns where the event is.
    #[must_use]
    pub fn span(&self) -> Span {
        self.span
    }
}
