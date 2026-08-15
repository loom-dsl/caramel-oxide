// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What a check reports and how a run renders it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// One violation a check found, located precisely enough to act on.
///
/// The fields are typed rather than folded into a formatted message, so a
/// caller can group or filter without parsing prose.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The file the violation lives in.
    pub path: PathBuf,
    /// The check that produced it, for grouping and for the reader to look up.
    pub check: &'static str,
    /// Where inside the file: a document id, a requirement id, a case name.
    pub location: Option<String>,
    /// What is wrong, in one sentence.
    pub message: String,
}

impl Finding {
    /// Builds a finding located at a named point inside a file.
    pub fn at(
        path: &Path,
        check: &'static str,
        location: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            check,
            location: Some(location.into()),
            message: message.into(),
        }
    }

    /// Builds a finding about a file as a whole.
    pub fn in_file(path: &Path, check: &'static str, message: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            check,
            location: None,
            message: message.into(),
        }
    }
}

/// Renders findings grouped by file, in a deterministic order.
///
/// Sorting is total over every field, so the same set of findings renders
/// byte-identically on every run regardless of the order checks produced them
/// or of any hash ordering inside a check.
pub fn render(findings: &[Finding]) -> String {
    let mut sorted: Vec<&Finding> = findings.iter().collect();
    sorted.sort();

    let mut out = String::new();
    let mut current: Option<&Path> = None;
    for finding in sorted {
        if current != Some(finding.path.as_path()) {
            let _ = writeln!(out, "{}", finding.path.display());
            current = Some(finding.path.as_path());
        }
        let _ = match &finding.location {
            Some(loc) => writeln!(out, "  [{}] {}: {}", finding.check, loc, finding.message),
            None => writeln!(out, "  [{}] {}", finding.check, finding.message),
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Finding> {
        vec![
            Finding::at(
                Path::new("b.yaml"),
                "traces",
                "AC2",
                "traces a missing item",
            ),
            Finding::in_file(Path::new("a.yaml"), "naming", "id does not match filename"),
            Finding::at(
                Path::new("a.yaml"),
                "ids",
                "R2a",
                "letter suffix is not valid",
            ),
            Finding::at(
                Path::new("a.yaml"),
                "ids",
                "R1a",
                "letter suffix is not valid",
            ),
        ]
    }

    #[test]
    fn renders_grouped_by_file_in_path_order() {
        let out = render(&sample());
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "a.yaml");
        assert_eq!(lines[4], "b.yaml");
        // Within a file, findings sort by check then location.
        assert!(lines[1].contains("[ids] R1a"));
        assert!(lines[2].contains("[ids] R2a"));
        assert!(lines[3].contains("[naming]"));
    }

    #[test]
    fn a_file_header_appears_once_per_file() {
        let out = render(&sample());
        assert_eq!(out.lines().filter(|l| *l == "a.yaml").count(), 1);
    }

    #[test]
    fn rendering_is_stable_across_runs() {
        let first = render(&sample());
        for _ in 0..100 {
            assert_eq!(
                render(&sample()),
                first,
                "render must not vary between runs"
            );
        }
    }

    #[test]
    fn input_order_does_not_change_output() {
        let mut reversed = sample();
        reversed.reverse();
        assert_eq!(render(&reversed), render(&sample()));
    }

    #[test]
    fn a_finding_without_a_location_omits_the_brackets() {
        let out = render(&[Finding::in_file(Path::new("a.yaml"), "naming", "wrong")]);
        assert_eq!(out, "a.yaml\n  [naming] wrong\n");
    }
}
