// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! One run of an engine in this program's place: it has the arguments, the
//! standard streams, and the signals of this program.

use std::convert::Infallible;
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use canary::log::{Begun, Exit};
use canary::{INHERITED, NAMED};
use signal_hook::consts::{SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2};
use signal_hook::iterator::Signals;

use crate::watch::Watch;

/// The signals a program can act on, which go to the engine.
const PASSED_ON: [i32; 6] = [SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGUSR1, SIGUSR2];

/// How long the engine has to end by itself before a signal is passed on.
///
/// A signal from the terminal, as Ctrl-C sends one, reaches the engine too, and
/// macOS does not say where a signal came from. A second one can come in the moment
/// in which agent-kernel ends, and then it ends by the signal and not with status
/// 2. With a second SIGINT or SIGTERM at most 3 ms after the first, v0.20261203.0
/// did so in 5 of 400 runs, and caramel-oxide in none. A run that was cancelled took
/// up to 24 ms to end.
const ENDS_WITHIN: Duration = Duration::from_millis(200);

const KILL: &str = "/bin/kill";

/// Runs the engine in the file `program` to its end, and returns how it ended.
///
/// The file's own path is the name it is started under, because agent-kernel
/// starts a child by that name.
///
/// # Errors
///
/// Returns an error when the engine cannot be started.
pub fn run(program: &Path, begun: &Begun) -> Result<Exit> {
    let mut signals = Signals::new::<_, i32>([])?;
    let mut watch = Watch::start(begun)?;
    let mut engine = Command::new(program)
        .args(env::args_os().skip(1))
        .env_remove(NAMED)
        .env(INHERITED, begun.engine.name())
        .spawn()
        .with_context(|| format!("cannot start {}, {}", begun.engine, program.display()))?;
    let process = engine.id();
    watch.over(process);
    for signal in PASSED_ON {
        // Not before the engine is there, which is to ignore what this program was
        // told to ignore, as `nohup` does. A signal that is not caught ends this
        // program, and then the watch ends the engine.
        let _ = signals.add_signal(signal);
    }
    let (runs, over) = mpsc::channel::<Infallible>();
    thread::spawn(move || {
        pass_on(signals.forever(), &over, ENDS_WITHIN, |signal| {
            send(signal, process);
        });
    });
    let status = engine.wait().context("waiting for the engine")?;
    drop(runs);
    watch.end();
    Exit::of(status).context("the engine ended without a status")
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
}
