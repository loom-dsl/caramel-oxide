// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The file that a run's record goes to (srd023-the-run R7.3).

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use caramel_oxide::engine::Entry;

/// A record on its way to a file, one JSON object on a line for each entry.
pub(crate) struct RecordFile {
    path: PathBuf,
    /// None once it could not be written.
    file: Option<File>,
}

impl RecordFile {
    /// Creates the file at `path`, empty.
    ///
    /// # Errors
    ///
    /// Returns why it cannot be written.
    pub(crate) fn create(path: PathBuf) -> Result<Self> {
        let file =
            File::create(&path).with_context(|| format!("cannot write {}", path.display()))?;
        let file = Some(file);
        Ok(Self { path, file })
    }

    /// Adds `entries`, each at once, so that the file holds it when this returns.
    ///
    /// A run that has begun goes on when its record cannot: what its steps did
    /// stands, and the rest of them belongs to it. `report` gets the reason, once.
    pub(crate) fn write(&mut self, entries: &[Entry], report: impl FnOnce(&str)) {
        let Some(file) = &mut self.file else {
            return;
        };
        let written = entries
            .iter()
            .try_for_each(|entry| file.write_all(format!("{entry}\n").as_bytes()));
        if let Err(error) = written {
            let path = self.path.display();
            report(&format!(
                "cannot write {path}, so the record ends here: {error}"
            ));
            self.file = None;
        }
    }
}
