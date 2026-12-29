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

//! The smoke test: the checker called over declaration texts, with no I/O,
//! on a failing set, a passing one, and one that names a file it lacks, and
//! through the loading exchange a host drives itself. The texts are the
//! specification's fixtures, compiled in.

use caramel_oxide::check::{self, check_texts, json_lines};
use caramel_oxide::model::{Body, Loading, ToolKind};
use caramel_oxide_test_support::loading::gather;

/// A file of the vendored v2.0/, its path as language.yaml writes it and
/// its text compiled in.
macro_rules! fixture {
    ($path:literal) => {
        (
            $path,
            include_str!(concat!(
                "../../../caramel-oxide/tests/loom-specification/v2.0/",
                $path
            )),
        )
    };
}

/// A machine whose transition leads to a state it does not declare.
const FAILING: (&str, &str) =
    fixture!("fixtures/specification/machine-transitions/undeclared-next.yaml");

/// A machine that composes a template, which composes another.
const COMPOSING: (&str, &str) = fixture!("fixtures/specification/compose-binding/valid.yaml");

/// The templates [`COMPOSING`] reaches.
const TEMPLATES: [(&str, &str); 2] = [
    fixture!("fixtures/units/review-passthrough.yaml"),
    fixture!("fixtures/units/review.yaml"),
];

/// The record `caramel check --format json` writes for [`FAILING`].
const FAILING_RECORD: &str = concat!(
    r#"{"statement":"R-MACH-011","#,
    r#""file":"fixtures/specification/machine-transitions/undeclared-next.yaml","#,
    r#""start":{"line":21,"column":44},"end":{"line":21,"column":52},"#,
    r#""node":["transitions",1,"next"],"#,
    r#""message":"`Finished` names no state the machine declares"}"#,
    "\n"
);

#[cfg(target_arch = "wasm32")]
#[test]
fn the_smoke_test_runs_in_a_wasm32_build() {
    assert_eq!(usize::BITS, 32);
}

#[test]
fn a_failing_set_yields_its_findings_as_the_cli_s_records() {
    let refusal = check_texts(&[FAILING]).expect_err("the set draws a finding");
    assert_eq!(json_lines(refusal.findings()), FAILING_RECORD);
    assert!(refusal.unresolved().is_empty());
}

#[test]
fn a_passing_set_yields_no_finding_and_its_checked_value() {
    let mut files = vec![COMPOSING];
    files.extend(TEMPLATES);
    let checked = check_texts(&files).expect("the set is clean");
    assert_eq!(checked.get().documents().count(), 3);
    assert_eq!(json_lines(&check::findings(checked.get())), "");
}

#[test]
fn a_set_lacking_a_file_it_names_is_unresolved_not_found() {
    let refusal = check_texts(&[COMPOSING]).expect_err("a template is missing");
    assert!(refusal.findings().is_empty(), "{:?}", refusal.findings());
    assert_eq!(refusal.unresolved().len(), 1);
}

#[test]
fn a_host_that_drives_the_loading_exchange_gets_the_same_findings() {
    let mut loading = Loading::new();
    loading.name_file(FAILING.0);
    let set = gather(loading, &[FAILING]);
    let refusal = check::check(set).expect_err("the set draws a finding");
    assert_eq!(json_lines(refusal.findings()), FAILING_RECORD);
}

/// A tool declaration whose arguments hold references, which a build with
/// no environment expands with their defaults (srd023-the-run R11.7).
const EXPANDED: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\ntools:\n  - name: show\n    \
type: exec\n    binary: printf\n    args: [\"${A:-x}\", \"${UNSET}\", \"${B:-}y\"]\n    \
description: Prints.\n    category: boundary\n    visibility: internal\n    signature:\n      \
input: builtin.Message\n      emits:\n        - {signal: Ran, message: builtin.Message<builtin.Text>}\n    \
outcomes: [{exit: 0, signal: Ran}, {default: Ran}]\n    \
side_effects: [{kind: subprocess, target: printf, description: Prints.}]\n    \
reversibility: {classification: irreversible, requires_confirmation: false}\n    \
undo: {strategy: noop, description: None.}\n";

#[test]
fn a_set_with_references_and_no_variables_takes_each_default() {
    let checked = check_texts(&[("u.yaml", EXPANDED)]).expect("the set is clean");
    let Some(Body::Declarations(unit)) = checked.get().document("u.yaml").map(|d| &d.body) else {
        panic!("the unit is mapped");
    };
    let Some(ToolKind::Exec(exec)) = &unit.tools[0].value.kind else {
        panic!("the tool is an exec tool");
    };
    let args: Vec<&str> = exec.args.iter().map(|arg| arg.value.as_str()).collect();
    assert_eq!(args, ["x", "", "y"]);
}
