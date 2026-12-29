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

//! Findings: the data every refusal and every check produces (ARCHITECTURE
//! decision 6, the "Documents and Findings" interface).
//!
//! A finding carries four fields, in this order of authority: the statement
//! it enforces, the span it points at, the node path to the node it concerns,
//! and a message for a reader (srd018-the-verdict R2.1). Consumers identify a
//! finding by the first three and never by its message (R2.5).

use std::cmp::Ordering;
use std::fmt;

use crate::syntax::Span;

/// Declares [`Statement`] from the ids of Loom 2.0.0's static statements.
macro_rules! statements {
    ($($variant:ident => $id:literal,)*) => {
        /// One of Loom 2.0.0's 69 static statements: the active statements of
        /// v2.0/language.yaml whose target is specification or processor
        /// (srd018-the-verdict R2.2, R6.1). A finding cites exactly one.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Statement {
            $(#[doc = concat!("`", $id, "`.")] $variant,)*
        }

        impl Statement {
            /// Every static statement, in language.yaml's order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// Returns the statement's id, as language.yaml writes it.
            #[must_use]
            pub fn id(self) -> &'static str {
                match self {
                    $(Self::$variant => $id,)*
                }
            }
        }
    };
}

statements! {
    Intro001 => "R-INTRO-001",
    Intro002 => "R-INTRO-002",
    Intro003 => "R-INTRO-003",
    Intro004 => "R-INTRO-004",
    Intro005 => "R-INTRO-005",
    Model001 => "R-MODEL-001",
    App001 => "R-APP-001",
    App002 => "R-APP-002",
    App003 => "R-APP-003",
    App004 => "R-APP-004",
    App005 => "R-APP-005",
    App007 => "R-APP-007",
    App008 => "R-APP-008",
    App010 => "R-APP-010",
    App011 => "R-APP-011",
    App012 => "R-APP-012",
    App015 => "R-APP-015",
    App016 => "R-APP-016",
    App017 => "R-APP-017",
    App018 => "R-APP-018",
    App019 => "R-APP-019",
    Prof001 => "R-PROF-001",
    Prof004 => "R-PROF-004",
    Prof005 => "R-PROF-005",
    Prof006 => "R-PROF-006",
    Mach001 => "R-MACH-001",
    Mach003 => "R-MACH-003",
    Mach004 => "R-MACH-004",
    Mach005 => "R-MACH-005",
    Mach006 => "R-MACH-006",
    Mach007 => "R-MACH-007",
    Mach008 => "R-MACH-008",
    Mach009 => "R-MACH-009",
    Mach010 => "R-MACH-010",
    Mach011 => "R-MACH-011",
    Mach012 => "R-MACH-012",
    Mach013 => "R-MACH-013",
    Mach014 => "R-MACH-014",
    Mach015 => "R-MACH-015",
    Mach016 => "R-MACH-016",
    Mach018 => "R-MACH-018",
    Mach019 => "R-MACH-019",
    Mach020 => "R-MACH-020",
    Mach021 => "R-MACH-021",
    Mach022 => "R-MACH-022",
    Mach024 => "R-MACH-024",
    Mach025 => "R-MACH-025",
    Tool001 => "R-TOOL-001",
    Tool002 => "R-TOOL-002",
    Tool003 => "R-TOOL-003",
    Tool004 => "R-TOOL-004",
    Tool005 => "R-TOOL-005",
    Tool006 => "R-TOOL-006",
    Prof007 => "R-PROF-007",
    Prof008 => "R-PROF-008",
    Prof009 => "R-PROF-009",
    Tool007 => "R-TOOL-007",
    Tool008 => "R-TOOL-008",
    Tool009 => "R-TOOL-009",
    Tool010 => "R-TOOL-010",
    Tool011 => "R-TOOL-011",
    Rest001 => "R-REST-001",
    Rest002 => "R-REST-002",
    Model007 => "R-MODEL-007",
    Conf001 => "R-CONF-001",
    Model002 => "R-MODEL-002",
    Model004 => "R-MODEL-004",
    Model005 => "R-MODEL-005",
    Model006 => "R-MODEL-006",
}

/// One step from a document's root toward a node (srd018-the-verdict R2.4).
///
/// Steps order as R3.3 sorts them: an index before a keyname, indices by
/// value, keynames by their bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// A sequence item, by its index counting from 0.
    Index(usize),
    /// A mapping value, by its keyname's scalar text.
    Key(String),
}

