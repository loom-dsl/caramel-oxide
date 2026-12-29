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

//! What is at the paths of a corpus, and the bytes of a file there
//! (srd024-the-tool-kinds R12). All of this blocks its thread.
//!
//! The corpus is held as a workspace is ([`super::place`]): its links are
//! followed, and so are those of each path, and a path that leads out of it
//! is outside. The core has held each path to it as a text already.

use std::fs::{self, Metadata, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

use caramel_oxide::engine::file::{LinkFault, PathFault};
use caramel_oxide::engine::resource::{Found, ResourceEnd, ResourceRequest};

use super::disk::open;
use super::place::{Place, Workspace, refused};

/// Does what `request` asks in `workspace`, the run's directory, which a
/// relative root is taken from.
pub(super) fn look(workspace: &Path, request: ResourceRequest) -> ResourceEnd {
    let root = match &request {
        ResourceRequest::List { root, .. } | ResourceRequest::Read { root, .. } => root,
    };
    let corpus = match Workspace::find(&workspace.join(root)) {
        Ok(corpus) => corpus,
        Err(PathFault::NoWorkspace(fault) | PathFault::Unresolved(fault)) => {
            return ResourceEnd::NoRoot(fault);
        }
        // Finding a workspace gives no other fault.
        Err(PathFault::Outside | PathFault::Missing) => {
            return ResourceEnd::NoRoot(LinkFault::NotADirectory);
        }
    };
    match request {
        ResourceRequest::List { paths, .. } => {
            let found = paths.iter().map(|path| match at(&corpus, path) {
                Ok((_, file)) => Found::File(file.len()),
                Err(found) => found,
            });
            ResourceEnd::Listed(found.collect())
        }
        ResourceRequest::Read { path, most, .. } => ResourceEnd::Read(read(&corpus, &path, most)),
    }
}

/// Reads the file at `path`, unless it has more than `most` bytes.
fn read(corpus: &Workspace, path: &str, most: Option<u64>) -> Found {
    let (real, file) = match at(corpus, path) {
        Ok(file) => file,
        Err(found) => return found,
    };
    if most.is_some_and(|most| file.len() > most) {
        return Found::File(file.len());
    }
    let mut content = Vec::new();
    let file = open(&real, OpenOptions::new().read(true));
    match file.and_then(|mut file| file.read_to_end(&mut content)) {
        Ok(_) => Found::Read(content),
        Err(error) => Found::Unresolved(refused("read", &real, &error).into()),
    }
}

/// Finds the file at `path` with its links followed, or what is there instead.
fn at(corpus: &Workspace, path: &str) -> Result<(PathBuf, Metadata), Found> {
    let real = match corpus.place(path) {
        Ok(Place::There(real)) => real,
        Ok(Place::Nowhere(_)) | Err(PathFault::Missing) => return Err(Found::Missing),
        Err(PathFault::Outside) => return Err(Found::Outside),
        Err(PathFault::NoWorkspace(fault) | PathFault::Unresolved(fault)) => {
            return Err(Found::Unresolved(fault));
        }
    };
    let file = fs::metadata(&real);
    let file = file.map_err(|error| Found::Unresolved(refused("stat", &real, &error).into()))?;
    if file.is_dir() {
        return Err(Found::Directory);
    }
    Ok((real, file))
}
