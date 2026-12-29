// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A file that starts read while a command writes it.

use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

/// Writes `value` to the file at `path`, which is replaced whole: whoever reads it
/// meanwhile has the text before or this one, and never a part.
pub(crate) fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let mut text = serde_json::to_vec_pretty(value)?;
    text.push(b'\n');
    let new = path.with_extension("new");
    fs::write(&new, text)?;
    fs::rename(new, path)
}
