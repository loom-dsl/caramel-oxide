// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The model component over the vendored specification
//! (st006-syntax-and-model R1.2).

use caramel_oxide::Finding;
use caramel_oxide::model::{Kind, map};

use crate::helpers::{read_spec, spec_yaml_files};

/// The valid machine and tool fixtures whose mapped models the snapshots fix,
/// each for a shape the kinds hold.
const SNAPSHOT_FIXTURES: [(&str, &str); 12] = [
    (
        "fixtures/specification/machine-transitions/valid.yaml",
        "R-MACH-011, transitions with and without actions, a label, a budget",
    ),
    (
        "fixtures/specification/compose-entry/valid.yaml",
        "R-MODEL-004, a compose entry with a prefix, arguments, an enter, and an exit",
    ),
    (
        "fixtures/specification/machine-composition/adoption.yaml",
        "R-MODEL-001, a machine adopting its one compose entry whole",
    ),
    (
        "fixtures/units/review.yaml",
        "R-MACH-008, a template declaring a parameter its action references",
    ),
    (
        "fixtures/specification/machine-for-each/valid.yaml",
        "R-MACH-016, a bounded parallel fan-out collecting every outcome",
    ),
    (
        "fixtures/units/for-each-order/machine-valid.yaml",
        "R-MACH-018 and R-MACH-020, a dispatching fan-out with a sequence contract",
    ),
    (
        "fixtures/units/expect/machine-valid-quarantine.yaml",
        "R-MACH-021, an expectation with refinements and a quarantine",
    ),
    (
        "fixtures/specification/tool-signature/valid.yaml",
        "R-TOOL-001, a typed tool, a generic tool, and a model word",
    ),
    (
        "fixtures/specification/tool-contract/valid.yaml",
        "R-TOOL-007, side effects, classifications, and undo strategies",
    ),
    (
        "fixtures/specification/exec-outcomes/valid.yaml",
        "R-TOOL-009, an exec tool's outcome table",
    ),
    (
        "fixtures/specification/expansion-fragment/named.yaml",
        "R-MODEL-002, an expansion naming its fragment",
    ),
    (
        "fixtures/units/closure/library-import.yaml",
        "R-TOOL-005, an import under a library root",
    ),
];

