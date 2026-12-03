// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What a name stands for.

use std::fmt::{self, Display, Formatter};
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};

use crate::version;

/// What agent-kernel's line for `--version` begins with.
const GO_ENGINE: &str = "agent-kernel version ";

/// What is at a path that the Go engine or the canary's program is expected at.
#[derive(Debug, PartialEq, Eq)]
pub enum Held {
    Nothing,
    /// The canary's program, of any build.
    Program,
    /// The Go engine, with the line it prints for its version.
    GoEngine(String),
    /// Something else, and what.
    Other(String),
}

impl Display for Held {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("missing"),
            Self::Program => f.write_str("the canary's program"),
            Self::GoEngine(version) => f.write_str(version),
            Self::Other(what) => f.write_str(what),
        }
    }
}

/// Returns what is at `path`. Only a file that is not the canary's program is asked
/// for its version, because the program would start an engine for it.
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
    let file = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Some(Held::Nothing)),
        file => file.with_context(|| format!("looking at {}", path.display()))?,
    };
    // A link would be taken away and a file put back.
    if !file.is_file() {
        return Ok(Some(Held::Other("a link or a directory".to_owned())));
    }
    let program = ::canary::is_program(path);
    let program = program.with_context(|| format!("reading {}", path.display()))?;
    Ok(program.then_some(Held::Program))
}
