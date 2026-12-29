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

//! Where a path leads, and whether that is in the workspace
//! (srd024-the-tool-kinds R10.2, R10.3).
//!
//! A path is cleaned as a text, its links are followed one by one, and what comes
//! out is held to the workspace, whose own links are followed too. The tools then
//! use that result, which has no link in it. Another process can still change the
//! files between the look and the use. A link that it puts in the place of the
//! file itself is not followed ([`super::disk`]). One in the place of a directory
//! on the way is, and so is one in what a search is given, since `rg` opens that
//! itself. Nothing is done against those: such a process can write there anyway,
//! with the rights that the run has.

use std::collections::VecDeque;
use std::env;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use caramel_oxide::engine::file::{LinkFault, PathFault, SystemFault};

use rustix::io::Errno;

use crate::exec::place::clean;
use crate::exec::reason;

/// The most links that are followed for one path. (agent-kernel v0.20261203.0
/// read a file behind 255 links, and not behind 256.)
const MOST_LINKS: usize = 255;

const ROOT: &str = "/";

/// The directory that the tools work in.
#[derive(Debug)]
pub(super) struct Workspace {
    /// As the run has it: absolute and clean, with its links.
    named: PathBuf,
    /// With its links followed.
    real: PathBuf,
}

/// Where in the workspace a path leads.
#[derive(Debug)]
pub(super) enum Place {
    /// To this path, which has no link in it.
    There(PathBuf),
    /// To nothing yet.
    Nowhere(NewFile),
}

/// The place of a file that is not there.
#[derive(Debug)]
pub(super) struct NewFile {
    /// Its clean path, by which it is named.
    pub named: PathBuf,
    /// The directories above it that are not there, from the first one on.
    pub directories: Vec<NewDirectory>,
    /// Where its path leads with all of its links followed. It differs from the
    /// clean path's own place where that is a link to nothing.
    pub leads: PathBuf,
}

/// A directory that is not there.
#[derive(Debug)]
pub(super) struct NewDirectory {
    /// Its clean path, by which it is named.
    pub named: PathBuf,
    /// The path to make it at, where the links above it are followed.
    pub real: PathBuf,
}

/// Why the links of a path have no end.
#[derive(Debug)]
enum Lost {
    /// Nothing is there.
    Missing {
        /// The first place on the way where nothing is.
        at: PathBuf,
        /// The same with the rest of the way after it, `..` among it.
        leads: PathBuf,
    },
    Fault(LinkFault),
}

impl Workspace {
    /// Finds the workspace that is written as `written`, which is empty for the
    /// directory the command was started in.
    ///
    /// caramel-oxide departs from agent-kernel here, and nowhere else for this:
    /// a relative workspace is the directory it names. agent-kernel leaves it
    /// relative, and then refuses every file that is in `.` as outside (R10.2).
    pub fn find(written: &Path) -> Result<Self, PathFault> {
        let named = if written.is_absolute() {
            clean(written)
        } else {
            // Without the links that `PWD` may have, so that the files of `.` are
            // named by their own names.
            let here = env::current_dir().map_err(|error| {
                PathFault::NoWorkspace(refused("getcwd", written, &error).into())
            })?;
            clean(&here.join(written))
        };
        let real = follow(&named).map_err(|lost| {
            PathFault::NoWorkspace(match lost {
                Lost::Missing { at, .. } => refused("lstat", &at, &Errno::NOENT.into()).into(),
                Lost::Fault(fault) => fault,
            })
        })?;
        Ok(Self { named, real })
    }

    /// Finds where `path` leads, from the workspace when it is relative.
    ///
    /// What keeps its links from being followed is told also where that is
    /// outside, as agent-kernel does it.
    pub fn place(&self, path: &str) -> Result<Place, PathFault> {
        let named = clean(&self.named.join(path));
        let leads = match follow(&named) {
            Ok(real) if self.holds(&real) => return Ok(Place::There(real)),
            Ok(_) => return Err(PathFault::Outside),
            Err(Lost::Fault(fault)) => return Err(PathFault::Unresolved(fault)),
            Err(Lost::Missing { leads, .. }) => leads,
        };
        // The nearest directory above it that is there says whether it is inside.
        let mut above = named.ancestors().skip(1);
        let above = above.find_map(|above| Some((above, follow(above).ok()?)));
        let Some((above, real)) = above.filter(|(_, real)| self.holds(real)) else {
            return Err(PathFault::Outside);
        };
        let missing = named.ancestors().skip(1).take_while(|path| *path != above);
        let mut directories: Vec<_> = missing
            .filter_map(|directory| {
                Some(NewDirectory {
                    real: real.join(directory.strip_prefix(above).ok()?),
                    named: directory.to_owned(),
                })
            })
            .collect();
        directories.reverse();
        Ok(Place::Nowhere(NewFile {
            named,
            directories,
            leads,
        }))
    }

