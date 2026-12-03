// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Support for the unit tests of an exec tool, which build one from the text
//! of its declaration.

use std::collections::BTreeMap;

use crate::model::{Body, Declarations, ToolKind, map};

use super::exec::{ExecConfigError, ExecTool};

/// Creates the exec tool `a` that runs `sh` with the `fields` of a flow
/// mapping, over an input type with the `schema` given.
pub(super) fn exec(fields: &str, schema: &str) -> Result<ExecTool, ExecConfigError> {
    let types = unit(&format!(
        "unit: t\ntypes:\n  - {{name: In, schema: {schema}}}\n  \
         - {{name: Texts, schema: {{type: array, items: {{type: string}}}}}}\n"
    ));
    let tools = unit(&format!(
        "unit: u\ntools:\n  - {{name: a, binary: sh, {fields} signature: {{input: \
         \"builtin.Message<t.In>\", emits: [{{signal: ToolDone, message: builtin.Message}}]}}}}\n"
    ));
    let types: BTreeMap<_, _> = types
        .types
        .into_iter()
        .map(|declared| (format!("t.{}", declared.value.name.value), declared))
        .collect();
    let tool = &tools.tools[0].value;
    let Some(ToolKind::Exec(exec)) = &tool.kind else {
        panic!("an exec tool");
    };
    ExecTool::new(tool, exec, &types)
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
