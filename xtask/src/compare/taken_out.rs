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

//! What is taken out of a run before it is compared: each value that differs
//! between two runs of one engine, with its reason.
//!
//! [`TAKEN_OUT`] is the whole list. An entry names where its value stands as
//! exactly as it can, because what is taken out is not compared: a time is taken
//! out when it lies in the test's own run, so a date that the suite made up
//! stays.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// One kind of value that two runs of one engine do not share.
struct TakenOut {
    /// What stands in its place.
    sign: &'static str,
    /// Why it differs between two runs of one engine. The list is read by
    /// people, and the table says what was taken out.
    reason: &'static str,
    /// Finds the value at the start of a text, given what comes before it, and
    /// says what to keep of it.
    find: for<'a> fn(&Circumstances, &Text<'a>) -> Option<Found<'a>>,
}

/// The first entry that finds its value at a place takes it.
const TAKEN_OUT: [TakenOut; 10] = [
    TakenOut {
        sign: "<jv>",
        reason: "corpus-view cuts what the program jv says of a document to 400 bytes, the \
                 document's path among them, so how much is left of it depends on how long the \
                 path is",
        find: what_jv_said,
    },
    TakenOut {
        sign: "<test>",
        reason: "each test has a directory of its own on each engine, for its files; the word roll \
                 also makes a branch's name of its path",
        find: directory_of_the_test,
    },
    TakenOut {
        sign: "<mktemp>",
        reason: "mktemp, which the words' scripts call, makes up a name; on macOS it does so \
                 outside the test's directory",
        find: made_by_mktemp,
    },
    TakenOut {
        sign: "#",
        reason: "Go's tests and agent-kernel put a random number into the name of a temporary \
                 file, and a test numbers its directories in an order that can be a map's",
        find: made_by_go,
    },
    TakenOut {
        sign: "<now>",
        reason: "a time at which the test ran, as in the Date header of the suite's stand-in for \
                 GitHub",
        find: moment_of_the_test,
    },
    TakenOut {
        sign: "<commit>",
        reason: "a commit that a test or a word makes holds the time, so its id changes",
        find: commit,
    },
    TakenOut {
        sign: "<short commit>",
        reason: "the same id as git abbreviates it, to seven digits or more",
        find: short_commit,
    },
    TakenOut {
        sign: "<port>",
        reason: "the suite's stand-ins listen on any free port of this machine",
        find: port,
    },
    TakenOut {
        sign: "<now>",
        reason: "backlog-reviewer repeats what a run that it starts wrote to standard error, and \
                 the line `run complete` there begins with the time, which agent-kernel writes as \
                 the local one",
        find: moment_of_a_run,
    },
    TakenOut {
        sign: "<duration>",
        reason: "the same line ends with how long that run took",
        find: duration_of_a_run,
    },
];

/// What is known of the test that a run belongs to.
#[derive(Debug, Clone)]
pub struct Circumstances {
    /// The test's directory, as it was made and with its links resolved, and each
    /// of them as it stands in a branch's name.
    test: Vec<String>,
    /// The machine's directory for temporary files, in both forms.
    temporary: Vec<String>,
    from: SystemTime,
    until: SystemTime,
}

impl Circumstances {
    pub fn new(test: &Path, from: SystemTime, until: SystemTime) -> Self {
        let mut test = both_forms(test);
        let in_names: Vec<String> = test.iter().map(|form| in_a_branch_name(form)).collect();
        test.extend(in_names);
        Self {
            test,
            temporary: both_forms(&std::env::temp_dir()),
            from,
            until,
        }
    }

    /// The text without what differs between two runs of one engine.
    pub fn take_out(&self, text: &str) -> String {
        self.take_out_spelled(text, |at, character| &text[at..at + character.len_utf8()])
    }

    /// [`Self::take_out`] for a text that is written in another way than it reads,
    /// as a string in JSON is. `spelled` gives a character as it is written, by its
    /// place in the text. What stays is written as it was.
    pub fn take_out_spelled<'a>(
        &self,
        text: &str,
        spelled: impl Fn(usize, char) -> &'a str,
    ) -> String {
        let mut written = String::with_capacity(text.len());
        let mut place = Text {
            before: String::with_capacity(text.len()),
            rest: text,
        };
        while let Some(next) = place.rest.chars().next() {
            let found = TAKEN_OUT
                .iter()
                .find_map(|entry| Some((entry, (entry.find)(self, &place)?)));
            if let Some((entry, found)) = found {
                for part in [found.kept, entry.sign, found.after] {
                    place.before.push_str(part);
                    written.push_str(part);
                }
                place.rest = &place.rest[found.length..];
            } else {
                written.push_str(spelled(text.len() - place.rest.len(), next));
                place.before.push(next);
                place.rest = &place.rest[next.len_utf8()..];
            }
        }
        written
    }
}

/// The list: each sign and its reason.
pub fn listed() -> impl Iterator<Item = (&'static str, &'static str)> {
    TAKEN_OUT.iter().map(|entry| (entry.sign, entry.reason))
}

