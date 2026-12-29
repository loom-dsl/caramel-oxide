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

//! The signals a program in an engine's place passes on to the engine it started:
//! the choosing program, and the wrapper of `cargo xtask compare` (GH-310).
//!
//! The two differ in when they begin to listen ([`Listen`]) and in how long the
//! engine has to end by itself before a signal goes on to it.

use std::convert::Infallible;
use std::io;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2};
use signal_hook::iterator::Signals;

/// The signals a program can act on, which go to the engine.
pub const PASSED_ON: [i32; 6] = [SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2];

const KILL: &str = "/bin/kill";

/// When a program begins to listen for the signals it passes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listen {
    /// Before the engine starts, so that no signal is lost between and none ends
    /// the program meanwhile.
    AtOnce,
    /// Not before the engine is there, which is to ignore what the program was told
    /// to ignore, as `nohup` does. A signal before ends the program, as one that is
    /// not caught does.
    OnceTheEngineIsThere,
}

/// The signals of a program that are to go on to its engine.
pub struct PassingOn {
    signals: Signals,
    listen: Listen,
}

impl PassingOn {
    /// Begins to listen for the signals that go on, at the moment `listen` says.
    ///
    /// # Errors
    ///
    /// Returns an error when the signals cannot be listened for.
    pub fn begin(listen: Listen) -> io::Result<Self> {
        let signals = match listen {
            Listen::AtOnce => Signals::new(PASSED_ON)?,
            Listen::OnceTheEngineIsThere => Signals::new::<_, i32>([])?,
        };
        Ok(Self { signals, listen })
    }

    /// Sends each signal on to the engine, the process `process`, that it has not
    /// ended within `grace` after, for as long as what is returned is kept.
    pub fn to(self, process: u32, grace: Duration) -> Passing {
        if self.listen == Listen::OnceTheEngineIsThere {
            for signal in PASSED_ON {
                // A signal that is ignored stays so.
                let _ = self.signals.add_signal(signal);
            }
        }
        let (runs, over) = mpsc::channel::<Infallible>();
        let mut signals = self.signals;
        thread::spawn(move || {
            pass_on(signals.forever(), &over, grace, |signal| {
                send(signal, process);
            });
        });
        Passing { _runs: runs }
    }
}

/// Signals go on to the engine while this is kept. It goes when the engine has
/// ended.
#[must_use]
pub struct Passing {
    _runs: Sender<Infallible>,
}

/// Sends each of `signals` on that the engine has not ended within `grace` after.
/// `over` is closed when it has ended.
fn pass_on(
    signals: impl IntoIterator<Item = i32>,
    over: &Receiver<Infallible>,
    grace: Duration,
    mut send: impl FnMut(i32),
) {
    for signal in signals {
        match over.recv_timeout(grace) {
            Err(RecvTimeoutError::Timeout) => send(signal),
            Err(RecvTimeoutError::Disconnected) => return,
            Ok(never) => match never {},
        }
    }
}

/// Sends `signal` to `process`, which can have ended already, and then there is
/// nothing to do. The standard library can send a signal to no process.
pub fn send(signal: i32, process: u32) {
    let _ = Command::new(KILL)
        .args([format!("-{signal}"), process.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signal_goes_on_only_while_the_engine_runs() {
        let mut sent = Vec::new();
        let (runs, over) = mpsc::channel();
        let soon = Duration::from_millis(1);
        pass_on([SIGINT, SIGTERM], &over, soon, |signal| sent.push(signal));
        assert_eq!(sent, [SIGINT, SIGTERM]);

        drop(runs);
        let never = Duration::MAX;
        pass_on([SIGINT], &over, never, |signal| sent.push(signal));
        assert_eq!(sent.len(), 2, "the engine has ended by itself");
    }

    #[test]
    fn with_no_grace_a_signal_goes_on_at_once() {
        let mut sent = Vec::new();
        let (_runs, over) = mpsc::channel();
        pass_on([SIGTERM], &over, Duration::ZERO, |signal| sent.push(signal));
        assert_eq!(sent, [SIGTERM]);
    }
}
