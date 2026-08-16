// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Checks over the interface layer: `docs/interfaces/`, the interface
//! declarations in `ARCHITECTURE.yaml`, and the interface references SRDs may
//! carry.

use std::collections::BTreeSet;

use super::finding::Finding;
use super::model::DocsTree;

/// Every interface declaration and specification file agree in both directions.
///
/// `interface.yaml` I1 and I2 make the rules: each ARCHITECTURE interface
/// entry carries a `spec_file` that resolves to a file in `docs/interfaces/`,
/// the file's `id` matches its filename, its `name` matches the entry that
/// points at it, and its `references` name documents that exist. An interface
/// file no entry points at is an orphan, reported too — an unreferenced port
/// is a contract nobody declared.
pub fn interface_resolution(tree: &DocsTree) -> Vec<Finding> {
    const CHECK: &str = "interfaces";
    let mut findings = Vec::new();
    let arch = &tree.architecture;

    let srd_ids: BTreeSet<&str> = tree.srds.iter().map(|d| d.doc.id.as_str()).collect();
    let uc_ids: BTreeSet<&str> = tree.use_cases.iter().map(|d| d.doc.id.as_str()).collect();

    // Interface files keyed by the path ARCHITECTURE would use to reach them,
    // relative to docs/.
    let by_rel_path: Vec<(String, &super::model::Doc<super::model::InterfaceSpec>)> = tree
        .interfaces
        .iter()
        .map(|doc| {
            let rel = doc
                .path
                .strip_prefix(&tree.root)
                .unwrap_or(&doc.path)
                .to_string_lossy()
                .replace('\\', "/");
            (rel, doc)
        })
        .collect();

    let mut referenced: BTreeSet<&str> = BTreeSet::new();

    for entry in &arch.doc.interfaces {
        let Some(spec_file) = &entry.spec_file else {
            findings.push(Finding::at(
                &arch.path,
                CHECK,
                &entry.name,
                "declares no spec_file, which interface.yaml I2 requires",
            ));
            continue;
        };
        let Some((rel, doc)) = by_rel_path.iter().find(|(rel, _)| rel == spec_file) else {
            findings.push(Finding::at(
                &arch.path,
                CHECK,
                &entry.name,
                format!("spec_file {spec_file} does not resolve to a file in docs/interfaces/"),
            ));
            continue;
        };
        referenced.insert(rel.as_str());
        if doc.doc.name != entry.name {
            findings.push(Finding::at(
                &doc.path,
                CHECK,
                &doc.doc.id,
                format!(
                    "names the interface \"{}\", but the ARCHITECTURE entry pointing at it is \"{}\"",
                    doc.doc.name, entry.name
                ),
            ));
        }
    }

    for (rel, doc) in &by_rel_path {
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
        if !referenced.contains(rel.as_str()) {
            findings.push(Finding::at(
                &doc.path,
                CHECK,
                &doc.doc.id,
                "no ARCHITECTURE interface entry points at this file",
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
        .architecture
        .doc
        .interfaces
        .iter()
        .map(|e| e.name.as_str())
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
                            "{field} names \"{name}\", which matches no interface in ARCHITECTURE.yaml"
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
    use crate::audit::tests_support::{TreeBuilder, arch_yaml, interface_yaml, srd_yaml};

    fn valid_tree() -> TreeBuilder {
        TreeBuilder::new("interfaces-valid")
            .srd("srd001-core.yaml", &srd_yaml("srd001-core", &[], &[]))
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-core", "Core", &["srd001-core"]),
            )
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-core.yaml"))]))
    }

    #[test]
    fn accepts_a_consistent_interface_layer() {
        let tree = valid_tree().build();
        assert!(interface_resolution(&tree).is_empty());
        assert!(srd_interface_references(&tree).is_empty());
    }

    #[test]
    fn a_dangling_spec_file_is_reported() {
        let tree = TreeBuilder::new("interfaces-dangling")
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-missing.yaml"))]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("does not resolve"));
    }

    #[test]
    fn a_missing_spec_file_field_is_reported() {
        let tree = TreeBuilder::new("interfaces-no-field")
            .architecture(&arch_yaml(&[("Core", None)]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("declares no spec_file"));
    }

    #[test]
    fn an_id_filename_mismatch_is_reported() {
        let tree = TreeBuilder::new("interfaces-id")
            .interface("ifc-core.yaml", &interface_yaml("ifc-other", "Core", &[]))
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-core.yaml"))]))
            .build();
        let findings = interface_resolution(&tree);
        assert!(
            findings
                .iter()
                .any(|f| f.message.contains("does not match its filename stem")),
            "{findings:?}"
        );
    }

    #[test]
    fn a_name_differing_from_architecture_is_reported() {
        let tree = TreeBuilder::new("interfaces-name")
            .interface("ifc-core.yaml", &interface_yaml("ifc-core", "Kernel", &[]))
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-core.yaml"))]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("\"Kernel\""));
        assert!(findings[0].message.contains("\"Core\""));
    }

    #[test]
    fn a_dangling_reference_is_reported() {
        let tree = TreeBuilder::new("interfaces-ref")
            .interface(
                "ifc-core.yaml",
                &interface_yaml("ifc-core", "Core", &["srd099-ghost"]),
            )
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-core.yaml"))]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("srd099-ghost"));
    }

    #[test]
    fn an_orphaned_interface_file_is_reported() {
        let tree = TreeBuilder::new("interfaces-orphan")
            .interface("ifc-extra.yaml", &interface_yaml("ifc-extra", "Extra", &[]))
            .architecture(&arch_yaml(&[]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 1);
        assert!(
            findings[0]
                .message
                .contains("no ARCHITECTURE interface entry")
        );
    }

    #[test]
    fn a_dangling_srd_interface_reference_is_reported() {
        let mut srd = srd_yaml("srd001-core", &[], &[]);
        srd.push_str("implemented_by:\n  - Ghost Interface\nused_by:\n  - Core\n");
        let tree = TreeBuilder::new("interfaces-srd-ref")
            .srd("srd001-core.yaml", &srd)
            .architecture(&arch_yaml(&[("Core", Some("interfaces/ifc-core.yaml"))]))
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
            .architecture(&arch_yaml(&[
                ("Core", Some("interfaces/ifc-core.yaml")),
                ("Absent", Some("interfaces/ifc-absent.yaml")),
            ]))
            .build();
        let findings = interface_resolution(&tree);
        assert_eq!(findings.len(), 4, "{findings:?}");
    }

    #[test]
    fn accepts_the_repository_tree() {
        let tree = crate::audit::load_repository_tree();
        assert!(interface_resolution(&tree).is_empty());
        assert!(srd_interface_references(&tree).is_empty());
    }
}
