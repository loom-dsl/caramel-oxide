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

//! The words of a release.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::record::AGENTS;

/// The file of a word that names everything else in it.
const PROFILE: &str = "profile.yaml";

/// Reads the words of a home, in order: the name of each directory under agents/
/// with a profile.
///
/// # Errors
///
/// Returns an error when the directory cannot be listed.
pub fn of(home: &Path) -> Result<Vec<String>> {
    let agents = home.join(AGENTS);
    let mut words = Vec::new();
    for entry in fs::read_dir(&agents).with_context(|| format!("listing {}", agents.display()))? {
        let entry = entry?;
        if entry.path().join(PROFILE).is_file() {
            words.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    words.sort();
    Ok(words)
}
