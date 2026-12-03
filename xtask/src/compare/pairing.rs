// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which run of one engine is compared with which run of the other, and what
//! differs between two runs.
//!
//! The runs of one test are compared with each other and with no other test's.
//! Within a test the order of the runs says little, because some tests go through
//! a Go map and some start runs side by side. So two runs belong together when
//! they run the same word with the same request in the same directory. Where a
//! test does that more than once, a run goes first to one that did the same
//! ([`pair`]). What is left over then differs, and goes to the run that is most
//! like it, so that the difference shown is the smallest one.

use std::fmt;
use std::path::Path;

use super::engine::Transition;
use super::record::{Exit, Run};
use super::taken_out::Circumstances;

const PROFILE: &str = "--profile";
const DIRECTORY: &str = "--directory";
const CHECK_ONLY: &str = "--validate-config";

/// What the last line of standard error begins with when a run came to its end.
const ENDED: &str = "final machine state: ";

/// How many characters of a text a difference shows.
const SHOWN: usize = 160;

/// What an engine was started for.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    /// A word of the release, by its name.
    Word(String),
    /// A profile that a test wrote itself, by its path.
    Profile(String),
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Word(name) => f.write_str(name),
            Self::Profile(path) => f.write_str(path),
        }
    }
}

/// A run with what differs between two runs of one engine taken out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparable {
    pub subject: Subject,
    /// Whether the engine only checked the profile and ran nothing
    /// (`--validate-config`).
    pub only_checked: bool,
    request: Option<String>,
    directory: String,
    did: Did,
}

/// What a run did, as far as it is compared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Did {
    /// None for a run that made no transition. agent-kernel writes a trace for a
    /// profile that it only checks or refuses, and caramel-oxide writes a record
    /// for a run alone.
    transitions: Option<Vec<Transition>>,
    report: String,
    ending: Vec<String>,
    exit: Option<Exit>,
}

impl Comparable {
    /// Prepares a run for the comparison. Returns none for a start of the engine
    /// that names no profile, as `--version`, which each engine answers with its
    /// own name.
    pub fn new(run: Run, words: &[String], here: &Circumstances) -> Option<Self> {
        let profile = Path::new(run.started.value(PROFILE)?);
        let directory = run
            .started
            .value(DIRECTORY)
            .unwrap_or(&run.started.directory);
        Some(Self {
            subject: subject(profile, words, here),
            only_checked: run.started.has(CHECK_ONLY),
            directory: here.take_out(directory),
            request: run
                .started
                .request
                .as_deref()
                .map(|text| here.take_out(text)),
            did: Did {
                transitions: run.transitions.filter(|made| !made.is_empty()),
                report: here.take_out(&run.report),
                ending: run.ending,
                exit: run.exit,
            },
        })
    }

    fn asked_the_same(&self, other: &Self) -> bool {
        self.request == other.request && self.directory == other.directory
    }

    fn is_of_one_kind(&self, other: &Self) -> bool {
        self.subject == other.subject && self.only_checked == other.only_checked
    }

    /// How much of a run is the same in another, the more telling parts first.
    fn likeness(&self, other: &Self) -> [bool; 4] {
        [
            self.asked_the_same(other),
            self.did.transitions == other.did.transitions,
            self.did.report == other.did.report,
            self.did.exit == other.did.exit,
        ]
    }
}

/// The word a profile is, by its path: the release and each copy that a test
/// makes hold it as agents/<word>/profile.yaml.
fn subject(profile: &Path, words: &[String], here: &Circumstances) -> Subject {
    let word = profile.parent().and_then(Path::file_name);
    let agents = profile
        .parent()
        .and_then(Path::parent)
        .and_then(Path::file_name);
    match word.map(|name| name.to_string_lossy().into_owned()) {
        Some(name) if agents == Some("agents".as_ref()) && words.contains(&name) => {
            Subject::Word(name)
        }
        _ => Subject::Profile(here.take_out(&profile.to_string_lossy())),
    }
}

/// One word, or one profile, of a test on both engines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    pub subject: Subject,
    pub only_checked: bool,
    /// The first difference, or none when the runs are the same.
    pub difference: Option<String>,
}

/// Compares the runs of one test. `names` are the engines' names.
pub fn compare(first: &[Comparable], second: &[Comparable], names: &[String; 2]) -> Vec<Compared> {
    pair(first, second)
        .into_iter()
        .filter_map(|pair| {
            let (one, difference) = match pair {
                (Some(one), Some(other)) => (one, difference(one, other, names)),
                (Some(one), None) => (one, Some(only_on(&names[0], &names[1], one))),
                (None, Some(other)) => (other, Some(only_on(&names[1], &names[0], other))),
                (None, None) => return None,
            };
            Some(Compared {
                subject: one.subject.clone(),
                only_checked: one.only_checked,
                difference,
            })
        })
        .collect()
}