/// A place in a text: what was shown of it already, and what is left.
struct Text<'a> {
    before: String,
    rest: &'a str,
}

impl Text<'_> {
    /// Whether a value can begin here, and is not the rest of a longer word.
    fn at_a_start(&self) -> bool {
        !self
            .before
            .ends_with(|last: char| last.is_ascii_alphanumeric())
    }
}

/// A value at the start of a text.
struct Found<'a> {
    length: usize,
    /// What of it stays, before and after the sign.
    kept: &'a str,
    after: &'a str,
}

impl Found<'_> {
    fn whole(length: usize) -> Self {
        Self {
            length,
            kept: "",
            after: "",
        }
    }
}

/// A path as it was given and with its links resolved, the longer one first. On
/// macOS both are in use, because /var is a link.
fn both_forms(path: &Path) -> Vec<String> {
    let mut forms: Vec<String> = [path.canonicalize().ok(), Some(PathBuf::from(path))]
        .into_iter()
        .flatten()
        .map(|path| path.to_string_lossy().trim_end_matches('/').to_owned())
        .collect();
    forms.sort_by_key(|form| std::cmp::Reverse(form.len()));
    forms.dedup();
    forms
}

/// A path as the word roll puts it into a branch's name: each run of characters
/// that such a name should not have is a hyphen, and none is at its start.
fn in_a_branch_name(path: &str) -> String {
    let stays = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let mut name = String::new();
    for character in path.trim_start_matches(|c| !stays(c)).chars() {
        if stays(character) {
            name.push(character);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    name
}

/// How many bytes the longest start of `text` has whose characters all pass.
fn span(text: &str, mut passes: impl FnMut(char) -> bool) -> usize {
    text.find(|character| !passes(character))
        .unwrap_or(text.len())
}

fn directory_of_the_test<'a>(here: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    here.test
        .iter()
        .find(|form| text.rest.starts_with(form.as_str()))
        .map(|form| Found::whole(form.len()))
}

fn made_by_mktemp<'a>(here: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    let made_up = |rest: &str, length: usize| span(rest, |c| c.is_ascii_alphanumeric()) == length;
    // Without a template: ten characters, under the machine's own directory or
    // under one named tmp, as the test's is.
    let directory = here
        .temporary
        .iter()
        .find_map(|form| text.rest.starts_with(form.as_str()).then(|| form.len() + 1))
        .or_else(|| text.rest.starts_with("/tmp/tmp.").then_some("/tmp/".len()));
    if let Some(length) = directory
        && let Some(name) = text.rest.get(length..)
        && let Some(random) = name.strip_prefix("tmp.")
        && made_up(random, 10)
    {
        return Some(Found::whole(length + "tmp.".len() + 10));
    }
    // With one of the templates in the words' declarations, of six.
    ["view.", "stage.", "-merge-docs."]
        .into_iter()
        .find(|prefix| {
            text.rest
                .strip_prefix(prefix)
                .is_some_and(|random| made_up(random, 6))
        })
        .map(|prefix| Found {
            length: prefix.len() + 6,
            kept: &text.rest[..prefix.len()],
            after: "",
        })
}

/// `TestName123/004` and `sdlc-manager-request-123.json`, right under the
/// directory that the test has for temporary files.
fn made_by_go<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    /// What a test's directory can have in its name beside letters and digits.
    const MARKS: &str = "!#$%&()+,-.=@^_{}~";
    let digit = |c: char| c.is_ascii_digit();
    let numbered = |rest: &str| rest.starts_with('/') && span(&rest[1..], digit) == 3;
    if !text.before.ends_with("<test>/tmp/") {
        return None;
    }
    let length = span(text.rest, |c| c.is_alphanumeric() || MARKS.contains(c));
    let (name, after) = if numbered(&text.rest[length..]) {
        (&text.rest[..length], "/#")
    } else {
        // A file or a directory, whose name can be the end of a sentence.
        let length = span(text.rest, |c| {
            c.is_ascii_alphanumeric() || "-_.".contains(c)
        });
        let name = text.rest[..length].trim_end_matches('.');
        match name.strip_suffix(".json") {
            Some(stem) => (stem, ".json"),
            None => (name, ""),
        }
    };
    let kept = name.trim_end_matches(digit);
    let length = name.len()
        + if after == "/#" {
            "/000".len()
        } else {
            after.len()
        };
    (kept.len() < name.len()).then_some(Found {
        length,
        kept,
        after,
    })
}

/// How long after its end a test's last second can still be named.
const ROUNDED: Duration = Duration::from_secs(1);

fn moment_of_the_test<'a>(here: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    /// The forms of a time, all in UTC. Y, o (of the month), D, h, m, and s stand
    /// for a digit, a for any letter, and n for a letter of the month.
    const FORMS: [&str; 3] = [
        "aaa, DD nnn YYYY hh:mm:ss GMT",
        "YYYY-oo-DDThh:mm:ssZ",
        "YYYYooDDThhmmssZ",
    ];
    if !text.at_a_start() {
        return None;
    }
    FORMS.iter().find_map(|form| {
        let moment = read_moment(form, text.rest)?;
        let during = moment + ROUNDED >= here.from && moment <= here.until + ROUNDED;
        during.then(|| Found::whole(form.len()))
    })
}

