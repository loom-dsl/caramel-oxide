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

//! Support for unit tests, which build a tool from the text of its declaration.

use std::collections::BTreeMap;

use crate::model::{Body, Declarations, Located, Tool, ToolKind, TypeDecl, map};

use super::exec::{ExecConfigError, ExecTool};

/// The types of an agent, by qualified name.
pub(super) type Declared = BTreeMap<String, Located<TypeDecl>>;

/// Creates the exec tool `a` that runs `sh` with the `fields` of a flow
/// mapping, over an input type with the `schema` given.
pub(super) fn exec(fields: &str, schema: &str) -> Result<ExecTool, ExecConfigError> {
    let (tool, types) = declared(
        &format!(
            "binary: sh, {fields} signature: {{input: \"builtin.Message<t.In>\", \
             emits: [{{signal: ToolDone, message: builtin.Message}}]}}"
        ),
        &[
            ("In", schema),
            ("Texts", "{type: array, items: {type: string}}"),
        ],
    );
    let Some(ToolKind::Exec(exec)) = &tool.kind else {
        panic!("an exec tool");
    };
    ExecTool::new(&tool, exec, &types)
}

/// Returns the tool `a` with the `fields` of a flow mapping, and the types `t`
/// declares, each by its name and its schema.
pub(super) fn declared(fields: &str, types: &[(&str, &str)]) -> (Tool, Declared) {
    let types: Vec<String> = types
        .iter()
        .map(|(name, schema)| format!("  - {{name: {name}, schema: {schema}}}\n"))
        .collect();
    let types = unit(&format!("unit: t\ntypes:\n{}", types.concat()));
    let mut tools = unit(&format!("unit: u\ntools:\n  - {{name: a, {fields}}}\n"));
    let types = types.types.into_iter();
    let types = types.map(|declared| (format!("t.{}", declared.value.name.value), declared));
    (tools.tools.remove(0).value, types.collect())
}

/// Maps a declaration unit that the model refuses nothing of.
fn unit(text: &str) -> Declarations {
    let text = format!("kind: tool-declaration\nschema_version: 1\n{text}");
    let (document, findings) = map("case.yaml", &text).into_parts();
    assert!(findings.is_empty(), "{findings:#?}\n{text}");
    match document.map(|document| document.body) {
        Some(Body::Declarations(unit)) => *unit,
        other => panic!("expected a declaration unit, found {other:?}"),
    }
}
