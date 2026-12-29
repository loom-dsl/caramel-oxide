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

//! Where a process runs, and what it is told of it.

use std::env;
use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

/// Returns the directory of a tool that declares `dir` (srd024-the-tool-kinds
/// R1.5). The workspace and an absolute directory stay as they are written,
/// and a relative one is joined to the workspace.
pub(super) fn directory(workspace: &Path, dir: Option<&str>) -> PathBuf {
    match dir.map(Path::new) {
        None => workspace.to_owned(),
        Some(dir) if dir.is_absolute() => dir.to_owned(),
        Some(dir) => clean(&workspace.join(dir)),
    }
}

/// Returns the value of the variable `PWD` for a process in `directory`
/// (srd023-the-run R1.9). `pwd` is the command's own, which names the directory
/// it was started in by the links that lead there.
pub(crate) fn absolute(directory: &Path, pwd: Option<&OsStr>) -> Option<PathBuf> {
    if directory.is_absolute() {
        return Some(clean(directory));
    }
    let named = pwd.map(Path::new).filter(|pwd| pwd.is_absolute());
    let started = match named.filter(|pwd| are_one(pwd, Path::new("."))) {
        Some(pwd) => pwd.to_owned(),
        None => env::current_dir().ok()?,
    };
    Some(clean(&started.join(directory)))
}

/// Returns a path without `.`, `..`, and empty parts, by its text alone.
pub(crate) fn clean(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match (part, clean.components().next_back()) {
            (Component::CurDir, _) | (Component::ParentDir, Some(Component::RootDir)) => {}
            (Component::ParentDir, Some(Component::Normal(_))) => {
                clean.pop();
            }
            (part, _) => clean.push(part),
        }
    }
    if clean.as_os_str().is_empty() {
        clean.push(Component::CurDir);
    }
    clean
}

/// Whether two paths lead to one file.
fn are_one(one: &Path, other: &Path) -> bool {
    let file = |path: &Path| path.metadata().ok().map(|file| (file.dev(), file.ino()));
    file(one).is_some_and(|one| file(other) == Some(one))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{clean, directory};

    #[test]
    fn a_relative_directory_is_joined_and_any_other_stays_as_it_is_written() {
        for (workspace, dir, want) in [
            ("/w/./x/", None, "/w/./x/"),
            (".", None, "."),
            ("", None, ""),
            ("/w", Some("/a/../b/"), "/a/../b/"),
            ("/w", Some("sub"), "/w/sub"),
            ("/w/x", Some("../y/"), "/w/y"),
            ("/w", Some("."), "/w"),
            (".", Some("sub"), "sub"),
            ("", Some("sub"), "sub"),
            ("./", Some("./"), "."),
            ("", Some("."), "."),
        ] {
            let got = directory(Path::new(workspace), dir);
            // Paths compare by their parts, and a report holds the text.
            assert_eq!(got.to_str(), Some(want), "{workspace:?} and {dir:?}");
        }
    }

    #[test]
    fn a_clean_path_has_no_part_that_leads_nowhere() {
        for (path, want) in [
            ("/a//b/./c/", "/a/b/c"),
            ("/../a", "/a"),
            ("/a/../..", "/"),
            ("../a/../../b", "../../b"),
            ("a/..", "."),
            ("", "."),
        ] {
            assert_eq!(clean(Path::new(path)).to_str(), Some(want), "{path:?}");
        }
    }
}
