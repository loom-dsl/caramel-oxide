// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `cargo xtask canary`: the one command that puts the canary's program in place,
//! the one that takes it away, and the one that says where it stands
//! (st030-tpm-starts-the-rust-engine R1.4 to R1.6).
//!
//! The program has the name `agent-kernel` while the canary is on, and other chats
//! use that name all day. So the name is never without an engine: each file comes
//! into place by a rename ([`place`]), and the name changes last. Whether the canary
//! is on is told by what the name stands for ([`held`]) and not by what this command
//! wrote down, because an install of the Go engine takes the name as well.

mod checkout;
mod held;
mod place;
mod starts;
mod status;

#[cfg(test)]
mod tests;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use ::canary::{CaramelOxide, Engine, GoEngine, ON_CARAMEL_OXIDE, Prefix, State};
use anyhow::{Context, Result, bail};

use checkout::{Built, Commit};
use held::Held;
use place::place;
use starts::Since;

/// The prefix under the home directory when none is named.
const DEFAULT_PREFIX: &str = ".local";

/// What `cargo xtask canary` takes.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Build caramel-oxide and the canary's program from this checkout, put the Go
    /// engine aside, and put the program under the name `agent-kernel`. With the
    /// canary on, take the new build.
    On {
        /// The commit to build, which the checkout is at, unchanged, and which is in
        /// origin/main. At least its first seven digits.
        #[arg(long)]
        commit: Commit,

        #[command(flatten)]
        place: Place,
    },

    /// Put the Go engine back under its name, as it was. The log stays, and so do
    /// both engines beside it, for the words that run at this moment.
    Off {
        #[command(flatten)]
        place: Place,
    },

    /// Say whether the canary is on and which engine answers, and sum up the log.
    Status {
        #[command(flatten)]
        place: Place,

        /// The directory that the answer is for [default: the one the command is
        /// started in].
        #[arg(long)]
        directory: Option<PathBuf>,

        /// Count the starts from this time on alone, in UTC, as
        /// 2026-12-03T14:00:00Z.
        #[arg(long, value_name = "TIME")]
        since: Option<Since>,
    },
}

/// Where the canary is.
#[derive(Debug, clap::Args)]
pub struct Place {
    /// The directory whose bin/agent-kernel is the name [default: ~/.local].
    #[arg(long)]
    prefix: Option<PathBuf>,
}

impl Command {
    /// Does what the command says and prints what it did.
    ///
    /// # Errors
    ///
    /// Returns why it did not.
    pub fn run(self) -> Result<()> {
        let said = match self {
            Self::On { commit, place } => {
                let checkout = crate::workspace_root();
                on(&place.prefix()?, &checkout, &commit, checkout::build)
            }
            Self::Off { place } => off(&place.prefix()?),
            Self::Status {
                place,
                directory,
                since,
            } => {
                let directory = directory.map_or_else(env::current_dir, std::path::absolute)?;
                let variable = |name: &str| env::var_os(name);
                status::of(&place.prefix()?, &directory, since.as_ref(), variable)
            }
        };
        println!("{}", said?.trim_end());
        Ok(())
    }
}

impl Place {
    fn prefix(self) -> Result<Prefix> {
        let path = match self.prefix {
            Some(path) => std::path::absolute(path)?,
            // The platform's own setting, as the engine's install.sh reads it.
            None => env::home_dir()
                .context("there is no home directory, so name the prefix with --prefix")?
                .join(DEFAULT_PREFIX),
        };
        Ok(Prefix::new(path))
    }
}

/// Turns the canary on with what `build` makes of `commit`, or gives it that build
/// when it is on.
///
/// # Errors
///
/// Returns why the name stands for what it did before: `checkout` is not as it has
/// to be, the Go engine is not there, or a file could not be put in place.
fn on(
    prefix: &Prefix,
    checkout: &Path,
    commit: &Commit,
    build: impl FnOnce(&Path, &str) -> Result<Built>,
) -> Result<String> {
    let commit = checkout::at(checkout, commit.as_str())?;
    go_engine(prefix)?;
    let made = build(checkout, &commit)?;
    checkout::at(checkout, &commit).context("the checkout changed during the build")?;
    let version = made.version(&commit)?;
    let state = put_in_place(prefix, &made, CaramelOxide { version, commit })?;
    Ok(format!(
        "The canary is on: {} starts a word of {ON_CARAMEL_OXIDE} on {}, and any other on {}.\n\
         `cargo xtask canary off` takes it back.",
        prefix.program().display(),
        state.caramel_oxide.version,
        state.agent_kernel.version
    ))
}

/// Puts the two engines, the state, and at last the program in place.
fn put_in_place(prefix: &Prefix, made: &Built, caramel_oxide: CaramelOxide) -> Result<State> {
    // The name can stand for another engine than before the build.
    let (engine, version) = go_engine(prefix)?;
    let share = prefix.share();
    fs::create_dir_all(&share).with_context(|| format!("making {}", share.display()))?;
    let aside = prefix.engine(Engine::AgentKernel);
    if engine != aside {
        place(&engine, &aside)?;
    }
    place(&made.caramel_oxide, &prefix.engine(Engine::CaramelOxide))?;
    let state = State {
        on: true,
        agent_kernel: GoEngine { version },
        caramel_oxide,
    };
    write(prefix, &state)?;
    place(&made.program, &prefix.program())?;
    Ok(state)
}

/// Returns the file of the Go engine, under its name or put aside, and its version.
fn go_engine(prefix: &Prefix) -> Result<(PathBuf, String)> {
    let program = prefix.program();
    let file = match held::by(&program)? {
        Held::Program => prefix.engine(Engine::AgentKernel),
        _ => program,
    };
    match held::by(&file)? {
        Held::GoEngine(version) => Ok((file, version)),
        other => bail!(
            "{} is {other}, and the canary needs the Go engine there: install a release of \
             air-apparent, which puts it under the name agent-kernel",
            file.display()
        ),
    }
}

/// Turns the canary off: the Go engine's file is under its name again, unless
/// another one is there.
///
/// # Errors
///
/// Returns an error when the Go engine's file is gone or cannot be put back.
fn off(prefix: &Prefix) -> Result<String> {
    let program = prefix.program();
    let name = program.display();
    // A state that cannot be read says nothing that would be wrong afterwards.
    let state = State::read(&prefix.state()).ok();
    let was_on = state.as_ref().is_some_and(|state| state.on);
    let said = match held::by(&program)? {
        Held::Program | Held::Nothing => {
            let aside = prefix.engine(Engine::AgentKernel);
            // It is not started, so that nothing but a missing file is in the way.
            match held::unasked(&aside)? {
                None => place(&aside, &program)?,
                Some(other) => bail!(
                    "{} is {other}, so there is no Go engine to put under the name {name}: \
                     install a release of air-apparent, which does so",
                    aside.display()
                ),
            }
            format!("The canary is off: {name} is the Go engine again, as it was.")
        }
        other if was_on => format!(
            "The canary is off: {name} was {other} already, which an install or a person put \
             there, and it stays."
        ),
        other => {
            return Ok(format!(
                "The canary is off already, and nothing was changed: {name} is {other}."
            ));
        }
    };
    if let Some(state) = state {
        write(prefix, &State { on: false, ..state })?;
    }
    Ok(said)
}

fn write(prefix: &Prefix, state: &State) -> Result<()> {
    let path = prefix.state();
    let written = state.write(&path);
    written.with_context(|| format!("writing {}", path.display()))
}
