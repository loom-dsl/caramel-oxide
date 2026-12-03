// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which engines the canary has, and whether it was turned on.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::engine::Engine;

/// The two engines that were put in place. A field that this program does not
/// know is left out when it reads one, so a later one may add some.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct State {
    /// Whether the canary was turned on and not off since. What the program's name
    /// stands for can be another thing: an install of the Go engine takes the name.
    #[serde(default)]
    pub on: bool,
    /// The Go engine.
    pub agent_kernel: GoEngine,
    /// The Rust engine.
    pub caramel_oxide: CaramelOxide,
}

/// What is known of the Go engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoEngine {
    /// What it prints for `--version`.
    pub version: String,
}

/// What is known of the Rust engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaramelOxide {
    /// What it prints for `--version`.
    pub version: String,
    /// The commit of main that it was built from.
    pub commit: String,
}

impl State {
    /// Reads the state in the file at `path`.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be read or holds no state.
    pub fn read(path: &Path) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    /// Writes the state to the file at `path`. A start that reads it meanwhile has
    /// the state before or this one, and never a part.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        let mut text = serde_json::to_vec_pretty(self)?;
        text.push(b'\n');
        let new = path.with_extension("new");
        fs::write(&new, text)?;
        fs::rename(new, path)
    }

    /// The version of `engine`.
    #[must_use]
    pub fn version(&self, engine: Engine) -> &str {
        match engine {
            Engine::AgentKernel => &self.agent_kernel.version,
            Engine::CaramelOxide => &self.caramel_oxide.version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_is_read_as_it_was_written() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("canary.json");
        let state = State {
            on: true,
            agent_kernel: GoEngine {
                version: "agent-kernel version 1".to_owned(),
            },
            caramel_oxide: CaramelOxide {
                version: "caramel-oxide version 2".to_owned(),
                commit: "2d12b90".to_owned(),
            },
        };
        state.write(&path).expect("it is written");
        assert_eq!(State::read(&path).expect("it is read"), state);
        let files = fs::read_dir(dir.path()).expect("the directory").count();
        assert_eq!(files, 1, "nothing is left beside it");
        for engine in Engine::ALL {
            assert!(state.version(engine).starts_with(engine.name()));
        }
    }

    #[test]
    fn a_state_may_hold_more_than_this_program_knows() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("canary.json");
        let later = r#"{
            "agent-kernel": {"version": "1", "put_aside": "today"},
            "caramel-oxide": {"version": "2", "commit": "3"},
            "since": "today"
        }"#;
        fs::write(&path, later).expect("it is written");
        let state = State::read(&path).expect("it is read");
        assert_eq!(state.version(Engine::CaramelOxide), "2");
    }
}
