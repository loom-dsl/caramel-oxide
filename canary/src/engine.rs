// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The two engines, and the variables that name one.

use std::ffi::OsStr;
use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};

/// The variable in which a person names the engine for one start.
pub const NAMED: &str = "AGENT_KERNEL_ENGINE";

/// The variable in which the program hands a word's engine to what the word
/// starts. It is another one than [`NAMED`], so the log can tell the two apart.
pub const INHERITED: &str = "CARAMEL_OXIDE_CANARY_ENGINE";

/// An engine that runs a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    /// The Go engine.
    AgentKernel,
    /// The Rust engine.
    CaramelOxide,
}

impl Engine {
    /// Both engines.
    pub const ALL: [Self; 2] = [Self::AgentKernel, Self::CaramelOxide];

    /// Returns the engine of that name.
    #[must_use]
    pub fn named(name: &OsStr) -> Option<Self> {
        Self::ALL.into_iter().find(|engine| name == engine.name())
    }

    /// The engine's name, which its file has and a person writes.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::AgentKernel => "agent-kernel",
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
    }
}
