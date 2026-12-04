// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Where the files of the canary lie.

use std::env;
use std::io;
use std::path::{Path, PathBuf};

use crate::engine::Engine;

/// The name that a skill and a word's script know the engine by.
const PROGRAM: &str = "agent-kernel";

/// The name that an application knows the Go engine by.
const AIR_APPARENT: &str = "air-apparent";

const BIN: &str = "bin";

/// The directory of everything but the two names.
const SHARE: &str = "share/caramel-oxide-canary";

const STATE: &str = "canary.json";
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

    /// The program, or the engine that has its name while the canary is off.
    #[must_use]
    pub fn program(&self) -> PathBuf {
        self.0.join(BIN).join(PROGRAM)
    }

    /// The name of the Go engine itself, while the canary is on.
    #[must_use]
    pub fn air_apparent(&self) -> PathBuf {
        self.0.join(BIN).join(AIR_APPARENT)
    }

    /// The directory of the engines, the state, the list, and the log.
    #[must_use]
    pub fn share(&self) -> PathBuf {
        self.0.join(SHARE)
    }

    /// The file of an engine.
    #[must_use]
    pub fn engine(&self, engine: Engine) -> PathBuf {
        self.share().join(engine.name())
    }

    /// The file that [`State`](crate::State) is kept in.
    #[must_use]
    pub fn state(&self) -> PathBuf {
        self.share().join(STATE)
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
