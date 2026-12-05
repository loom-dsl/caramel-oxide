// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Parameters a template or a declaration fragment declares, the arguments a
//! compose or expand entry binds, and where a `$param` reference may stand
//! (R-MACH-008); [`super::bind`] puts the arguments in the references' place.

use crate::finding::{NodePath, Statement};
use crate::syntax::{Content, Node};

use super::located::{Located, Value};
use super::read::{Fields, Reader, key_text, prose_at};

/// How a parameter reference opens, `$param(name)`.
const REFERENCE: &str = "$param(";

/// How a parameter reference closes.
const REFERENCE_END: char = ')';

/// What stands for a reference where only the text around it is judged.
const STAND_IN: &str = "x";

/// A parameter a template or a declaration fragment declares under `params`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// The parameter's name, which `$param(name)` references.
    pub name: Located<String>,
    /// The type the parameter's value takes, as written under `type`.
    pub value_type: Option<Located<String>>,
    /// The value the parameter takes when nothing binds it.
    pub default: Option<Located<Value>>,
    /// Prose about the parameter.
    pub description: Option<Located<String>>,
}

/// An argument a compose or expand entry binds under `args`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Argument {
    /// The parameter the argument binds.
    pub name: Located<String>,
    /// The value it binds, as written.
    pub value: Located<Value>,
}

/// A piece of a scalar's text: what is written out, or a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Piece<'t> {
    /// Text that stands as written.
    Text(&'t str),
    /// `$param(name)`, by the parameter's name.
    Reference(&'t str),
}

/// Reads the document's `params`.
pub(super) fn params(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Param>> {
    const STATEMENT: Statement = Statement::Mach008;
    let Some(field) = fields.get("params") else {
        return Vec::new();
    };
    let Some(items) = reader.items(field.value, &field.path, STATEMENT, "`params`") else {
        return Vec::new();
    };
    let mut params = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let path = field.path.index(index);
        let Some(entry) = reader.fields(item, &path, STATEMENT, "a parameter") else {
            continue;
        };
        let Some(name) = reader.required_text(&entry, "name", STATEMENT, "a parameter") else {
            continue;
        };
        let param = Param {
            name,
            value_type: reader.text_at(&entry, "type", STATEMENT),
            default: entry.written_at("default"),
            description: prose_at(&entry, "description"),
        };
        params.push(reader.located(item, &path, param));
    }
    params
}

/// Reads the mapping of arguments at `key`, under the statement that gives
/// the entry its `args`.
pub(super) fn arguments(
    reader: &mut Reader,
    fields: &Fields<'_>,
    key: &str,
    statement: Statement,
) -> Vec<Argument> {
    let Some(field) = fields.get(key) else {
        return Vec::new();
    };
    let what = format!("`{key}`");
    let Some(args) = reader.fields(field.value, &field.path, statement, &what) else {
        return Vec::new();
    };
    args.each()
        .filter_map(|(name, field)| {
            Some(Argument {
                name: field.keyed(name?.to_owned()),
                value: field.written(),
            })
        })
        .collect()
}

/// Returns every `$param` reference written inside a scalar value, each the
/// parameter's name at the scalar that holds it, and leaves that scalar open.
/// Refuses every reference written as a mapping name, where substitution
/// never reaches and an argument could add a key (R-MACH-008).
pub(super) fn references(
    reader: &mut Reader,
    node: &Node,
    path: &NodePath,
) -> Vec<Located<String>> {
    let mut found = Vec::new();
    collect_references(reader, node, path, &mut found);
    found
}

fn collect_references(
    reader: &mut Reader,
    node: &Node,
    path: &NodePath,
    found: &mut Vec<Located<String>>,
) {
    match node.content() {
        Content::Mapping(entries) => {
            for entry in entries {
                let key = key_text(entry.key()).unwrap_or_default();
                let child = path.key(key);
                if key.contains(REFERENCE) {
                    let message = format!(
                        "`{key}` puts a parameter reference where a mapping name stands; \
                         a reference stands only inside a scalar value"
                    );
                    reader.refuse(Statement::Mach008, entry.key().span(), &child, message);
                }
                collect_references(reader, entry.value(), &child, found);
            }
        }
        Content::Sequence(items) => {
            for (index, item) in items.iter().enumerate() {
                collect_references(reader, item, &path.index(index), found);
            }
        }
        Content::Scalar(scalar) => {
            for piece in pieces(scalar.text()) {
                if let Piece::Reference(name) = piece {
                    found.push(reader.located(node, path, name.to_owned()));
                    reader.leave_open(node.span());
                }
            }
        }
        Content::Alias(_) => {}
    }
}

/// Reports whether `text` references a parameter, so that only the place a
/// template or fragment is used decides it. It allocates nothing, so a check
/// may ask it of every name it meets.
pub(crate) fn is_open(text: &str) -> bool {
    pieces(text).any(|piece| matches!(piece, Piece::Reference(_)))
}

/// Returns `text` with a letter in each reference's place, for judging what
/// stands around the references.
pub(super) fn filled(text: &str) -> String {
    pieces(text)
        .map(|piece| match piece {
            Piece::Text(text) => text,
            Piece::Reference(_) => STAND_IN,
        })
        .collect()
}

/// Returns the reference to the parameter `name`, as a document writes it.
pub(super) fn reference(name: &str) -> String {
    format!("{REFERENCE}{name}{REFERENCE_END}")
}

/// Splits `text` into what is written out and the references in it, in
/// order; a reference that never closes is text.
pub(super) fn pieces(text: &str) -> Pieces<'_> {
    Pieces {
        rest: text,
        reference: None,
    }
}