    /// Finds where `path` leads when something has to be there.
    pub fn existing(&self, path: &str) -> Result<PathBuf, PathFault> {
        match self.place(path)? {
            Place::There(real) => Ok(real),
            Place::Nowhere(_) => Err(PathFault::Missing),
        }
    }

    /// Whether a path without links is the workspace or in it.
    pub fn holds(&self, real: &Path) -> bool {
        real.starts_with(&self.real)
    }

    /// Returns the name of a file, which is its path from the workspace as the
    /// run has it. For a workspace that is a link, the path of what is in it
    /// begins with `..` (R10.3).
    pub fn name(&self, file: &Path) -> Vec<u8> {
        let mut name = PathBuf::new();
        for above in self.named.ancestors() {
            if let Ok(below) = file.strip_prefix(above) {
                name.extend(below);
                break;
            }
            name.push(Component::ParentDir);
        }
        if name.as_os_str().is_empty() {
            name.push(Component::CurDir);
        }
        name.as_os_str().as_bytes().to_owned()
    }
}

/// Returns the fault of a call that the system refused.
pub(super) fn refused(call: &'static str, path: &Path, error: &io::Error) -> SystemFault {
    SystemFault {
        call,
        path: path.to_string_lossy().into_owned(),
        reason: reason(error),
    }
}

/// Returns the place of an absolute path with every link in it followed.
fn follow(path: &Path) -> Result<PathBuf, Lost> {
    let mut real = PathBuf::from(ROOT);
    let mut left: VecDeque<OsString> = parts(path).collect();
    let mut links = 0;
    while let Some(part) = left.pop_front() {
        if part == Component::ParentDir.as_os_str() {
            real.pop();
            continue;
        }
        let at = real.join(part);
        let file = match at.symlink_metadata() {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let mut leads = at.clone();
                leads.extend(left);
                return Err(Lost::Missing { at, leads });
            }
            Err(error) => return Err(Lost::Fault(refused("lstat", &at, &error).into())),
        };
        if file.is_symlink() {
            links += 1;
            if links > MOST_LINKS {
                return Err(Lost::Fault(LinkFault::TooManyLinks));
            }
            let target = at.read_link();
            let target =
                target.map_err(|error| Lost::Fault(refused("readlink", &at, &error).into()))?;
            if target.is_absolute() {
                real = ROOT.into();
            }
            for part in parts(&target).rev() {
                left.push_front(part);
            }
        } else if file.is_dir() || left.is_empty() {
            real = at;
        } else {
            return Err(Lost::Fault(LinkFault::NotADirectory));
        }
    }
    Ok(real)
}

/// Returns the names in a path, `..` among them.
fn parts(path: &Path) -> impl DoubleEndedIterator<Item = OsString> {
    let parts = path.components();
    let parts = parts.filter(|part| matches!(part, Component::Normal(_) | Component::ParentDir));
    parts.map(|part| part.as_os_str().to_owned())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Workspace;

    #[test]
    fn a_file_is_named_from_the_workspace_as_the_run_has_it() {
        for (named, real, file, want) in [
            ("/w", "/w", "/w/d/a", "d/a"),
            ("/w", "/w", "/w", "."),
            ("/t/wl", "/t/work", "/t/work/a", "../work/a"),
            (
                "/var/t/w",
                "/private/var/t/w",
                "/private/var/t/w/a",
                "../../../private/var/t/w/a",
            ),
            ("/w/d", "/w", "/w", ".."),
            ("/", "/", "/a", "a"),
        ] {
            let workspace = Workspace {
                named: named.into(),
                real: real.into(),
            };
            let name = String::from_utf8(workspace.name(Path::new(file)));
            assert_eq!(name.as_deref(), Ok(want), "{file} from {named}");
        }
    }

    #[test]
    fn a_path_that_begins_with_the_workspaces_name_is_outside() {
        let workspace = Workspace {
            named: "/t/work".into(),
            real: "/t/work".into(),
        };
        let holds = |path| workspace.holds(Path::new(path));
        assert!(holds("/t/work") && holds("/t/work/a"));
        assert!(!holds("/t/work2/a") && !holds("/t") && !holds("/"));
    }
}
