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

//! Where the install stands, for a person to read (ARCHITECTURE decision 17).

use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use caramel_oxide_chooser::log::{self, Chooser};
use caramel_oxide_chooser::{
    Engine, INHERITED, INHERITED_BEFORE, NAMED, Prefix, Repositories, Repository, choose, release,
};

use super::held::{self, Held};
use super::starts::{self, Since};
use super::version;

/// Says what `agent-kernel` is, which release is installed, whether the Go engine
/// is there, which repositories are on the list, which engine answers in
/// `directory`, and what the log holds. `variable` looks a variable of the
/// environment up.
///
/// # Errors
///
/// Returns an error when a file is there and cannot be read, and when there is no
/// such directory.
pub fn of(
    prefix: &Prefix,
    directory: &Path,
    since: Option<&Since>,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<String> {
    ensure!(directory.is_dir(), "there is no {}", directory.display());
    let held = held::by(&prefix.program())?;
    let mut said = standing(prefix, &held);
    said.push_str("\n\n");

    writeln!(said, "- prefix: {}", prefix.path().display())?;
    said.push_str(&installed(prefix));
    said.push_str(&go_engine(prefix)?);
    said.push_str(&listed(&prefix.repositories())?);
    let answer = answer(prefix, &held, directory, variable);
    writeln!(said, "- in {}: {answer}", directory.display())?;

    let path = prefix.log();
    let log = log::read(&path).with_context(|| format!("reading {}", path.display()))?;
    writeln!(said, "\n{}", starts::sum_up(&path, &log, since)?)?;
    Ok(said)
}

/// Says what the name `agent-kernel` stands for, which is `held`.
fn standing(prefix: &Prefix, held: &Held) -> String {
    let program = prefix.program();
    let name = program.display();
    match held {
        Held::Program => format!(
            "{name} is the choosing program: it starts caramel-oxide for a word of a repository \
             on the list, and air-apparent for any other."
        ),
        Held::CaramelOxide(_) => format!(
            "{name} is {held} itself, in every directory, and the list chooses nothing. An \
             install over the Go engine puts the choosing program there."
        ),
        Held::GoEngine(_) => format!(
            "{name} is the Go engine, {held}, in every directory, which an installer of \
             air-apparent put there, and the list chooses nothing. caramel-oxide's install.sh \
             keeps that engine as air-apparent and puts the choosing program back."
        ),
        Held::Nothing => format!(
            "There is no {name}. caramel-oxide's install.sh puts an engine or the choosing \
             program there."
        ),
        Held::Other(_) => format!("{name} is {held}, and the list chooses nothing."),
    }
}

/// Says which release is installed, and which of its files are missing.
fn installed(prefix: &Prefix) -> String {
    let path = prefix.release();
    let mut said = match release::read(&path) {
        Ok(Some(release)) => format!("- release: {release}\n"),
        Ok(None) => format!("- release: {}, not there\n", path.display()),
        Err(error) => format!(
            "- release: {}, which cannot be read: {error}\n",
            path.display()
        ),
    };
    let engine = prefix.engine(Engine::CaramelOxide);
    if !engine.is_file() {
        let _ = writeln!(said, "- missing: {}", engine.display());
    }
    said
}

/// Says whether the Go engine is there, and which one.
fn go_engine(prefix: &Prefix) -> Result<String> {
    let path = prefix.engine(Engine::AirApparent);
    let name = path.display();
    Ok(match held::by(&path)? {
        Held::GoEngine(version) => format!("- air-apparent: {version}\n"),
        Held::Nothing => format!(
            "- air-apparent: {name}, not there, so a repository that is not on the list gets no \
             engine\n"
        ),
        held => format!("- air-apparent: {name} is {held}, and no Go engine\n"),
    })
}

/// Says which repositories are on the list at `path`.
fn listed(path: &Path) -> Result<String> {
    let mut said = String::new();
    match Repositories::read(path) {
        Ok(list) => {
            let there = if path.exists() { "" } else { ", not there" };
            writeln!(said, "- list: {}{there}", path.display())?;
            writeln!(said, "- on the list: {list}")?;
        }
        Err(error) => writeln!(said, "- list: {error}")?,
    }
    Ok(said)
}

/// Says what starts in `directory`, and why.
fn answer(
    prefix: &Prefix,
    held: &Held,
    directory: &Path,
    variable: impl Fn(&str) -> Option<OsString>,
) -> String {
    if *held != Held::Program {
        let name = prefix.program();
        let name = name.display();
        return format!("{held}, as in every directory, because {name} is no choosing program");
    }
    let named = |name: &str| variable(name).is_some_and(|value| !value.is_empty());
    let (engine, chooser) = match choose(&variable, directory, prefix) {
        Ok(chosen) => chosen,
        Err(error) => return format!("no engine, because {error}"),
    };
    let why = match (chooser, engine) {
        (Chooser::Person, _) => format!("{NAMED} names it"),
        (Chooser::Word, _) => {
            let by = if named(INHERITED) {
                INHERITED
            } else {
                INHERITED_BEFORE
            };
            format!("{by} names it, as for what a word starts")
        }
        (Chooser::Repository, engine) => match Repository::of(directory) {
            Some(repository) => {
                let is = match engine {
                    Engine::CaramelOxide => "is",
                    Engine::AirApparent => "is not",
                };
                format!("the repository's origin is {repository}, which {is} on the list")
            }
            None => "it is no repository whose origin is on github.com".to_owned(),
        },
    };
    match version::of(&prefix.engine(engine)) {
        Ok(line) => format!("{line}, because {why}"),
        Err(error) => format!("{engine}, because {why}, and it does not start: {error:#}"),
    }
}
