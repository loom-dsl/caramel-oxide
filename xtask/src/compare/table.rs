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

//! The result: a row for each word of the release, and what else a reader needs
//! to trust the rows, as Markdown.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Duration;

use super::pairing::{Compared, Subject};
use super::suite::Outcome;
use super::taken_out;

/// What one test of the suite gave on both engines.
#[derive(Debug)]
pub struct Tested {
    pub name: String,
    pub first: Outcome,
    /// None where the second engine was not asked, because no chosen word ran on
    /// the first.
    pub second: Option<Outcome>,
    pub compared: Vec<Compared>,
}

impl Tested {
    /// How the test ended on both engines, when it ended otherwise on the second.
    fn ended_otherwise(&self) -> Option<(&Outcome, &Outcome)> {
        let (first, second) = (&self.first, self.second.as_ref()?);
        (std::mem::discriminant(first) != std::mem::discriminant(second)).then_some((first, second))
    }

    /// What counts for a word or a profile: all but a check that one engine alone
    /// was asked for, in a test that ended otherwise.
    ///
    /// Such a test stopped before the check, at something else, and the table lists
    /// it. In a test that ended alike nothing else shows the missing check, so there
    /// it counts.
    fn counted(&self) -> impl Iterator<Item = &Compared> {
        let stopped = self.ended_otherwise().is_some();
        self.compared
            .iter()
            .filter(move |one| !(stopped && one.only_checked && one.alone))
    }
}

/// What one word came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every run that was compared is the same, and there was at least one.
    Same {
        runs: usize,
        /// How many requests to a model they sent, on one engine.
        requests: usize,
    },
    Different {
        runs: usize,
        requests: usize,
        different: usize,
        test: String,
        first: String,
    },
    NotRun {
        reason: String,
    },
}

/// The whole result of a comparison.
pub struct Table {
    pub release: String,
    pub engines: [String; 2],
    /// The time of all tests on each engine, added up.
    pub took: [Duration; 2],
    pub jobs: usize,
    pub rows: BTreeMap<String, Verdict>,
    pub tested: Vec<Tested>,
}

/// Judges one word by every run of it.
///
/// A check of a word's profile can show a difference, and it is no run of the
/// word. `why_not` says why the suite started none.
pub fn judge(word: &str, tested: &[Tested], why_not: impl Fn() -> String) -> Verdict {
    let subject = Subject::Word(word.to_owned());
    let (mut runs, mut requests, mut different, mut first) = (0, 0, 0, None);
    for test in tested {
        for compared in test.counted().filter(|one| one.subject == subject) {
            runs += usize::from(!compared.only_checked);
            requests += compared.requests;
            if let Some(difference) = &compared.difference {
                different += 1;
                first.get_or_insert((&test.name, difference));
            }
        }
    }
    match first {
        Some((test, first)) => Verdict::Different {
            runs,
            requests,
            different,
            test: test.clone(),
            first: first.clone(),
        },
        None if runs > 0 => Verdict::Same { runs, requests },
        None => Verdict::NotRun { reason: why_not() },
    }
}

impl Table {
    /// How many words differ.
    pub fn different(&self) -> usize {
        self.count(|verdict| matches!(verdict, Verdict::Different { .. }))
    }

    /// The tests that ended otherwise on the second engine, with both outcomes.
    /// What a word writes is in no record, and the suite's own assertions hold it.
    pub fn ended_otherwise(&self) -> Vec<(&str, &Outcome, &Outcome)> {
        self.tested
            .iter()
            .filter_map(|test| {
                let (first, second) = test.ended_otherwise()?;
                Some((test.name.as_str(), first, second))
            })
            .collect()
    }

    fn count(&self, of: impl Fn(&Verdict) -> bool) -> usize {
        self.rows.values().filter(|verdict| of(verdict)).count()
    }

    /// The differences in profiles that tests wrote themselves: test, profile,
    /// and difference.
    pub fn other_profiles(&self) -> Vec<(&str, &Subject, &str)> {
        self.tested
            .iter()
            .flat_map(|test| test.counted().map(|one| (test.name.as_str(), one)))
            .filter(|(_, one)| matches!(one.subject, Subject::Profile(_)))
            .filter_map(|(test, one)| Some((test, &one.subject, one.difference.as_deref()?)))
            .collect()
    }

