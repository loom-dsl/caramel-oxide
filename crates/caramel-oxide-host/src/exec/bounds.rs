// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What ends an effect before its program does.

use std::time::Duration;

use tokio::time::{Instant, sleep_until};
use tokio_util::sync::CancellationToken;

/// Why the host ended a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stopped {
    /// The time limit was reached.
    AtLimit,
    /// The command was interrupted.
    Interrupted,
}

/// The time limit of an effect and the command's interrupt.
#[derive(Debug)]
pub(super) struct Bounds<'a> {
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

    /// Waits until one of them is reached.
    pub async fn reached(&self) -> Stopped {
        tokio::select! {
            biased;
            () = self.interrupt.cancelled() => Stopped::Interrupted,
            () = sleep_until(self.deadline) => Stopped::AtLimit,
        }
    }
}
