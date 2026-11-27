// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The specification consistency check.
//!
//! `audit` loads the whole `docs/` tree once, hands a shared reference to every
//! registered check, and reports every finding they return together. Checks do
//! no I/O and hold no state, so each is testable against a fixture tree built
//! in memory.

pub mod finding;
pub mod index;
pub mod interfaces;
pub mod markdown;

// Some fields no check reads. They are not dead: every one is required by
// serde, so a document missing `title`, `goals`, or `out_of_scope` fails to
// load. That is the required-fields rule in design.yaml enforced by
// deserialization rather than by a check, and dropping the field to silence
// the lint would drop the rule with it.
#[allow(dead_code)]
pub mod model;

pub mod naming;
pub mod traceability;

#[cfg(test)]
pub mod tests_support;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use finding::Finding;
use model::DocsTree;

/// A check reads the loaded tree and returns every violation it finds.
///
/// Checks never stop at the first violation. A tree with five defects should
/// take one audit run to diagnose, not five.
type Check = fn(&DocsTree) -> Vec<Finding>;

/// Every check the audit runs, in the order they report.
///
/// Adding a check means adding an entry here; no dispatch site changes.
const CHECKS: &[Check] = &[
    traceability::requirement_id_format,
    traceability::acceptance_criterion_coverage,
    traceability::touchpoint_r_groups,
    traceability::use_case_test_suite,
    traceability::use_case_roadmap,
    index::index_resolution,
    index::test_case_traces,
    naming::filename_conventions,
    naming::suite_fields,
    naming::test_fn_names,
    interfaces::interface_resolution,
    interfaces::srd_interface_references,
];

/// Loads the repository's own tree, for tests that assert the checks accept it.
#[cfg(test)]
pub fn load_repository_tree() -> DocsTree {
    DocsTree::load(&docs_root()).expect("the repository tree loads")
}

/// Runs the audit against the repository's `docs/` tree.
///
/// # Errors
///
/// Returns an error when the tree cannot be loaded, or when any check reports
/// a finding. Findings print to stdout before the error returns, so a caller
/// sees what is wrong rather than only how many things are.
pub fn run() -> Result<()> {
    run_at(&docs_root())
}

/// Runs the audit against a specific docs directory.
///
/// # Errors
///
/// As [`run`].
pub fn run_at(docs: &Path) -> Result<()> {
    let tree = DocsTree::load(docs)
        .with_context(|| format!("loading the specification tree at {}", docs.display()))?;

    let findings: Vec<Finding> = CHECKS.iter().flat_map(|check| check(&tree)).collect();

    if findings.is_empty() {
        println!(
            "audit: {} SRDs, {} use cases, {} test suites, {} interfaces, {} releases, {} indexed SRDs — no findings",
            tree.srds.len(),
            tree.use_cases.len(),
            tree.suites.len(),
            tree.interfaces.len(),
            tree.roadmap.doc.releases.len(),
            tree.specifications.doc.srd_index.len()
        );
        return Ok(());
    }

    print!("{}", finding::render(&findings));
    bail!("audit found {} problems", findings.len())
}

/// Returns the repository's `docs/` directory.
///
/// The workspace root is resolved from the manifest directory at compile time
/// rather than from the working directory, so the audit reads the same tree
/// whichever subdirectory cargo was invoked from. This is a compile-time
/// constant, not a runtime environment read.
fn docs_root() -> PathBuf {
    workspace_root().join("docs")
}

