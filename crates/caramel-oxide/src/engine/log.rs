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

//! The steps a run has taken, in the order they ended (srd023-the-run R3.1).

use std::time::Duration;

use super::{duration, signal};

/// The label of the step that holds a run's request.
pub const SEED: &str = "seed";

/// How the core says a step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decided {
    /// The signal it raised, or `None` for `CommandError`.
    pub signal: Option<String>,
    /// Its output. A step that could not run has the reason here.
    pub output: Vec<u8>,
    /// Whether the tool holds its output to be JSON. A join writes such an
    /// output a second time, as the value it is (srd023-the-run R6.5).
    pub json: bool,
    /// What went wrong, for `CommandError`. It is the output too, unless that
    /// is what a program wrote, or nothing (srd024-the-tool-kinds R1.9, R1.10).
    /// It is for a join and for the run's lines on standard error, and for a
    /// child without an output of its own for those lines alone (R4.5 there).
    pub error: Option<String>,
}

impl Decided {
    /// Returns the end of a step that raised `signal` with a text.
    pub(super) fn raised(signal: &str, output: impl Into<Vec<u8>>) -> Self {
        Self {
            signal: Some(signal.to_owned()),
            output: output.into(),
            json: false,
            error: None,
        }
    }

    /// Returns the end of a step that raised `signal` with JSON.
    pub(super) fn json(signal: &str, output: impl Into<Vec<u8>>) -> Self {
        Self {
            json: true,
            ..Self::raised(signal, output)
        }
    }

    /// Returns the same end with the reason for it, which the run's reader is
    /// told when the step has no output.
    pub(super) fn because(self, reason: impl Into<String>) -> Self {
        Self {
            error: Some(reason.into()),
            ..self
        }
    }

    /// Returns the end of a step that could not run, for the reason given.
    pub(super) fn failed(reason: impl Into<String>) -> Self {
        let error = reason.into();
        Self::broken(error.clone(), error)
    }

    /// Returns the end of a step that the host ended at its time limit.
    pub(super) fn timed_out(name: &str, limit: Duration) -> Self {
        let error = format!("timeout executing {name} after {}", duration::write(limit));
        Self::broken(format!("timeout: {name}"), error)
    }

    /// Returns the end of a step that went wrong, with another output than the
    /// reason for it.
    pub(super) fn broken(output: impl Into<Vec<u8>>, error: impl Into<String>) -> Self {
        Self {
            signal: None,
            output: output.into(),
            json: false,
            error: Some(error.into()),
        }
    }
}

/// One finished step: what ran, how it ended, and what it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogStep {
    /// The tool's name, `for_each.join` for a join, or `seed` for the request.
    pub tool: String,
    /// The transition's label, when it has one.
    pub label: Option<String>,
    /// The signal the step ended with.
    pub signal: String,
    /// The step's output. It is bytes, because a program's output need not be
    /// UTF-8 and reaches the next program, and the report, unchanged
    /// (srd024-the-tool-kinds R1.6).
    pub output: Vec<u8>,
}

/// The log of a run's steps, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepLog {
    steps: Vec<LogStep>,
    element: Option<LogStep>,
    given: Option<LogStep>,
}

impl StepLog {
    /// Creates the log of a run with `request`, which a step `seed` holds, an
    /// empty one too (srd023-the-run R1.4).
    #[must_use]
    pub fn new(request: Option<&[u8]>) -> Self {
        let mut log = Self::default();
        if let Some(bytes) = request {
            log.push(LogStep {
                tool: SEED.to_owned(),
                label: Some(SEED.to_owned()),
                signal: signal::SEED.to_owned(),
                output: bytes.to_owned(),
            });
        }
        log
    }

    /// Adds a step that has ended.
    pub fn push(&mut self, step: LogStep) {
        self.steps.push(step);
    }

    /// Binds the element a `for_each` runs its action for, in place of the one
    /// before it, or no element once the loop has ended (srd023-the-run R6.1).
    /// A label addresses it as it does a step, and it is never the last one.
    pub fn bind(&mut self, element: Option<LogStep>) {
        self.element = element;
    }

    /// Gives the next tool a message of its own in place of the last step's
    /// output, or takes it back: the arguments of the call that a model makes
    /// (srd023-the-run R9.2). No label addresses it.
    pub(super) fn give(&mut self, message: Option<LogStep>) {
        self.given = message;
    }

    /// Returns the newest step `label` addresses, by its label or its tool's
    /// name, and, with `signal`, only one that ended with it.
    #[must_use]
    pub fn newest(&self, label: &str, signal: Option<&str>) -> Option<&LogStep> {
        let mut newest_first = self.element.iter().chain(self.steps.iter().rev());
        newest_first.find(|step| {
            (step.label.as_deref() == Some(label) || step.tool == label)
                && signal.is_none_or(|signal| step.signal == signal)
        })
    }

    /// Returns the step that ended last, whose output is the message the next
    /// tool gets, or the one that stands in its place.
    #[must_use]
    pub fn last(&self) -> Option<&LogStep> {
        self.given.as_ref().or(self.steps.last())
    }

    /// Returns every step, oldest first.
    #[must_use]
    pub fn steps(&self) -> &[LogStep] {
        &self.steps
    }
}
