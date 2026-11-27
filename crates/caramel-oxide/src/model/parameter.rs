// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Parameters a template or a declaration fragment declares, the arguments a
//! compose or expand entry binds, and where a `$param` reference may stand
//! (R-MACH-008).

use crate::finding::{NodePath, Statement};
use crate::syntax::{Content, Node};

use super::located::{Located, Value};
use super::read::{Fields, Reader, key_text, prose_at, value};

/// How a parameter reference opens, `$param(name)`.
const REFERENCE: &str = "$param(";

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
            default: entry
                .get("default")
                .map(|field| value(field.value, &field.path)),
            description: prose_at(&entry, "description"),
        };
        params.push(Located::new(param, item.span(), path));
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
            let name = Located::new(name?.to_owned(), field.key.span(), field.path.clone());
            let value = value(field.value, &field.path);
            Some(Argument { name, value })
        })
        .collect()
}

/// Returns every `$param` reference written inside a scalar value, each the
/// parameter's name at the scalar that holds it, and refuses every reference
/// written as a mapping name, where substitution never reaches and an
/// argument could add a key (R-MACH-008).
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
            for name in referenced_names(scalar.text()) {
                found.push(Located::new(name.to_owned(), node.span(), path.clone()));
            }
        }
        Content::Alias(_) => {}
    }
}

/// Returns the name of each `$param(name)` in `text`, in order.
fn referenced_names(text: &str) -> impl Iterator<Item = &str> {
    text.split(REFERENCE)
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(name, _)| name))
}
