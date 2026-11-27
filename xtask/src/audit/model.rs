// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Typed model of the specification tree under `docs/`.
//!
//! Shapes are typed where the documents fix them and left as
//! [`serde_yaml::Value`] where they genuinely vary, so the model never invents
//! a schema the documents do not have. Ordered collections use [`IndexMap`] so
//! findings render in declaration order rather than hash order.

use std::fs;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::Deserialize;

/// A document paired with the path it was read from.
///
/// Findings name files, so every document carries its own path rather than
/// relying on the caller to remember which one it came from.
#[derive(Debug, Clone)]
pub struct Doc<T> {
    pub path: PathBuf,
    pub doc: T,
}

/// A single-entry mapping such as `- R1.1: text` or `- F1: text`.
///
/// The specification documents use this shape for goals, flow steps,
/// touchpoints, and requirement items.
pub type Labeled<T> = IndexMap<String, T>;

/// Returns the one label and value of a single-entry mapping.
///
/// Returns `None` when the mapping does not hold exactly one entry, which is
/// itself a document defect a check reports.
pub fn sole_entry<T>(map: &Labeled<T>) -> Option<(&str, &T)> {
    if map.len() == 1 {
        map.iter().next().map(|(k, v)| (k.as_str(), v))
    } else {
        None
    }
}

/// A software requirements document.
#[derive(Debug, Clone, Deserialize)]
pub struct Srd {
    pub id: String,
    pub title: String,
    pub goals: Vec<Labeled<String>>,
    pub requirements: IndexMap<String, RequirementGroup>,
    pub non_goals: Vec<String>,
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    /// Interfaces this SRD provides an implementation for. Optional per
    /// `interface.yaml`; every entry must name a declared interface.
    #[serde(default)]
    pub implemented_by: Vec<String>,
    /// Interfaces this SRD consumes. Optional, same resolution rule.
    #[serde(default)]
    pub used_by: Vec<String>,
}

/// One `R<n>` group of requirement items.
#[derive(Debug, Clone, Deserialize)]
pub struct RequirementGroup {
    pub title: String,
    pub items: Vec<Labeled<RequirementText>>,
}

/// The value of a requirement item.
///
/// `design.yaml` permits a bare string or a weighted mapping carrying `text`
/// and `weight`. Both parse, so a legal document never fails to load even
/// though every current requirement uses the bare form.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum RequirementText {
    Text(String),
    Weighted { text: String, weight: Option<u32> },
}

impl RequirementText {
    /// Returns the requirement prose, whichever form declared it.
    pub fn text(&self) -> &str {
        match self {
            Self::Text(t) | Self::Weighted { text: t, .. } => t,
        }
    }
}

/// An acceptance criterion and the requirement items it validates.
#[derive(Debug, Clone, Deserialize)]
pub struct AcceptanceCriterion {
    pub id: String,
    pub criterion: String,
    pub traces: Vec<String>,
}

/// A use case: one end-to-end path through the system.
#[derive(Debug, Clone, Deserialize)]
pub struct UseCase {
    pub id: String,
    pub title: String,
    pub flow: Vec<Labeled<String>>,
    pub touchpoints: Vec<Labeled<String>>,
    pub success_criteria: Vec<SuccessCriterion>,
    pub out_of_scope: Vec<String>,
    pub test_suite: String,
}

/// A checkable outcome and the acceptance criteria it exercises.
#[derive(Debug, Clone, Deserialize)]
pub struct SuccessCriterion {
    pub id: String,
    pub criterion: String,
    pub traces: Vec<String>,
}

/// A test suite, in one of the two forms its filename names.
///
/// A release suite, `test-rel-[release-id]`, names its release and lists the
/// use cases it covers. A suite named for what it tests, `test-[name]`,
/// traces SRD requirements and may leave both out. `naming::suite_fields`
/// holds each form to its fields.
#[derive(Debug, Clone, Deserialize)]
pub struct TestSuite {
    pub id: String,
    pub title: String,
    /// Required of a release suite; optional for a named suite.
    #[serde(default)]
    pub release: Option<String>,
    /// Use case ids for a release suite, which must carry the field; SRD
    /// requirement ids for a named suite, which may leave it out.
    #[serde(default)]
    pub traces: Option<Vec<String>>,
    /// Absent from a suite that declares no cases.
    #[serde(default)]
    pub test_cases: Vec<TestCase>,
}

/// One test case: inputs, expected outputs, and what it traces to.
#[derive(Debug, Clone, Deserialize)]
pub struct TestCase {
    pub name: String,
    pub test_fn: String,
    /// Shapes vary per case, so this stays untyped by design.
    pub inputs: serde_yaml::Value,
    pub expected: serde_yaml::Value,
    pub traces: Vec<String>,
}

/// The roadmap: releases and the use case each delivers.
#[derive(Debug, Clone, Deserialize)]
pub struct Roadmap {
    pub id: String,
    pub releases: Vec<Release>,
}

/// One release and its use cases.
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub version: String,
    pub name: String,
    pub status: String,
    /// Absent from a release that schedules SRDs before its use case exists.
    #[serde(default)]
    pub use_cases: Vec<RoadmapUseCase>,
}

/// A use case entry within a release.
#[derive(Debug, Clone, Deserialize)]
pub struct RoadmapUseCase {
    pub id: String,
    pub status: String,
}

/// The traceability index across every artifact.
#[derive(Debug, Clone, Deserialize)]
pub struct Specifications {
    pub id: String,
    pub srd_index: Vec<IndexEntry>,
    pub use_case_index: Vec<UseCaseIndexEntry>,
    pub test_suite_index: Vec<TestSuiteIndexEntry>,
}

/// An `srd_index` entry.
#[derive(Debug, Clone, Deserialize)]
pub struct IndexEntry {
    pub id: String,
    pub title: String,
    pub path: String,
}

