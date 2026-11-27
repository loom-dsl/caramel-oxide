// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Where each field came from, and the values the model keeps as written.

use std::fmt;

use crate::finding::NodePath;
use crate::syntax::Span;

/// A field of the model, with the span and the node path it was written at,
/// so a finding about it can point at its source (srd018-the-verdict R2.3,
/// R2.4).
#[derive(Clone, PartialEq, Eq)]
pub struct Located<T> {
    /// The field's value.
    pub value: T,
    /// The span of the node the value was read from.
    pub span: Span,
    /// The path from the document's root to that node.
    pub node: NodePath,
}

/// A value the model holds as written because no statement gives it a kind
/// of its own here: a compose argument, a builtin's `config`, an exec tool's
/// `argv`, an expectation's refinement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A scalar's text.
    Scalar(String),
    /// A sequence's items.
    Sequence(Vec<Located<Value>>),
    /// A mapping's entries, each a keyname and its value.
    Mapping(Vec<(Located<String>, Located<Value>)>),
    /// An alias, which R-INTRO-005 refuses, by its anchor's name.
    Alias(String),
}

impl<T> Located<T> {
    pub(crate) fn new(value: T, span: Span, node: NodePath) -> Self {
        Self { value, span, node }
    }
}

/// Writes the value, then its span as lines and columns and its node path.
impl<T: fmt::Debug> fmt::Debug for Located<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "{:#?}", self.value)?;
        } else {
            write!(f, "{:?}", self.value)?;
        }
        let (start, end) = (self.span.start(), self.span.end());
        write!(
            f,
            " @ {}:{}-{}:{} {}",
            start.line(),
            start.column(),
            end.line(),
            end.column(),
            self.node
        )
    }
}
