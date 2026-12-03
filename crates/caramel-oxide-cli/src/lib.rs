// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The two command lines of caramel-oxide (ARCHITECTURE interface "The command
//! line", srd018-the-verdict R1, R3, and R4, srd023-the-run R1 and R2).
//!
//! `caramel check` reads a declaration set from the file system, answering
//! the core's loading exchange, runs the core's check over it, and writes
//! each finding to standard output, as text through miette or as JSON Lines,
//! and every error to standard error. `caramel run --script` runs a checked
//! profile against results from a file and writes the run's record
//! (ft002-the-scripted-run R1.2).
//!
//! `caramel-oxide` takes the command line that `agent-kernel` takes and runs one
//! word of sdlc-manager on the native host. It prints the word's report.
//!
//! Each is a binary of its own, and only that decides which of the two runs.
//! They parse arguments, do the I/O, and render; every decision about what is
//! read, what is found, and what a run does belongs to the core (decisions 1
//! and 4).

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod args;
mod load;
mod model;
mod moment;
mod record;
mod render;
mod run;
mod script;
mod verdict;
mod version;
mod word;

use std::process::ExitCode;

use clap::Parser;

use args::{Cli, Command, Word};

/// Runs `caramel` with this process's arguments, exiting 2 through clap on a
/// usage error.
#[must_use]
pub fn caramel() -> ExitCode {
    match Cli::parse().command {
        Command::Check(check) => verdict::run(&check).into(),
        Command::Run(run) => run::run(&run).into(),
    }
}

/// Runs `caramel-oxide` with this process's arguments.
#[must_use]
pub fn caramel_oxide() -> ExitCode {
    match Word::try_parse() {
        Ok(word) => word::run(&word).into(),
        Err(error) => word::usage(&error).into(),
    }
}