/// A `use_case_index` entry.
#[derive(Debug, Clone, Deserialize)]
pub struct UseCaseIndexEntry {
    pub id: String,
    pub title: String,
    pub release: String,
    pub status: String,
    pub test_suite: String,
    pub path: String,
}

/// A `test_suite_index` entry.
#[derive(Debug, Clone, Deserialize)]
pub struct TestSuiteIndexEntry {
    pub id: String,
    pub title: String,
    pub traces: Vec<String>,
    pub test_case_count: usize,
    pub path: String,
}

/// An interface specification file under `docs/interfaces/`.
#[derive(Debug, Clone, Deserialize)]
pub struct InterfaceSpec {
    pub id: String,
    pub name: String,
    pub summary: String,
    /// SRD and use case ids the interface traces to. Optional per the
    /// interface-specification format; every entry must resolve.
    #[serde(default)]
    pub references: Vec<String>,
}

/// Everything under `docs/` that a check reads, loaded once.
#[derive(Debug)]
pub struct DocsTree {
    pub root: PathBuf,
    pub srds: Vec<Doc<Srd>>,
    pub use_cases: Vec<Doc<UseCase>>,
    pub suites: Vec<Doc<TestSuite>>,
    pub interfaces: Vec<Doc<InterfaceSpec>>,
    /// The ids of the SRDs still held as Markdown, which the index lists but
    /// no check here reads; the program's corpus gate checks them.
    pub markdown_srds: Vec<Doc<String>>,
    pub roadmap: Doc<Roadmap>,
    pub specifications: Doc<Specifications>,
}

/// Returned when the specification tree cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("reading {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("parsing {path}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("expected a directory at {path}")]
    MissingDirectory { path: PathBuf },

    #[error("{yaml} and {markdown} are two copies of one document; keep one")]
    TwoCopies { yaml: PathBuf, markdown: PathBuf },
}

impl DocsTree {
    /// Loads every specification document under `root`.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError::MissingDirectory`] when an expected specs
    /// directory is absent, [`LoadError::Io`] when a file cannot be read, and
    /// [`LoadError::Parse`] when a file is not valid YAML for its document
    /// kind. Every variant names the offending path.
    pub fn load(root: &Path) -> Result<Self, LoadError> {
        let specs = root.join("specs");
        Ok(Self {
            root: root.to_path_buf(),
            srds: load_dir(&specs.join("software-requirements"))?,
            use_cases: load_dir(&specs.join("use-cases"))?,
            suites: load_dir(&specs.join("test-suites"))?,
            interfaces: load_dir(&root.join("interfaces"))?,
            markdown_srds: markdown_ids(&specs.join("software-requirements"))?,
            roadmap: load_foundation(root, "road-map")?,
            specifications: load_foundation(root, "SPECIFICATIONS")?,
        })
    }
}

/// Reads a foundation document from the one copy the repository holds.
///
/// The road map and the specifications index are Markdown until the switch
/// to YAML converts them, and YAML after (caramel-oxide#62). Either copy
/// loads into the same model; a repository holding both is refused, because
/// two copies of one document drift.
fn load_foundation<T: for<'de> Deserialize<'de>>(
    root: &Path,
    stem: &str,
) -> Result<Doc<T>, LoadError> {
    let yaml = root.join(format!("{stem}.yaml"));
    let markdown = root.join(format!("{stem}.md"));
    match (yaml.exists(), markdown.exists()) {
        (true, true) => Err(LoadError::TwoCopies { yaml, markdown }),
        (false, true) => load_markdown(&markdown),
        _ => load_file(&yaml),
    }
}

/// Reads and deserializes one Markdown foundation document.
fn load_markdown<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Doc<T>, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let parse = |source| LoadError::Parse {
        path: path.to_path_buf(),
        source,
    };
    let doc =
        serde_yaml::from_value(super::markdown::read(&text).map_err(parse)?).map_err(parse)?;
    Ok(Doc {
        path: path.to_path_buf(),
        doc,
    })
}

/// Lists the Markdown documents in a directory by the id each file names.
///
/// The format names a document's file for its id, so the stem is the id.
fn markdown_ids(dir: &Path) -> Result<Vec<Doc<String>>, LoadError> {
    let entries = fs::read_dir(dir).map_err(|_| LoadError::MissingDirectory {
        path: dir.to_path_buf(),
    })?;
    let mut docs = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|source| LoadError::Io {
                path: dir.to_path_buf(),
                source,
            })?
            .path();
        if path.extension().is_some_and(|e| e == "md")
            && let Some(stem) = path.file_stem()
            && stem != "README"
        {
            let doc = stem.to_string_lossy().into_owned();
            docs.push(Doc { path, doc });
        }
    }
    docs.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(docs)
}

/// Reads and deserializes every `.yaml` file in a directory, sorted by path.
fn load_dir<T: for<'de> Deserialize<'de>>(dir: &Path) -> Result<Vec<Doc<T>>, LoadError> {
    let mut paths = Vec::new();
    let entries = fs::read_dir(dir).map_err(|_| LoadError::MissingDirectory {
        path: dir.to_path_buf(),
    })?;
    for entry in entries {
        let path = entry
            .map_err(|source| LoadError::Io {
                path: dir.to_path_buf(),
                source,
            })?
            .path();
        if path.extension().is_some_and(|e| e == "yaml") {
            paths.push(path);
        }
    }
    paths.sort();
    paths.iter().map(|p| load_file(p)).collect()
}

/// Reads and deserializes one YAML document.
fn load_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Doc<T>, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let doc = serde_yaml::from_str(&text).map_err(|source| LoadError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Doc {
        path: path.to_path_buf(),
        doc,
    })
}
