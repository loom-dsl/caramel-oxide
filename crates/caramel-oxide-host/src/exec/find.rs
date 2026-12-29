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

//! Finds a program on the `PATH`, as agent-kernel does
//! (srd024-the-tool-kinds R1.1, R1.9).

use std::env;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use caramel_oxide::engine::exec::StartError;
use rustix::fs::{Access, AtFlags, CWD, accessat};
use rustix::io::Errno;

use super::place::clean;

/// How much of a file says whether it is a text.
const HEAD: u64 = 128;

/// Returns the path of `program`. A name with a slash is one already, and it is
/// relative to the directory the program is to run in.
pub(super) fn on_path(program: &OsStr, path: Option<&OsStr>) -> Result<PathBuf, StartError> {
    if program.as_bytes().contains(&b'/') {
        return Ok(program.into());
    }
    let path = path.filter(|path| !path.is_empty());
    let found = path
        .into_iter()
        .flat_map(env::split_paths)
        .map(|entry| clean(&entry.join(program)))
        .find(|file| is_executable(file));
    match found {
        Some(file) if file.is_absolute() => Ok(file),
        Some(_) => Err(StartError::Relative {
            program: program.to_string_lossy().into_owned(),
        }),
        None => Err(StartError::NotFound {
            program: program.to_string_lossy().into_owned(),
        }),
    }
}

/// Checks what the standard library would hide. The system starts no text whose
/// first line names no interpreter, and the C library then runs `sh` on it.
/// agent-kernel does not.
pub(super) fn is_startable(file: &Path) -> io::Result<()> {
    let mut head = Vec::new();
    // A program that may be run and not read is no script.
    let read = is_executable(file)
        && File::open(file).is_ok_and(|file| file.take(HEAD).read_to_end(&mut head).is_ok());
    if read && !head.starts_with(b"#!") && !head.contains(&0) {
        return Err(Errno::NOEXEC.into());
    }
    Ok(())
}

fn is_executable(file: &Path) -> bool {
    file.metadata().is_ok_and(|file| file.is_file())
        && accessat(CWD, file, Access::EXEC_OK, AtFlags::EACCESS).is_ok()
}
