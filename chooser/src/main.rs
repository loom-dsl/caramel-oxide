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

//! The choosing program of caramel-oxide's release (ARCHITECTURE decisions 16 and
//! 17). What it does depends on the name that it is started under:
//!
//! - `caramel-oxide-chooser`, its own: the commands of a person, which move a
//!   repository onto its list and back and say where it stands ([`commands`],
//!   st038-a-published-release R3.2).
//! - `agent-kernel-watch`: the [`watch`] of one start.
//! - `air-apparent` or `caramel-oxide`, an engine's: nothing, because it stands where
//!   an engine should, and would start itself.
//! - any other, `agent-kernel` as a rule: it starts caramel-oxide for a word over a
//!   repository that is on its list, and the Go engine, `air-apparent`, for any other,
//!   and writes one line to a log (st030-tpm-starts-the-rust-engine,
//!   st042-the-repositories-move, st038-a-published-release R2.3). It has no arguments
//!   of its own then: all it gets are the engine's.

mod commands;
mod flags;
mod launch;
mod watch;

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{self, Path, PathBuf};
use std::process::{self, ExitCode};
use std::time::{Instant, SystemTime};

use anyhow::{Result, bail};
use caramel_oxide_chooser::log::{self, Begun, Exit};
use caramel_oxide_chooser::{Engine, Prefix, release};

/// What a line of this program on standard error begins with, as an engine stands
/// behind the same name. It is in the program's file whatever the program does, and
/// [`caramel_oxide_chooser::is_program`] and install.sh know the program by it.
const PREFIX: &str = "the choosing program of caramel-oxide";

/// The program's own name, under which it takes the commands of a person.
const OWN_NAME: &str = "caramel-oxide-chooser";

/// The exit status when no engine was started. No engine uses it.
const NOT_STARTED: u8 = 125;

fn main() -> ExitCode {
    let name = started_as();
    if name == watch::NAME {
        return match watch::main() {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    if name == OWN_NAME {
        return commands::main();
    }
    if let Some(engine) = Engine::ALL.into_iter().find(|engine| name == engine.name()) {
        say(&format!(
            "this program stands under the name of the engine {engine}, and starts nothing: \
             put the engine there, with caramel-oxide's install.sh or air-apparent's installer"
        ));
        return ExitCode::from(NOT_STARTED);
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

/// Returns the name that the program was started under, without its directory.
fn started_as() -> OsString {
    let first = env::args_os().next().unwrap_or_default();
    let name = Path::new(&first).file_name().map(OsStr::to_owned);
    name.unwrap_or(first)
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
    // The variables come from the environment, because nothing else reaches what a
    // word starts in whatever directory.
    let variable = |name: &str| env::var_os(name);
    let chosen = caramel_oxide_chooser::choose(variable, Path::new(directory), &prefix);
    let (engine, chosen_by) = chosen?;
    let program = prefix.engine(engine);
    not_itself(&program)?;
    let begun = Begun {
        time: log::time(moment),
        engine,
        version: version(&prefix, engine),
        chosen_by,
        profile: flags::value(&arguments, flags::PROFILE).map(whole),
        directory: whole(directory),
    };
    let ended = launch::run(&program, &begun);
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

/// Returns an error when the file `program` is this program, or a copy of it, as one
/// that a person copied under the Go engine's name would be. It would start itself
/// without end. A program of the same length alone is read, and an engine is longer.
///
/// # Errors
///
/// Returns an error when it is, or when it cannot be read.
fn not_itself(program: &Path) -> Result<()> {
    let this = env::current_exe()?;
    // An engine that is not there is said where it is started.
    let (Ok(engine), Ok(own)) = (fs::metadata(program), fs::metadata(&this)) else {
        return Ok(());
    };
    let same_file = (engine.dev(), engine.ino()) == (own.dev(), own.ino());
    if same_file || engine.len() == own.len() && fs::read(program)? == fs::read(&this)? {
        bail!(
            "{} is this choosing program itself, and no engine, so it starts nothing: put the \
             engine there, with caramel-oxide's install.sh or air-apparent's installer",
            program.display()
        );
    }
    Ok(())
}

/// Returns caramel-oxide's release, as its install wrote it down. Without one the
/// word runs all the same, and the log does not name it. The Go engine's is not
/// known.
fn version(prefix: &Prefix, engine: Engine) -> Option<String> {
    if engine == Engine::AirApparent {
        return None;
    }
    let path = prefix.release();
    release::read(&path).unwrap_or_else(|error| {
        let path = path.display();
        say(&format!("cannot read the release, {path}: {error}"));
        None
    })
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
