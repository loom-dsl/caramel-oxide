// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `caramel`, the command line of caramel-oxide (ARCHITECTURE interface "The
//! command line", srd018-the-verdict R1, R3, and R4).
//!
//! `caramel check` reads a declaration set from the file system, answering
//! the core's loading exchange, runs the core's check over it, and writes
//! each finding to standard output, as text through miette or as JSON Lines,
//! and every error to standard error. `caramel run --script` runs a checked
//! profile against results from a file and writes the run's record
//! (ft002-the-scripted-run R1.2). The CLI parses arguments, does the I/O, and
//! renders; every decision about what is read, what is found, and what a run
//! does belongs to the core (decisions 1 and 4).

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod args;
mod load;
mod render;
mod run;
mod script;
mod verdict;

use std::process::ExitCode;

use clap::Parser;

use args::{Cli, Command};

/// Parses the arguments, exiting 2 through clap on a usage error, and runs
/// the command.
fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check(check) => verdict::run(&check).into(),
        Command::Run(run) => run::run(&run).into(),
    }
}
