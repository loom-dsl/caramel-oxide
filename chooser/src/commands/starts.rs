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

//! What the log's starts add up to, for each word on each engine.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::path::Path;
use std::str::FromStr;

use caramel_oxide_chooser::Engine;
use caramel_oxide_chooser::log::{Chooser, Exit, Log, Start};

/// A time to count from, in the form the log has it, so that the two compare as
/// texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Since(String);

/// Which row of the table a start is in.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Kind {
    by: By,
    engine: Engine,
    word: String,
}

/// What started a word. The words that a word starts are more than those that
/// somebody asked for, and they say nothing of how often that was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum By {
    /// A person, or a skill for one.
    Person,
    Word,
}

/// What the starts of one kind add up to.
#[derive(Debug, Default)]
struct Sum {
    not_zero: usize,
    named: usize,
    milliseconds: Vec<u64>,
}

/// The form of a time in UTC without the fraction of the second, each digit a 0.
const FORM: &str = "0000-00-00T00:00:00";

const HEAD: &str = "\
| started by | engine | word | starts | exit not 0 | named by a person | median | longest |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |";

const NOTE: &str = "\
`exit not 0` counts the starts that ended with another status than 0 or by a signal. A word that is
right to refuse exits with 2, so such a start need not be a fault. `named by a person` counts those
for which a person named the engine.";

impl FromStr for Since {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let normal = || {
            let time = text.strip_suffix('Z')?;
            let (second, fraction) = time.split_once('.').unwrap_or((time, "0"));
            let zeros: String = second
                .chars()
                .map(|one| if one.is_ascii_digit() { '0' } else { one })
                .collect();
            let digits = fraction.bytes().all(|byte| byte.is_ascii_digit());
            (zeros == FORM && digits).then(|| format!("{second}.{fraction:0<3.3}Z"))
        };
        let wrong = || "a time is in UTC, as 2026-12-03T14:00:00Z".to_owned();
        normal().map(Self).ok_or_else(wrong)
    }
}

impl fmt::Display for By {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Person => "a person",
            Self::Word => "a word",
        })
    }
}

impl Kind {
    fn of(start: &Start) -> Self {
        let begun = &start.begun;
        Self {
            by: match begun.chosen_by {
                Chooser::Repository | Chooser::Person => By::Person,
                Chooser::Word => By::Word,
            },
            engine: begun.engine,
            word: word(begun.profile.as_deref()),
        }
    }
}

impl Sum {
    fn add(&mut self, start: &Start) {
        self.not_zero += usize::from(start.exit != Exit::Status(0));
        self.named += usize::from(start.begun.chosen_by == Chooser::Person);
        self.milliseconds.push(start.milliseconds);
    }

    /// Returns the median and the longest of the times.
    fn times(&self) -> (u64, u64) {
        let mut times = self.milliseconds.clone();
        times.sort_unstable();
        let half = times.len() / 2;
        let middle = &times[(times.len() - 1) / 2..=half];
        let median = middle.iter().sum::<u64>() / middle.len() as u64;
        (median, times[times.len() - 1])
    }
}

/// Returns the name of the word: the directory that its profile lies in.
fn word(profile: Option<&str>) -> String {
    let Some(profile) = profile else {
        return "(no profile)".to_owned();
    };
    let directory = Path::new(profile).parent().and_then(Path::file_name);
    directory.map_or_else(
        || profile.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Sums up the log at `path`, from a time on when one is named, as Markdown.
///
/// # Errors
///
/// Returns no error: writing to a text cannot fail.
pub fn sum_up(path: &Path, log: &Log, since: Option<&Since>) -> Result<String, fmt::Error> {
    let counts = |start: &&Start| since.is_none_or(|since| start.begun.time >= since.0);
    let mut kinds: BTreeMap<Kind, Sum> = BTreeMap::new();
    let mut all = [0; 2];
    for start in log.starts.iter().filter(counts) {
        let kind = Kind::of(start);
        all[kind.by as usize] += 1;
        kinds.entry(kind).or_default().add(start);
    }
    let [persons, words] = all;
    let mut said = format!(
        "The log, {}, holds {} starts",
        path.display(),
        persons + words
    );
    if let Some(Since(time)) = since {
        write!(said, " from {time} on")?;
    }
    write!(
        said,
        ": {persons} by a person or a skill, and {words} by a word."
    )?;
    if log.unreadable > 0 {
        write!(said, " {} of its lines are no start.", log.unreadable)?;
    }
    if kinds.is_empty() {
        return Ok(said);
    }
    write!(said, "\n\n{HEAD}\n")?;
    for (Kind { by, engine, word }, sum) in &kinds {
        let (starts, (median, longest)) = (sum.milliseconds.len(), sum.times());
        let (not_zero, named) = (sum.not_zero, sum.named);
        writeln!(
            said,
            "| {by} | {engine} | {word} | {starts} | {not_zero} | {named} | {} | {} |",
            seconds(median),
            seconds(longest)
        )?;
    }
    write!(said, "\n{NOTE}")?;
    Ok(said)
}

fn seconds(milliseconds: u64) -> String {
    format!("{}.{:03} s", milliseconds / 1000, milliseconds % 1000)
}
