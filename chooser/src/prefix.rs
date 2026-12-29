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

//! Where the files of an install lie (ARCHITECTURE decision 17): the names in
//! `bin`, and the install's directory `share/caramel-oxide`.

use std::env;
use std::io;
use std::path::{Path, PathBuf};

use crate::engine::Engine;

const BIN: &str = "bin";

/// The name that a skill and a word's script start a word by.
const PROGRAM: &str = "agent-kernel";

/// The name that the program has for the commands of a person.
const CHOOSER: &str = "caramel-oxide-chooser";

/// The install's directory: the engine, the program, the release, the list, and
/// the log.
const SHARE: &str = "share/caramel-oxide";

const RELEASE: &str = "release";
const REPOSITORIES: &str = "repositories.json";
const LOG: &str = "starts.jsonl";

/// The directory that `bin` and `share` lie in, as `~/.local` is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prefix(PathBuf);

impl Prefix {
    /// The prefix at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// The prefix that the running program lies in. It does not come from `HOME`,
    /// which some callers change.
    ///
    /// # Errors
    ///
    /// Returns an error when the system does not say where the program is.
    pub fn of_this_program() -> io::Result<Self> {
        Self::of(&env::current_exe()?)
    }

    /// The prefix that `program` lies in, also when that is a link to it.
    ///
    /// # Errors
    ///
    /// Returns an error when there is no such file.
    pub fn of(program: &Path) -> io::Result<Self> {
        let program = program.canonicalize()?;
        let prefix = program.parent().and_then(Path::parent);
        prefix.map(|path| Self(path.to_owned())).ok_or_else(|| {
            let program = program.display();
            io::Error::other(format!("{program} lies in no bin directory"))
        })
    }

    /// The directory itself.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The name `agent-kernel`: this program where an engine was there before the
    /// install, and caramel-oxide itself where none was.
    #[must_use]
    pub fn program(&self) -> PathBuf {
        self.0.join(BIN).join(PROGRAM)
    }

    /// The name of this program for the commands of a person.
    #[must_use]
    pub fn chooser(&self) -> PathBuf {
        self.0.join(BIN).join(CHOOSER)
    }

    /// The install's directory.
    #[must_use]
    pub fn share(&self) -> PathBuf {
        self.0.join(SHARE)
    }

    /// The file of an engine: caramel-oxide in the install's directory, and the Go
    /// engine under its own name in `bin`.
    #[must_use]
    pub fn engine(&self, engine: Engine) -> PathBuf {
        match engine {
            Engine::CaramelOxide => self.share().join(engine.name()),
            Engine::AirApparent => self.0.join(BIN).join(engine.name()),
        }
    }

    /// The file that names the release that is installed, as its caramel-oxide
    /// prints it for `--version` ([`release`](crate::release)).
    #[must_use]
    pub fn release(&self) -> PathBuf {
        self.share().join(RELEASE)
    }

    /// The file that [`Repositories`](crate::Repositories) are kept in.
    #[must_use]
    pub fn repositories(&self) -> PathBuf {
        self.share().join(REPOSITORIES)
    }

    /// The file of the [`log`](crate::log).
    #[must_use]
    pub fn log(&self) -> PathBuf {
        self.share().join(LOG)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_file_lies_where_the_installer_puts_it() {
        let prefix = Prefix::new(PathBuf::from("/p"));
        for (path, want) in [
            (prefix.program(), "/p/bin/agent-kernel"),
            (prefix.chooser(), "/p/bin/caramel-oxide-chooser"),
            (prefix.engine(Engine::AirApparent), "/p/bin/air-apparent"),
            (
                prefix.engine(Engine::CaramelOxide),
                "/p/share/caramel-oxide/caramel-oxide",
            ),
            (prefix.release(), "/p/share/caramel-oxide/release"),
            (
                prefix.repositories(),
                "/p/share/caramel-oxide/repositories.json",
            ),
            (prefix.log(), "/p/share/caramel-oxide/starts.jsonl"),
        ] {
            assert_eq!(path, Path::new(want));
        }
    }
}
