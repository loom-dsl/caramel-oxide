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

//! YAML text in, a spanned tree out (ARCHITECTURE component syntax).
//!
//! This is the only component that reads YAML syntax, and it knows nothing of
//! Loom. [`parse`] folds saphyr-parser's event stream into a [`Tree`] in which
//! every [`Node`] carries its [`Span`]: byte offsets, and a start and end line
//! and column (srd018-the-verdict R2.3). Nothing is resolved: a scalar keeps
//! its text and style, untyped, and an alias stays an alias.
//!
//! What YAML's syntax allows and a document-level statement may refuse is not
//! decided here. Duplicate keys, anchors, aliases, merge keys, tags, and every
//! document after the first surface as located [`Event`]s beside the tree, for
//! the model to judge. Only text that is not YAML at all is an error, a
//! [`SyntaxError`] placed where the parser stopped (R1.6).

mod event;
mod parse;
mod span;
mod tree;

pub use event::{Event, EventKind};
pub use parse::{SyntaxError, parse, parse_replaced};
pub use span::{Position, Replaced, Span};
pub use tree::{Content, Entry, Node, Property, Scalar, ScalarStyle, Tree};
