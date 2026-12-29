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

//! The model component over the vendored specification
//! (st006-syntax-and-model R1.2).

use caramel_oxide::Finding;
use caramel_oxide::model::{Body, map};

use crate::helpers::{read_spec, spec_yaml_files, valid_fixtures};

/// The valid fixtures whose mapped models the snapshots fix, a representative
/// set: each for a shape one of the kinds holds.
const SNAPSHOT_FIXTURES: [(&str, &str); 24] = [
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
    (
        "fixtures/specification/application-keynames/governance.yaml",
        "R-APP-001, the topology beside the governance a repository keeps",
    ),
    (
        "fixtures/specification/application-channel-attributes/valid.yaml",
        "R-APP-010, a channel's transport, reliability, and rate limit",
    ),
    (
        "fixtures/specification/application-patterns/valid.yaml",
        "R-APP-015, channels with patterns and the services on their sides",
    ),
    (
        "fixtures/specification/profile-action-channels/valid.yaml",
        "R-PROF-005, actions moved to a network channel and to local transports",
    ),
    (
        "fixtures/specification/profile-closure/library.yaml",
        "R-PROF-008, a profile declaring a library root",
    ),
    (
        "fixtures/specification/document-kind/valid.yaml",
        "R-INTRO-003, an agent-profile whose `tools` is one path",
    ),
    (
        "fixtures/units/closure/tools.yaml",
        "R-PROF-007, a tool selection",
    ),
    (
        "fixtures/specification/rest-server/valid.yaml",
        "R-REST-001 and R-REST-002, a client's resource and operation, and a loopback server",
    ),
    (
        "fixtures/specification/types-schema/valid.yaml",
        "R-TOOL-002, types in the closed subset, a generic, and a reference binding it",
    ),
    (
        "fixtures/specification/types-schema/union-valid.yaml",
        "R-TOOL-002, a discriminated union as an array's items",
    ),
    (
        "fixtures/specification/channel-schema-body/valid.yaml",
        "R-TOOL-004, a channel schema's object body",
    ),
    (
        "fixtures/specification/model-dialect/valid.yaml",
        "R-MODEL-007, a chat dialect",
    ),
];

