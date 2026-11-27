// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Checks over filenames and test function names.

use std::collections::BTreeMap;

use super::finding::Finding;
use super::model::DocsTree;

/// Filenames match the patterns `design.yaml` `naming_conventions` sets, and
/// every document's id matches its filename without the extension.
///
/// A document whose id and filename disagree breaks every index that resolves
/// one from the other.
pub fn filename_conventions(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "naming";
    let mut findings = Vec::new();

    for srd in &tree.srds {
        findings.extend(check_name(
            &srd.path,
            CHECK,
            &srd.doc.id,
            is_srd_filename,
            "srd[NNN]-[feature-name].yaml",
        ));
    }
    for uc in &tree.use_cases {
        findings.extend(check_name(
            &uc.path,
            CHECK,
            &uc.doc.id,
            is_use_case_filename,
            "rel[NN].[N]-uc[NNN]-[short-name].yaml",
        ));
    }
    for suite in &tree.suites {
        findings.extend(check_name(
            &suite.path,
            CHECK,
            &suite.doc.id,
            is_suite_filename,
            "test-rel-[release-id].yaml or test-[name].yaml",
        ));
    }
    findings
}

/// Checks one document's filename shape and its id agreement.
fn check_name(
    path: &std::path::Path,
    check: &'static str,
    id: &str,
    matches: fn(&str) -> bool,
    pattern: &str,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        findings.push(Finding::in_file(path, check, "filename is not valid UTF-8"));
        return findings;
    };
    if !matches(stem) {
        findings.push(Finding::in_file(
            path,
            check,
            format!("filename does not match {pattern}"),
        ));
    }
    if stem != id {
        findings.push(Finding::at(
            path,
            check,
            id,
            format!("id does not match the filename stem {stem}"),
        ));
    }
    findings
}

/// Matches `srd` followed by three digits, a dash, and a kebab-case name.
fn is_srd_filename(stem: &str) -> bool {
    let Some(rest) = stem.strip_prefix("srd") else {
        return false;
    };
    rest.len() > 4
        && rest[..3].bytes().all(|b| b.is_ascii_digit())
        && is_kebab(&rest[4..])
        && rest.as_bytes()[3] == b'-'
}

/// Matches `rel[NN].[N]-uc[NNN]-[short-name]`.
fn is_use_case_filename(stem: &str) -> bool {
    let Some(rest) = stem.strip_prefix("rel") else {
        return false;
    };
    let Some((release, tail)) = rest.split_once("-uc") else {
        return false;
    };
    let Some((major, minor)) = release.split_once('.') else {
        return false;
    };
    if major.len() != 2 || minor.len() != 1 || !is_digits(major) || !is_digits(minor) {
        return false;
    }
    tail.len() > 4 && is_digits(&tail[..3]) && tail.as_bytes()[3] == b'-' && is_kebab(&tail[4..])
}

/// Matches either suite form: a release suite or a named suite.
fn is_suite_filename(stem: &str) -> bool {
    is_release_suite_filename(stem) || is_named_suite_filename(stem)
}

/// Matches a release suite, `test-rel-[NN].[N]`.
fn is_release_suite_filename(stem: &str) -> bool {
    let Some(release) = stem.strip_prefix("test-rel-") else {
        return false;
    };
    let Some((major, minor)) = release.split_once('.') else {
        return false;
    };
    major.len() == 2 && minor.len() == 1 && is_digits(major) && is_digits(minor)
}