/// Reads a time of the form at the start of the text.
fn read_moment(form: &str, text: &str) -> Option<SystemTime> {
    const MONTHS: &str = "JanFebMarAprMayJunJulAugSepOctNovDec";
    let written = text.get(..form.len())?;
    let field = |letter: char| -> String {
        form.chars()
            .zip(written.chars())
            .filter(|(place, _)| *place == letter)
            .map(|(_, character)| character)
            .collect()
    };
    let fits = form
        .chars()
        .zip(written.chars())
        .all(|(place, character)| match place {
            'Y' | 'o' | 'D' | 'h' | 'm' | 's' => character.is_ascii_digit(),
            'a' | 'n' => character.is_ascii_alphabetic(),
            literal => character == literal,
        });
    if !fits || !written.is_ascii() {
        return None;
    }
    let number = |letter: char| field(letter).parse::<u64>().ok();
    let month = match number('o') {
        Some(month) => month,
        None => MONTHS.find(&field('n')).map(|at| at as u64 / 3 + 1)?,
    };
    let days = days_since_the_epoch(number('Y')?, month, number('D')?)?;
    let seconds = ((days * 24 + number('h')?) * 60 + number('m')?) * 60 + number('s')?;
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

/// The days from 1970-01-01 to a date of the Gregorian calendar.
fn days_since_the_epoch(year: u64, month: u64, day: u64) -> Option<u64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // A year that begins in March ends with the day that a leap year adds.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year.checked_sub(1)?, month + 9)
    };
    let days = year * 365 + year / 4 - year / 100 + year / 400 + (month * 153 + 2) / 5 + day;
    days.checked_sub(719_469)
}

fn is_of_an_id(character: char) -> bool {
    matches!(character, '0'..='9' | 'a'..='f')
}

/// The length of the hexadecimal word at the start of the text, or none where the
/// word holds another letter or began before.
fn id_length(text: &Text<'_>) -> Option<usize> {
    let length = span(text.rest, is_of_an_id);
    let ends = !text.rest[length..].starts_with(|c: char| c.is_ascii_alphanumeric());
    (text.at_a_start() && ends).then_some(length)
}

fn commit<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    (id_length(text)? == 40).then(|| Found::whole(40))
}

fn short_commit<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    let length = id_length(text)?;
    let id = &text.rest[..length];
    let mixed =
        id.contains(|c: char| c.is_ascii_digit()) && id.contains(|c: char| c.is_alphabetic());
    // Digits alone are a number elsewhere, and letters alone can be a word.
    let named = || {
        let before = text.before.trim_end_matches(['\\', '"', ':', ' ']);
        // `[branch id] subject`, as git says of a commit that it made.
        let made = || {
            let branch = text.before.rsplit('[').next().unwrap_or_default();
            text.rest[length..].starts_with("] ")
                && branch.len() < text.before.len()
                && branch.ends_with(' ')
                && !branch.contains([']', ',', '"', '\n'])
        };
        text.before.ends_with('@')
            || before.ends_with(" at")
            || before.ends_with("commit")
            || made()
    };
    ((7..=12).contains(&length) && (mixed || named())).then(|| Found::whole(length))
}

fn port<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    let local = ["127.0.0.1:", "localhost:"]
        .iter()
        .any(|host| text.before.ends_with(host));
    let length = span(text.rest, |c| c.is_ascii_digit());
    (local && length > 0).then(|| Found::whole(length))
}

/// What follows the time in an engine's line about a run that ended.
const RUN_COMPLETE: &str = " run complete: status=";

fn moment_of_a_run<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    const FORM: &str = "YYYY/oo/DD hh:mm:ss";
    let begins = text.before.is_empty() || text.before.ends_with('\n');
    (begins && read_moment(FORM, text.rest).is_some())
        .then(|| Found::whole(FORM.len()))
        .filter(|found| text.rest[found.length..].starts_with(RUN_COMPLETE))
}

fn duration_of_a_run<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    let line = text.before.rsplit('\n').next()?;
    let begins = line.strip_prefix("<now>")?.starts_with(RUN_COMPLETE);
    let length = span(text.rest, |c| !c.is_whitespace());
    (begins && line.ends_with(" duration=") && length > 0).then(|| Found::whole(length))
}

/// The rest of `<document> fails <kind>.schema.yaml: schema <path>: ok  instance`,
/// which ends with its line, or with the JSON string that holds it.
fn what_jv_said<'a>(_: &Circumstances, text: &Text<'a>) -> Option<Found<'a>> {
    if !text.before.ends_with(": ok  instance ") {
        return None;
    }
    let line = text.before.rsplit(['"', '\n']).next()?;
    if !line.contains(" fails ") || !line.contains(".schema.yaml: schema ") {
        return None;
    }
    let mut escaped = false;
    let length = span(text.rest, |c| {
        let goes_on = c != '\n' && (c != '"' || escaped);
        escaped = c == '\\' && !escaped;
        goes_on
    });
    Some(Found::whole(length))
}
