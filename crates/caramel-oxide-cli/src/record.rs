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

//! The file that a run's record goes to (srd023-the-run R7.3).

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use caramel_oxide::engine::{Entry, json};

/// A record on its way to a file, one JSON object on a line for each entry.
pub(crate) struct RecordFile {
    path: PathBuf,
    /// None once it could not be written.
    file: Option<File>,
}

impl RecordFile {
    /// Creates the file at `path`, with the one line that names the program
    /// that runs, whose `--version` prints `engine` (srd023-the-run R7.3,
    /// st038-a-published-release R1.2). It is no entry of the engine's record.
    ///
    /// # Errors
    ///
    /// Returns why it cannot be written.
    pub(crate) fn create(path: PathBuf, engine: &str) -> Result<Self> {
        let cannot = || format!("cannot write {}", path.display());
        let mut file = File::create(&path).with_context(cannot)?;
        file.write_all(first_line(engine).as_bytes())
            .with_context(cannot)?;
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

/// Returns the line that a record file begins with, with the field `type` first
/// as in each entry (srd023-the-run R7.3).
fn first_line(engine: &str) -> String {
    let version = json::quoted(engine);
    format!("{{\"type\":\"engine\",\"version\":{version}}}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;

    #[test]
    fn the_file_begins_with_the_program_that_runs() {
        let directory = tempfile::tempdir().expect("a temporary directory");
        let path = directory.path().join("record");
        let version = r#"caramel-oxide version 0.20261206.0 (commit "0123abc")"#;
        RecordFile::create(path.clone(), version).expect("it can be written");
        let want = r#"{"type":"engine","version":"caramel-oxide version 0.20261206.0 (commit \"0123abc\")"}"#;
        let written = fs::read_to_string(&path).expect("it can be read");
        assert_eq!(written, format!("{want}\n"));
        let read: serde_json::Value = serde_json::from_str(want).expect("it is JSON");
        assert_eq!(read["version"], version);
    }
}
