// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which engine a start gets, and what chose it
//! (st030-tpm-starts-the-rust-engine R1.1, R1.2, R1.5).

use std::env;
use std::ffi::OsString;
use std::path::Path;

use anyhow::{Result, bail};
use canary::log::Chooser;
use canary::{Engine, INHERITED, NAMED, engine_for};

/// Returns the engine that a person names, or else the one of the word that
/// started this one, or else the one of the repository at `directory`.
///
/// Both names come from the environment, because nothing else reaches what a word
/// starts in whatever directory.
///
/// # Errors
///
/// Returns an error when a variable holds another name. An empty one is none.
pub fn engine(directory: &Path) -> Result<(Engine, Chooser)> {
    choose(|name| env::var_os(name), || engine_for(directory))
}

fn choose(
    variable: impl Fn(&str) -> Option<OsString>,
    of_the_repository: impl FnOnce() -> Engine,
) -> Result<(Engine, Chooser)> {
    for (name, chooser) in [(NAMED, Chooser::Person), (INHERITED, Chooser::Word)] {
        if let Some(value) = variable(name).filter(|value| !value.is_empty()) {
            let Some(engine) = Engine::named(&value) else {
                let [one, other] = Engine::ALL;
                let value = value.display();
                bail!("{name} is `{value}`, and an engine is {one} or {other}");
            };
            return Ok((engine, chooser));
        }
    }
    Ok((of_the_repository(), Chooser::Repository))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chooses in a repository of the Go engine.
    fn chosen(named: Option<&str>, inherited: Option<&str>) -> Result<(Engine, Chooser)> {
        let variable = |name: &str| {
            let value = if name == NAMED { named } else { inherited };
            value.map(OsString::from)
        };
        choose(variable, || Engine::AgentKernel)
    }

    #[test]
    fn a_person_counts_before_the_word_and_the_word_before_the_repository() {
        use Chooser::{Person, Repository, Word};
        use Engine::{AgentKernel, CaramelOxide};

        let (go, rust) = (Some("agent-kernel"), Some("caramel-oxide"));
        for (named, inherited, want) in [
            (None, None, (AgentKernel, Repository)),
            (Some(""), Some(""), (AgentKernel, Repository)),
            (None, rust, (CaramelOxide, Word)),
            (Some(""), rust, (CaramelOxide, Word)),
            (rust, None, (CaramelOxide, Person)),
            (go, rust, (AgentKernel, Person)),
            (rust, go, (CaramelOxide, Person)),
        ] {
            let got = chosen(named, inherited).expect("a name");
            assert_eq!(got, want, "{named:?}, {inherited:?}");
        }
    }

    #[test]
    fn another_name_is_refused() {
        for (named, inherited, want) in [
            (Some("caramel"), None, NAMED),
            (None, Some("1"), INHERITED),
            (Some("go"), Some("caramel-oxide"), NAMED),
        ] {
            let error = chosen(named, inherited).expect_err("no engine");
            let error = error.to_string();
            assert!(error.starts_with(want), "{error}");
            assert!(error.ends_with("agent-kernel or caramel-oxide"), "{error}");
        }
    }
}
