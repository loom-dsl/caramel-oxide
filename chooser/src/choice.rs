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

//! Which engine a start gets, and what chose it
//! (st030-tpm-starts-the-rust-engine R1.1, R1.2, R1.5, st042-the-repositories-move,
//! st038-a-published-release R2.3).

use std::ffi::OsString;
use std::io;
use std::path::{self, Path};

use crate::engine::{Engine, INHERITED, INHERITED_BEFORE, NAMED};
use crate::log::Chooser;
use crate::prefix::Prefix;
use crate::repositories::Repositories;
use crate::repository::Repository;

/// The variables that name an engine, in the order in which they count.
const VARIABLES: [(&str, Chooser); 3] = [
    (NAMED, Chooser::Person),
    (INHERITED, Chooser::Word),
    (INHERITED_BEFORE, Chooser::Word),
];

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
/// not read. It names the variable or the file. It returns one too where the Go
/// engine is chosen and the machine has none, `air-apparent`, and then it names the
/// ways out (st038-a-published-release R2.3).
pub fn choose(
    variable: impl Fn(&str) -> Option<OsString>,
    directory: &Path,
    prefix: &Prefix,
) -> io::Result<(Engine, Chooser)> {
    let named = VARIABLES.into_iter().find_map(|(name, chooser)| {
        let value = variable(name).filter(|value| !value.is_empty())?;
        Some((name, value, chooser))
    });
    if let Some((name, value, chooser)) = named {
        let Some(engine) = Engine::named(&value) else {
            let value = value.display();
            let no_engine = format!(
                "{name} is `{value}`, and an engine is caramel-oxide or air-apparent, which \
                 agent-kernel names too"
            );
            return Err(io::Error::new(io::ErrorKind::InvalidInput, no_engine));
        };
        if engine == Engine::AirApparent {
            there_is_a_go_engine(prefix, || format!("{name} names the Go engine"))?;
        }
        return Ok((engine, chooser));
    }
    let list = Repositories::read(&prefix.repositories())?;
    let engine = match Repository::of(directory) {
        Some(repository) if list.contains(&repository) => Engine::CaramelOxide,
        repository => {
            there_is_a_go_engine(prefix, || off_the_list(directory, repository))?;
            Engine::AirApparent
        }
    };
    Ok((engine, Chooser::Repository))
}

/// Returns an error when the Go engine is not there, which says `why` it was
/// chosen and how to get on: the way back to the Go engine is an install of it.
fn there_is_a_go_engine(prefix: &Prefix, why: impl FnOnce() -> String) -> io::Result<()> {
    let file = prefix.engine(Engine::AirApparent);
    // A link that leads nowhere is no engine either.
    if file.exists() {
        return Ok(());
    }
    let why = why();
    let file = file.display();
    let no_engine = format!(
        "{why}, and this machine has none, {file}: move the repository onto the list with \
         `caramel-oxide-chooser move <checkout>`, or install the Go engine with air-apparent's \
         installer and then run caramel-oxide's install.sh again, which keeps it as air-apparent"
    );
    Err(io::Error::new(io::ErrorKind::NotFound, no_engine))
}

/// Says why a directory's words run on the Go engine.
fn off_the_list(directory: &Path, repository: Option<Repository>) -> String {
    // It fails when the directory of the start is gone.
    let whole = path::absolute(directory).unwrap_or_else(|_| directory.to_owned());
    let directory = whole.display();
    match repository {
        Some(repository) => format!(
            "the repository of {directory}, {repository}, is not on the list of those whose \
             words run on caramel-oxide, so its words run on the Go engine"
        ),
        None => format!(
            "{directory} is in no repository whose origin is on github.com, so its words run on \
             the Go engine"
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// A prefix with the Go engine in it, outside any repository.
    fn home() -> tempfile::TempDir {
        let home = tempfile::tempdir().expect("a directory");
        let prefix = Prefix::new(home.path().to_owned());
        let go = prefix.engine(Engine::AirApparent);
        fs::create_dir_all(go.parent().expect("bin")).expect("make bin");
        fs::write(&go, "").expect("write the Go engine");
        home
    }

    /// Chooses outside any repository, which is the Go engine's.
    fn chosen(home: &Path, variables: [Option<&str>; 3]) -> io::Result<(Engine, Chooser)> {
        let variable = |name: &str| {
            let at = VARIABLES.iter().position(|(one, _)| *one == name)?;
            variables[at].map(OsString::from)
        };
        let prefix = Prefix::new(home.to_owned());
        choose(variable, home, &prefix)
    }

    #[test]
    fn a_person_counts_before_the_word_and_the_word_before_the_repository() {
        use Chooser::{Person, Repository, Word};
        use Engine::{AirApparent, CaramelOxide};

        let home = home();
        let (go, before, rust) = (
            Some("air-apparent"),
            Some("agent-kernel"),
            Some("caramel-oxide"),
        );
        for (variables, want) in [
            ([None, None, None], (AirApparent, Repository)),
            ([Some(""), Some(""), Some("")], (AirApparent, Repository)),
            ([None, rust, None], (CaramelOxide, Word)),
            ([Some(""), rust, None], (CaramelOxide, Word)),
            ([None, None, rust], (CaramelOxide, Word)),
            ([None, Some(""), before], (AirApparent, Word)),
            ([None, go, rust], (AirApparent, Word)),
            ([rust, None, None], (CaramelOxide, Person)),
            ([go, rust, rust], (AirApparent, Person)),
            ([before, rust, None], (AirApparent, Person)),
            ([rust, go, go], (CaramelOxide, Person)),
        ] {
            let got = chosen(home.path(), variables).expect("a name");
            assert_eq!(got, want, "{variables:?}");
        }
    }

    #[test]
    fn another_name_is_refused() {
        let home = home();
        for (variables, want) in [
            ([Some("caramel"), None, None], NAMED),
            ([None, Some("1"), None], INHERITED),
            ([None, None, Some("go")], INHERITED_BEFORE),
            ([Some("go"), Some("caramel-oxide"), None], NAMED),
        ] {
            let error = chosen(home.path(), variables).expect_err("no engine");
            let error = error.to_string();
            assert!(error.starts_with(want), "{error}");
            assert!(error.ends_with("which agent-kernel names too"), "{error}");
        }
    }

    #[test]
    fn without_the_go_engine_only_caramel_oxide_is_chosen() {
        let home = home();
        let prefix = Prefix::new(home.path().to_owned());
        fs::remove_file(prefix.engine(Engine::AirApparent)).expect("remove the Go engine");
        let rust = Some("caramel-oxide");
        let got = chosen(home.path(), [None, rust, None]).expect("caramel-oxide");
        assert_eq!(got, (Engine::CaramelOxide, Chooser::Word));
        for (variables, why) in [
            (
                [None, None, None],
                "is in no repository whose origin is on github.com",
            ),
            (
                [Some("air-apparent"), rust, None],
                "AGENT_KERNEL_ENGINE names the Go engine",
            ),
            (
                [None, Some("agent-kernel"), None],
                "CARAMEL_OXIDE_CHOOSER_ENGINE names the Go",
            ),
        ] {
            let error = chosen(home.path(), variables).expect_err("no Go engine");
            assert_eq!(error.kind(), io::ErrorKind::NotFound);
            let error = error.to_string();
            assert!(error.contains(why), "{error}");
            for way_out in [
                "`caramel-oxide-chooser move <checkout>`",
                "air-apparent's installer",
            ] {
                assert!(error.contains(way_out), "{error}");
            }
        }
    }
}