/// The steps from a document's root to a node; the root's path is empty.
///
/// Paths order step by step, a path before any longer path it begins (R3.3).
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodePath(Vec<Step>);

/// A located refusal or check result (srd018-the-verdict R2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    statement: Statement,
    file: String,
    span: Span,
    node: NodePath,
    message: String,
}

impl Statement {
    /// Returns the statement whose id is `id`, if it is one of the 69.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|statement| statement.id() == id)
    }
}

impl NodePath {
    /// Returns the root's path, which has no step.
    #[must_use]
    pub fn root() -> Self {
        Self::default()
    }

    /// Returns this path extended by the value at keyname `key`.
    #[must_use]
    pub fn key(&self, key: &str) -> Self {
        self.with(Step::Key(key.to_owned()))
    }

    /// Returns this path extended by the item at `index`.
    #[must_use]
    pub fn index(&self, index: usize) -> Self {
        self.with(Step::Index(index))
    }

    /// Returns the path's steps, from the root.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.0
    }

    fn with(&self, step: Step) -> Self {
        let mut steps = self.0.clone();
        steps.push(step);
        Self(steps)
    }
}

impl Finding {
    /// Puts each value of `values` that the message quotes back as the
    /// reference it came from (srd023-the-run R11.4).
    pub(crate) fn quote_as_written(&mut self, values: &[(String, String)]) {
        if !values.is_empty() {
            self.message = crate::model::quoted_as_written(&self.message, values);
        }
    }

    pub(crate) fn new(
        statement: Statement,
        file: &str,
        span: Span,
        node: NodePath,
        message: String,
    ) -> Self {
        Self {
            statement,
            file: file.to_owned(),
            span,
            node,
            message,
        }
    }

    /// Returns the statement the finding enforces.
    #[must_use]
    pub fn statement(&self) -> Statement {
        self.statement
    }

    /// Returns the file the finding names, the document's resolved path.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// Returns the span of the node the finding points at.
    #[must_use]
    pub fn span(&self) -> Span {
        self.span
    }

    /// Returns the path from the document's root to the node it concerns.
    #[must_use]
    pub fn node(&self) -> &NodePath {
        &self.node
    }

    /// Returns the message, which is for a reader and never identifies it.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns what a consumer identifies the finding by: its statement and
    /// where it points, never its message (srd018-the-verdict R2.5).
    pub(crate) fn identity(&self) -> (Statement, &str, Span, &NodePath) {
        (self.statement, &self.file, self.span, &self.node)
    }

    /// Returns the keys R3.3 sorts by, before the message.
    fn order_key(&self) -> (&str, [usize; 4], &str, &NodePath) {
        let (start, end) = (self.span.start(), self.span.end());
        let lines = [start.line(), start.column(), end.line(), end.column()];
        (&self.file, lines, self.statement.id(), &self.node)
    }
}

impl Ord for Statement {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id().cmp(other.id())
    }
}

impl PartialOrd for Statement {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// Writes the path as `/` and each step, as `/transitions/0/next`.
impl fmt::Display for NodePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("/");
        }
        for step in &self.0 {
            match step {
                Step::Index(index) => write!(f, "/{index}")?,
                Step::Key(key) => write!(f, "/{key}")?,
            }
        }
        Ok(())
    }
}

impl fmt::Debug for NodePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Findings sort by file, span, statement id, node path, then message
/// (srd018-the-verdict R3.3).
impl Ord for Finding {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order_key()
            .cmp(&other.order_key())
            .then_with(|| self.message.cmp(&other.message))
    }
}

impl PartialOrd for Finding {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_are_the_69_static_ones_with_unique_ids() {
        assert_eq!(Statement::ALL.len(), 69);
        for statement in Statement::ALL {
            assert_eq!(Statement::from_id(statement.id()), Some(*statement));
        }
        assert_eq!(Statement::from_id("R-MACH-002"), None, "retired");
        assert_eq!(Statement::from_id("R-RUN-001"), None, "a runtime statement");
    }

    #[test]
    fn paths_order_indices_before_keys_and_prefixes_first() {
        let root = NodePath::root();
        let mut paths = [
            root.key("b"),
            root.key("a").index(0),
            root.index(3),
            root.key("a"),
            root.index(1),
        ];
        paths.sort();
        let written: Vec<String> = paths.iter().map(ToString::to_string).collect();
        assert_eq!(written, ["/1", "/3", "/a", "/a/0", "/b"]);
        assert_eq!(root.to_string(), "/");
    }
}
