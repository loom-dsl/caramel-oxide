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

//! The loading exchange a test drives, as a host does: the test names its entries
//! on a [`Loading`], and [`gather`] answers each need from [`Files`], on disk or in
//! memory.

use std::fs;
use std::path::{Path, PathBuf};

use caramel_oxide::model::{DocumentSet, Listed, Loading, Need};

/// Where the files of a test's exchange come from.
pub trait Files {
    /// Returns the text of the file at `path`, or `None` when there is none.
    fn read(&self, path: &str) -> Option<String>;

    /// Returns the entries of the directory at `path` in the order of their names,
    /// or `None` when there is none.
    fn list(&self, path: &str) -> Option<Vec<Listed>>;
}

/// The files of a directory on disk, each path relative to it.
pub struct Disk {
    root: PathBuf,
    /// Whether a path that is absolute or climbs above `root` has no file.
    confined: bool,
}

impl Disk {
    /// The files that each path names relative to `root`, and an absolute path
    /// names itself.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            confined: false,
        }
    }

    /// The files beneath `root` and nothing else: a path that is absolute or
    /// climbs above it names none.
    pub fn beneath(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            confined: true,
        }
    }

    fn path(&self, path: &str) -> Option<PathBuf> {
        let outside = path.starts_with('/') || path.split('/').any(|step| step == "..");
        (!(self.confined && outside)).then(|| self.root.join(path))
    }
}

impl Files for Disk {
    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.path(path)?).ok()
    }

    fn list(&self, path: &str) -> Option<Vec<Listed>> {
        listing(&self.path(path)?)
    }
}

/// Texts in memory, each a path and its text, with no directory. A path given
/// twice has its first text.
impl<P: AsRef<str>, T: AsRef<str>> Files for [(P, T)] {
    fn read(&self, path: &str) -> Option<String> {
        let (_, text) = self.iter().find(|(name, _)| name.as_ref() == path)?;
        Some(text.as_ref().to_owned())
    }

    fn list(&self, _: &str) -> Option<Vec<Listed>> {
        None
    }
}

impl<P: AsRef<str>, T: AsRef<str>, const N: usize> Files for [(P, T); N] {
    fn read(&self, path: &str) -> Option<String> {
        self.as_slice().read(path)
    }

    fn list(&self, path: &str) -> Option<Vec<Listed>> {
        self.as_slice().list(path)
    }
}

/// The order in which the needs outstanding at once are answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// As they were asked.
    Asked,
    /// The last asked first.
    Reversed,
}

/// Answers every need of `loading` from `files`, in the order they are asked, and
/// returns the set.
pub fn gather(loading: Loading, files: &(impl Files + ?Sized)) -> DocumentSet {
    gather_in(Order::Asked, loading, files)
}

/// As [`gather`], answering in each round the needs outstanding then, in `order`.
pub fn gather_in(order: Order, mut loading: Loading, files: &(impl Files + ?Sized)) -> DocumentSet {
    loop {
        let mut needs: Vec<Need> = std::iter::from_fn(|| loading.next_need()).collect();
        if needs.is_empty() {
            return loading.finish();
        }
        if order == Order::Reversed {
            needs.reverse();
        }
        for need in needs {
            match need {
                Need::Read(path) => {
                    let text = files.read(&path);
                    loading.read(&path, text.as_deref());
                }
                Need::List(path) => {
                    let entries = files.list(&path);
                    loading.list(&path, entries.as_deref());
                }
            }
        }
    }
}

/// Lists the directory at `path` on disk, in the order of the names.
pub fn listing(path: &Path) -> Option<Vec<Listed>> {
    let mut entries: Vec<Listed> = fs::read_dir(path)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| Listed {
            name: entry.file_name().to_string_lossy().into_owned(),
            directory: entry.path().is_dir(),
        })
        .collect();
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Some(entries)
}
