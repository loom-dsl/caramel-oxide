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

//! The forms a path takes in a document, and the lexical rules that resolve
//! one (srd018-the-verdict R1.3).
//!
//! R-PROF-007 and R-TOOL-005 give a path relative to its file, an absolute
//! path, and a path under a library root. A path into a package,
//! `<package>:<path>`, is none of them: R-APP-019 alone speaks of a package,
//! and no statement says how a profile names one. The form is read as
//! agent-kernel reads it when it runs (caramel-oxide#194), a kebab name, a
//! colon, and a relative path that does not climb out of the package.

use super::parameter::is_open;
use super::read::is_kebab;

/// The directory library roots stand under, `/opt/<root>/...` (R-PROF-008).
const LIBRARY_PREFIX: &str = "/opt/";

/// What separates a package's name from the path in it.
const PACKAGE_SEPARATOR: char = ':';

/// A path as a document writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Written {
    /// Relative to the file that holds it, or absolute.
    Plain(String),
    /// Below a library root, `/opt/<root>/<below>`.
    Library {
        /// The root's name.
        root: String,
        /// The path below the root.
        below: String,
    },
    /// Below a package's directory, `<package>:<below>`.
    Package {
        /// The package's name.
        package: String,
        /// The path below its directory.
        below: String,
    },
}

impl Written {
    /// Reads a path a document writes.
    pub(super) fn read(text: &str) -> Self {
        if let Some((root, below)) = text
            .strip_prefix(LIBRARY_PREFIX)
            .and_then(|rest| rest.split_once('/'))
            && !root.is_empty()
            && !below.is_empty()
        {
            let (root, below) = (root.to_owned(), below.to_owned());
            return Self::Library { root, below };
        }
        if let Some((package, below)) = text.split_once(PACKAGE_SEPARATOR)
            && is_kebab(package)
            && stays_below(below)
        {
            let (package, below) = (package.to_owned(), below.to_owned());
            return Self::Package { package, below };
        }
        Self::Plain(text.to_owned())
    }

    /// Reports whether a parameter writes part of the path, so that only the
    /// place the document is used decides where it leads.
    pub(super) fn is_open(&self) -> bool {
        let (Self::Plain(path)
        | Self::Library { below: path, .. }
        | Self::Package { below: path, .. }) = self;
        is_open(path)
    }
}

/// Reports whether `path` is relative and ends below where it starts.
fn stays_below(path: &str) -> bool {
    let path_is_relative = !path.is_empty() && !path.starts_with('/');
    path_is_relative && !normalize(path).starts_with("..")
}

/// Returns the directory of `path`, empty for a path with none.
pub(crate) fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// Joins `path` to `directory` and normalizes the result; an absolute
/// `path` stands as written.
pub(crate) fn join(directory: &str, path: &str) -> String {
    if path.starts_with('/') || directory.is_empty() {
        return normalize(path);
    }
    normalize(&format!("{directory}/{path}"))
}

/// Normalizes a path lexically: `/` between steps, no `.` step, and each
/// `..` taking the step before it; a `..` with no step before it is kept.
pub(crate) fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut steps: Vec<&str> = Vec::new();
    for step in path.split('/') {
        match step {
            "" | "." => {}
            ".." if steps.last().is_some_and(|last| *last != "..") => {
                steps.pop();
            }
            ".." if absolute => {}
            _ => steps.push(step),
        }
    }
    let joined = steps.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_resolve_lexically() {
        let cases = [
            ("fixtures/a/b.yaml", "../../units/c.yaml", "units/c.yaml"),
            ("fixtures/a/b.yaml", "./c.yaml", "fixtures/a/c.yaml"),
            ("b.yaml", "../c.yaml", "../c.yaml"),
            ("fixtures/a/b.yaml", "/etc/c.yaml", "/etc/c.yaml"),
            ("fixtures/a/b.yaml", "x//y/../z.yaml", "fixtures/a/x/z.yaml"),
        ];
        for (from, written, want) in cases {
            assert_eq!(
                join(parent(from), written),
                want,
                "case: {written} from {from}"
            );
        }
        assert_eq!(normalize("/../a"), "/a", "nothing climbs above the root");
    }

    #[test]
    fn a_written_path_is_of_one_form() {
        let library = Written::Library {
            root: "lib".into(),
            below: "a/b.yaml".into(),
        };
        assert_eq!(Written::read("/opt/lib/a/b.yaml"), library);
        let package = Written::Package {
            package: "some-tools".into(),
            below: "builtin/done.yaml".into(),
        };
        assert_eq!(Written::read("some-tools:builtin/done.yaml"), package);
        for plain in [
            "a.yaml",
            "/opt/lib",
            "/opt//a.yaml",
            "some-tools:/a.yaml",
            "some-tools:../a.yaml",
            "some-tools:",
            "Some:a.yaml",
        ] {
            assert_eq!(
                Written::read(plain),
                Written::Plain(plain.into()),
                "case: {plain}"
            );
        }
    }
}
