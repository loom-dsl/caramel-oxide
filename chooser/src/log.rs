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

//! The log of the starts, one line of JSON for each, written when the engine has
//! ended (st030-tpm-starts-the-rust-engine R1.3). It holds nothing of the request,
//! the outputs, or the environment.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::engine::Engine;
use crate::moment;

/// What is known of a start before its engine runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Begun {
    /// When it began, in UTC (RFC 3339).
    pub time: String,
    /// The engine.
    pub engine: Engine,
    /// caramel-oxide's release, as its install wrote it down. The Go engine's is
    /// not known.
    pub version: Option<String>,
    /// What chose the engine.
    pub chosen_by: Chooser,
    /// The profile that the engine was started for. There is none beside
    /// `--version`.
    pub profile: Option<String>,
    /// The directory that the word is over.
    pub directory: String,
}

/// What chooses the engine of a start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Chooser {
    /// The repository that the word is over.
    Repository,
    /// The word that started this one, which runs on the same engine.
    Word,
    /// A person, who named the engine.
    Person,
}

/// How an engine ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Exit {
    /// With an exit status.
    Status(i32),
    /// By a signal.
    Signal(i32),
}

/// One start, as a line of the log holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    /// What was known of it before.
    #[serde(flatten)]
    pub begun: Begun,
    /// How it ended.
    #[serde(flatten)]
    pub exit: Exit,
    /// How long it took.
    pub milliseconds: u64,
}

/// What a log holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Log {
    /// The starts, in the order they ended.
    pub starts: Vec<Start>,
    /// How many lines are no start, as a full disk leaves one.
    pub unreadable: usize,
}

impl Begun {
    /// Returns the start that ended after `took`.
    #[must_use]
    pub fn ended(self, exit: Exit, took: Duration) -> Start {
        Start {
            begun: self,
            exit,
            // It does not reach the number's end in 500 million years.
            milliseconds: u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        }
    }
}

impl Exit {
    /// Returns how the process of `status` ended, or none while it only stands
    /// still.
    #[must_use]
    pub fn of(status: ExitStatus) -> Option<Self> {
        let by_signal = || status.signal().map(Self::Signal);
        status.code().map(Self::Status).or_else(by_signal)
    }
}

/// Returns the moment as a start's `time` has it.
#[must_use]
pub fn time(moment: SystemTime) -> String {
    moment::utc(moment)
}

/// Writes `start` to the end of the log at `path`, which need not be there.
/// Several programs may write at a time: each line is one write, and the system
/// puts it behind the others.
///
/// # Errors
///
/// Returns an error when the line is not written, or not all of it.
pub fn append(path: &Path, start: &Start) -> io::Result<()> {
    let mut line = serde_json::to_vec(start)?;
    line.push(b'\n');
    let mut log = OpenOptions::new().append(true).create(true).open(path)?;
    if log.write(&line)? == line.len() {
        Ok(())
    } else {
        Err(io::ErrorKind::WriteZero.into())
    }
}

/// Reads the log at `path`. One that is not there holds no start.
///
/// # Errors
///
/// Returns an error when the file cannot be read.
pub fn read(path: &Path) -> io::Result<Log> {
    let text = match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Log::default()),
        read => read?,
    };
    let mut log = Log::default();
    let lines = text.split(|byte| *byte == b'\n');
    for line in lines.filter(|line| !line.is_empty()) {
        match serde_json::from_slice(line) {
            Ok(start) => log.starts.push(start),
            Err(_) => log.unreadable += 1,
        }
    }
    Ok(log)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(exit: Exit) -> Start {
        let begun = Begun {
            time: "2026-12-03T14:33:06.125Z".to_owned(),
            engine: Engine::CaramelOxide,
            version: Some("caramel-oxide version 0.1.0".to_owned()),
            chosen_by: Chooser::Repository,
            profile: Some("/a/agents/close/profile.yaml".to_owned()),
            directory: "/a".to_owned(),
        };
        begun.ended(exit, Duration::from_micros(1_250_900))
    }

    #[test]
    fn a_line_is_read_as_it_was_written() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("starts.jsonl");
        assert_eq!(read(&path).expect("no log is an empty one"), Log::default());
        let starts = vec![start(Exit::Status(2)), start(Exit::Signal(15))];
        for start in &starts {
            append(&path, start).expect("it is written");
        }
        let text = fs::read_to_string(&path).expect("it is there");
        assert_eq!(
            text.lines().next(),
            Some(
                r#"{"time":"2026-12-03T14:33:06.125Z","engine":"caramel-oxide","version":"caramel-oxide version 0.1.0","chosen_by":"repository","profile":"/a/agents/close/profile.yaml","directory":"/a","status":2,"milliseconds":1250}"#
            )
        );
        assert!(text.contains(r#""signal":15,"#), "{text}");
        let log = read(&path).expect("it is read");
        assert_eq!((log.starts, log.unreadable), (starts, 0));
    }

    #[test]
    fn a_line_of_the_canary_is_read_with_the_go_engines_name() {
        let line = r#"{"time":"2026-12-04T10:00:00.000Z","engine":"agent-kernel","version":"agent-kernel version v0.20261203.0","chosen_by":"repository","profile":null,"directory":"/a","status":0,"milliseconds":7}"#;
        let start: Start = serde_json::from_str(line).expect("the canary's line");
        assert_eq!(start.begun.engine, Engine::AirApparent);
        let written = serde_json::to_string(&start).expect("a line");
        assert!(written.contains(r#""engine":"air-apparent""#), "{written}");
    }

    #[test]
    fn a_broken_line_does_not_hide_the_others() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("starts.jsonl");
        fs::write(&path, "{\"time\":\"2026-\n\n").expect("it is written");
        append(&path, &start(Exit::Status(0))).expect("it is written");
        let log = read(&path).expect("it is read");
        assert_eq!((log.starts.len(), log.unreadable), (1, 1));
    }
}
