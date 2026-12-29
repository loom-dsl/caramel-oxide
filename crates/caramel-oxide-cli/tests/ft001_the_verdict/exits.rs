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

//! How `caramel check` exits, and what it writes where (srd018-the-verdict
//! R3.4, R4): 0 for a set that loaded completely with no finding, 1 for a
//! finding, and 2 for a usage or I/O error, an unresolved reference among
//! them, which takes precedence over a finding that is still written.

use std::fs::File;
use std::io;
use std::process::{Command, Stdio};

use crate::helpers::{FAILING, PASSING, REVIEW_DESK, SETS, SPEC, caramel, run};

/// A fixture whose services and schemas name files the fixture tree lacks,
/// and whose cycle draws one R-APP-005 finding.
const UNRESOLVED_WITH_FINDING: &str =
    "fixtures/specification/application-budgets/request-reply-only-cycle.yaml";

/// A valid fixture that names a machine.yaml and a tools.yaml the fixture
/// tree lacks (srd018-the-verdict R1.5).
const UNRESOLVED_ALONE: &str = "fixtures/specification/document-kind/valid.yaml";

/// A set whose profile reaches a unit by the standard library's package, and
/// whose unit reaches another by the library's root.
const PACKAGED: &str = "packaged-desk/profile.yaml";

/// The directory, beside that set, that holds both.
const LIBRARY: &str = "standard-library";

#[test]
fn a_passing_set_exits_0_and_writes_nothing() {
    for format in ["text", "json"] {
        let done = caramel(SPEC, &["check", "--format", format, PASSING]);
        assert_eq!(done.code, Some(0), "{format}: {}", done.stderr);
        assert_eq!(done.stdout, "", "{format}");
        assert_eq!(done.stderr, "", "{format}");
    }
    let library = caramel(SPEC, &["check", "--library", "agent-core=.", PASSING]);
    assert_eq!(library.code, Some(0), "{}", library.stderr);
}

