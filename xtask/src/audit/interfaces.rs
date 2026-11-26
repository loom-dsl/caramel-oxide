// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Checks over the interface layer: the specification files under
//! `docs/interfaces/`, and the interface references SRDs may carry.
//!
//! `docs/interfaces/` is its own index (`interface.yaml` I1). ARCHITECTURE
//! describes the engine's interfaces by name and summary in the program's
//! format, which carries no path to a specification file, so no check here
//! reads it.

use std::collections::{BTreeMap, BTreeSet};

use super::finding::Finding;
use super::model::DocsTree;

/// Every interface specification file is well formed and resolves.
///
/// `interface.yaml` I1 to I3 make the rules: each file's `id` matches its
/// filename, its `name` is unique across `docs/interfaces/`, and its
/// `references` name documents that exist.
pub fn interface_resolution(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "interfaces";
    let mut findings = Vec::new();

    let srd_ids: BTreeSet<&str> = tree
        .srds
        .iter()
        .map(|d| d.doc.id.as_str())
        .chain(tree.markdown_srds.iter().map(|d| d.doc.as_str()))
        .collect();
    let uc_ids: BTreeSet<&str> = tree.use_cases.iter().map(|d| d.doc.id.as_str()).collect();

    let mut by_name: BTreeMap<&str, &str> = BTreeMap::new();
    for doc in &tree.interfaces {
        let stem = doc
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if doc.doc.id != stem {
            findings.push(Finding::at(
                &doc.path,
                CHECK,
                &doc.doc.id,
                format!("id does not match its filename stem {stem}"),
            ));
        }
        if let Some(first) = by_name.insert(doc.doc.name.as_str(), doc.doc.id.as_str()) {
            findings.push(Finding::at(
                &doc.path,
                CHECK,
                &doc.doc.id,
                format!(
                    "names the interface \"{}\", which {first} already names",
                    doc.doc.name
                ),
            ));
        }
        for reference in &doc.doc.references {
            if !srd_ids.contains(reference.as_str()) && !uc_ids.contains(reference.as_str()) {
                findings.push(Finding::at(
                    &doc.path,
                    CHECK,
                    &doc.doc.id,
                    format!("references {reference}, which is not a document in the tree"),
                ));
            }
        }
    }

    findings
}

/// Every SRD `implemented_by` and `used_by` entry names a declared interface.
///
/// The fields are optional, and no current SRD carries them; the check exists
/// so the first SRD that does cannot point at an interface nobody declared.
pub fn srd_interface_references(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "interfaces";
    let mut findings = Vec::new();

    let interface_names: BTreeSet<&str> = tree
        .interfaces
        .iter()
        .map(|d| d.doc.name.as_str())
        .collect();

    for srd in &tree.srds {
        for (field, values) in [
            ("implemented_by", &srd.doc.implemented_by),
            ("used_by", &srd.doc.used_by),
        ] {
            for name in values {
                if !interface_names.contains(name.as_str()) {
                    findings.push(Finding::at(
                        &srd.path,
                        CHECK,
                        &srd.doc.id,
                        format!(
                            "{field} names \"{name}\", which matches no interface in docs/interfaces/"
                        ),
                    ));
                }
            }
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::tests_support::{TreeBuilder, interface_yaml, srd_yaml};

    fn valid_tree() -> TreeBuilder {
        TreeBuilder::new("interfaces-valid")
            .srd("srd001-core.yaml", &srd_yaml("srd001-core", &[], &[]))
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-core", "Core", &["srd001-core"]),
            )
    }

    #[test]
    fn accepts_a_consistent_interface_layer() {
        let tree = valid_tree().build();
        assert!(interface_resolution(&tree).is_empty());
        assert!(srd_interface_references(&tree).is_empty());
    }

    #[test]
    fn an_id_filename_mismatch_is_reported() {
        let tree = TreeBuilder::new("interfaces-id")
            .interface("ifc-core.yaml", &interface_yaml("ifc-other", "Core", &[]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0]
                .message
                .contains("does not match its filename stem")
        );
    }

    #[test]
    fn a_name_two_files_declare_is_reported() {
        let tree = TreeBuilder::new("interfaces-name")
            .interface("ifc-core.yaml", &interface_yaml("ifc-core", "Core", &[]))
            .interface(
                "ifc-kernel.yaml",
                &interface_yaml("ifc-kernel", "Core", &[]),
            )
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].message.contains("\"Core\""));
        assert!(findings[0].message.contains("ifc-core"));
    }

    #[test]
    fn a_dangling_reference_is_reported() {
        let tree = TreeBuilder::new("interfaces-ref")
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-core", "Core", &["srd099-ghost"]),
            )
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("srd099-ghost"));
    }

    #[test]
    fn a_reference_to_a_markdown_srd_resolves() {
        let tree = TreeBuilder::new("interfaces-markdown-ref")
            .markdown_srd("srd001-subsystem.md")
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-core", "Core", &["srd001-subsystem"]),
            )
            .build();
        assert!(interface_resolution(&tree).is_empty());
    }

    #[test]
    fn a_dangling_srd_interface_reference_is_reported() {
        let mut srd = srd_yaml("srd001-core", &[], &[]);
        srd.push_str("implemented_by:\n  - Ghost Interface\nused_by:\n  - Core\n");
        let tree = TreeBuilder::new("interfaces-srd-ref")
            .srd("srd001-core.yaml", &srd)
            .interface("ifc-core.yaml", &interface_yaml("ifc-core", "Core", &[]))
            .build();
        let findings = srd_interface_references(&tree);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].message.contains("Ghost Interface"));
        assert!(findings[0].message.contains("implemented_by"));
    }

    #[test]
    fn every_violation_is_reported_not_just_the_first() {
        let tree = TreeBuilder::new("interfaces-multi")
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-wrong", "Kernel", &["srd099-ghost"]),
            )
            .interface(
                "ifc-kernel.yaml",
                &interface_yaml("ifc-kernel", "Kernel", &[]),
            )
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 3, "{findings:?}");
    }

    #[test]
    fn accepts_the_repository_tree() {
        let tree = crate::audit::load_repository_tree();
        assert!(interface_resolution(&tree).is_empty());
        assert!(srd_interface_references(&tree).is_empty());
    }
}
