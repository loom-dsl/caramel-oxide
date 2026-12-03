// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The steps a run has taken, in the order they ended (srd023-the-run R3.1).

/// The label of the step that holds a run's request.
pub const SEED: &str = "seed";

/// How the core says a step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decided {
    /// The signal it raised, or `None` for `CommandError`.
    pub signal: Option<String>,
    /// Its output. A step that could not run has the reason here.
    pub output: Vec<u8>,
    /// Why it failed, when its output is empty because a program left none. It
    /// is for the run's lines on standard error and for nothing else
    /// (srd024-the-tool-kinds R1.9).
    pub reason: Option<String>,
}

impl Decided {
    /// Returns the end of a step that raised `signal`.
    pub(super) fn raised(signal: &str, output: impl Into<Vec<u8>>) -> Self {
        Self {
            signal: Some(signal.to_owned()),
            output: output.into(),
            reason: None,
        }
    }

    /// Returns the end of a step that could not run, for the reason given.
    pub(super) fn failed(reason: impl Into<Vec<u8>>) -> Self {
        Self {
            signal: None,
            output: reason.into(),
            reason: None,
        }
    }

    /// Returns the end of a step whose program left no output, for the reason
    /// given.
    pub(super) fn silent(reason: String) -> Self {
        Self {
            signal: None,
            output: Vec::new(),
            reason: Some(reason),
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
}

impl StepLog {
    /// Creates the log of a run with `request`, which a step `seed` holds
    /// unless it is empty (srd023-the-run R1.4).
    #[must_use]
    pub fn new(request: Option<&[u8]>) -> Self {
        let mut log = Self::default();
        if let Some(bytes) = request.filter(|bytes| !bytes.is_empty()) {
            log.push(LogStep {
                tool: SEED.to_owned(),
                label: Some(SEED.to_owned()),
                signal: "Seed".to_owned(),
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
    /// tool gets.
    #[must_use]
    pub fn last(&self) -> Option<&LogStep> {
        self.steps.last()
    }

    /// Returns every step, oldest first.
    #[must_use]
    pub fn steps(&self) -> &[LogStep] {
        &self.steps
    }
}
