// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which engine a start gets, and what chose it
//! (st030-tpm-starts-the-rust-engine R1.1, R1.2, R1.5, st042-the-repositories-move).

use std::ffi::OsString;
use std::io;
use std::path::Path;

use crate::engine::{Engine, INHERITED, NAMED};
use crate::log::Chooser;
use crate::prefix::Prefix;
use crate::repositories::Repositories;
use crate::repository::Repository;

/// Returns the engine that a person names, or else the one of the word that started
/// this one, or else the one of the repository at `directory`: caramel-oxide where
/// its Git remote `origin` is on the list under `prefix`, and the Go engine anywhere
/// else, also where git can read no repository. `variable` looks a variable of the
/// environment up, and an empty one names none.
///
/// The list is not read for an engine that is named, so a word that runs goes on to
/// its end, whatever happens to the list.
///
/// # Errors
///
/// Returns an error when a variable names what is no engine, and when the list does
/// not read. It names the variable or the file.
pub fn choose(
    variable: impl Fn(&str) -> Option<OsString>,
    directory: &Path,
    prefix: &Prefix,
) -> io::Result<(Engine, Chooser)> {
    for (name, chooser) in [(NAMED, Chooser::Person), (INHERITED, Chooser::Word)] {
        if let Some(value) = variable(name).filter(|value| !value.is_empty()) {
            let engine = Engine::named(&value).ok_or_else(|| {
                let [one, other] = Engine::ALL;
                let value = value.display();
                let no_engine = format!("{name} is `{value}`, and an engine is {one} or {other}");
                io::Error::new(io::ErrorKind::InvalidInput, no_engine)
            });
            return Ok((engine?, chooser));
        }
    }
    let list = Repositories::read(&prefix.repositories())?;
    let engine = match Repository::of(directory) {
        Some(repository) if list.contains(&repository) => Engine::CaramelOxide,
        _ => Engine::AgentKernel,
    };
    Ok((engine, Chooser::Repository))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chooses outside any repository, which is the Go engine's.
    fn chosen(named: Option<&str>, inherited: Option<&str>) -> io::Result<(Engine, Chooser)> {
        let nowhere = tempfile::tempdir().expect("a directory");
        let variable = |name: &str| {
            let value = if name == NAMED { named } else { inherited };
            value.map(OsString::from)
        };
        let prefix = Prefix::new(nowhere.path().to_owned());
        choose(variable, nowhere.path(), &prefix)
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