/// The pieces of a scalar's text, split as they are taken, so that reading
/// them allocates nothing.
pub(super) struct Pieces<'t> {
    /// The text not split yet.
    rest: &'t str,
    /// The reference that follows the text piece just taken.
    reference: Option<&'t str>,
}

impl<'t> Iterator for Pieces<'t> {
    type Item = Piece<'t>;

    fn next(&mut self) -> Option<Piece<'t>> {
        if let Some(name) = self.reference.take() {
            return Some(Piece::Reference(name));
        }
        if self.rest.is_empty() {
            return None;
        }
        if let Some((before, after)) = self.rest.split_once(REFERENCE)
            && let Some((name, after)) = after.split_once(REFERENCE_END)
        {
            self.rest = after;
            if before.is_empty() {
                return Some(Piece::Reference(name));
            }
            self.reference = Some(name);
            return Some(Piece::Text(before));
        }
        let text = self.rest;
        self.rest = "";
        Some(Piece::Text(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_splits_at_its_references() {
        let cases: [(&str, &[Piece<'_>]); 7] = [
            ("", &[]),
            ("go", &[Piece::Text("go")]),
            ("$param(a)", &[Piece::Reference("a")]),
            (
                "x.$param(a)-$param(b)",
                &[
                    Piece::Text("x."),
                    Piece::Reference("a"),
                    Piece::Text("-"),
                    Piece::Reference("b"),
                ],
            ),
            ("$param(a", &[Piece::Text("$param(a")]),
            (
                "$param(a)$param(b",
                &[Piece::Reference("a"), Piece::Text("$param(b")],
            ),
            ("$param()x", &[Piece::Reference(""), Piece::Text("x")]),
        ];
        for (text, want) in cases {
            let found: Vec<Piece<'_>> = pieces(text).collect();
            assert_eq!(found, want, "case: {text}");
            let open = want
                .iter()
                .any(|piece| matches!(piece, Piece::Reference(_)));
            assert_eq!(is_open(text), open, "case: {text}");
        }
        assert_eq!(filled("a.$param(b)"), "a.x");
        assert!(is_open("$param(a)") && !is_open("$from(a).b"));
    }
}
