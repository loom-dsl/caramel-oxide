// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Checks over requirement identifiers and the traceability chain.
//!
//! Every check takes the loaded tree by shared reference, does no I/O, and
//! returns every violation it finds rather than stopping at the first. A tree
//! with five defects takes one audit run to diagnose.

use std::collections::BTreeSet;

use super::finding::Finding;
use super::model::{DocsTree, sole_entry};

/// Requirement ids are numeric dotted, and match the group they sit under.
///
/// `design.yaml` states the rule: `R{group}.{item}`, numeric only. A letter
/// suffix such as `R2a` is a finding, and so is an item whose group number
/// disagrees with the group that declares it.
pub fn requirement_id_format(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "requirement-id";
    let mut findings = Vec::new();

    for srd in &tree.srds {
        for (group_id, group) in &srd.doc.requirements {
            let Some(group_number) = group_number(group_id) else {
                findings.push(Finding::at(
                    &srd.path,
                    CHECK,
                    group_id,
                    "group id is not R followed by digits",
                ));
                continue;
            };
            for item in &group.items {
                let Some((item_id, _)) = sole_entry(item) else {
                    findings.push(Finding::at(
                        &srd.path,
                        CHECK,
                        group_id,
                        "requirement item is not a single-entry mapping",
                    ));
                    continue;
                };
                findings.extend(check_item_id(
                    &srd.path,
                    CHECK,
                    group_id,
                    group_number,
                    item_id,
                ));
            }
        }
    }
    findings
}

/// Validates one requirement item id against its declaring group.
fn check_item_id(
    path: &std::path::Path,
    check: &'static str,
    group_id: &str,
    group_number: u32,
    item_id: &str,
) -> Option<Finding> {
    let Some((item_group, _item_index)) = parse_item_id(item_id) else {
        return Some(Finding::at(
            path,
            check,
            item_id,
            "id is not numeric dotted in the form R<group>.<item>",
        ));
    };
    if item_group != group_number {
        return Some(Finding::at(
            path,
            check,
            item_id,
            format!("id names group R{item_group} but is declared under {group_id}"),
        ));
    }
    None
}

/// Parses `R1` into `1`, rejecting anything else.
fn group_number(group_id: &str) -> Option<u32> {
    group_id.strip_prefix('R')?.parse().ok()
}

/// Parses `R1.2` into `(1, 2)`, rejecting letter suffixes and extra parts.
fn parse_item_id(item_id: &str) -> Option<(u32, u32)> {
    let rest = item_id.strip_prefix('R')?;
    let (group, item) = rest.split_once('.')?;
    Some((group.parse().ok()?, item.parse().ok()?))
}

/// Every requirement item is traced by an acceptance criterion, and no
/// criterion traces an item that does not exist.
///
/// Both directions are findings. An untraced requirement is untested; a
/// criterion pointing at a missing item is a stale reference.
pub fn acceptance_criterion_coverage(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "ac-coverage";
    let mut findings = Vec::new();

    for srd in &tree.srds {
        let declared: BTreeSet<&str> = srd
            .doc
            .requirements
            .values()
            .flat_map(|g| g.items.iter())
            .filter_map(|item| sole_entry(item).map(|(id, _)| id))
            .collect();

        let mut traced: BTreeSet<&str> = BTreeSet::new();
        for ac in &srd.doc.acceptance_criteria {
            for item in &ac.traces {
                traced.insert(item.as_str());
                if !declared.contains(item.as_str()) {
                    findings.push(Finding::at(
                        &srd.path,
                        CHECK,
                        &ac.id,
                        format!("traces {item}, which this document does not declare"),
                    ));
                }
            }
        }

        for item in declared.difference(&traced) {
            findings.push(Finding::at(
                &srd.path,
                CHECK,
                *item,
                "no acceptance criterion traces this requirement",
            ));
        }
    }
    findings
}

