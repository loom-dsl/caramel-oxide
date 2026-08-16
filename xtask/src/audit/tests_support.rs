// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Fixture trees for check tests.
//!
//! Documents are written as YAML strings and deserialized in memory, so a
//! fixture needs no temp directory and a check test touches no filesystem.
//! Paths are synthetic and appear only in findings.

use std::fmt::Write as _;
use std::path::PathBuf;

use super::model::{Doc, DocsTree};

/// Assembles a [`DocsTree`] from YAML fragments.
///
/// Every collection starts empty, so a test declares only the documents its
/// check reads.
pub struct TreeBuilder {
    name: String,
    srds: Vec<Doc<super::model::Srd>>,
    use_cases: Vec<Doc<super::model::UseCase>>,
    suites: Vec<Doc<super::model::TestSuite>>,
    interfaces: Vec<Doc<super::model::InterfaceSpec>>,
    roadmap_ids: Vec<String>,
    spec_yaml: String,
    arch_yaml: String,
}

impl TreeBuilder {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            srds: Vec::new(),
            use_cases: Vec::new(),
            suites: Vec::new(),
            interfaces: Vec::new(),
            roadmap_ids: Vec::new(),
            spec_yaml: spec_yaml(&SpecIndex::default()),
            arch_yaml: arch_yaml(&[]),
        }
    }

    pub fn srd(mut self, file: &str, yaml: &str) -> Self {
        self.srds
            .push(parse(&self.name, "software-requirements", file, yaml));
        self
    }

    pub fn use_case(mut self, file: &str, yaml: &str) -> Self {
        self.use_cases
            .push(parse(&self.name, "use-cases", file, yaml));
        self
    }

    pub fn suite(mut self, file: &str, yaml: &str) -> Self {
        self.suites
            .push(parse(&self.name, "test-suites", file, yaml));
        self
    }

    /// Adds an interface specification file under `interfaces/`.
    pub fn interface(mut self, file: &str, yaml: &str) -> Self {
        let path = PathBuf::from(format!("fixtures/{}/interfaces/{file}", self.name));
        let doc = serde_yaml::from_str(yaml)
            .unwrap_or_else(|e| panic!("fixture {file} is not a valid interface: {e}\n{yaml}"));
        self.interfaces.push(Doc { path, doc });
        self
    }

    /// Declares the ARCHITECTURE interface entries. Absent, the list is empty.
    pub fn architecture(mut self, yaml: &str) -> Self {
        self.arch_yaml = yaml.to_string();
        self
    }

    /// Declares the use case ids the roadmap lists, all under one release.
    pub fn roadmap(mut self, use_case_ids: &[&str]) -> Self {
        self.roadmap_ids = use_case_ids.iter().map(|s| (*s).to_string()).collect();
        self
    }

    /// Declares the specifications index. Absent, every section is empty.
    pub fn specifications(mut self, index: &SpecIndex<'_>) -> Self {
        self.spec_yaml = spec_yaml(index);
        self
    }

    pub fn build(self) -> DocsTree {
        let root = PathBuf::from(format!("fixtures/{}", self.name));
        DocsTree {
            roadmap: parse(
                &self.name,
                "",
                "road-map.yaml",
                &roadmap_yaml(&self.roadmap_ids),
            ),
            specifications: parse(&self.name, "", "SPECIFICATIONS.yaml", &self.spec_yaml),
            architecture: parse(&self.name, "", "ARCHITECTURE.yaml", &self.arch_yaml),
            root,
            srds: self.srds,
            use_cases: self.use_cases,
            suites: self.suites,
            interfaces: self.interfaces,
        }
    }
}

