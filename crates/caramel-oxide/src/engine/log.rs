// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The steps a run has taken, in the order they ended (srd023-the-run R3.1).

/// The label of the step that holds a run's request.
pub const SEED: &str = "seed";

/// One finished step: what ran, how it ended, and what it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogStep {
    /// The tool's name, `for_each.join` for a join, or `seed` for the request.
    pub tool: String,
    /// The transition's label, when it has one.
    pub label: Option<String>,
    /// The signal the step ended with.
    pub signal: String,
    /// The step's output, as the text it is.
    pub output: String,
}

impl LogStep {
    /// Returns the name a message from this step gives as its source.
    #[must_use]
    pub fn source(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.tool)
    }
}

/// The log of a run's steps, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepLog {
    steps: Vec<LogStep>,
}

impl StepLog {
    /// Creates the log of a run with `request`, which a step `seed` holds
    /// unless it is empty (srd023-the-run R1.4).
    #[must_use]
    pub fn new(request: Option<&str>) -> Self {
        let mut log = Self::default();
        if let Some(text) = request.filter(|text| !text.is_empty()) {
            log.push(LogStep {
                tool: SEED.to_owned(),
                label: Some(SEED.to_owned()),
                signal: "Seed".to_owned(),
                output: text.to_owned(),
            });
        }
        log
    }

    /// Adds a step that has ended.
    pub fn push(&mut self, step: LogStep) {
        self.steps.push(step);
    }

    /// Removes the newest step, as the element a `for_each` bound.
    pub fn pop(&mut self) -> Option<LogStep> {
        self.steps.pop()
    }

    /// Returns the newest step `label` addresses, by its label or its tool's
    /// name, and, with `signal`, only one that ended with it.
    #[must_use]
    pub fn newest(&self, label: &str, signal: Option<&str>) -> Option<&LogStep> {
        self.steps.iter().rev().find(|step| {
            (step.label.as_deref() == Some(label) || step.tool == label)
                && signal.is_none_or(|signal| step.signal == signal)
        })
    }

    /// Returns the step that ended last.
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