/// A touchpoint that cites a requirements document names its R-groups.
///
/// `design.yaml` states that bare citations break codereadiness computation,
/// so `srd001-machine-core` alone is a finding while
/// `srd001-machine-core R1, R2` is not.
pub fn touchpoint_r_groups(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "touchpoint-groups";
    let mut findings = Vec::new();

    for uc in &tree.use_cases {
        for touchpoint in &uc.doc.touchpoints {
            let Some((id, text)) = sole_entry(touchpoint) else {
                findings.push(Finding::in_file(
                    &uc.path,
                    CHECK,
                    "touchpoint is not a single-entry mapping",
                ));
                continue;
            };
            for citation in srd_citations(text) {
                if !cites_r_group(text, &citation) {
                    findings.push(Finding::at(
                        &uc.path,
                        CHECK,
                        id,
                        format!("cites {citation} without an R-group reference"),
                    ));
                }
            }
        }
    }
    findings
}

/// Returns every `srdNNN-name` citation in a touchpoint's text.
fn srd_citations(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (start, _) in text.match_indices("srd") {
        let tail = &text[start..];
        let len = srd_id_len(tail);
        if len > 0 {
            let id = tail[..len].to_string();
            if !found.contains(&id) {
                found.push(id);
            }
        }
    }
    found
}

/// Returns the byte length of an `srdNNN-name` id at the start of `s`, or 0.
fn srd_id_len(s: &str) -> usize {
    let bytes = s.as_bytes();
    if bytes.len() < 7 || !bytes[3..6].iter().all(u8::is_ascii_digit) || bytes[6] != b'-' {
        return 0;
    }
    let tail = &s[6..];
    let name = tail
        .char_indices()
        .take_while(|(_, c)| c.is_ascii_lowercase() || *c == '-')
        .map(|(i, c)| i + c.len_utf8())
        .last()
        .unwrap_or(0);
    if name <= 1 { 0 } else { 6 + name }
}

