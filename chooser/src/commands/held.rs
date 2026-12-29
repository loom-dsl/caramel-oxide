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

//! What a name in `bin` stands for.

use std::fmt::{self, Display, Formatter};
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};
use caramel_oxide_chooser::is_program;

use super::version;

/// What the Go engine's line for `--version` begins with.
const GO_ENGINE: &str = "agent-kernel version ";

/// What caramel-oxide's line for `--version` begins with.
const CARAMEL_OXIDE: &str = "caramel-oxide version ";

/// What is at a path that an engine or the choosing program is expected at.
#[derive(Debug, PartialEq, Eq)]
pub enum Held {
    Nothing,
    /// A choosing program, of any build, or the canary's program before it.
    Program,
    /// The Go engine, with the line it prints for its version.
    GoEngine(String),
    /// caramel-oxide itself, with the line it prints for its version.
    CaramelOxide(String),
    /// Something else, and what.
    Other(String),
}

impl Display for Held {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("missing"),
            Self::Program => f.write_str("a choosing program"),
            Self::GoEngine(version) | Self::CaramelOxide(version) => f.write_str(version),
            Self::Other(what) => f.write_str(what),
        }
    }
}

/// Returns what is at `path`, through a link as a start goes. Only a file that is
/// not a choosing program is asked for its version, because the program would start
/// an engine for it.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn by(path: &Path) -> Result<Held> {
    if let Some(held) = unasked(path)? {
        return Ok(held);
    }
    Ok(match version::of(path) {
        Ok(line) if line.starts_with(GO_ENGINE) => Held::GoEngine(line),
        Ok(line) if line.starts_with(CARAMEL_OXIDE) => Held::CaramelOxide(line),
        Ok(line) => Held::Other(format!(
            "another program, which says `{line}` for --version"
        )),
        Err(error) => Held::Other(format!("a file that does not start ({error:#})")),
    })
}

/// Returns what is at `path`, or none for a file that has to be asked.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn unasked(path: &Path) -> Result<Option<Held>> {
    let file = match fs::metadata(path) {
        // Also for a link that leads nowhere.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Some(Held::Nothing)),
        file => file.with_context(|| format!("looking at {}", path.display()))?,
    };
    if !file.is_file() {
        return Ok(Some(Held::Other("a directory".to_owned())));
    }
    let program = is_program(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(program.then_some(Held::Program))
}