    /// Writes the result as Markdown.
    ///
    /// # Errors
    ///
    /// Returns an error when `text` takes no more, which a `String` always does.
    pub fn markdown(&self, text: &mut String) -> std::fmt::Result {
        let [first, second] = &self.engines;
        writeln!(text, "# The words of {} on two engines\n", self.release)?;
        for (engine, took) in self.engines.iter().zip(self.took) {
            writeln!(
                text,
                "- {engine}: the suite's tests took {} added up, {} at a time",
                minutes(took),
                self.jobs
            )?;
        }
        writeln!(
            text,
            "- {} words: {} the same, {} different, {} not run\n",
            self.rows.len(),
            self.count(|verdict| matches!(verdict, Verdict::Same { .. })),
            self.different(),
            self.count(|verdict| matches!(verdict, Verdict::NotRun { .. }))
        )?;
        writeln!(
            text,
            "| word | result | runs compared | requests to a model | first difference, or why not run |"
        )?;
        writeln!(text, "| --- | --- | --- | --- | --- |")?;
        for (word, verdict) in &self.rows {
            let (result, runs, requests, why) = match verdict {
                Verdict::Same { runs, requests } => ("the same", *runs, *requests, String::new()),
                Verdict::Different {
                    runs,
                    requests,
                    different,
                    test,
                    first,
                } => (
                    "different",
                    *runs,
                    *requests,
                    format!("{test}, {first} ({different} of its runs differ)"),
                ),
                Verdict::NotRun { reason } => ("not run", 0, 0, reason.clone()),
            };
            writeln!(
                text,
                "| {word} | {result} | {runs} | {requests} | {} |",
                cell(&why)
            )?;
        }

        let others = self.other_profiles();
        if !others.is_empty() {
            writeln!(text, "\n## Profiles of the suite's own that differ\n")?;
            for (test, profile, difference) in others {
                writeln!(text, "- {test}, `{profile}`: {difference}")?;
            }
        }
        let otherwise = self.ended_otherwise();
        if !otherwise.is_empty() {
            writeln!(text, "\n## Tests that ended otherwise on {second}\n")?;
            for (test, on_first, on_second) in otherwise {
                writeln!(
                    text,
                    "- {test}: {} on {first}, {} on {second}",
                    said(on_first),
                    said(on_second)
                )?;
            }
        }
        writeln!(text, "\n## Tests that fail on {first} too\n")?;
        self.list(text, |outcome| match outcome {
            Outcome::Failed(reason) => Some(reason),
            _ => None,
        })?;
        writeln!(text, "\n## Tests that did not run, or not to their end\n")?;
        self.list(text, |outcome| match outcome {
            Outcome::NotRun(reason) => Some(reason),
            _ => None,
        })?;
        writeln!(text, "\n## What was taken out before the comparison\n")?;
        for (sign, reason) in taken_out::listed() {
            writeln!(text, "- `{sign}`: {reason}")?;
        }
        Ok(())
    }

    /// The tests whose outcome on the first engine has a reason, under each
    /// reason.
    fn list(
        &self,
        text: &mut String,
        of: impl Fn(&Outcome) -> Option<&String>,
    ) -> std::fmt::Result {
        let mut by_reason: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for test in &self.tested {
            if let Some(reason) = of(&test.first) {
                by_reason
                    .entry(without_place(reason))
                    .or_default()
                    .push(&test.name);
            }
        }
        if by_reason.is_empty() {
            writeln!(text, "None.")?;
        }
        for (reason, tests) in by_reason {
            writeln!(text, "- {reason} ({}): {}", tests.len(), tests.join(", "))?;
        }
        Ok(())
    }
}

/// A reason without the place in the suite's source that a Go test puts before
/// it, so that the same reason is one entry.
pub fn without_place(reason: &str) -> &str {
    match reason.split_once(": ") {
        Some((place, rest)) if place.contains(".go:") => rest,
        _ => reason,
    }
}

fn said(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Passed => "passed".to_owned(),
        Outcome::Failed(reason) => format!("failed ({reason})"),
        Outcome::NotRun(reason) => format!("not run ({reason})"),
    }
}

fn minutes(time: Duration) -> String {
    format!("{} min {} s", time.as_secs() / 60, time.as_secs() % 60)
}

/// A text that does not end its cell.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}