/// Every vendored document the model refuses, under fixtures/, with each
/// finding as its statement, span, and node path. Each is an invalid fixture
/// of the statement its finding cites, or the unit such a fixture loads.
const REFUSED: [(&str, &[&str]); 43] = [
    (
        "specification/compose-entry/enter-without-on.yaml",
        &["R-MODEL-004 27:12-27:24 /compose/0/enter"],
    ),
    (
        "specification/compose-entry/missing-template.yaml",
        &["R-MODEL-004 24:5-26:36 /compose/0"],
    ),
    (
        "specification/document-kind/missing-kind.yaml",
        &["R-INTRO-003 4:1-7:18 /"],
    ),
    (
        "specification/document-kind/unknown-kind.yaml",
        &["R-INTRO-003 5:7-5:24 /kind"],
    ),
    (
        "specification/document-kind/wrong-version.yaml",
        &["R-INTRO-003 5:17-5:18 /schema_version"],
    ),
    (
        "specification/exec-outcomes/builtin-outcomes.yaml",
        &["R-TOOL-009 19:5-19:13 /tools/0/outcomes"],
    ),
    (
        "specification/exec-outcomes/no-default.yaml",
        &["R-TOOL-009 23:7-24:39 /tools/0/outcomes"],
    ),
    (
        "specification/expansion-fragment/unnamed.yaml",
        &["R-MODEL-002 10:5-10:72 /expand/0"],
    ),
    (
        "specification/machine-budget/unknown-limit.yaml",
        &["R-MACH-013 8:51-8:62 /budget/max_retries"],
    ),
    (
        "specification/machine-composition/adoption-beside-another.yaml",
        &["R-MODEL-001 5:1-12:29 /"],
    ),
    (
        "specification/machine-composition/no-body-no-compose.yaml",
        &["R-MODEL-001 4:1-6:13 /"],
    ),
    (
        "specification/machine-failure-policy/unknown-field.yaml",
        &["R-MACH-025 9:30-9:37 /on_failure/suspend"],
    ),
    (
        "specification/machine-for-each/body-other-label.yaml",
        &["R-MACH-016 34:13-34:31 /transitions/1/for_each/body"],
    ),
    (
        "specification/machine-for-each/bound-in-sequential.yaml",
        &["R-MACH-016 35:24-35:25 /transitions/1/for_each/max_concurrency"],
    ),
    (
        "specification/machine-for-each/collect-all-without-partial.yaml",
        &["R-MACH-016 41:18-41:76 /transitions/1/for_each/join/signals"],
    ),
    (
        "specification/machine-for-each/items-not-selector.yaml",
        &["R-MACH-016 33:14-33:18 /transitions/1/for_each/items"],
    ),
    (
        "specification/machine-for-each/no-continue-signal.yaml",
        &["R-MACH-016 32:7-40:94 /transitions/1/for_each"],
    ),
    (
        "specification/machine-for-each/parallel-without-bound.yaml",
        &["R-MACH-016 32:7-40:94 /transitions/1/for_each"],
    ),
    (
        "specification/machine-keynames/invalid.yaml",
        &["R-MACH-001 15:3-15:35 /transitions"],
    ),
    (
        "specification/machine-reuse/expands.yaml",
        &["R-MACH-004 15:1-15:7 /expand"],
    ),
    (
        "specification/machine-transitions/bad-label.yaml",
        &["R-MACH-011 20:69-20:80 /transitions/0/label"],
    ),
    (
        "specification/machine-transitions/summary-without-action.yaml",
        &["R-MACH-011 21:50-21:57 /transitions/1/summary"],
    ),
    (
        "specification/root-mapping/invalid.yaml",
        &["R-INTRO-001 4:1-5:35 /"],
    ),
    (
        "specification/tool-contract/exec-builtin-strategy.yaml",
        &["R-TOOL-007 53:22-53:43 /tools/2/undo/strategy"],
    ),
    (
        "specification/tool-contract/strategy-wrong-classification.yaml",
        &["R-TOOL-007 23:22-23:51 /tools/0/undo/strategy"],
    ),
    (
        "specification/tool-contract/unknown-classification.yaml",
        &["R-TOOL-007 52:37-52:45 /tools/2/reversibility/classification"],
    ),
    (
        "specification/tool-contract/unknown-strategy.yaml",
        &["R-TOOL-007 37:22-37:33 /tools/1/undo/strategy"],
    ),
    (
        "specification/tool-fields/builtin-without-init.yaml",
        &["R-TOOL-006 8:5-17:73 /tools/0"],
    ),
    (
        "specification/tool-fields/unknown-type.yaml",
        &["R-TOOL-006 9:11-9:17 /tools/0/type"],
    ),
    (
        "specification/tool-fields/unknown-visibility.yaml",
        &["R-TOOL-006 12:17-12:23 /tools/0/visibility"],
    ),
    (
        "specification/tool-signature/model-word-no-input.yaml",
        &["R-TOOL-001 16:7-18:73 /tools/0/signature"],
    ),
    (
        "specification/tool-signature/nested-generic.yaml",
        &["R-TOOL-001 20:38-20:106 /tools/0/signature/emits/0/message"],
    ),
    (
        "specification/tool-signature/no-input.yaml",
        &["R-TOOL-001 17:7-19:73 /tools/0/signature"],
    ),
    (
        "specification/tool-signature/signal-without-message.yaml",
        &["R-TOOL-001 19:11-19:28 /tools/0/signature/emits/0"],
    ),
    (
        "specification/tool-signature/signature-output.yaml",
        &["R-TOOL-001 18:7-18:13 /tools/0/signature/output"],
    ),
    (
        "specification/yaml-purity/anchors.yaml",
        &[
            "R-INTRO-005 8:10-8:17 /endpoints/first",
            "R-INTRO-005 13:5-13:7 /endpoints/second/<<",
            "R-INTRO-005 13:9-13:16 /endpoints/second/<<",
        ],
    ),
    (
        "units/closure/bad-import.yaml",
        &["R-TOOL-005 8:5-8:35 /imports/0"],
    ),
    (
        "units/expect/machine-from-in-where.yaml",
        &["R-MACH-021 27:69-27:89 /transitions/0/expect/where/target/enum/0"],
    ),
    (
        "units/expect/machine-where-outside-subset.yaml",
        &["R-MACH-021 27:37-27:44 /transitions/0/expect/where/steps/pattern"],
    ),
    (
        "units/for-each-dispatch/machine-action-and-dispatch.yaml",
        &["R-MACH-018 30:7-37:101 /transitions/1/for_each"],
    ),
    (
        "units/for-each-dispatch/machine-tool-variable-value.yaml",
        &["R-MACH-018 33:62-33:67 /transitions/1/for_each/dispatch/actions/review"],
    ),
    (
        "units/for-each-order/machine-order-without-dispatch.yaml",
        &["R-MACH-020 33:7-33:12 /transitions/1/for_each/order"],
    ),
    (
        "units/param-mapping-name.yaml",
        &["R-MACH-008 14:72-14:88 /states/0/$param(reviewer)"],
    ),
];