/// Reports whether an R-group reference follows a citation.
///
/// The search stops at the closing parenthesis, so a later citation's groups
/// in the same sentence cannot satisfy an earlier bare one.
fn cites_r_group(text: &str, citation: &str) -> bool {
    let Some(start) = text.find(citation) else {
        return false;
    };
    let after = &text[start + citation.len()..];
    let scope = after.split(')').next().unwrap_or(after);
    let scope = scope.split("srd").next().unwrap_or(scope);
    scope
        .match_indices('R')
        .any(|(i, _)| scope[i + 1..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Every use case names a test suite that names it back.
///
/// The two directions produce distinct findings, because "use case names a
/// missing suite" and "suite traces a missing use case" are different repairs.
pub fn use_case_test_suite(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "use-case-suite";
    let mut findings = Vec::new();
    let suite_ids: BTreeSet<&str> = tree.suites.iter().map(|s| s.doc.id.as_str()).collect();
    let use_case_ids: BTreeSet<&str> = tree.use_cases.iter().map(|u| u.doc.id.as_str()).collect();

    for uc in &tree.use_cases {
        let named = uc.doc.test_suite.as_str();
        if !suite_ids.contains(named) {
            findings.push(Finding::at(
                &uc.path,
                CHECK,
                &uc.doc.id,
                format!("names test suite {named}, which does not exist"),
            ));
            continue;
        }
        let traced_back = tree
            .suites
            .iter()
            .find(|s| s.doc.id == named)
            .is_some_and(|s| s.doc.traces.iter().flatten().any(|t| t == &uc.doc.id));
        if !traced_back {
            findings.push(Finding::at(
                &uc.path,
                CHECK,
                &uc.doc.id,
                format!("names test suite {named}, which does not trace back to it"),
            ));
        }
    }

    // A named suite traces SRD requirements, which naming::suite_fields checks.
    for suite in tree
        .suites
        .iter()
        .filter(|s| super::naming::is_release_suite(&s.path))
    {
        for traced in suite.doc.traces.iter().flatten() {
            if !use_case_ids.contains(traced.as_str()) {
                findings.push(Finding::at(
                    &suite.path,
                    CHECK,
                    &suite.doc.id,
                    format!("traces {traced}, which is not a use case"),
                ));
            }
        }
    }
    findings
}

/// Every use case appears in the roadmap, and every roadmap entry has a file.
pub fn use_case_roadmap(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "use-case-roadmap";
    let mut findings = Vec::new();

    let on_disk: BTreeSet<&str> = tree.use_cases.iter().map(|u| u.doc.id.as_str()).collect();
    let in_roadmap: BTreeSet<&str> = tree
        .roadmap
        .doc
        .releases
        .iter()
        .flat_map(|r| r.use_cases.iter())
        .map(|u| u.id.as_str())
        .collect();

    for uc in &tree.use_cases {
        if !in_roadmap.contains(uc.doc.id.as_str()) {
            findings.push(Finding::at(
                &uc.path,
                CHECK,
                &uc.doc.id,
                "does not appear in any release in the road map",
            ));
        }
    }

    for missing in in_roadmap.difference(&on_disk) {
        findings.push(Finding::at(
            &tree.roadmap.path,
            CHECK,
            *missing,
            "is listed in a release but has no use case file",
        ));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::tests_support::{TreeBuilder, srd_yaml, suite_yaml, use_case_yaml};

    #[test]
    fn accepts_the_repository_tree() {
        let tree = crate::audit::load_repository_tree();
        for (name, check) in [
            (
                "requirement_id_format",
                requirement_id_format as fn(&DocsTree) -> Vec<Finding>,
            ),
            (
                "acceptance_criterion_coverage",
                acceptance_criterion_coverage,
            ),
            ("touchpoint_r_groups", touchpoint_r_groups),
            ("use_case_test_suite", use_case_test_suite),
            ("use_case_roadmap", use_case_roadmap),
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
    fn flags_a_letter_suffix_and_a_group_mismatch() {
        let tree = TreeBuilder::new("ids")
            .srd(
                "srd001-a.yaml",
                &srd_yaml(
                    "srd001-a",
                    &[("R1", &["R1.1", "R2a", "R2.1"])],
                    &[("AC1", &["R1.1"])],
                ),
            )
            .build();

        let findings = requirement_id_format(&tree);
        assert_eq!(findings.len(), 2, "one malformed id, one group mismatch");
        assert!(
            findings
                .iter()
                .any(|f| f.location.as_deref() == Some("R2a"))
        );
        assert!(findings.iter().any(|f| {
            f.location.as_deref() == Some("R2.1") && f.message.contains("declared under R1")
        }));
    }

    #[test]
    fn flags_an_untraced_item_and_a_ghost_trace() {
        let tree = TreeBuilder::new("coverage")
            .srd(
                "srd001-a.yaml",
                &srd_yaml(
                    "srd001-a",
                    &[("R1", &["R1.1", "R1.2"])],
                    &[("AC1", &["R1.1", "R9.9"])],
                ),
            )
            .build();

        let findings = acceptance_criterion_coverage(&tree);
        assert_eq!(findings.len(), 2);
        assert!(findings.iter().any(|f| f.message.contains("R9.9")));
        assert!(
            findings
                .iter()
                .any(|f| f.location.as_deref() == Some("R1.2"))
        );
    }

    #[test]
    fn flags_a_bare_srd_citation() {
        let tree = TreeBuilder::new("touchpoints")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml(
                    "rel00.0-uc001-a",
                    "test-rel-00.0",
                    &[
                        "Loader: reads the table (srd001-machine-core R5)",
                        "Registry: resolves names (srd011-registry)",
                    ],
                ),
            )
            .build();

        let findings = touchpoint_r_groups(&tree);
        assert_eq!(findings.len(), 1, "only the bare citation fires");
        assert!(findings[0].message.contains("srd011-registry"));
        assert_eq!(findings[0].location.as_deref(), Some("T2"));
    }

    #[test]
    fn a_later_citation_does_not_satisfy_an_earlier_bare_one() {
        let tree = TreeBuilder::new("two-citations")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml(
                    "rel00.0-uc001-a",
                    "test-rel-00.0",
                    &["Both: srd011-registry and srd001-machine-core R5"],
                ),
            )
            .build();

        let findings = touchpoint_r_groups(&tree);
        assert_eq!(findings.len(), 1, "the bare first citation still fires");
        assert!(findings[0].message.contains("srd011-registry"));
    }

    #[test]
    fn flags_both_directions_of_a_broken_suite_link() {
        let tree = TreeBuilder::new("suites")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-a", "test-rel-99.9", &["T: none"]),
            )
            .suite(
                "test-rel-00.0.yaml",
                &suite_yaml("test-rel-00.0", &["rel00.0-uc999-ghost"]),
            )
            .build();

        let findings = use_case_test_suite(&tree);
        assert_eq!(findings.len(), 2);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("does not exist"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("is not a use case"))
        );
    }

    #[test]
    fn flags_a_suite_that_does_not_trace_back() {
        let tree = TreeBuilder::new("one-sided")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-a", "test-rel-00.0", &["T: none"]),
            )
            .suite("test-rel-00.0.yaml", &suite_yaml("test-rel-00.0", &[]))
            .build();

        let findings = use_case_test_suite(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("does not trace back"));
    }

    #[test]
    fn flags_both_directions_of_a_roadmap_gap() {
        let tree = TreeBuilder::new("roadmap")
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml("rel00.0-uc001-a", "test-rel-00.0", &["T: none"]),
            )
            .roadmap(&["rel00.1-uc001-ghost"])
            .build();

        let findings = use_case_roadmap(&tree);
        assert_eq!(findings.len(), 2);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("does not appear"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("has no use case file"))
        );
    }

    /// One tree carrying one violation of each check reports all five in a
    /// single run, rather than stopping at the first.
    #[test]
    fn five_distinct_defects_report_together() {
        let tree = TreeBuilder::new("all-five")
            .srd(
                "srd001-a.yaml",
                &srd_yaml(
                    "srd001-a",
                    &[("R1", &["R1.1", "R2a"])],
                    &[("AC1", &["R1.1"])],
                ),
            )
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml(
                    "rel00.0-uc001-a",
                    "test-rel-99.9",
                    &["Registry: resolves names (srd011-registry)"],
                ),
            )
            .suite("test-rel-00.0.yaml", &suite_yaml("test-rel-00.0", &[]))
            .roadmap(&["rel00.1-uc001-ghost"])
            .build();

        let findings: Vec<Finding> = [
            requirement_id_format as fn(&DocsTree) -> Vec<Finding>,
            acceptance_criterion_coverage,
            touchpoint_r_groups,
            use_case_test_suite,
            use_case_roadmap,
        ]
        .iter()
        .flat_map(|check| check(&tree))
        .collect();

        let checks: BTreeSet<&str> = findings.iter().map(|f| f.check).collect();
        assert_eq!(
            checks.len(),
            5,
            "every check should fire once:\n{}",
            crate::audit::finding::render(&findings)
        );
    }

    #[test]
    fn a_valid_tree_produces_no_findings() {
        let tree = TreeBuilder::new("valid")
            .srd(
                "srd001-a.yaml",
                &srd_yaml("srd001-a", &[("R1", &["R1.1"])], &[("AC1", &["R1.1"])]),
            )
            .use_case(
                "rel00.0-uc001-a.yaml",
                &use_case_yaml(
                    "rel00.0-uc001-a",
                    "test-rel-00.0",
                    &["Loader: (srd001-a R1)"],
                ),
            )
            .suite(
                "test-rel-00.0.yaml",
                &suite_yaml("test-rel-00.0", &["rel00.0-uc001-a"]),
            )
            .roadmap(&["rel00.0-uc001-a"])
            .build();

        assert!(requirement_id_format(&tree).is_empty());
        assert!(acceptance_criterion_coverage(&tree).is_empty());
        assert!(touchpoint_r_groups(&tree).is_empty());
        assert!(use_case_test_suite(&tree).is_empty());
        assert!(use_case_roadmap(&tree).is_empty());
    }
}
