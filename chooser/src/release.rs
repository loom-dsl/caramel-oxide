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

//! The release that is installed, as the installer wrote it down: the line that
//! its caramel-oxide prints for `--version` (ARCHITECTURE decision 17,
//! st038-a-published-release R1.2).

use std::fs;
use std::io;
use std::path::Path;

/// Returns the release that the file at `path` names, and none where there is no
/// such file or it names none.
///
/// # Errors
///
/// Returns an error when the file is there and cannot be read.
pub fn read(path: &Path) -> io::Result<Option<String>> {
    let text = match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        read => read?,
    };
    let text = String::from_utf8_lossy(&text);
    let line = text.lines().next().unwrap_or_default().trim();
    Ok((!line.is_empty()).then(|| line.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_release_is_the_first_line_of_its_file() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("release");
        assert_eq!(read(&path).expect("no file names none"), None);
        let release = "caramel-oxide version 0.20261206.0 (commit a)";
        for (text, names_it) in [
            (format!("{release}\n"), true),
            (release.to_owned(), true),
            (format!("  {release}  \nmore\n"), true),
            (String::new(), false),
            ("\n".to_owned(), false),
        ] {
            fs::write(&path, &text).expect("write the release");
            let read = read(&path).expect("it reads");
            assert_eq!(read.as_deref(), names_it.then_some(release), "{text:?}");
        }
        fs::remove_file(&path).expect("remove it");
        fs::create_dir(&path).expect("a directory in its place");
        assert!(read(&path).is_err());
    }
}