/// Returns the workspace root, one level above the xtask crate.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the xtask crate always sits one level below the workspace root")
        .to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A fixture tree under `target/`, removed when the test ends.
    struct Fixture {
        docs: PathBuf,
    }

    impl Fixture {
        /// Builds the minimum tree `DocsTree::load` accepts.
        fn new(name: &str) -> Self {
            let docs = workspace_root().join("target/audit-fixtures").join(name);
            let _ = fs::remove_dir_all(&docs);
            for dir in ["software-requirements", "use-cases", "test-suites"] {
                fs::create_dir_all(docs.join("specs").join(dir)).expect("create fixture dir");
            }
            fs::create_dir_all(docs.join("interfaces")).expect("create interfaces dir");
            fs::write(
                docs.join("road-map.yaml"),
                "id: r\ntitle: t\nreleases: []\n",
            )
            .expect("write roadmap");
            fs::write(docs.join("SPECIFICATIONS.yaml"), SPEC_STUB).expect("write specifications");
            Self { docs }
        }

        fn write_srd(&self, file: &str, body: &str) {
            fs::write(
                self.docs.join("specs/software-requirements").join(file),
                body,
            )
            .expect("write srd");
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.docs);
        }
    }

    const SPEC_STUB: &str = "id: s\ntitle: t\noverview: o\nroadmap_summary: []\n\
        srd_index: []\nuse_case_index: []\ntest_suite_index: []\ncoverage_gaps: []\n";

    #[test]
    fn loads_the_repository_docs_tree() {
        let tree = DocsTree::load(&docs_root()).expect("the repository tree loads");
        assert_eq!(tree.srds.len(), 19, "software requirements documents");
        assert_eq!(tree.use_cases.len(), 14, "use cases");
        assert_eq!(tree.suites.len(), 14, "test suites");
        assert_eq!(tree.interfaces.len(), 9, "interface specifications");
        assert_eq!(tree.roadmap.doc.releases.len(), 15, "roadmap releases");
        assert_eq!(tree.markdown_srds.len(), 0, "SRDs still held as Markdown");
        assert_eq!(tree.specifications.doc.srd_index.len(), 19, "srd index");
    }

    #[test]
    fn a_foundation_document_loads_from_its_yaml_copy() {
        let fixture = Fixture::new("yaml-copy");
        let tree = DocsTree::load(&fixture.docs).expect("the YAML copies load");
        assert_eq!(tree.specifications.doc.id, "s");
        assert!(tree.roadmap.doc.releases.is_empty());
    }

    #[test]
    fn two_copies_of_a_foundation_document_are_refused() {
        let fixture = Fixture::new("two-copies");
        fs::write(fixture.docs.join("road-map.md"), "---\nid: r\n---\n").expect("write md");

        let err = DocsTree::load(&fixture.docs).expect_err("two copies must not load");
        assert!(matches!(err, model::LoadError::TwoCopies { .. }), "{err:?}");
        assert!(err.to_string().contains("road-map.md"), "names both: {err}");
    }

    #[test]
    fn a_malformed_document_names_its_file() {
        let fixture = Fixture::new("malformed");
        fixture.write_srd("srd001-broken.yaml", "id: srd001-broken\n  : : :\n");

        let err = DocsTree::load(&fixture.docs).expect_err("malformed YAML must not load");
        assert!(
            matches!(err, model::LoadError::Parse { .. }),
            "expected a parse error, got {err:?}"
        );
        assert!(
            err.to_string().contains("srd001-broken.yaml"),
            "error names the file: {err}"
        );
    }

    #[test]
    fn a_missing_specs_directory_is_an_error() {
        let fixture = Fixture::new("missing-dir");
        fs::remove_dir_all(fixture.docs.join("specs/use-cases")).expect("remove dir");

        let err = DocsTree::load(&fixture.docs).expect_err("a missing directory must not load");
        assert!(matches!(err, model::LoadError::MissingDirectory { .. }));
        assert!(err.to_string().contains("use-cases"), "names the directory");
    }

    #[test]
    fn documents_load_in_sorted_path_order() {
        let tree = DocsTree::load(&docs_root()).expect("the repository tree loads");
        let ids: Vec<&str> = tree.srds.iter().map(|d| d.doc.id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(ids, sorted, "srds load in a deterministic order");
    }

    #[test]
    fn the_repository_tree_passes_every_registered_check() {
        run_at(&docs_root()).expect("the repository tree must satisfy its own rules");
    }
}