/// Puts each run of one engine beside a run of the other. A run that has none is
/// alone in its pair.
fn pair<'a>(
    first: &'a [Comparable],
    second: &'a [Comparable],
) -> Vec<(Option<&'a Comparable>, Option<&'a Comparable>)> {
    let mut left: Vec<&Comparable> = second.iter().collect();
    let mut pairs: Vec<_> = first
        .iter()
        .map(|one| {
            let equal = left.iter().position(|other| *other == one);
            (Some(one), equal.map(|at| left.remove(at)))
        })
        .collect();
    for (one, other) in &mut pairs {
        if let (Some(one), None) = (*one, *other) {
            let likest = (0..left.len())
                .filter(|at| one.is_of_one_kind(left[*at]))
                // The first of several, as they were started.
                .rev()
                .max_by_key(|at| one.likeness(left[*at]));
            *other = likest.map(|at| left.remove(at));
        }
    }
    pairs.extend(left.into_iter().map(|other| (None, Some(other))));
    pairs
}

/// What to say of a run that only one engine was started for.
fn only_on(here: &str, not_here: &str, run: &Comparable) -> String {
    format!(
        "{here} was started for it once more than {not_here}, with the request {}",
        quoted(&excerpt(run.request.as_deref().unwrap_or_default(), 0))
    )
}

/// The first difference between two runs: what they were asked, then the
/// transitions, the report, the last two lines of standard error, and the exit.
///
/// A run that came to its end made a transition. Where neither engine's is kept,
/// nothing was compared, and that is no proof that they are the same.
fn difference(one: &Comparable, other: &Comparable, names: &[String; 2]) -> Option<String> {
    let say = |what: &str, one: &str, other: &str| {
        let at = one
            .chars()
            .zip(other.chars())
            .take_while(|(a, b)| a == b)
            .count();
        Some(format!(
            "{what}: {} on {}, {} on {}",
            quoted(&excerpt(one, at)),
            names[0],
            quoted(&excerpt(other, at)),
            names[1]
        ))
    };
    if one.directory != other.directory {
        return say("the directory", &one.directory, &other.directory);
    }
    if one.request != other.request {
        let text = |run: &Comparable| run.request.clone().unwrap_or_default();
        return say("the request", &text(one), &text(other));
    }
    let (one, other) = (&one.did, &other.did);
    if one.transitions != other.transitions {
        let Some((steps, others)) = one.transitions.as_ref().zip(other.transitions.as_ref()) else {
            let count = |run: &Did| match &run.transitions {
                Some(transitions) => format!("{} of them", transitions.len()),
                None => "none kept".to_owned(),
            };
            return say("the transitions", &count(one), &count(other));
        };
        let at = steps.iter().zip(others).take_while(|(a, b)| a == b).count();
        let step = |list: &[Transition]| {
            list.get(at)
                .map_or("the end of the run".to_owned(), ToString::to_string)
        };
        return Some(format!(
            "transition {}: {} on {}, {} on {}",
            at + 1,
            quoted(&step(steps)),
            names[0],
            quoted(&step(others)),
            names[1]
        ));
    }
    if one.report != other.report {
        let lines = |run: &Did| {
            run.report
                .split('\n')
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let (lines, others) = (lines(one), lines(other));
        let at = lines
            .iter()
            .zip(&others)
            .take_while(|(a, b)| a == b)
            .count();
        let line = |list: &[String]| list.get(at).cloned().unwrap_or("no line".to_owned());
        return say(
            &format!("line {} of the report", at + 1),
            &line(&lines),
            &line(&others),
        );
    }
    if one.ending != other.ending {
        return say(
            "the last lines of standard error",
            &one.ending.join(", "),
            &other.ending.join(", "),
        );
    }
    if one.exit != other.exit {
        return say("the exit", &shown(one.exit), &shown(other.exit));
    }
    let ended = one.ending.iter().any(|line| line.starts_with(ENDED));
    (ended && one.transitions.is_none())
        .then(|| "the transitions: none kept on either engine, of a run that ended".to_owned())
}

fn shown(exit: Option<Exit>) -> String {
    match exit {
        Some(Exit::Status(status)) => format!("status {status}"),
        Some(Exit::Signal(signal)) => format!("signal {signal}"),
        None => "killed".to_owned(),
    }
}

/// The part of a text around a place, so that a difference in a long line shows.
fn excerpt(text: &str, at: usize) -> String {
    let from = at.saturating_sub(SHOWN / 3);
    let mut characters = text.chars().skip(from);
    let mut shown: String = characters.by_ref().take(SHOWN).collect();
    if from > 0 {
        shown.insert_str(0, "...");
    }
    if characters.next().is_some() {
        shown.push_str("...");
    }
    shown
}

/// A text as Markdown shows code, on one line.
fn quoted(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|character| match character {
            '`' => '\'',
            '\n' | '\r' | '\t' => ' ',
            other => other,
        })
        .collect();
    if text.trim().is_empty() {
        "nothing".to_owned()
    } else {
        format!("`{text}`")
    }
}
