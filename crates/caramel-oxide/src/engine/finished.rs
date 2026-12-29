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

//! A run that has ended, with everything a command prints of it
//! (srd023-the-run R2).

use std::fmt;

use super::chat::Tokens;
use super::json;

/// The most bytes of a summary that a report holds (srd023-the-run R2.1).
const REPORT_MAX: usize = 1_048_576;

/// What stands in place of the end of a longer one.
const CUT: &[u8] = b"... [terminal summary truncated]";

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// `succeeded`, the one status that is no failure.
    Succeeded,
    /// `failed`.
    Failed,
    /// `budget_exceeded`.
    BudgetExceeded,
    /// `cancelled`: the host stopped the run (srd023-the-run R4.9).
    Cancelled,
}

impl Status {
    const ALL: [Self; 4] = [
        Self::Succeeded,
        Self::Failed,
        Self::BudgetExceeded,
        Self::Cancelled,
    ];

    /// Reads a state's `run_status`.
    pub(super) fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|status| status.word() == word)
    }

    fn word(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::BudgetExceeded => "budget_exceeded",
            Self::Cancelled => "cancelled",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// Something a run says to its reader on standard error while it goes on
/// (srd023-the-run R2.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// A step ended with `CommandError`.
    Failed {
        /// The tool, as the run's log names it.
        tool: String,
        /// Its output, or the reason there is none.
        output: Vec<u8>,
    },
    /// A transition reports a field of its step's output (srd023-the-run R5.3).
    Reported {
        /// The transition's label, when it has one.
        label: Option<String>,
        /// The path of the field.
        path: String,
        /// Its value, as text.
        value: String,
    },
}

/// Writes the line for standard error, without the newline at its end.
impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed { tool, output } => write!(f, "{tool} failed: {}", json::text(output)),
            Self::Reported { label, path, value } => {
                if let Some(label) = label {
                    write!(f, "{label} ")?;
                }
                write!(f, "{path}: {value}")
            }
        }
    }
}

/// The step a run ended with, for the line that says where it failed
/// (srd023-the-run R2.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastStep {
    /// The tool, as the run's log names it.
    pub tool: String,
    /// The state the step ran from.
    pub state: String,
    /// The signal it ended with.
    pub signal: String,
    /// The state it led to.
    pub next: String,
    /// Its output, or the reason there is none.
    pub output: Vec<u8>,
}

/// A run that has ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// How it ended.
    pub status: Status,
    /// The state it ended in.
    pub state: String,
    /// How many iterations it took (srd023-the-run R4.4).
    pub iterations: u64,
    /// The tokens its model took, none for a run without one
    /// (srd023-the-run R9.7).
    pub tokens: Tokens,
    /// The run's summary, whole, and empty for a run without one
    /// (srd023-the-run R5.1).
    pub summary: Vec<u8>,
    /// What it said to its reader, in order. [`Engine::notes`] has each one as
    /// soon as it is said.
    ///
    /// [`Engine::notes`]: super::Engine::notes
    pub notes: Vec<Note>,
    /// Its last step, unless none ran.
    pub last: Option<LastStep>,
}

impl Finished {
    /// Returns the run's report, which is all that goes to standard output: the
    /// summary and one newline, or nothing for an empty one. A longer summary
    /// than a report holds is cut (srd023-the-run R2.1).
    #[must_use]
    pub fn report(&self) -> Vec<u8> {
        let mut report = self.summary.clone();
        if report.len() > REPORT_MAX {
            report.truncate(REPORT_MAX - CUT.len());
            report.extend_from_slice(CUT);
        }
        if !report.is_empty() {
            report.push(b'\n');
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::{Finished, REPORT_MAX, Status, Tokens};

    fn finished(summary: &[u8]) -> Finished {
        Finished {
            status: Status::Succeeded,
            state: "Done".to_owned(),
            iterations: 1,
            tokens: Tokens::default(),
            summary: summary.to_owned(),
            notes: Vec::new(),
            last: None,
        }
    }

    #[test]
    fn the_report_is_the_summary_and_one_newline() {
        assert_eq!(finished(b"").report(), b"");
        assert_eq!(finished(b"a\xff").report(), b"a\xff\n");
        assert_eq!(finished(b"a\n\n").report(), b"a\n\n\n");
    }

    #[test]
    fn a_long_summary_is_cut_to_the_most_a_report_holds() {
        let whole = finished(&vec![b'x'; REPORT_MAX]).report();
        assert_eq!(whole.len(), REPORT_MAX + 1);
        assert!(whole.ends_with(b"xx\n"));
        let cut = finished(&vec![b'x'; REPORT_MAX + 1]).report();
        assert_eq!(cut.len(), REPORT_MAX + 1);
        assert!(cut.ends_with(b"xx... [terminal summary truncated]\n"));
    }

    #[test]
    fn a_status_is_read_as_it_is_written() {
        for status in Status::ALL {
            assert_eq!(Status::parse(&status.to_string()), Some(status));
        }
        assert_eq!(Status::parse("suspended"), None);
    }
}