/// Matches a suite named for what it tests, `test-[name]`.
///
/// The name is lowercase words of letters and digits joined by single
/// hyphens, starting with a letter. A name beginning `rel` as its own word is
/// left to the release form, so `test-rel-sweep` is neither.
fn is_named_suite_filename(stem: &str) -> bool {
    let Some(name) = stem.strip_prefix("test-") else {
        return false;
    };
    let mut words = name.split('-');
    if words.clone().next() == Some("rel") {
        return false;
    }
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && words.all(|w| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Reports whether a suite's filename takes the release form.
pub fn is_release_suite(path: &std::path::Path) -> bool {
    path.file_stem()
        .and_then(|s| s.to_str())
        .is_some_and(is_release_suite_filename)
}

/// A suite's fields agree with the form its filename takes.
///
/// A release suite names its release and carries the use cases it covers in
/// `traces`. A named suite may leave both out, but it traces SRD
/// requirements: each suite-level trace names an SRD and an item that SRD
/// declares, each case trace names an SRD (`case-traces` resolves its item),
/// and at least one trace does.
pub fn suite_fields(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "suite-fields";
    let srd_items = super::index::srd_item_index(tree);
    let mut findings = Vec::new();

    for suite in &tree.suites {
        let Some(stem) = suite.path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let id = suite.doc.id.as_str();
        if is_release_suite_filename(stem) {
            if suite.doc.release.as_deref().is_none_or(str::is_empty) {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    id,
                    "a release suite names no release",
                ));
            }
            if suite.doc.traces.is_none() {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    id,
                    "a release suite carries no traces field",
                ));
            }
            continue;
        }
        if !is_named_suite_filename(stem) {
            continue;
        }
        let mut srd_traces = 0;
        for trace in suite.doc.traces.iter().flatten() {
            let resolves = trace.split_once(' ').is_some_and(|(doc, item)| {
                doc.starts_with("srd")
                    && srd_items
                        .get(doc)
                        .is_some_and(|items| items.contains(item.trim()))
            });
            if resolves {
                srd_traces += 1;
            } else {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    id,
                    format!("traces {trace}, which is not an SRD requirement in the tree"),
                ));
            }
        }
        for case in &suite.doc.test_cases {
            for trace in &case.traces {
                if trace.starts_with("srd") {
                    srd_traces += 1;
                } else {
                    findings.push(Finding::at(
                        &suite.path,
                        CHECK,
                        &case.name,
                        format!("traces {trace}, but a named suite traces SRD requirements only"),
                    ));
                }
            }
        }
        if srd_traces == 0 {
            findings.push(Finding::at(
                &suite.path,
                CHECK,
                id,
                "a named suite traces no SRD requirement",
            ));
        }
    }
    findings
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Test function names are unique across every suite and valid identifiers.
///
/// `testing.yaml` T3 requires each spec entry to reference the function that
/// implements it. A name repeated across two suites is the case that hides a
/// copy-paste error, which is why uniqueness is checked tree-wide rather than
/// per suite.
pub fn test_fn_names(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "test-fn";
    let mut findings = Vec::new();
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();

    for suite in &tree.suites {
        for case in &suite.doc.test_cases {
            let name = case.test_fn.as_str();
            if name.is_empty() {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    &case.name,
                    "test_fn is empty",
                ));
                continue;
            }
            if !is_snake_case(name) {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    &case.name,
                    format!("test_fn {name} is not a snake_case identifier"),
                ));
            }
            if let Some(previous) = seen.insert(name, suite.doc.id.as_str()) {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    &case.name,
                    format!("test_fn {name} is already used in {previous}"),
                ));
            }
        }
    }
    findings
}