/// Every vendored document the model refuses, under fixtures/ but for the
/// retired, with each finding as its statement, span, and node path. Each is an
/// invalid fixture of the statement its finding cites, or the unit such a
/// fixture loads, but for three the specification itself leaves refused:
/// root-mapping/valid.yaml declares no `kind` (srd018-the-verdict R6.2 names
/// it), yaml-purity/valid.yaml is a rest-definition without `rest.version`, and
/// channel-schema-kind/wrong-kind.yaml is an agent-profile with neither `name`,
/// `machine`, nor `tools`. Each is valid, or invalid, for another statement,
/// whose verdict these findings do not touch.
const REFUSED: [(&str, &[&str]); 79] = [
    (
        "specification/application-channel-attributes/bad-rate-limit.yaml",
        &["R-APP-010 13:127-13:131 /channels/0/policy/rate_limit"],
    ),
    (
        "specification/application-channel-attributes/unimplemented-transport.yaml",
        &["R-APP-010 13:72-13:74 /channels/0/transport"],
    ),
    (
        "specification/application-channel-attributes/unknown-reliability.yaml",
        &["R-APP-010 13:91-13:103 /channels/0/reliability"],
    ),
    (
        "specification/application-channel-attributes/unknown-transport.yaml",
        &["R-APP-010 13:72-13:86 /channels/0/transport"],
    ),
    (
        "specification/application-channels/negative-budget.yaml",
        &["R-APP-002 45:13-45:15 /services/4/budget"],
    ),
    (
        "specification/application-instance-ranges/max-below-min.yaml",
        &["R-APP-007 52:30-52:31 /services/5/instances/max"],
    ),
    (
        "specification/application-keynames/invalid.yaml",
        &["R-APP-001 10:5-11:21 /services/0"],
    ),
    (
        "specification/application-keynames/services-and-roots.yaml",
        &["R-APP-001 13:1-13:6 /roots"],
    ),
    (
        "specification/application-patterns/unknown-pattern.yaml",
        &["R-APP-015 17:74-17:83 /channels/0/pattern"],
    ),
    (
        "specification/channel-schema-body/array-type.yaml",
        &["R-TOOL-004 6:7-6:12 /type"],
    ),
    (
        "specification/channel-schema-body/outside-subset.yaml",
        &["R-TOOL-004 9:32-9:39 /properties/workspace_id/pattern"],
    ),
    (
        "specification/channel-schema-kind/wrong-kind.yaml",
        &[
            "R-PROF-001 5:1-7:13 /",
            "R-PROF-001 5:1-7:13 /",
            "R-PROF-007 5:1-7:13 /",
        ],
    ),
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
        "specification/model-dialect/bad-unit.yaml",
        &["R-MODEL-007 6:7-6:19 /unit"],
    ),
    (
        "specification/model-dialect/no-provider.yaml",
        &["R-MODEL-007 4:1-23:64 /"],
    ),
    (
        "specification/model-dialect/not-post.yaml",
        &["R-MODEL-007 8:1-8:7 /method"],
    ),
    (
        "specification/model-dialect/relative-path.yaml",
        &["R-MODEL-007 8:7-8:14 /path"],
    ),
    (
        "specification/model-dialect/unknown-field.yaml",
        &["R-MODEL-007 8:1-8:10 /streaming"],
    ),
    (
        "specification/profile-action-channels/local-with-channel.yaml",
        &["R-PROF-005 11:48-11:55 /action_channels/0/channel"],
    ),
    (
        "specification/profile-action-channels/network-without-channel.yaml",
        &["R-PROF-005 10:5-10:43 /action_channels/0"],
    ),
    (
        "specification/profile-action-channels/unknown-transport.yaml",
        &["R-PROF-005 10:38-10:42 /action_channels/0/transport"],
    ),
    (
        "specification/profile-closure/reserved-root.yaml",
        &["R-PROF-008 10:13-10:23 /libraries/agent-core"],
    ),
    (
        "specification/profile-keynames/invalid.yaml",
        &["R-PROF-001 4:1-7:20 /"],
    ),
    (
        "specification/rest-client/irreversible-without-confirmation.yaml",
        &["R-REST-001 40:26-40:68 /rest/clients/tracker/operations/close_issue/reversibility"],
    ),
    (
        "specification/rest-client/mutation-without-side-effects.yaml",
        &["R-REST-001 32:11-38:97 /rest/clients/tracker/operations/close_issue"],
    ),
    (
        "specification/rest-client/no-version.yaml",
        &["R-REST-001 7:3-54:31 /rest"],
    ),
    (
        "specification/rest-client/unknown-resource-verb.yaml",
        &["R-REST-001 19:13-19:18 /rest/clients/tracker/resources/issue/operations/fetch"],
    ),
    (
        "specification/rest-server/no-binding.yaml",
        &["R-REST-002 46:11-54:31 /rest/servers/control/endpoints/approve"],
    ),
    (
        "specification/rest-server/public-address.yaml",
        &["R-REST-002 43:16-43:28 /rest/servers/control/address"],
    ),
    (
        "specification/root-mapping/invalid.yaml",
        &["R-INTRO-001 4:1-5:35 /"],
    ),
    (
        "specification/root-mapping/valid.yaml",
        &["R-INTRO-003 4:1-5:38 /", "R-INTRO-003 4:1-5:38 /"],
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
        "specification/types-schema/mixed-reference.yaml",
        &["R-TOOL-002 22:51-22:62 /types/1/schema/properties/entries/items/description"],
    ),
    (
        "specification/types-schema/outside-subset.yaml",
        &["R-TOOL-002 13:32-13:39 /types/0/schema/properties/count/minimum"],
    ),
    (
        "specification/types-schema/union-no-discriminator.yaml",
        &["R-TOOL-002 26:9-26:93 /types/2/schema/items"],
    ),
    (
        "specification/types-schema/union-root.yaml",
        &["R-TOOL-002 24:7-25:26 /types/2/schema"],
    ),
    (
        "specification/types-schema/union-scalar-variant.yaml",
        &["R-TOOL-002 26:57-26:71 /types/2/schema/items/oneOf/1"],
    ),
    (
        "specification/types-schema/unknown-json-type.yaml",
        &["R-TOOL-002 13:23-13:30 /types/0/schema/properties/count/type"],
    ),
    (
        "specification/yaml-purity/anchors.yaml",
        &[
            "R-REST-001 5:1-13:16 /",
            "R-INTRO-005 8:10-8:17 /endpoints/first",
            "R-INTRO-005 13:5-13:7 /endpoints/second/<<",
            "R-INTRO-005 13:9-13:16 /endpoints/second/<<",
        ],
    ),
    (
        "specification/yaml-purity/valid.yaml",
        &["R-REST-001 4:1-14:60 /"],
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
fn valid_fixtures_map_into_the_model() {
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
fn every_valid_fixture_maps_with_no_finding_of_its_statement() {
    let fixtures = valid_fixtures();
    assert_eq!(
        fixtures.len(),
        60,
        "srd018-the-verdict R6.2 counts 60 valid fixtures"
    );
    for (statement, path) in fixtures {
        let mapped = map(&path, &read_spec(&path));
        // R6.2: root-mapping/valid.yaml declares no kind, so it holds no body.
        if path != "fixtures/specification/root-mapping/valid.yaml" {
            let document = mapped.document().map(|document| &document.body);
            assert!(
                !matches!(document, None | Some(Body::Deprecated)),
                "{path} maps into a document of its kind"
            );
        }
        let cited: Vec<String> = mapped
            .findings()
            .iter()
            .filter(|finding| finding.statement().id() == statement)
            .map(written)
            .collect();
        assert!(
            cited.is_empty(),
            "{path}, valid for {statement}, draws {cited:?}"
        );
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
fn every_other_document_maps_with_no_finding() {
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
        let got: Vec<String> = mapped.findings().iter().map(written).collect();
        assert!(got.is_empty(), "{path} maps with no finding: {got:?}");
        assert!(mapped.document().is_some(), "{path} maps into a document");
        mapped_clean += 1;
    }
    // Every document under fixtures/ but the retired ones and those REFUSED
    // lists, of every kind: 193 at loom-specification/v2.0.0. Of them only
    // units/control-stage-fragment.yaml, a deprecated stage-fragment, keeps
    // its header alone.
    assert_eq!(mapped_clean, 193, "the sweep reaches every clean document");
}
