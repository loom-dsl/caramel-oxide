// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What an engine says for `--version`.

use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

/// Returns the first line that `program` prints for `--version`. It is empty when
/// the program prints nothing.
///
/// # Errors
///
/// Returns an error when the program does not start.
pub fn of(program: &Path) -> Result<String> {
    let output = Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("running {} --version", program.display()))?;
    let printed = String::from_utf8_lossy(&output.stdout);
    Ok(printed.lines().next().unwrap_or_default().to_owned())
}
