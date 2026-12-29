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

//! The work on one file: it is read, written in place, or made
//! (srd024-the-tool-kinds R10.4 to R10.6). All of this blocks its thread.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use caramel_oxide::engine::file::{Edit, FileEnd, Part, PathFault};
use rustix::fs::OFlags;
use tokio_util::sync::CancellationToken;

use crate::exec::place::clean;

use super::place::{Place, Workspace, refused};

/// What a new directory and a new file may be used for, less the umask.
const NEW_DIRECTORY: u32 = 0o755;
const NEW_FILE: u32 = 0o644;

/// What became of the work. An end that cuts it short is the error, for `?`.
pub(super) type Done = Result<FileEnd, FileEnd>;

/// The files of a run.
#[derive(Debug)]
pub(super) struct Disk {
    /// The workspace, as it is written.
    workspace: PathBuf,
    /// Cancelled when nothing waits for the work any more.
    given_up: CancellationToken,
}

impl Disk {
    pub fn new(workspace: PathBuf, given_up: CancellationToken) -> Self {
        Self {
            workspace,
            given_up,
        }
    }

    /// Finds what is at `path`, as a program is given it.
    pub fn find(&self, path: &str) -> Result<PathBuf, PathFault> {
        Workspace::find(&self.workspace)?.existing(path)
    }

    /// Reads the file or the directory at `path`.
    pub fn read(&self, path: &str) -> Done {
        let workspace = self.workspace()?;
        let real = workspace.existing(path).map_err(FileEnd::Rejected)?;
        if real.is_dir() {
            let names = names(&real).unwrap_or_default();
            return Ok(FileEnd::Directory { names });
        }
        Ok(FileEnd::Read {
            file: workspace.name(&real),
            content: content(&real)?,
        })
    }

    /// Writes `content` over the file at `path`, or makes it.
    pub fn write(&self, path: &str, content: &[u8]) -> Done {
        let workspace = self.workspace()?;
        let file = match workspace.place(path).map_err(FileEnd::Rejected)? {
            Place::There(real) => {
                let file = workspace.name(&real);
                if real.is_dir() {
                    return Ok(FileEnd::OverDirectory { file });
                }
                // agent-kernel keeps the old file for an undo. No word runs one, so
                // all that is left of it is that a file which cannot be read is
                // not written.
                open(&real, OpenOptions::new().read(true))
                    .map_err(|error| failed(Part::Read, "open", &real, &error))?;
                self.put(&real, &real, content)?;
                file
            }
            Place::Nowhere(new) => {
                // caramel-oxide departs from agent-kernel here, and nowhere else
                // for this: a link to nothing is followed before the file is made,
                // and where it leads has to be in the workspace. agent-kernel
                // makes the file there, wherever that is (R10.2).
                if !workspace.holds(&clean(&new.leads)) {
                    return Err(FileEnd::Rejected(PathFault::Outside));
                }
                self.is_awaited()?;
                for directory in &new.directories {
                    let made = DirBuilder::new()
                        .mode(NEW_DIRECTORY)
                        .create(&directory.real);
                    made.map_err(|error| {
                        failed(Part::MakeDirectory, "mkdir", &directory.named, &error)
                    })?;
                }
                // The place may still have a `..` behind a name that is not there.
                // It is left in, and the system then finds nothing to go up from.
                self.put(&new.leads, &new.named, content)?;
                workspace.name(&new.named)
            }
        };
        Ok(FileEnd::Written { file })
    }

    /// Changes the file at `path`.
    pub fn edit(&self, path: &str, edit: &Edit) -> Done {
        let workspace = self.workspace()?;
        let real = workspace.existing(path).map_err(FileEnd::Rejected)?;
        let content = content(&real)?;
        let file = workspace.name(&real);
        match edit.apply(&content) {
            Ok(changed) => {
                self.put(&real, &real, &changed)?;
                Ok(FileEnd::Written { file })
            }
            Err(occurrences) => Ok(FileEnd::Kept {
                file,
                occurrences,
                content,
            }),
        }
    }

    fn workspace(&self) -> Result<Workspace, FileEnd> {
        Workspace::find(&self.workspace).map_err(FileEnd::Rejected)
    }

    /// Writes the file at `real`, which a fault calls `named`. A file that is
    /// there keeps its mode, its owner, and its other links, because it stays the
    /// same file. So it is not whole while it is written.
    fn put(&self, real: &Path, named: &Path, content: &[u8]) -> Result<(), FileEnd> {
        self.is_awaited()?;
        let mut options = OpenOptions::new();
        options
            .write(true)
            .create(true)
            .truncate(true)
            .mode(NEW_FILE);
        let file = open(real, &mut options);
        let mut file = file.map_err(|error| failed(Part::Write, "open", named, &error))?;
        let written = file.write_all(content);
        written.map_err(|error| failed(Part::Write, "write", named, &error))
    }

    /// Ends work that nothing waits for before it changes the disk.
    fn is_awaited(&self) -> Result<(), FileEnd> {
        if self.given_up.is_cancelled() {
            return Err(FileEnd::TimedOut);
        }
        Ok(())
    }
}

/// Opens a path whose links were followed. One that has become a link since is
/// refused.
pub(super) fn open(real: &Path, options: &mut OpenOptions) -> io::Result<File> {
    let not_a_link = OFlags::NOFOLLOW.bits().cast_signed();
    options.custom_flags(not_a_link).open(real)
}

fn content(real: &Path) -> Result<Vec<u8>, FileEnd> {
    let mut content = Vec::new();
    let file = open(real, OpenOptions::new().read(true));
    let mut file = file.map_err(|error| failed(Part::Read, "open", real, &error))?;
    file.read_to_end(&mut content)
        .map_err(|error| failed(Part::Read, "read", real, &error))?;
    Ok(content)
}

/// Returns the names of what is in a directory.
fn names(directory: &Path) -> io::Result<Vec<Vec<u8>>> {
    let entries = fs::read_dir(directory)?;
    entries
        .map(|entry| Ok(entry?.file_name().into_vec()))
        .collect()
}

fn failed(part: Part, call: &'static str, path: &Path, error: &io::Error) -> FileEnd {
    FileEnd::Failed {
        part,
        fault: refused(call, path, error),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use tempfile::TempDir;
    use tokio_util::sync::CancellationToken;

    use super::{Disk, content};

    #[test]
    fn a_link_that_has_taken_the_place_of_a_file_is_not_followed() {
        let directory = TempDir::new().expect("a directory");
        let (file, link) = (directory.path().join("f"), directory.path().join("l"));
        fs::write(&file, "old").expect("a file");
        symlink("f", &link).expect("a link");
        let disk = Disk::new(directory.path().into(), CancellationToken::new());
        content(&link).expect_err("no file is read");
        disk.put(&link, &link, b"new")
            .expect_err("no file is written");
        assert_eq!(fs::read_to_string(&file).expect("a file"), "old");
        disk.put(&file, &file, b"new").expect("a file is written");
        assert_eq!(content(&file), Ok(b"new".into()));
    }
}
