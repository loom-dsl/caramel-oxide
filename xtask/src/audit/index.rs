// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Checks over the specifications index and test-case traces.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::finding::Finding;
use super::model::{DocsTree, sole_entry};

/// Every indexed path resolves, every id agrees, and every index is complete.
///
/// The specifications index asserts what the tree contains. An index that
/// disagrees with the tree is worse than no index, because a reader trusts it.
pub fn index_resolution(tree: &DocsTree) -> Vec<Finding> {
    index_resolution_with(tree, &|path: &Path| path.exists())
}

/// As [`index_resolution`], with the path-existence test injected.
///
/// Tests substitute the predicate so they stay hermetic; production passes
/// [`Path::exists`].
fn index_resolution_with(tree: &DocsTree, exists: &dyn Fn(&Path) -> bool) -> Vec<Finding> {
    const CHECK: &str = "index";
    let spec = &tree.specifications;
    let mut findings = Vec::new();

    // An SRD still held as Markdown is on disk too; the index lists it.
    let srd_ids: BTreeSet<&str> = tree
        .srds
        .iter()
        .map(|d| d.doc.id.as_str())
        .chain(tree.markdown_srds.iter().map(|d| d.doc.as_str()))
        .collect();
    let uc_ids: BTreeSet<&str> = tree.use_cases.iter().map(|d| d.doc.id.as_str()).collect();
    let suite_cases: BTreeMap<&str, usize> = tree
        .suites
        .iter()
        .map(|d| (d.doc.id.as_str(), d.doc.test_cases.len()))
        .collect();
    let suite_index_ids: BTreeSet<&str> = spec
        .doc
        .test_suite_index
        .iter()
        .map(|e| e.id.as_str())
        .collect();

    for entry in &spec.doc.srd_index {
        findings.extend(check_path(tree, exists, CHECK, &entry.id, &entry.path));
    }
    for entry in &spec.doc.use_case_index {
        findings.extend(check_path(tree, exists, CHECK, &entry.id, &entry.path));
        if !suite_index_ids.contains(entry.test_suite.as_str()) {
            findings.push(Finding::at(
                &spec.path,
                CHECK,
                &entry.id,
                format!(
                    "names test suite {}, which the index omits",
                    entry.test_suite
                ),
            ));
        }
    }
    for entry in &spec.doc.test_suite_index {
        findings.extend(check_path(tree, exists, CHECK, &entry.id, &entry.path));
        if let Some(actual) = suite_cases.get(entry.id.as_str())
            && *actual != entry.test_case_count
        {
            findings.push(Finding::at(
                &spec.path,
                CHECK,
                &entry.id,
                format!(
                    "test_case_count is {}, but the suite holds {actual}",
                    entry.test_case_count
                ),
            ));
        }
    }

    findings.extend(completeness(
        &spec.path,
        CHECK,
        "srd_index",
        &srd_ids,
        &spec.doc.srd_index.iter().map(|e| e.id.as_str()).collect(),
    ));
    findings.extend(completeness(
        &spec.path,
        CHECK,
        "use_case_index",
        &uc_ids,
        &spec
            .doc
            .use_case_index
            .iter()
            .map(|e| e.id.as_str())
            .collect(),
    ));
    findings.extend(completeness(
        &spec.path,
        CHECK,
        "test_suite_index",
        &suite_cases.keys().copied().collect(),
        &suite_index_ids,
    ));
    findings
}

/// Resolves an indexed path against the docs tree.
///
/// The format writes an index path from the repository root
/// (`docs/specs/...`), and `tree.root` is the `docs/` directory itself, so a
/// path outside `docs/` resolves to nothing.
fn resolve(tree: &DocsTree, path: &str) -> Option<PathBuf> {
    path.strip_prefix("docs/").map(|rel| tree.root.join(rel))
}

/// Confirms an indexed path exists and names a document with a matching id.
fn check_path(
    tree: &DocsTree,
    exists: &dyn Fn(&Path) -> bool,
    check: &'static str,
    id: &str,
    path: &str,
) -> Option<Finding> {
    let Some(resolved) = resolve(tree, path) else {
        return Some(Finding::at(
            &tree.specifications.path,
            check,
            id,
            format!("path {path} is not a repository path under docs/"),
        ));
    };
    if !exists(&resolved) {
        return Some(Finding::at(
            &tree.specifications.path,
            check,
            id,
            format!("path {path} does not resolve to a file"),
        ));
    }
    let loaded = loaded_id_at(tree, &resolved);
    match loaded {
        Some(actual) if actual != id => Some(Finding::at(
            &tree.specifications.path,
            check,
            id,
            format!("path {path} holds a document whose id is {actual}"),
        )),
        _ => None,
    }
}