#[test]
fn a_failing_set_exits_1_and_writes_its_findings_to_standard_output() {
    let json = caramel(SPEC, &["check", "--format", "json", FAILING]);
    assert_eq!(json.code, Some(1), "{}", json.stderr);
    assert_eq!(json.stderr, "");
    assert_eq!(json.stdout.lines().count(), 1, "{}", json.stdout);
    assert!(
        json.stdout
            .starts_with(r#"{"statement":"R-MACH-011","file":""#)
    );

    let text = caramel(SPEC, &["check", FAILING]);
    assert_eq!(text.code, Some(1), "{}", text.stderr);
    assert_eq!(text.stderr, "");
    assert!(text.stdout.contains("R-MACH-011"), "{}", text.stdout);
    assert!(
        text.stdout.contains(&format!("[{FAILING}:21:44]")),
        "{}",
        text.stdout
    );
    assert!(
        text.stdout
            .contains("`Finished` names no state the machine declares")
    );
    assert!(text.stdout.contains("next: Finished"), "the source line");
}

#[test]
fn a_missing_path_exits_2_and_names_it_on_standard_error() {
    let done = caramel(SPEC, &["check", "--format", "json", "no-such-set.yaml"]);
    assert_eq!(done.code, Some(2));
    assert_eq!(done.stdout, "");
    assert!(
        done.stderr
            .starts_with("caramel: cannot read no-such-set.yaml: "),
        "{}",
        done.stderr
    );
}

#[test]
fn an_unresolved_reference_exits_2_and_the_findings_reached_are_still_written() {
    let done = caramel(
        SPEC,
        &["check", "--format", "json", UNRESOLVED_WITH_FINDING],
    );
    assert_eq!(done.code, Some(2), "2 takes precedence over 1");
    assert_eq!(done.stdout.lines().count(), 1, "{}", done.stdout);
    assert!(
        done.stdout.starts_with(r#"{"statement":"R-APP-005""#),
        "{}",
        done.stdout
    );
    let expected = format!(
        "caramel: unresolved reference: {UNRESOLVED_WITH_FINDING}:16:39-16:60 /services/0/source \
         names fixtures/specification/application-budgets/agents/a/profile.yaml, and cannot read it: "
    );
    assert!(done.stderr.contains(&expected), "{}", done.stderr);
    let first = format!("caramel: unresolved reference: {UNRESOLVED_WITH_FINDING}:13:23-13:48");
    assert!(
        done.stderr.starts_with(&first),
        "in span order: {}",
        done.stderr
    );
    assert_eq!(
        done.stderr.lines().count(),
        4,
        "each reference once: {}",
        done.stderr
    );
}

#[test]
fn an_unresolved_reference_with_no_finding_exits_2() {
    let done = caramel(SPEC, &["check", UNRESOLVED_ALONE]);
    assert_eq!(done.code, Some(2));
    assert_eq!(done.stdout, "");
    assert!(
        done.stderr.contains("unresolved reference: "),
        "{}",
        done.stderr
    );
    assert!(
        done.stderr
            .contains("fixtures/specification/document-kind/machine.yaml")
    );
}

#[test]
fn a_usage_error_exits_2_and_writes_nothing_to_standard_output() {
    let usages: [&[&str]; 6] = [
        &[],
        &["check"],
        &["check", "--strict", FAILING],
        &["check", "--format", "yaml", FAILING],
        &["check", "--library", "agent-core", FAILING],
        &["check", "--library", "=.", FAILING],
    ];
    for arguments in usages {
        let done = caramel(SPEC, arguments);
        assert_eq!(done.code, Some(2), "{arguments:?}");
        assert_eq!(done.stdout, "", "{arguments:?}");
        assert!(!done.stderr.is_empty(), "{arguments:?}");
    }
}

#[test]
fn a_named_directory_contributes_its_yaml_files_and_passes_over_the_rest() {
    let done = caramel(SETS, &["check", "--format", "json", REVIEW_DESK]);
    assert_eq!(done.code, Some(1), "{}", done.stderr);
    assert_eq!(done.stderr, "");
    for file in [
        "machine.yaml",
        "tools/declarations.yaml",
        "tools/types.yaml",
    ] {
        let named = format!(r#""file":"{REVIEW_DESK}/{file}""#);
        assert!(done.stdout.contains(&named), "{file}: {}", done.stdout);
    }
    assert!(
        !done.stdout.contains(".draft.yaml"),
        "a dot file is passed over"
    );
    assert!(!done.stdout.contains("README.txt"));
}

#[test]
fn standard_output_that_cannot_be_written_exits_2() {
    // A pipe whose reading end is closed before the run starts, and a file
    // opened only for reading, each refuse every write.
    let (reader, writer) = io::pipe().expect("a pipe opens");
    drop(reader);
    let read_only = File::open(format!("{SPEC}/{FAILING}")).expect("the fixture opens");
    for stdout in [Stdio::from(writer), Stdio::from(read_only)] {
        let output = Command::new(assert_cmd::cargo::cargo_bin!("caramel"))
            .current_dir(SPEC)
            .args(["check", "--format", "json", FAILING])
            .stdout(stdout)
            .stderr(Stdio::piped())
            .output()
            .expect("the built caramel binary runs");
        let done = run(&output);
        assert_eq!(done.code, Some(2), "{}", done.stderr);
        let reported = done
            .stderr
            .starts_with("caramel: cannot write standard output: ");
        assert!(reported, "{}", done.stderr);
    }
}

#[test]
fn the_core_root_resolves_the_package_and_the_standard_library() {
    let done = caramel(SETS, &["check", "--core-root", LIBRARY, PACKAGED]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(done.stderr, "");
}

#[test]
fn a_package_with_no_core_root_exits_2_and_names_the_flag() {
    let done = caramel(SETS, &["check", PACKAGED]);
    assert_eq!(done.code, Some(2), "{}", done.stdout);
    assert_eq!(done.stdout, "", "what the package holds is not judged");
    let expected = format!(
        "caramel: unresolved reference: {PACKAGED}:11:21-11:54 /tool_declarations/0 names \
         agent-core-tools, which has no directory in this run; --core-root <dir> gives the \
         standard library's\n"
    );
    assert_eq!(done.stderr, expected);
}

#[test]
fn a_library_named_on_the_command_line_wins_over_the_core_root() {
    let arguments = [
        "check",
        "--core-root",
        LIBRARY,
        "--library",
        "agent-core=elsewhere",
        PACKAGED,
    ];
    let done = caramel(SETS, &arguments);
    assert_eq!(done.code, Some(2), "{}", done.stdout);
    assert!(
        done.stderr.contains("names elsewhere/types/draft.yaml"),
        "{}",
        done.stderr
    );
}
