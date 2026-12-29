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

//! The commands of a person, which the program takes under its own name,
//! `caramel-oxide-chooser` (ARCHITECTURE decision 17, st038-a-published-release
//! R3.2). They took the place of `cargo xtask canary` and behave as its did: two put
//! a repository on the list and take it off ([`moves`],
//! st042-the-repositories-move), and one says where the install stands
//! ([`status`]). The canary's `on` and `off` have no successor: an install puts the
//! program in place, and `back --all` is the way back
//! (eng05-two-engines-in-one-repository).
//!
//! They work on the install that the program lies in, so they take no prefix.

mod held;
mod moves;
mod starts;
mod status;
mod version;

#[cfg(test)]
mod tests;

use std::env;
use std::path::{self, PathBuf};
use std::process::ExitCode;

use anyhow::{Result, ensure};
use caramel_oxide_chooser::Prefix;
use clap::Parser;

use moves::Done;
use starts::Since;

/// The exit status of a command line that is no command, as clap has it.
const USAGE: u8 = 2;

/// Moves a repository's words onto caramel-oxide and back, and says where the
/// install stands. Under the name agent-kernel this program starts caramel-oxide for
/// a word of a repository on its list, and air-apparent for any other.
#[derive(Debug, Parser)]
#[command(name = "caramel-oxide-chooser", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// What `caramel-oxide-chooser` takes.
#[derive(Debug, clap::Subcommand)]
enum Command {
    /// Put the repositories of these checkouts on the list, so that their words run
    /// on caramel-oxide. One with a word that caramel-oxide does not load stays.
    Move {
        /// A checkout or a worktree.
        #[arg(required = true, value_name = "CHECKOUT")]
        checkouts: Vec<PathBuf>,
    },

    /// Take these repositories off the list, so that their words run on the Go
    /// engine, air-apparent.
    Back {
        /// A checkout, or a repository as `owner/name`.
        #[arg(required_unless_present = "all", value_name = "CHECKOUT|OWNER/NAME")]
        repositories: Vec<PathBuf>,

        /// Take every repository off.
        #[arg(long, conflicts_with = "repositories")]
        all: bool,
    },

    /// Name the release, the Go engine, and the repositories on the list, say which
    /// engine answers in a directory and why, and sum up the log.
    Status {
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

/// Runs the command of the command line, prints what it did, and returns 0 when it
/// did all, 1 when it did not, and 2 for a command line that is no command.
pub fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            // Help goes to standard output, and a usage error to standard error.
            let _ = error.print();
            let status = u8::try_from(error.exit_code()).unwrap_or(USAGE);
            return ExitCode::from(status);
        }
    };
    match Prefix::of_this_program()
        .map_err(anyhow::Error::from)
        .and_then(|prefix| cli.command.run(&prefix))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            crate::say(&format!("{error:#}"));
            ExitCode::FAILURE
        }
    }
}

impl Command {
    /// Does what the command says for the install at `prefix`, and prints what it
    /// did.
    ///
    /// # Errors
    ///
    /// Returns why it did not, or what it did not do after it did the rest.
    fn run(self, prefix: &Prefix) -> Result<()> {
        let whole = |said| Done {
            said,
            left: Vec::new(),
        };
        let done = match self {
            Self::Move { checkouts } => moves::to_caramel_oxide(prefix, &checkouts),
            Self::Back { all: true, .. } => moves::all_back(prefix),
            Self::Back { repositories, .. } => moves::back(prefix, &repositories),
            Self::Status { directory, since } => {
                let directory = directory.map_or_else(env::current_dir, path::absolute)?;
                let variable = |name: &str| env::var_os(name);
                status::of(prefix, &directory, since.as_ref(), variable).map(whole)
            }
        };
        let Done { said, left } = done?;
        println!("{}", said.trim_end());
        ensure!(
            left.is_empty(),
            "not done for {}:\n- {}",
            left.len(),
            left.join("\n- ")
        );
        Ok(())
    }
}
