// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Where the canary stands, for a person to read.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

use ::canary::log::{self, Chooser};
use ::canary::{Engine, INHERITED, NAMED, Prefix, Repositories, Repository, State, choose};
use anyhow::{Context, Result, ensure};

use super::held::{self, Held};
use super::starts::{self, Since};
use crate::version;

/// Says whether the canary is on, what it has, which repositories are on the list,
/// which engine answers in `directory`, and what the log holds. `variable` looks a
/// variable of the environment up.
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
    let state = State::read(&prefix.state());
    let mut said = standing(prefix, &held, state.as_ref().is_ok_and(|state| state.on));
    said.push_str("\n\n");

    writeln!(said, "- prefix: {}", prefix.path().display())?;
    said.push_str(&recorded(&prefix.state(), &state)?);
    if held == Held::Program || state.is_ok() {
        for file in Engine::ALL.map(|engine| prefix.engine(engine)) {
            if !file.is_file() {
                writeln!(said, "- missing: {}", file.display())?;
            }
        }
    }
    said.push_str(&listed(&prefix.repositories())?);
    let answer = answer(prefix, &held, directory, variable);
    writeln!(said, "- in {}: {answer}", directory.display())?;

    let path = prefix.log();
    let log = log::read(&path).with_context(|| format!("reading {}", path.display()))?;
    writeln!(said, "\n{}", starts::sum_up(&path, &log, since)?)?;
    Ok(said)
}

/// Says what the state at `path` records, or why it records nothing.
fn recorded(path: &Path, state: &io::Result<State>) -> Result<String> {
    let mut said = format!("- state: {}", path.display());
    match state {
        Ok(state) => {
            let (rust, go) = (&state.caramel_oxide, &state.agent_kernel);
            writeln!(said)?;
            writeln!(said, "- build: {}, of commit {}", rust.version, rust.commit)?;
            writeln!(said, "- put aside: {}", go.version)?;
        }
        // The canary was never on in this prefix, or someone took the file away.
        Err(error) if error.kind() == io::ErrorKind::NotFound => writeln!(said, ", not there")?,
        Err(error) => writeln!(said, ", which cannot be read: {error}")?,
    }
    Ok(said)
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

/// Says whether the canary is on, when it `was_on` after the last command.
fn standing(prefix: &Prefix, held: &Held, was_on: bool) -> String {
    let program = prefix.program();
    let name = program.display();
    match held {
        Held::Program => format!("The canary is on: {name} is its program."),
        Held::Nothing => format!(
            "The canary is off, and there is no {name}. `cargo xtask canary off` puts the Go \
             engine there when it was put aside."
        ),
        _ if was_on => format!(
            "The canary is off, though nobody turned it off: {name} is {held}, which an install or \
             a person put there, unless `on` stopped halfway. `cargo xtask canary on` puts that \
             engine aside, and `off` leaves it there."
        ),
        _ => format!("The canary is off: {name} is {held}."),
    }
}

/// Says what starts in `directory`, and why.
fn answer(
    prefix: &Prefix,
    held: &Held,
    directory: &Path,
    variable: impl Fn(&str) -> Option<OsString>,
) -> String {
    if *held != Held::Program {
        return format!("{held}, as in every directory, because the canary is off");
    }
    let (engine, chooser) = match choose(variable, directory, prefix) {
        Ok(chosen) => chosen,
        Err(error) => return format!("no engine, because {error}"),
    };
    let why = match (chooser, engine) {
        (Chooser::Person, _) => format!("{NAMED} names it"),
        (Chooser::Word, _) => format!("{INHERITED} names it, as for what a word starts"),
        (Chooser::Repository, engine) => match Repository::of(directory) {
            Some(repository) => {
                let is = match engine {
                    Engine::CaramelOxide => "is",
                    Engine::AgentKernel => "is not",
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
