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

//! What ends the engine when the program is killed, which no program can act on.
//!
//! It is this program once more, started under another name. It reads lines from
//! the program that started it: the start, the engine's process, and one when the
//! engine has ended. When that program is gone without the last one, it kills the
//! engine and writes the start's line of the log in the other's place.

use std::env;
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use anyhow::{Context, Result};
use caramel_oxide_chooser::Prefix;
use caramel_oxide_chooser::log::{self, Begun, Exit};
use caramel_oxide_chooser::signals::send;
use signal_hook::consts::SIGKILL;

/// The name it is started under.
pub const NAME: &str = "agent-kernel-watch";

/// The last line.
const OVER: &str = "over";

/// The watch, as the program that started it has it.
pub struct Watch(Child);

impl Watch {
    /// Starts one for the start `begun`, before there is an engine.
    ///
    /// # Errors
    ///
    /// Returns an error when it cannot start.
    pub fn start(begun: &Begun) -> Result<Self> {
        let mut command = Command::new(env::current_exe()?);
        command
            .arg0(NAME)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            // A signal for the program's own group, as a terminal sends one, must
            // leave it alone.
            .process_group(0);
        let mut watch = Self(command.spawn().context("starting the watch")?);
        watch.tell(&serde_json::to_string(begun)?);
        Ok(watch)
    }

    /// Sets it over the engine in `process`.
    pub fn over(&mut self, process: u32) {
        self.tell(&process.to_string());
    }

    /// Ends it, because the engine has ended.
    pub fn end(mut self) {
        self.tell(OVER);
    }

    fn tell(&mut self, line: &str) {
        if let Some(input) = &mut self.0.stdin {
            // It fails when somebody has killed the watch, and the word goes on
            // without one.
            let _ = input.write_all(format!("{line}\n").as_bytes());
        }
    }
}

/// Watches until the program or the engine has ended.
///
/// # Errors
///
/// Returns why it has watched nothing, or not written the line. Nobody reads it.
pub fn main() -> Result<()> {
    let prefix = Prefix::of_this_program()?;
    let mut lines = io::stdin().lines();
    let begun = lines.next().context("there is no start")??;
    let begun: Begun = serde_json::from_str(&begun)?;
    let process = lines.next().context("there is no engine")??.parse()?;
    let clock = Instant::now();
    if lines.next().is_none() {
        send(SIGKILL, process);
        let start = begun.ended(Exit::Signal(SIGKILL), clock.elapsed());
        log::append(&prefix.log(), &start)?;
    }
    Ok(())
}
