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

//! The syntax component over the vendored specification
//! (st006-syntax-and-model R1.1).

use caramel_oxide::syntax::{EventKind, parse};

use crate::helpers::{assert_spans_hold, read_spec, render, spec_yaml_files};

/// The valid fixtures whose trees the snapshots fix, each for a shape of YAML
/// the specification writes.
const SNAPSHOT_FIXTURES: [(&str, &str); 6] = [
    (
        "fixtures/specification/root-mapping/valid.yaml",
        "R-INTRO-001, a block mapping of plain scalars",
    ),
    (
        "fixtures/specification/document-kind/valid.yaml",
        "R-INTRO-003, the kind and schema_version header",
    ),
    (
        "fixtures/specification/yaml-purity/valid.yaml",
        "R-INTRO-005, nested block mappings holding flow mappings",
    ),
    (
        "fixtures/specification/machine-transitions/valid.yaml",
        "R-MACH-011, flow sequences and block sequences of flow mappings",
    ),
    (
        "fixtures/specification/exec-outcomes/valid.yaml",
        "R-TOOL-009, double-quoted scalars, and block and flow collections nested both ways",
    ),
    (
        "fixtures/specification/model-dialect/valid.yaml",
        "R-MODEL-007, quoted templates and plain scalars carrying punctuation",
    ),
];

/// The fixture R-INTRO-005 holds invalid for its anchor, alias, and merge key.
const ANCHORS_FIXTURE: &str = "fixtures/specification/yaml-purity/anchors.yaml";

/// Names a fixture's snapshot by its directory and file under
/// fixtures/specification/.
fn snapshot_name(path: &str) -> String {
    path.trim_start_matches("fixtures/specification/")
        .trim_end_matches(".yaml")
        .replace('/', "__")
}

#[test]
fn valid_fixtures_parse_with_spans() {
    for (path, shape) in SNAPSHOT_FIXTURES {
        let text = read_spec(path);
        let tree = parse(&text).unwrap_or_else(|error| panic!("{path} parses: {error}"));
        assert_spans_hold(path, &text, &tree);
        insta::with_settings!({
            description => format!("{path}: {shape}"),
            omit_expression => true,
        }, {
            insta::assert_snapshot!(snapshot_name(path), render(&tree));
        });
    }
}

#[test]
fn every_vendored_yaml_file_parses_as_one_document_with_consistent_spans() {
    let files = spec_yaml_files();
    assert!(
        files.iter().any(|path| path == "language.yaml"),
        "language.yaml is vendored"
    );
    for path in &files {
        let text = read_spec(path);
        let tree = parse(&text).unwrap_or_else(|error| panic!("{path} parses: {error}"));
        assert!(tree.root().is_some(), "{path} holds a document");
        let documents = tree
            .events()
            .iter()
            .filter(|event| matches!(event.kind(), EventKind::ExtraDocument))
            .count();
        assert_eq!(documents, 0, "{path} holds one document");
        assert_spans_hold(path, &text, &tree);
    }
}

#[test]
fn the_anchors_fixture_surfaces_its_anchor_merge_key_and_alias() {
    let text = read_spec(ANCHORS_FIXTURE);
    let tree = parse(&text).expect("the anchors fixture is well-formed YAML");
    let kinds: Vec<&str> = tree
        .events()
        .iter()
        .map(|event| match event.kind() {
            EventKind::Anchor { .. } => "anchor",
            EventKind::MergeKey => "merge key",
            EventKind::Alias { .. } => "alias",
            other => panic!("{ANCHORS_FIXTURE} has an unexpected event {other:?}"),
        })
        .collect();
    assert_eq!(kinds, ["anchor", "merge key", "alias"]);
    assert_spans_hold(ANCHORS_FIXTURE, &text, &tree);
    insta::with_settings!({
        description => format!("{ANCHORS_FIXTURE}: R-INTRO-005, located events for the model to judge"),
        omit_expression => true,
    }, {
        insta::assert_snapshot!(snapshot_name(ANCHORS_FIXTURE), render(&tree));
    });
}
