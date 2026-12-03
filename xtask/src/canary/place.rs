// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! How a file comes into place.

use std::fs::{self, File, FileTimes};
use std::io;
use std::path::Path;

use anyhow::{Context, Result};

/// Puts a copy of the program `from` at `to`, with its mode and the time it was
/// written. Whoever starts `to` meanwhile gets the file before or this one, and what
/// runs keeps the file it has.
///
/// It is no second link to the file: an install that writes into the file would
/// change both, and macOS now and then kills a program that starts while another
/// process links to its file (xtask/src/compare/wrapper.rs).
///
/// # Errors
///
/// Returns an error when `to` is as it was.
pub fn place(from: &Path, to: &Path) -> Result<()> {
    let new = to.with_extension("new");
    let placed = copy(from, &new).and_then(|()| fs::rename(&new, to));
    if placed.is_err() {
        // It may not be there.
        let _ = fs::remove_file(&new);
    }
    placed.with_context(|| format!("putting {} at {}", from.display(), to.display()))
}

fn copy(from: &Path, new: &Path) -> io::Result<()> {
    // The copy has the mode of the file.
    fs::copy(from, new)?;
    let written = fs::metadata(from)?.modified()?;
    let file = File::open(new)?;
    file.set_times(FileTimes::new().set_modified(written))?;
    file.sync_all()
}
