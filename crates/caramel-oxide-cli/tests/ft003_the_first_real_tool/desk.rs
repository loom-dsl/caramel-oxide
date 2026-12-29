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

//! The word of these tests, laid down in a directory of its own, and a run of
//! it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// Where the words are as they stand: `word`, which runs the two scripts of its
/// request, and `parent`, which runs that word.
const WORDS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/ft003_the_first_real_tool"
);

/// A file that a script makes when it runs.
pub const MADE: &str = "made";

/// A directory with a copy of each word, whose files a test may change.
pub struct Desk {
    directory: TempDir,
}

/// One run of `caramel-oxide`: its exit status and what it wrote to each stream.
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl Desk {
    pub fn new() -> Self {
        let desk = Self {
            directory: TempDir::new().expect("a temporary directory"),
        };
        for word in ["word", "parent"] {
            fs::create_dir(desk.path(word)).expect("the word's directory");
            let files = fs::read_dir(Path::new(WORDS).join(word));
            for entry in files.expect("the word is there") {
                let file = entry.expect("it can be listed").path();
                let name = file.file_name().expect("a file has a name");
                fs::copy(&file, desk.path(word).join(name)).expect("it can be copied");
            }
        }
        desk
    }

    /// Returns the path of something in the directory, as the system knows it:
    /// the temporary directory of macOS lies behind a link.
    pub fn path(&self, below: &str) -> PathBuf {
        let directory = self.directory.path().canonicalize();
        directory.expect("the directory is there").join(below)
    }

    pub fn write(&self, below: &str, text: &str) {
        let path = self.path(below);
        fs::create_dir_all(path.parent().expect("it is in the directory")).expect("made");
        fs::write(path, text).expect("it can be written");
    }

    pub fn read(&self, below: &str) -> String {
        fs::read_to_string(self.path(below)).expect("it can be read")
    }

    /// Changes one place of a file.
    pub fn change(&self, below: &str, from: &str, to: &str) {
        let text = self.read(below);
        assert_eq!(text.matches(from).count(), 1, "{from} in {below}");
        self.write(below, &text.replace(from, to));
    }

    /// Returns `caramel-oxide` with the word's profile, and with a request that
    /// holds the scripts, started in the directory.
    pub fn command(&self, first: &str, second: &str) -> Command {
        let request = serde_json::json!({"first": first, "second": second});
        self.write("request.json", &request.to_string());
        let mut command = self.bare();
        command
            .args(["--profile", "word/profile.yaml"])
            .args(["--request", "request.json"]);
        command
    }

    /// Returns `caramel-oxide` without a flag, started in the directory.
    pub fn bare(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_caramel-oxide"));
        command.current_dir(self.path(""));
        command
    }

    /// Whether a script has run that makes [`MADE`].
    pub fn has_made(&self) -> bool {
        self.path(MADE).exists()
    }
}

/// Runs a command to its end.
pub fn run(command: &mut Command) -> Run {
    command.output().expect("caramel-oxide runs").into()
}

impl From<Output> for Run {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("standard output is UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("standard error is UTF-8"),
        }
    }
}

impl Run {
    /// Asserts that no run started, and that `reason` is on standard error.
    pub fn is_refused(&self, reason: &str) {
        assert_eq!((self.code, &*self.stdout), (Some(1), ""), "{}", self.stderr);
        assert!(self.stderr.contains(reason), "{}", self.stderr);
        assert!(self.stderr.contains("Error: "), "{}", self.stderr);
    }

    /// Asserts that the run ended so, by its last two lines (srd023 R2.2).
    pub fn ended(&self, code: i32, status: &str, state: &str) {
        assert_eq!(self.code, Some(code), "{}", self.stderr);
        assert_eq!(self.ending(), ending(status, state));
    }

    /// Returns the last two lines of standard error.
    pub fn ending(&self) -> String {
        let lines: Vec<&str> = self.stderr.split_inclusive('\n').collect();
        lines[lines.len().saturating_sub(2)..].concat()
    }
}

/// Returns the last two lines of standard error of a run that ended so.
pub fn ending(status: &str, state: &str) -> String {
    format!("terminal state: {status}\nfinal machine state: {state}\n")
}

/// Returns a path as text.
pub fn text(path: &Path) -> &str {
    path.to_str().expect("a path of these tests is UTF-8")
}
