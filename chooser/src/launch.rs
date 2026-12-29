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

//! One run of an engine in this program's place: it has the arguments, the
//! standard streams, and the signals of this program.

use std::env;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use caramel_oxide_chooser::log::{Begun, Exit};
use caramel_oxide_chooser::signals::{Listen, PassingOn};
use caramel_oxide_chooser::{INHERITED, INHERITED_BEFORE, NAMED};

use crate::watch::Watch;

/// How long the engine has to end by itself before a signal is passed on.
///
/// A signal from the terminal, as Ctrl-C sends one, reaches the engine too, and
/// macOS does not say where a signal came from. A second one can come in the moment
/// in which agent-kernel ends, and then it ends by the signal and not with status
/// 2. With a second SIGINT or SIGTERM at most 3 ms after the first, v0.20261203.0
/// did so in 5 of 400 runs, and caramel-oxide in none. A run that was cancelled took
/// up to 24 ms to end.
const ENDS_WITHIN: Duration = Duration::from_millis(200);

/// Runs the engine in the file `program` to its end, and returns how it ended.
///
/// The file's own path is the name it is started under, because agent-kernel
/// starts a child by that name.
///
/// # Errors
///
/// Returns an error when the engine cannot be started.
pub fn run(program: &Path, begun: &Begun) -> Result<Exit> {
    // Not before the engine is there, which is to ignore what this program was told
    // to ignore, as `nohup` does. A signal that is not caught ends this program, and
    // then the watch ends the engine.
    let signals = PassingOn::begin(Listen::OnceTheEngineIsThere)?;
    let mut watch = Watch::start(begun)?;
    let mut engine = Command::new(program)
        .args(env::args_os().skip(1))
        .env_remove(NAMED)
        .env_remove(INHERITED_BEFORE)
        .env(INHERITED, begun.engine.name())
        .spawn()
        .with_context(|| format!("cannot start {}, {}", begun.engine, program.display()))?;
    let process = engine.id();
    watch.over(process);
    let passing = signals.to(process, ENDS_WITHIN);
    let status = engine.wait().context("waiting for the engine")?;
    drop(passing);
    watch.end();
    Exit::of(status).context("the engine ended without a status")
}