/// Reports whether a name is a valid `snake_case` Rust identifier.
fn is_snake_case(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::tests_support::{
        Case, TreeBuilder, srd_yaml, suite_with_cases, use_case_yaml,
    };

    #[test]
    fn accepts_the_repository_tree() {
        let tree = crate::audit::load_repository_tree();
        for (name, check) in [
            (
                "filename_conventions",
                filename_conventions as fn(&DocsTree) -> Vec<Finding>,
            ),
            ("test_fn_names", test_fn_names),
        ] {
            let findings = check(&tree);
            assert!(
                findings.is_empty(),
                "{name} fired on the repository tree:\n{}",
                crate::audit::finding::render(&findings)
            );
        }
    }

    #[test]
    fn accepts_the_real_filename_shapes() {
        assert!(is_srd_filename("srd001-machine-core"));
        assert!(is_use_case_filename(
            "rel00.0-uc001-load-and-validate-machine"
        ));
        assert!(is_suite_filename("test-rel-00.0"));
        assert!(is_suite_filename("test-rel-99.0"));
        assert!(is_suite_filename("test-fixture-sweep"));
        assert!(is_suite_filename("test-sweep2"));
    }

    #[test]
    fn refuses_a_suite_name_without_the_test_prefix() {
        for stem in ["fixture-sweep", "tests-fixture-sweep", "rel-00.0"] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    #[test]
    fn refuses_a_malformed_release_id() {
        for stem in [
            "test-rel-0.0",
            "test-rel-00.00",
            "test-rel-aa.b",
            "test-rel-00",
        ] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    #[test]
    fn refuses_an_empty_or_malformed_name() {
        for stem in [
            "test-",
            "test--sweep",
            "test-fixture--sweep",
            "test-fixture-",
            "test-fixture_sweep",
            "test-00.0",
            "test-2-sweep",
        ] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    #[test]
    fn refuses_an_uppercase_name() {
        for stem in ["test-Fixture-Sweep", "test-fixture-SWEEP"] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    #[test]
    fn refuses_a_rel_name_that_is_not_a_release_id() {
        for stem in ["test-rel", "test-rel-sweep", "test-rel-00-sweep"] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    const NAMED_SRD: &str = "srd001-a.yaml";

    fn named_tree(file: &str, yaml: &str) -> DocsTree {
        TreeBuilder::new("named-suite")
            .srd(
                NAMED_SRD,
                &srd_yaml("srd001-a", &[("R1", &["R1.1"])], &[("AC1", &["R1.1"])]),
            )
            .suite(file, yaml)
            .build()
    }

    #[test]
    fn accepts_a_named_suite_with_srd_traces_and_no_release() {
        let tree = named_tree(
            "test-sweep.yaml",
            "id: test-sweep\ntitle: Fixture\ntraces:\n  - srd001-a R1.1\ntest_cases:\n  - name: case-a\n    test_fn: sweep_case_a\n    inputs: {}\n    expected: []\n    traces:\n      - srd001-a AC1\n",
        );
        assert!(filename_conventions(&tree).is_empty());
        assert!(suite_fields(&tree).is_empty(), "{:?}", suite_fields(&tree));
    }

    #[test]
    fn refuses_a_named_suite_whose_id_differs_from_its_filename() {
        let tree = named_tree(
            "test-sweep.yaml",
            "id: test-other\ntitle: Fixture\ntraces:\n  - srd001-a R1.1\n",
        );
        let findings = filename_conventions(&tree);
        assert_eq!(findings.len(), 1);
        assert!(
            findings[0]
                .message
                .contains("does not match the filename stem")
        );
    }

    #[test]
    fn refuses_a_named_suite_that_traces_no_srd_requirement() {
        let tree = named_tree("test-sweep.yaml", "id: test-sweep\ntitle: Fixture\n");
        let findings = suite_fields(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("traces no SRD requirement"));
    }

    #[test]
    fn refuses_a_named_suite_trace_that_is_not_an_srd_requirement() {
        let tree = named_tree(
            "test-sweep.yaml",
            "id: test-sweep\ntitle: Fixture\ntraces:\n  - srd001-a R9.9\n  - rel00.0-uc001-a\ntest_cases:\n  - name: case-a\n    test_fn: sweep_case_a\n    inputs: {}\n    expected: []\n    traces:\n      - rel00.0-uc001-a S1\n",
        );
        let findings = suite_fields(&tree);
        assert_eq!(findings.len(), 4, "{findings:?}");
        assert_eq!(
            findings
                .iter()
                .filter(|f| f.message.contains("not an SRD requirement in the tree"))
                .count(),
            2
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("traces SRD requirements only"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("traces no SRD requirement"))
        );
    }

    #[test]
    fn refuses_a_release_suite_without_its_release_or_traces() {
        let tree = TreeBuilder::new("release-fields")
            .suite("test-rel-00.0.yaml", "id: test-rel-00.0\ntitle: Fixture\n")
            .build();
        let findings = suite_fields(&tree);
        assert_eq!(findings.len(), 2, "{findings:?}");
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("names no release"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("carries no traces field"))
        );
    }

    #[test]
    fn rejects_malformed_filename_shapes() {
        for stem in ["srd01-short", "srd0001-long", "srdabc-letters", "srd001"] {
            assert!(!is_srd_filename(stem), "should reject {stem}");
        }
        for stem in [
            "rel0.0-uc001-a",
            "rel00.00-uc001-a",
            "rel00.0-uc01-a",
            "rel00.0-a",
        ] {
            assert!(!is_use_case_filename(stem), "should reject {stem}");
        }
        for stem in [
            "test-rel-0.0",
            "test-rel-00.00",
            "test-00.0",
            "test-rel-aa.b",
        ] {
            assert!(!is_suite_filename(stem), "should reject {stem}");
        }
    }

    #[test]
    fn flags_a_misnamed_file_and_a_mismatched_id() {
        let tree = TreeBuilder::new("naming")
            .srd("srd1-short.yaml", &srd_yaml("srd1-short", &[], &[]))
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-different", "test-rel-00.0", &["T: none"]),
            )
            .build();

        let findings = filename_conventions(&tree);
        assert_eq!(findings.len(), 2, "one shape violation, one id mismatch");
        assert!(findings.iter().any(|f| f.message.contains("srd[NNN]")));
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("does not match the filename stem"))
        );
    }

    #[test]
    fn flags_a_duplicate_test_fn_across_suites() {
        let shared = Case::new("case-a", "rel00_0_uc001_shared");
        let tree = TreeBuilder::new("dup-fn")
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases("test-rel-00.0", std::slice::from_ref(&shared)),
            )
            .suite(
                "test-rel-00.1.yaml",
                &suite_with_cases("test-rel-00.1", &[shared]),
            )
            .build();

        let findings = test_fn_names(&tree);
        assert_eq!(findings.len(), 1);
        assert!(
            findings[0]
                .message
                .contains("already used in test-rel-00.0")
        );
    }

    #[test]
    fn flags_a_test_fn_that_is_not_snake_case() {
        let tree = TreeBuilder::new("bad-fn")
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases("test-rel-00.0", &[Case::new("case-a", "Rel00_0-UC001-Bad")]),
            )
            .build();

        let findings = test_fn_names(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("not a snake_case identifier"));
    }

    #[test]
    fn a_valid_tree_produces_no_findings() {
        let tree = TreeBuilder::new("valid-naming")
            .srd("srd001-a.yaml", &srd_yaml("srd001-a", &[], &[]))
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-a", "test-rel-00.0", &["T: none"]),
            )
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases("test-rel-00.0", &[Case::new("case-a", "rel00_0_uc001_a")]),
            )
            .build();

        assert!(filename_conventions(&tree).is_empty());
        assert!(test_fn_names(&tree).is_empty());
    }
}
