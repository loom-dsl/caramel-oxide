// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A run from its first effect to its end: the engine says what is to be done,
//! and [`Host`] does it, whatever its kind (docs/engineering/eng02, the effect
//! loop).

use std::convert::Infallible;
use std::future::pending;
use std::io;
use std::time::Instant;

use caramel_oxide::engine::{
    Effect, Engine, Entry, Finished, Note, Outcome, Request, ResumeError, Step,
};
use thiserror::Error;
use tokio::runtime;
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

use crate::exec::{ExecHost, Interrupted};
use crate::rest::RestHost;

/// The signal of a step that the engine or its host ends (R-MACH-005).
const COMMAND_ERROR: &str = "CommandError";

/// Performs every effect of a run.
#[derive(Debug, Clone)]
pub struct Host {
    exec: ExecHost,
    rest: RestHost,
}

/// What a run added since it was last followed, oldest first.
#[derive(Debug, Clone, Copy)]
pub struct Progress<'a> {
    /// The entries of its record.
    pub entries: &'a [Entry],
    /// What it says to its reader.
    pub notes: &'a [Note],
}

/// Why a run has no end to report.
#[derive(Debug, Error)]
pub enum RunError {
    /// The system gave no runtime, or no way to hear of a signal. Nothing ran.
    #[error("the run cannot start")]
    Start(#[source] io::Error),
    /// The host gave the engine what it does not wait for, which is a fault of
    /// this crate. The run stopped there.
    #[error("the run stopped")]
    Outcome(#[from] ResumeError),
}

impl Host {
    /// Creates the host of a run whose programs `exec` starts and whose requests
    /// `rest` sends.
    #[must_use]
    pub fn new(exec: ExecHost, rest: RestHost) -> Self {
        Self { exec, rest }
    }

    /// Runs `engine` to its end and waits for it. `follow` gets what the run
    /// added before each effect is performed, and once more at the end, so it has
    /// all of a run whenever the run waits (srd023-the-run R7.2).
    ///
    /// From here on SIGINT and SIGTERM no longer end this process. They cancel
    /// the run: every process of the step that runs is ended, and the run ends
    /// as `cancelled` (R4.9 there).
    ///
    /// # Errors
    ///
    /// Returns why the run has no end.
    pub fn run(
        &self,
        engine: Engine,
        follow: impl FnMut(Progress<'_>),
    ) -> Result<Finished, RunError> {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        let runtime = runtime.map_err(RunError::Start)?;
        let finished = runtime.block_on(self.until_signalled(engine, follow));
        // The system may still look for the host of a request that was given up.
        runtime.shutdown_background();
        finished
    }

    async fn until_signalled(
        &self,
        engine: Engine,
        follow: impl FnMut(Progress<'_>),
    ) -> Result<Finished, RunError> {
        let mut interrupted = signal(SignalKind::interrupt()).map_err(RunError::Start)?;
        let mut terminated = signal(SignalKind::terminate()).map_err(RunError::Start)?;
        let interrupt = CancellationToken::new();
        let signalled = async {
            tokio::select! {
                _ = interrupted.recv() => {}
                _ = terminated.recv() => {}
            }
            interrupt.cancel();
            pending::<Infallible>().await
        };
        tokio::select! {
            finished = self.to_the_end(engine, &interrupt, follow) => Ok(finished?),
            never = signalled => match never {},
        }
    }

    async fn to_the_end(
        &self,
        mut engine: Engine,
        interrupt: &CancellationToken,
        mut follow: impl FnMut(Progress<'_>),
    ) -> Result<Finished, ResumeError> {
        let (mut entries, mut notes) = (0, 0);
        let mut follow = |engine: &Engine| {
            follow(Progress {
                entries: &engine.record().entries()[entries..],
                notes: &engine.notes()[notes..],
            });
            entries = engine.record().entries().len();
            notes = engine.notes().len();
        };
        loop {
            let step = engine.next_step();
            follow(&engine);
            let effect = match step {
                Step::Effect(effect) => effect,
                Step::Finished(finished) => return Ok(finished),
            };
            let begun = Instant::now();
            let Ok(outcome) = self.perform(&effect, interrupt).await else {
                let finished = engine.cancel();
                follow(&engine);
                return Ok(finished);
            };
            engine.resume(effect.id, outcome, begun.elapsed())?;
        }
    }

    /// Performs one effect. This is the one place where a request becomes an
    /// outcome, with an arm for each kind.
    async fn perform(
        &self,
        effect: &Effect,
        interrupt: &CancellationToken,
    ) -> Result<Outcome, Interrupted> {
        match &effect.request {
            Request::Exec(request) => {
                let end = self.exec.perform(request, effect.limit, interrupt).await?;
                Ok(Outcome::Exec(end))
            }
            Request::Child => Ok(not_built(effect, "a child run")),
            Request::Rest(request) => {
                let end = self.rest.perform(request, interrupt).await?;
                Ok(Outcome::Rest(end))
            }
        }
    }
}

/// Returns the outcome of an effect that this host does not perform yet
/// (caramel-oxide#203).
fn not_built(effect: &Effect, what: &str) -> Outcome {
    let reason = format!("{}: caramel-oxide does not yet perform {what}", effect.tool);
    Outcome::Raised {
        signal: COMMAND_ERROR.to_owned(),
        output: reason.into_bytes(),
    }
}
