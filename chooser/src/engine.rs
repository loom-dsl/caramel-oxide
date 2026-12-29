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

//! The two engines, and the variables that name one.

use std::ffi::OsStr;
use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};

/// The variable in which a person names the engine for one start.
pub const NAMED: &str = "AGENT_KERNEL_ENGINE";

/// The variable in which the program hands a word's engine to what the word
/// starts. It is another one than [`NAMED`], so the log can tell the two apart.
pub const INHERITED: &str = "CARAMEL_OXIDE_CHOOSER_ENGINE";

/// The variable in which the canary's program handed a word's engine on. It is
/// read after [`INHERITED`], for a word that the canary started before an install
/// put this program in its place (ARCHITECTURE decision 17), and never set.
pub const INHERITED_BEFORE: &str = "CARAMEL_OXIDE_CANARY_ENGINE";

/// The name that the Go engine had before it had its own, and that a person and
/// the canary's log still write for it (ARCHITECTURE decision 16).
const GO_ENGINE_BEFORE: &str = "agent-kernel";

/// An engine that runs a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Engine {
    /// The Go engine, `air-apparent`. A line of the canary's log names it
    /// `agent-kernel`.
    #[serde(rename = "air-apparent", alias = "agent-kernel")]
    AirApparent,
    /// The Rust engine.
    #[serde(rename = "caramel-oxide")]
    CaramelOxide,
}

impl Engine {
    /// Both engines.
    pub const ALL: [Self; 2] = [Self::AirApparent, Self::CaramelOxide];

    /// Returns the engine of that name. `agent-kernel` is the Go engine's name
    /// from before, which a person may still write.
    #[must_use]
    pub fn named(name: &OsStr) -> Option<Self> {
        if name == GO_ENGINE_BEFORE {
            return Some(Self::AirApparent);
        }
        Self::ALL.into_iter().find(|engine| name == engine.name())
    }

    /// The engine's name, which its file has and a person writes.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::AirApparent => "air-apparent",
            Self::CaramelOxide => "caramel-oxide",
        }
    }
}

impl Display for Engine {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_is_written_by_its_name() {
        for engine in Engine::ALL {
            assert_eq!(Engine::named(engine.name().as_ref()), Some(engine));
            let written = serde_json::to_string(&engine).expect("a name");
            assert_eq!(written, format!("\"{engine}\""));
        }
        assert_eq!(Engine::named("Agent-Kernel".as_ref()), None);
        assert_eq!(Engine::named("".as_ref()), None);
    }

    #[test]
    fn the_go_engine_is_known_by_its_name_from_before() {
        assert_eq!(
            Engine::named("agent-kernel".as_ref()),
            Some(Engine::AirApparent)
        );
        let read: Engine = serde_json::from_str("\"agent-kernel\"").expect("the canary's");
        assert_eq!(read, Engine::AirApparent);
    }
}
