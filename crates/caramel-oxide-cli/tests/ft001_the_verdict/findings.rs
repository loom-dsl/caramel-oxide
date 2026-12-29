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

//! The machine-readable findings, fixed by snapshots (ft001 R1.4 and AC2,
//! srd018-the-verdict R3.2, R3.3): `caramel check --format json` over a
//! representative fixture of each statement group, and over a declaration
//! set no fixture covers.

use crate::helpers::{REVIEW_DESK, SETS, SPEC, caramel};

/// One fixture of each statement group, with how its set exits: each draws
/// findings, and the application fixture also names files the fixture tree
/// lacks, so its findings are written and it exits 2.
const FIXTURES: [(&str, i32); 10] = [
    ("root-mapping/invalid.yaml", 1),
    ("yaml-purity/anchors.yaml", 1),
    ("compose-binding/unbound.yaml", 1),
    ("machine-for-each-order/refused-undeclared.yaml", 1),
    ("application-budgets/unbudgeted-cycle.yaml", 2),
    ("channel-schema-kind/wrong-kind.yaml", 1),
    ("profile-closure/reserved-root.yaml", 1),
    ("exec-outcomes/overlapping-exit.yaml", 1),
    ("types-schema/union-root.yaml", 1),
    ("rest-client/undeclared-path-param.yaml", 1),
];

/// Where the fixtures lie under the vendored v2.0/.
const FIXTURE_DIRECTORY: &str = "fixtures/specification";

#[test]
fn the_findings_over_the_fixtures_are_json_lines_fixed_by_snapshots() {
    for (fixture, code) in FIXTURES {
        let path = format!("{FIXTURE_DIRECTORY}/{fixture}");
        let done = caramel(SPEC, &["check", "--format", "json", &path]);
        assert_eq!(done.code, Some(code), "{fixture}: {}", done.stderr);
        assert!(!done.stdout.is_empty(), "{fixture} draws findings");
        let name = fixture.trim_end_matches(".yaml").replace('/', "__");
        snapshot(
            &name,
            &format!("caramel check --format json {path}: exits {code}"),
            &done.stdout,
        );
    }
}

#[test]
fn the_findings_over_a_set_no_fixture_covers_are_fixed_by_a_snapshot() {
    let done = caramel(SETS, &["check", "--format", "json", REVIEW_DESK]);
    assert_eq!(done.code, Some(1), "{}", done.stderr);
    let description = format!("caramel check --format json {REVIEW_DESK}: exits 1");
    snapshot(REVIEW_DESK, &description, &done.stdout);
}

#[test]
fn the_same_set_writes_byte_identical_findings_on_every_run() {
    let first = caramel(SETS, &["check", "--format", "json", REVIEW_DESK]);
    let second = caramel(SETS, &["check", "--format", "json", REVIEW_DESK]);
    assert_eq!(first.stdout, second.stdout);
}

/// Fixes `lines` as the snapshot `name`, described by the run that wrote
/// them.
fn snapshot(name: &str, description: &str, lines: &str) {
    insta::with_settings!({ description => description, omit_expression => true }, {
        insta::assert_snapshot!(name, lines);
    });
}
