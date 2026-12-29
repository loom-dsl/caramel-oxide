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

//! The record of a run: each transition, each step, and the end, in order
//! (srd023-the-run R7).
//!
//! It holds no input, no output, and no time, so one machine with the same
//! results has the same record on any host, and no credential is in it. An
//! [`Entry`] is written as one JSON object on one line, by its [`Display`]
//! alone, so it goes to whatever the caller writes text to.
//!
//! [`Display`]: fmt::Display

use std::fmt;

use super::finished::Status;
use super::json;

/// One entry of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A transition was taken, and its action begins.
    Transition {
        /// The state it leaves.
        state: String,
        /// The signal it leaves on.
        signal: String,
        /// The tool it runs. A transition that runs none, or one for each
        /// element by the element's kind, has none.
        tool: Option<String>,
        /// Its label, when it has one.
        label: Option<String>,
        /// The state it leads to.
        next: String,
    },
    /// A step ended.
    Step {
        /// The tool it ran, or `for_each.join` for the join of a `for_each`.
        tool: String,
        /// Its label, when it has one.
        label: Option<String>,
        /// The signal it ended with.
        signal: String,
        /// The number of its element, counted from 0, when it is one of a
        /// `for_each`.
        index: Option<usize>,
    },
    /// The run ended.
    End {
        /// The state it ended in.
        state: String,
        /// How it ended.
        status: Status,
        /// How many iterations it took.
        iterations: u64,
    },
}

/// Writes the entry as a JSON object on one line, without the newline at its
/// end: `type` first, a tool or a label that is none as null, and `index` only
/// for an element's step.
impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let or_null = |text: &Option<String>| text.as_deref().map_or("null".into(), json::quoted);
        match self {
            Self::Transition {
                state,
                signal,
                tool,
                label,
                next,
            } => write!(
                f,
                r#"{{"type":"transition","state":{},"signal":{},"tool":{},"label":{},"next":{}}}"#,
                json::quoted(state),
                json::quoted(signal),
                or_null(tool),
                or_null(label),
                json::quoted(next)
            ),
            Self::Step {
                tool,
                label,
                signal,
                index,
            } => {
                write!(
                    f,
                    r#"{{"type":"step","tool":{},"label":{},"signal":{}"#,
                    json::quoted(tool),
                    or_null(label),
                    json::quoted(signal)
                )?;
                if let Some(index) = index {
                    write!(f, r#","index":{index}"#)?;
                }
                f.write_str("}")
            }
            Self::End {
                state,
                status,
                iterations,
            } => write!(
                f,
                r#"{{"type":"end","state":{},"status":"{status}","iterations":{iterations}}}"#,
                json::quoted(state)
            ),
        }
    }
}

/// The record of a run, which grows with it and is complete whenever the engine
/// waits for a result.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    entries: Vec<Entry>,
}

impl Record {
    /// Returns the entries, oldest first. A host that writes them as they come
    /// keeps how many it has written, for no entry changes.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub(super) fn push(&mut self, entry: Entry) {
        self.entries.push(entry);
    }
}

/// Writes the record as JSON Lines, each entry's line with its newline.
impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.entries
            .iter()
            .try_for_each(|entry| writeln!(f, "{entry}"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Record, Status};

    #[test]
    fn an_entry_is_one_json_object_on_one_line() {
        let mut record = Record::default();
        let text = |text: &str| text.to_owned();
        record.push(Entry::Transition {
            state: text("A"),
            signal: text("Seed"),
            tool: None,
            label: None,
            next: text("B"),
        });
        record.push(Entry::Step {
            tool: text("say"),
            label: Some(text("a \"label\"")),
            signal: text("Said"),
            index: Some(0),
        });
        record.push(Entry::End {
            state: text("B"),
            status: Status::BudgetExceeded,
            iterations: 2,
        });
        assert_eq!(
            record.to_string(),
            concat!(
                r#"{"type":"transition","state":"A","signal":"Seed","tool":null,"label":null,"next":"B"}"#,
                "\n",
                r#"{"type":"step","tool":"say","label":"a \"label\"","signal":"Said","index":0}"#,
                "\n",
                r#"{"type":"end","state":"B","status":"budget_exceeded","iterations":2}"#,
                "\n"
            )
        );
    }
}
