// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The line that `--version` prints, which names the commit the program was
//! built from when the build was told one (srd023-the-run R1.8, st030).
//!
//! The build is told in the variable `CARAMEL_OXIDE_COMMIT` at compile time. The
//! program runs no git when it is built, so a build of a changed tree cannot
//! claim a commit by itself.

/// What the build was told its commit is. An empty value counts as none.
const COMMIT: Option<&str> = option_env!("CARAMEL_OXIDE_COMMIT");

/// What the line says of a build that was told no commit.
const NO_COMMIT: &str = "build of no named commit";

/// Returns the line `--version` prints, for the commit the build was told.
pub(crate) fn line() -> String {
    text(COMMIT)
}

/// Returns the program's name, its version, and the commit or that there is
/// none. The first words are those that `cargo xtask compare` reads.
fn text(commit: Option<&str>) -> String {
    let version = env!("CARGO_PKG_VERSION");
    match commit.map(str::trim).filter(|commit| !commit.is_empty()) {
        Some(commit) => format!("caramel-oxide version {version} (commit {commit})"),
        None => format!("caramel-oxide version {version} ({NO_COMMIT})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_that_was_told_a_commit_names_it() {
        let line = text(Some("0123abc"));
        assert_eq!(
            line,
            format!(
                "caramel-oxide version {} (commit 0123abc)",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn a_build_that_was_told_none_or_an_empty_one_says_so() {
        for told in [None, Some(""), Some("  ")] {
            let line = text(told);
            assert!(line.ends_with("(build of no named commit)"), "{line}");
            assert!(line.starts_with("caramel-oxide version "), "{line}");
        }
    }
}
