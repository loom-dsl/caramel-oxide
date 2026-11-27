// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Support for the model's unit tests: a text's findings written compactly,
//! and the heads of the documents the cases complete.

use crate::finding::Finding;

use super::document::{Body, map};
use super::machine::Machine;
use super::tool::Declarations;

/// A machine's first seven lines; a case's text starts on line 8.
pub(super) const MACHINE_HEAD: &str = "kind: machine
schema_version: 1
name: m
initial_state: A
terminal_states: [B]
states: [A, {name: B, run_status: succeeded}]
signals: [S]
";

/// A declaration unit's first four lines, ending in `tools:`; a case's tools
/// start on line 5.
pub(super) const TOOLS_HEAD: &str = "kind: tool-declaration
schema_version: 1
unit: u
tools:
";

/// A signature every tool case can carry.
pub(super) const SIGNATURE: &str =
    "signature: {input: builtin.Message, emits: [{signal: ToolDone, message: builtin.Message}]}";

/// Returns the findings of `text`, each as its statement, span, and path.
pub(super) fn findings(text: &str) -> Vec<String> {
    map("case.yaml", text)
        .findings()
        .iter()
        .map(written)
        .collect()
}

/// Maps `text`, which must be a machine.
pub(super) fn machine(text: &str) -> Machine {
    match map("case.yaml", text)
        .into_parts()
        .0
        .map(|document| document.body)
    {
        Some(Body::Machine(machine)) => *machine,
        other => panic!("expected a machine, found {other:?}"),
    }
}

/// Maps `text`, which must be a declaration unit.
pub(super) fn declarations(text: &str) -> Declarations {
    match map("case.yaml", text)
        .into_parts()
        .0
        .map(|document| document.body)
    {
        Some(Body::Declarations(declarations)) => *declarations,
        other => panic!("expected a declaration unit, found {other:?}"),
    }
}

fn written(finding: &Finding) -> String {
    let (start, end) = (finding.span().start(), finding.span().end());
    format!(
        "{} {}:{}-{}:{} {}",
        finding.statement(),
        start.line(),
        start.column(),
        end.line(),
        end.column(),
        finding.node()
    )
}