/// Deserializes one fixture document, panicking with the YAML on failure.
fn parse<T: for<'de> serde::Deserialize<'de>>(
    tree: &str,
    dir: &str,
    file: &str,
    yaml: &str,
) -> Doc<T> {
    let path = if dir.is_empty() {
        PathBuf::from(format!("fixtures/{tree}/{file}"))
    } else {
        PathBuf::from(format!("fixtures/{tree}/specs/{dir}/{file}"))
    };
    let doc = serde_yaml::from_str(yaml)
        .unwrap_or_else(|e| panic!("fixture {file} is not valid YAML for its kind: {e}\n{yaml}"));
    Doc { path, doc }
}

/// Builds a requirements document with the given groups and criteria.
///
/// `groups` maps a group id to its item ids; `criteria` maps a criterion id to
/// the item ids it traces.
pub fn srd_yaml(id: &str, groups: &[(&str, &[&str])], criteria: &[(&str, &[&str])]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "id: {id}");
    out.push_str("title: Fixture\nproblem: |\n  none\ngoals:\n  - G1: none\nrequirements:\n");
    for (group, items) in groups {
        let _ = writeln!(out, "  {group}:");
        out.push_str("    title: Fixture group\n    items:\n");
        for item in *items {
            let _ = writeln!(out, "      - \"{item}\": fixture requirement");
        }
    }
    out.push_str("non_goals:\n  - none\nacceptance_criteria:\n");
    for (ac, traces) in criteria {
        let _ = writeln!(out, "  - id: {ac}");
        out.push_str("    criterion: fixture\n    traces:\n");
        for trace in *traces {
            let _ = writeln!(out, "      - \"{trace}\"");
        }
    }
    out
}

/// Builds a use case whose touchpoints are the given strings, numbered T1..Tn.
pub fn use_case_yaml(id: &str, test_suite: &str, touchpoints: &[&str]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "id: {id}");
    out.push_str(
        "title: Fixture\nsummary: |\n  none\nactor: none\ntrigger: none\n\
         flow:\n  - F1: none\ntouchpoints:\n",
    );
    for (index, text) in touchpoints.iter().enumerate() {
        let quoted = text.replace('"', "'");
        let _ = writeln!(out, "  - T{}: \"{}\"", index + 1, quoted);
    }
    out.push_str(
        "success_criteria:\n  - id: S1\n    criterion: fixture\n    traces: []\n\
         out_of_scope:\n  - none\n",
    );
    let _ = writeln!(out, "test_suite: {test_suite}");
    out
}

/// Builds a test suite that traces the given use case ids and holds no cases.
pub fn suite_yaml(id: &str, traces: &[&str]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "id: {id}");
    out.push_str("title: Fixture\nrelease: rel00.0\ntraces:\n");
    if traces.is_empty() {
        out.push_str("  []\n");
    } else {
        for trace in traces {
            let _ = writeln!(out, "  - {trace}");
        }
    }
    out
}

/// One test case in a fixture suite.
#[derive(Clone)]
pub struct Case {
    name: String,
    test_fn: String,
    traces: Vec<String>,
}

impl Case {
    pub fn new(name: &str, test_fn: &str) -> Self {
        Self {
            name: name.to_string(),
            test_fn: test_fn.to_string(),
            traces: Vec::new(),
        }
    }

    #[must_use]
    pub fn traces(mut self, traces: &[&str]) -> Self {
        self.traces = traces.iter().map(|t| (*t).to_string()).collect();
        self
    }
}

/// Builds a test suite holding the given cases.
pub fn suite_with_cases(id: &str, cases: &[Case]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "id: {id}");
    out.push_str("title: Fixture\nrelease: rel00.0\ntraces:\n  []\ntest_cases:\n");
    if cases.is_empty() {
        out.push_str("  []\n");
    }
    for case in cases {
        let _ = writeln!(out, "  - name: {}", case.name);
        let _ = writeln!(out, "    test_fn: {}", case.test_fn);
        out.push_str("    inputs:\n      operation: none\n    expected:\n      - none\n");
        out.push_str("    traces:\n");
        if case.traces.is_empty() {
            out.push_str("      []\n");
        }
        for trace in &case.traces {
            let _ = writeln!(out, "      - \"{trace}\"");
        }
    }
    out
}

