// Copyright (C) 2026 Petar Djukic
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3 of the License.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

//! The line that `--version` prints, which names the release and the commit the
//! program was built from when the build was told them (srd023-the-run R1.8,
//! st030, st038-a-published-release R1.2).
//!
//! The build is told in the variables `CARAMEL_OXIDE_RELEASE` and
//! `CARAMEL_OXIDE_COMMIT` at compile time, which `cargo xtask release` sets
//! (ARCHITECTURE decision 17). The program runs no git when it is built, so a
//! build of a changed tree cannot claim a commit by itself. Cargo builds the
//! crate again when either variable changes, because it keeps what each
//! `option_env!` read.

/// What the build was told its release is, 0.YYYYMMDD.N. An empty value counts
/// as none.
const RELEASE: Option<&str> = option_env!("CARAMEL_OXIDE_RELEASE");

/// What the build was told its commit is. An empty value counts as none.
const COMMIT: Option<&str> = option_env!("CARAMEL_OXIDE_COMMIT");

/// What the line says of a build that was told no commit.
const NO_COMMIT: &str = "build of no named commit";

/// What the bracket begins with for a build that was told no release.
const NO_RELEASE: &str = "no release, ";

/// Returns the line `--version` prints, for the release and the commit the build
/// was told.
pub(crate) fn line() -> String {
    text(RELEASE, COMMIT)
}

/// Returns the program's name, its version, and the commit or that there is
/// none. The version is the release's, or the crate's with the bracket saying
/// that there is no release. The first words are those that `cargo xtask
/// compare` reads.
fn text(release: Option<&str>, commit: Option<&str>) -> String {
    let (version, before) = match named(release) {
        Some(release) => (release, ""),
        None => (env!("CARGO_PKG_VERSION"), NO_RELEASE),
    };
    match named(commit) {
        Some(commit) => format!("caramel-oxide version {version} ({before}commit {commit})"),
        None => format!("caramel-oxide version {version} ({before}{NO_COMMIT})"),
    }
}

/// Returns what the build was told, or none when it was told an empty value.
fn named(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRATE: &str = env!("CARGO_PKG_VERSION");

    #[test]
    fn a_build_of_a_release_names_it_and_its_commit() {
        let line = text(Some("0.20261206.0"), Some("0123abc"));
        assert_eq!(line, "caramel-oxide version 0.20261206.0 (commit 0123abc)");
    }

    #[test]
    fn a_build_of_a_release_that_was_told_no_commit_says_so() {
        for commit in [None, Some(""), Some("  ")] {
            let line = text(Some("0.20261206.0"), commit);
            let want = "caramel-oxide version 0.20261206.0 (build of no named commit)";
            assert_eq!(line, want, "{commit:?}");
        }
    }

    #[test]
    fn a_build_that_was_told_a_commit_and_no_release_names_the_crate_and_the_commit() {
        for release in [None, Some(""), Some("  ")] {
            let line = text(release, Some("0123abc"));
            let want = format!("caramel-oxide version {CRATE} (no release, commit 0123abc)");
            assert_eq!(line, want, "{release:?}");
        }
    }

    #[test]
    fn a_build_that_was_told_neither_says_so() {
        for (release, commit) in [(None, None), (Some(""), Some("")), (Some(" "), None)] {
            let line = text(release, commit);
            let want =
                format!("caramel-oxide version {CRATE} (no release, build of no named commit)");
            assert_eq!(line, want, "{release:?} {commit:?}");
        }
    }

    #[test]
    fn the_line_is_of_what_the_build_was_told() {
        assert_eq!(line(), text(RELEASE, COMMIT));
    }
}