/// Returns the id of the loaded document at a path, when one was loaded.
fn loaded_id_at<'a>(tree: &'a DocsTree, path: &Path) -> Option<&'a str> {
    tree.srds
        .iter()
        .find(|d| d.path == path)
        .map(|d| d.doc.id.as_str())
        .or_else(|| {
            tree.use_cases
                .iter()
                .find(|d| d.path == path)
                .map(|d| d.doc.id.as_str())
        })
        .or_else(|| {
            tree.suites
                .iter()
                .find(|d| d.path == path)
                .map(|d| d.doc.id.as_str())
        })
        .or_else(|| {
            tree.markdown_srds
                .iter()
                .find(|d| d.path == path)
                .map(|d| d.doc.as_str())
        })
}

/// Reports ids present on disk but unindexed, and indexed but absent.
fn completeness(
    path: &Path,
    check: &'static str,
    section: &str,
    on_disk: &BTreeSet<&str>,
    indexed: &BTreeSet<&str>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for missing in on_disk.difference(indexed) {
        findings.push(Finding::at(
            path,
            check,
            section,
            format!("{missing} exists but {section} omits it"),
        ));
    }
    for extra in indexed.difference(on_disk) {
        findings.push(Finding::at(
            path,
            check,
            section,
            format!("{section} lists {extra}, which is not on disk"),
        ));
    }
    findings
}

