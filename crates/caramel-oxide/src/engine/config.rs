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

//! What every kind of tool does with its declaration: the check of the fields
//! of its `config`, and the one error that refuses it.

use thiserror::Error;

use super::chat::ChatConfigError;
use super::child::ChildConfigError;
use super::compose::ComposeConfigError;
use super::exec::ExecConfigError;
use super::file::FileConfigError;
use super::json::Value;
use super::predicate::PredicateConfigError;
use super::resource::ResourceConfigError;
use super::rest::RestConfigError;
use super::structured::StructuredConfigError;
use super::vector::VectorConfigError;

/// Why a tool's declaration is refused when the profile is loaded, by the kind
/// of the tool, in the kind's own words.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    /// A tool that runs a program.
    #[error(transparent)]
    Exec(#[from] ExecConfigError),
    /// A `value_predicate`, whose `config` decides nothing.
    #[error(transparent)]
    Predicate(#[from] PredicateConfigError),
    /// A `compose`, whose `config` gives no text.
    #[error(transparent)]
    Compose(#[from] ComposeConfigError),
    /// A `self_invoke`, whose `config` starts no child.
    #[error(transparent)]
    Child(#[from] ChildConfigError),
    /// A `rest_client_invoke`, whose operation cannot be sent as it is declared.
    #[error(transparent)]
    Rest(#[from] RestConfigError),
    /// A tool of a conversation with a model, whose `config` or model dialect it
    /// cannot be run with.
    #[error(transparent)]
    Chat(#[from] ChatConfigError),
    /// A tool that works on files.
    #[error(transparent)]
    File(#[from] FileConfigError),
    /// A `normalize_vector`, whose `config` names no vector.
    #[error(transparent)]
    Vector(#[from] VectorConfigError),
    /// A `list_resource` or a `read_resource`, whose `config` names no corpus
    /// that it reads.
    #[error(transparent)]
    Resource(#[from] ResourceConfigError),
    /// A `parse_structured`, whose `config` names no source, or whose schema
    /// has what caramel-oxide does not hold a value to.
    #[error(transparent)]
    Structured(#[from] StructuredConfigError),
}

/// Refuses a `config` with a field that is none of `fields`, by the field's
/// name. One that is no mapping has no field.
pub(super) fn known(config: &Value, fields: &[&str]) -> Result<(), String> {
    let names = config
        .as_object()
        .into_iter()
        .flat_map(serde_json::Map::keys);
    known_names(names, fields)
}

/// Refuses the first of the `names` of a declaration's fields that is none of
/// `fields`, by its name.
pub(super) fn known_names<'a>(
    mut names: impl Iterator<Item = &'a String>,
    fields: &[&str],
) -> Result<(), String> {
    match names.find(|name| !fields.contains(&name.as_str())) {
        Some(name) => Err(name.clone()),
        None => Ok(()),
    }
}

/// Returns the text of a field of a `config` that is there and not empty.
pub(super) fn text<'c>(config: &'c Value, field: &str) -> Option<&'c str> {
    let text = config.get(field).and_then(Value::as_str);
    text.filter(|text| !text.is_empty())
}