/// The three index sections a specifications fixture declares.
#[derive(Default)]
pub struct SpecIndex<'a> {
    /// `(id, path)` per software requirements document.
    pub srds: &'a [(&'a str, &'a str)],
    /// `(id, path, test_suite)` per use case.
    pub use_cases: &'a [(&'a str, &'a str, &'a str)],
    /// `(id, path, test_case_count)` per test suite.
    pub suites: &'a [(&'a str, &'a str, usize)],
}

/// Builds a specifications document carrying the given index entries.
fn spec_yaml(index: &SpecIndex<'_>) -> String {
    let mut out =
        String::from("id: fixture-specs\ntitle: Fixture\noverview: none\nroadmap_summary: []\n");
    out.push_str("srd_index:\n");
    if index.srds.is_empty() {
        out.push_str("  []\n");
    }
    for (id, path) in index.srds {
        let _ = writeln!(out, "  - id: {id}");
        out.push_str("    title: Fixture\n");
        let _ = writeln!(out, "    path: {path}");
    }
    out.push_str("use_case_index:\n");
    if index.use_cases.is_empty() {
        out.push_str("  []\n");
    }
    for (id, path, suite) in index.use_cases {
        let _ = writeln!(out, "  - id: {id}");
        out.push_str("    title: Fixture\n    release: \"00.0\"\n    status: planned\n");
        let _ = writeln!(out, "    test_suite: {suite}");
        let _ = writeln!(out, "    path: {path}");
    }
    out.push_str("test_suite_index:\n");
    if index.suites.is_empty() {
        out.push_str("  []\n");
    }
    for (id, path, count) in index.suites {
        let _ = writeln!(out, "  - id: {id}");
        out.push_str("    title: Fixture\n    traces:\n      []\n");
        let _ = writeln!(out, "    test_case_count: {count}");
        let _ = writeln!(out, "    path: {path}");
    }
    out.push_str("srd_to_use_case_mapping: []\ncoverage_gaps: none\n");
    out
}

/// Builds a roadmap listing the given use case ids under one release.
///
/// Written line by line rather than as one continued literal, because a `\`
/// continuation strips the leading indentation that YAML depends on.
fn roadmap_yaml(use_case_ids: &[String]) -> String {
    let mut out = String::from(
        "id: fixture-roadmap\ntitle: Fixture\nreleases:\n  - version: \"00.0\"\n\
         ",
    );
    out.push_str("    name: Fixture\n    status: planned\n    use_cases:\n");
    if use_case_ids.is_empty() {
        out.push_str("      []\n");
    } else {
        for id in use_case_ids {
            let _ = writeln!(out, "      - id: {id}");
            out.push_str("        status: planned\n");
        }
    }
    out
}

/// Builds an interface specification with the given references.
pub fn interface_yaml(id: &str, name: &str, references: &[&str]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "id: {id}");
    let _ = writeln!(out, "name: {name}");
    out.push_str("summary: |\n  fixture\n");
    if !references.is_empty() {
        out.push_str("references:\n");
        for reference in references {
            let _ = writeln!(out, "  - {reference}");
        }
    }
    out
}

/// Builds an ARCHITECTURE document holding the given interface entries.
///
/// Each entry is a name and an optional `spec_file`, matching the two shapes
/// the check distinguishes.
pub fn arch_yaml(entries: &[(&str, Option<&str>)]) -> String {
    let mut out = String::from("interfaces:\n");
    if entries.is_empty() {
        out = String::from("interfaces: []\n");
    }
    for (name, spec_file) in entries {
        let _ = writeln!(out, "  - name: {name}");
        if let Some(path) = spec_file {
            let _ = writeln!(out, "    spec_file: {path}");
        }
        let _ = writeln!(out, "    summary: fixture");
    }
    out
}
