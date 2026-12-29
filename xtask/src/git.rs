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

//! What a task asks git about a checkout.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

const GIT: &str = "git";

/// Runs git in `checkout` and returns what it printed.
///
/// # Errors
///
/// Returns an error naming the command when git cannot be spawned or exits
/// unsuccessfully, carrying what git printed to standard error.
pub fn run(checkout: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new(GIT)
        .arg("-C")
        .arg(checkout)
        .args(args)
        .output()
        .with_context(|| format!("running {GIT}: is it on PATH?"))?;
    if !output.status.success() {
        bail!(
            "{GIT} {} in {} failed: {}",
            args.join(" "),
            checkout.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

/// Runs git in `dir` for a fixture, with no hook, signing, or identity of
/// the machine's own configuration taking part.
#[cfg(test)]
pub fn fixture(dir: &Path, args: &[&str]) {
    let mut all = vec![
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "tag.gpgsign=false",
        "-c",
        "core.hooksPath=/dev/null",
    ];
    all.extend_from_slice(args);
    run(dir, &all).expect("fixture git command succeeds");
}