/// Every test-case trace names a document and an item that both exist.
///
/// `design.yaml` `traces_format` permits an SRD with a requirement item or an
/// acceptance criterion, or a use case with a success criterion.
pub fn test_case_traces(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "case-traces";
    let mut findings = Vec::new();

    let srd_items = srd_item_index(tree);
    let uc_items = use_case_item_index(tree);

    for suite in &tree.suites {
        for case in &suite.doc.test_cases {
            for trace in &case.traces {
                let Some((doc_id, item)) = trace.split_once(' ') else {
                    findings.push(Finding::at(
                        &suite.path,
                        CHECK,
                        &case.name,
                        format!("trace {trace} is not a document id followed by an item id"),
                    ));
                    continue;
                };
                let known = if doc_id.starts_with("srd") {
                    &srd_items
                } else {
                    &uc_items
                };
                match known.get(doc_id) {
                    None => findings.push(Finding::at(
                        &suite.path,
                        CHECK,
                        &case.name,
                        format!("traces {doc_id}, which is not a document in the tree"),
                    )),
                    Some(items) if !items.contains(item.trim()) => {
                        findings.push(Finding::at(
                            &suite.path,
                            CHECK,
                            &case.name,
                            format!("traces {doc_id} {item}, which that document does not declare"),
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    findings
}

/// Maps each SRD id to every requirement item and acceptance criterion id.
pub(super) fn srd_item_index(tree: &DocsTree) -> BTreeMap<&str, BTreeSet<&str>> {
    tree.srds
        .iter()
        .map(|srd| {
            let mut items: BTreeSet<&str> = srd
                .doc
                .requirements
                .values()
                .flat_map(|g| g.items.iter())
                .filter_map(|item| sole_entry(item).map(|(id, _)| id))
                .collect();
            items.extend(srd.doc.acceptance_criteria.iter().map(|ac| ac.id.as_str()));
            (srd.doc.id.as_str(), items)
        })
        .collect()
}

/// Maps each use case id to its success criterion ids.
fn use_case_item_index(tree: &DocsTree) -> BTreeMap<&str, BTreeSet<&str>> {
    tree.use_cases
        .iter()
        .map(|uc| {
            let items = uc
                .doc
                .success_criteria
                .iter()
                .map(|s| s.id.as_str())
                .collect();
            (uc.doc.id.as_str(), items)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::tests_support::{
        Case, SpecIndex, TreeBuilder, srd_yaml, suite_with_cases, use_case_yaml,
    };

    /// Treats every path as present, so index tests stay hermetic.
    fn all_present(_: &Path) -> bool {
        true
    }

    #[test]
    fn accepts_the_repository_tree() {
        let tree = crate::audit::load_repository_tree();
        for (name, check) in [
            (
                "index_resolution",
                index_resolution as fn(&DocsTree) -> Vec<Finding>,
            ),
            ("test_case_traces", test_case_traces),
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
    fn flags_a_path_that_does_not_resolve() {
        let tree = TreeBuilder::new("bad-path")
            .srd("srd001-a.yaml", &srd_yaml("srd001-a", &[], &[]))
            .specifications(&SpecIndex {
                srds: &[("srd001-a", "docs/specs/software-requirements/srd001-a.yaml")],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &|_| false);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("does not resolve"))
        );
    }

    #[test]
    fn flags_a_path_outside_docs() {
        let tree = TreeBuilder::new("outside-docs")
            .srd("srd001-a.yaml", &srd_yaml("srd001-a", &[], &[]))
            .specifications(&SpecIndex {
                srds: &[("srd001-a", "specs/software-requirements/srd001-a.yaml")],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &all_present);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0]
                .message
                .contains("not a repository path under docs/")
        );
    }

    #[test]
    fn a_markdown_srd_counts_as_on_disk() {
        let tree = TreeBuilder::new("markdown-srd")
            .markdown_srd("srd001-subsystem.md")
            .specifications(&SpecIndex {
                srds: &[(
                    "srd001-subsystem",
                    "docs/specs/software-requirements/srd001-subsystem.md",
                )],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &all_present);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn flags_a_wrong_test_case_count() {
        let tree = TreeBuilder::new("bad-count")
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases("test-rel-00.0", &[Case::new("a", "rel00_0_a")]),
            )
            .specifications(&SpecIndex {
                suites: &[(
                    "test-rel-00.0",
                    "docs/specs/test-suites/test-rel-00.0.yaml",
                    7,
                )],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &all_present);
        assert!(findings.iter().any(|f| {
            f.message
                .contains("test_case_count is 7, but the suite holds 1")
        }));
    }

    #[test]
    fn flags_both_directions_of_index_incompleteness() {
        let tree = TreeBuilder::new("incomplete")
            .srd("srd001-a.yaml", &srd_yaml("srd001-a", &[], &[]))
            .specifications(&SpecIndex {
                srds: &[(
                    "srd002-ghost",
                    "docs/specs/software-requirements/srd002-ghost.yaml",
                )],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &all_present);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("srd001-a exists but"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("which is not on disk"))
        );
    }

    #[test]
    fn flags_a_use_case_naming_an_unindexed_suite() {
        let tree = TreeBuilder::new("unindexed-suite")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-a", "test-rel-00.0", &["T: none"]),
            )
            .specifications(&SpecIndex {
                use_cases: &[(
                    "rel00.0-uc001-a",
                    "docs/specs/use-cases/rel00.0-uc001-a.yaml",
                    "test-rel-99.9",
                )],
                ..SpecIndex::default()
            })
            .build();

        let findings = index_resolution_with(&tree, &all_present);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("which the index omits"))
        );
    }

    #[test]
    fn flags_traces_to_a_missing_document_and_a_missing_item() {
        let tree = TreeBuilder::new("bad-traces")
            .srd(
                "srd001-a.yaml",
                &srd_yaml("srd001-a", &[("R1", &["R1.1"])], &[("AC1", &["R1.1"])]),
            )
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases(
                    "test-rel-00.0",
                    &[Case::new("a", "rel00_0_a").traces(&[
                        "srd001-a AC1",
                        "srd001-a AC9",
                        "srd999-ghost AC1",
                    ])],
                ),
            )
            .build();

        let findings = test_case_traces(&tree);
        assert_eq!(findings.len(), 2, "the valid trace does not fire");
        assert!(findings.iter().any(|f| f.message.contains("srd999-ghost")));
        assert!(findings.iter().any(|f| f.message.contains("AC9")));
    }

    #[test]
    fn accepts_a_trace_to_a_requirement_item() {
        let tree = TreeBuilder::new("r-item-trace")
            .srd(
                "srd001-a.yaml",
                &srd_yaml("srd001-a", &[("R1", &["R1.1"])], &[("AC1", &["R1.1"])]),
            )
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases(
                    "test-rel-00.0",
                    &[Case::new("a", "rel00_0_a").traces(&["srd001-a R1.1"])],
                ),
            )
            .build();

        assert!(
            test_case_traces(&tree).is_empty(),
            "R-item traces are valid"
        );
    }

    #[test]
    fn flags_a_trace_with_no_item() {
        let tree = TreeBuilder::new("no-item")
            .suite(
                "test-rel-00.0.yaml",
                &suite_with_cases(
                    "test-rel-00.0",
                    &[Case::new("a", "rel00_0_a").traces(&["srd001-a"])],
                ),
            )
            .build();

        let findings = test_case_traces(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("followed by an item id"));
    }
}