/// Writes a finding as its statement, its span's lines and columns, and its
/// node path.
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

/// Names a fixture's snapshot by its path under fixtures/.
fn snapshot_name(path: &str) -> String {
    path.trim_start_matches("fixtures/")
        .trim_start_matches("specification/")
        .trim_end_matches(".yaml")
        .replace('/', "__")
}

#[test]
fn valid_machine_and_tool_fixtures_map_into_the_model() {
    for (path, shape) in SNAPSHOT_FIXTURES {
        let mapped = map(path, &read_spec(path));
        assert!(
            mapped.findings().is_empty(),
            "{path} maps with no finding: {:?}",
            mapped.findings()
        );
        let document = mapped
            .document()
            .expect("a valid fixture maps into a document");
        insta::with_settings!({
            description => format!("{path}: {shape}"),
            omit_expression => true,
        }, {
            insta::assert_snapshot!(snapshot_name(path), format!("{document:#?}"));
        });
    }
}

#[test]
fn refused_documents_yield_their_statement_span_and_node_path() {
    for (path, want) in REFUSED {
        let path = format!("fixtures/{path}");
        let mapped = map(&path, &read_spec(&path));
        let got: Vec<String> = mapped.findings().iter().map(written).collect();
        assert_eq!(got, want, "findings of {path}");
        for finding in mapped.findings() {
            assert_eq!(finding.file(), path, "a finding names its file");
            assert!(
                !finding.message().is_empty(),
                "a finding says what is wrong"
            );
        }
    }
}

#[test]
fn every_other_machine_and_tool_document_maps_with_no_finding() {
    let mut mapped_clean = 0;
    for path in spec_yaml_files() {
        let Some(fixture) = path.strip_prefix("fixtures/") else {
            continue;
        };
        if fixture.starts_with("retired/") || REFUSED.iter().any(|(refused, _)| *refused == fixture)
        {
            continue;
        }
        let mapped = map(&path, &read_spec(&path));
        let kind = mapped.document().map(|document| document.header.kind.value);
        if !matches!(kind, Some(Kind::Machine | Kind::ToolDeclaration)) {
            continue;
        }
        let got: Vec<String> = mapped.findings().iter().map(written).collect();
        assert!(got.is_empty(), "{path} maps with no finding: {got:?}");
        mapped_clean += 1;
    }
    // Every machine and tool-declaration document under fixtures/ but the
    // retired ones and those REFUSED lists: 111 at loom-specification/v2.0.0.
    assert_eq!(mapped_clean, 111, "the sweep reaches every clean document");
}
