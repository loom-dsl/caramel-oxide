// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The program that has the name `agent-kernel` while the canary is on. It starts
//! caramel-oxide for a word over a repository that is on its list, and the Go engine
//! for any other, and writes one line to a log (st030-tpm-starts-the-rust-engine,
//! st042-the-repositories-move).
//!
//! It has no arguments of its own: all it gets are the engine's.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod flags;
mod launch;
mod watch;

use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::{self, Path, PathBuf};
use std::process::{self, ExitCode};
use std::time::{Instant, SystemTime};

use anyhow::Result;
use canary::log::{self, Begun, Exit};
use canary::{Engine, Prefix, State};

/// What a line of this program on standard error begins with, as an engine stands
/// behind the same name. [`canary::is_program`] knows the program by these words.
const PREFIX: &str = "the canary of caramel-oxide";

/// The exit status when no engine was started. No engine uses it.
const NOT_STARTED: u8 = 125;

fn main() -> ExitCode {
    if watch::is_called() {
        return match watch::main() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    match start() {
        Ok(Exit::Status(status)) => process::exit(status),
        Ok(Exit::Signal(signal)) => {
            // Ends this process as the engine ended. It returns only for a signal
            // that does not end a process, and no such signal did.
            let _ = signal_hook::low_level::emulate_default_handler(signal);
            process::exit(128 + signal)
        }
        Err(error) => {
            say(&format!("{error:#}"));
            ExitCode::from(NOT_STARTED)
        }
    }
}

/// Starts the engine that is chosen, writes the line of the log, and returns how
/// the engine ended.
///
/// # Errors
///
/// Returns why no engine was started. It is never the other one instead.
fn start() -> Result<Exit> {
    let (clock, moment) = (Instant::now(), SystemTime::now());
    let prefix = Prefix::of_this_program()?;
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let directory = flags::value(&arguments, flags::DIRECTORY).unwrap_or(OsStr::new("."));
    // Both variables come from the environment, because nothing else reaches what a
    // word starts in whatever directory.
    let variable = |name: &str| env::var_os(name);
    let (engine, chosen_by) = canary::choose(variable, Path::new(directory), &prefix)?;
    let begun = Begun {
        time: log::time(moment),
        engine,
        version: version(&prefix, engine),
        chosen_by,
        profile: flags::value(&arguments, flags::PROFILE).map(whole),
        directory: whole(directory),
    };
    let ended = launch::run(&prefix.engine(engine), &begun);
    let exit = match &ended {
        Ok(exit) => *exit,
        Err(_) => Exit::Status(NOT_STARTED.into()),
    };
    let path = prefix.log();
    if let Err(error) = log::append(&path, &begun.ended(exit, clock.elapsed())) {
        let path = path.display();
        say(&format!("cannot write the log {path}: {error}"));
    }
    ended
}

/// Returns the version that was put in place. Without one the word runs all the
/// same, and the log does not name it.
fn version(prefix: &Prefix, engine: Engine) -> Option<String> {
    let path = prefix.state();
    match State::read(&path) {
        Ok(state) => Some(state.version(engine).to_owned()),
        Err(error) => {
            let path = path.display();
            say(&format!(
                "cannot read the engines' versions, {path}: {error}"
            ));
            None
        }
    }
}

/// Returns `path` from the root on, so that the log does not depend on where the
/// program was started.
fn whole(path: &OsStr) -> String {
    // It fails when the directory of the start is gone.
    let whole = path::absolute(path).unwrap_or_else(|_| PathBuf::from(path));
    whole.to_string_lossy().into_owned()
}

/// Says something on standard error. Nothing can be done when it is closed.
fn say(message: &str) {
    let _ = writeln!(io::stderr(), "{PREFIX}: {message}");
}
