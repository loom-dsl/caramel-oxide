// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What ends an effect before it has come to its own end.

use std::future::Future;
use std::time::Duration;

use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

/// Why the host ended an effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    /// The time limit was reached.
    AtLimit,
    /// The command was interrupted.
    Interrupted,
}

/// The time limit of an effect and the command's interrupt.
#[derive(Debug)]
pub(crate) struct Bounds<'a> {
    deadline: Instant,
    interrupt: &'a CancellationToken,
}

impl<'a> Bounds<'a> {
    /// Returns the bounds of an effect that begins now.
    pub fn new(limit: Duration, interrupt: &'a CancellationToken) -> Self {
        Self {
            deadline: Instant::now() + limit,
            interrupt,
        }
    }

    /// Refuses to start a process once the command is interrupted.
    pub fn check(&self) -> Result<(), Stopped> {
        if self.interrupt.is_cancelled() {
            return Err(Stopped::Interrupted);
        }
        Ok(())
    }

    /// Waits for the end of `work`, unless one of them is reached before it.
    pub async fn within<T>(&self, work: impl Future<Output = T>) -> Result<T, Stopped> {
        tokio::select! {
            biased;
            stopped = self.reached() => Err(stopped),
            done = work => Ok(done),
        }
    }

    /// Waits until one of them is reached.
    async fn reached(&self) -> Stopped {
        tokio::select! {
            biased;
            () = self.interrupt.cancelled() => Stopped::Interrupted,
            () = sleep_until(self.deadline) => Stopped::AtLimit,
        }
    }
}
