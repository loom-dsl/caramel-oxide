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

//! The file I/O behind the core's loading exchange (srd018-the-verdict R1.1,
//! R1.4, R1.5).
//!
//! The core names what it needs, a file to read or a directory to list, by
//! its lexically resolved path, and decides what joins the set; this module
//! only reads and lists, relative to the working directory, and keeps each
//! text it read for rendering and each error for the message that names it.

use std::collections::BTreeMap;
use std::fs;
use std::io;

use caramel_oxide::model::{DocumentSet, Listed, Loading, Need, Variables};

use crate::args::Roots;

/// The path the core writes for the working directory, which it resolves
/// `.` to.
const WORKING_DIRECTORY: &str = "";

/// What the file system says the working directory is.
const CURRENT: &str = ".";

/// A declaration set read from the file system.
pub(crate) struct Loaded {
    /// The set the core gathered.
    pub(crate) set: DocumentSet,
    /// Each file's text, by the path the core read it as.
    pub(crate) texts: BTreeMap<String, String>,
    /// Each path that could not be read or listed, with why.
    pub(crate) failures: BTreeMap<String, Failure>,
}

/// Why a path could not be read or listed.
pub(crate) struct Failure {
    /// What was attempted.
    pub(crate) operation: Operation,
    /// The error the file system gave.
    pub(crate) error: io::Error,
}

/// The two things the exchange asks of the file system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    /// Reading a file's text.
    Read,
    /// Listing a directory's entries.
    List,
}

/// The command's own environment, which it hands the core as data so that
/// `${}` references expand alike in a check and a run; a variable whose name
/// or value is no UTF-8 is left out (srd023-the-run R11.7).
fn environment() -> Variables {
    std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}

/// Loads the set `paths` name, whose library and package paths resolve against
/// `roots`, answering every need the core raises until none is outstanding.
pub(crate) fn load(paths: &[String], roots: &Roots) -> Loaded {
    let mut loading = Loading::new();
    loading.environment(environment());
    if let Some(working) = std::env::current_dir()
        .ok()
        .and_then(|working| working.to_str().map(str::to_owned))
    {
        loading.working_directory(&working);
    }
    for library in &roots.libraries {
        loading.library(&library.name, &library.path);
    }
    if let Some(core_root) = &roots.core_root {
        loading.core_root(core_root);
    }
    for path in paths {
        if fs::metadata(path).is_ok_and(|metadata| metadata.is_dir()) {
            loading.name_directory(path);
        } else {
            loading.name_file(path);
        }
    }
    let mut loaded = Loaded {
        set: DocumentSet::default(),
        texts: BTreeMap::new(),
        failures: BTreeMap::new(),
    };
    while let Some(need) = loading.next_need() {
        answer(&mut loading, need, &mut loaded);
    }
    loaded.set = loading.finish();
    loaded
}

/// Answers one need from the file system, keeping the text read or the
/// error met.
fn answer(loading: &mut Loading, need: Need, loaded: &mut Loaded) {
    match need {
        Need::Read(path) => match fs::read_to_string(on_disk(&path)) {
            Ok(text) => {
                loading.read(&path, Some(&text));
                loaded.texts.insert(path, text);
            }
            Err(error) => {
                loading.read(&path, None);
                let operation = Operation::Read;
                loaded.failures.insert(path, Failure { operation, error });
            }
        },
        Need::List(path) => match listing(&path) {
            Ok(entries) => loading.list(&path, Some(&entries)),
            Err(error) => {
                loading.list(&path, None);
                let operation = Operation::List;
                loaded.failures.insert(path, Failure { operation, error });
            }
        },
    }
}

/// Returns the path the file system knows a core path by.
fn on_disk(path: &str) -> &str {
    if path == WORKING_DIRECTORY {
        CURRENT
    } else {
        path
    }
}

/// Lists `directory` for the core, in byte order of the names, so the set
/// is gathered in the same order on every host.
///
/// Reading: R1.1 counts regular files beneath a named directory. A link to a
/// file counts as the file. A link to a directory is passed over, so a link
/// back up the tree cannot make the listing endless, and so is anything that
/// is neither a file nor a directory, and a name that is not UTF-8, which no
/// resolved path can write.
fn listing(directory: &str) -> io::Result<Vec<Listed>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(on_disk(directory))? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let kind = entry.file_type()?;
        let directory = if kind.is_symlink() {
            match fs::metadata(entry.path()) {
                Ok(target) if target.is_file() => false,
                _ => continue,
            }
        } else if kind.is_dir() || kind.is_file() {
            kind.is_dir()
        } else {
            continue;
        };
        entries.push(Listed { name, directory });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}
