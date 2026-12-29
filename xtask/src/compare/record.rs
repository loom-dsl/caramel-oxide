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

//! What is kept of one start of an engine, as files in a directory of its own.
//!
//! The wrapper writes a file as soon as it knows what is in it, so a run that is
//! killed leaves what it did until then. A run that has no `ended.json` was
//! killed together with its wrapper. One that sent something to its model has a
//! directory `sent` with a file for each request, and one whose requests could not
//! be kept has a file `not-kept` with the reason.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::engine::{Engine, Transition};

const STARTED: &str = "started.json";
const TRANSITIONS: &str = "transitions";
const REPORT: &str = "stdout";
const DIAGNOSTICS: &str = "stderr";
const SENT: &str = "sent";
const NOT_KEPT: &str = "not-kept";
const ENDED: &str = "ended.json";

/// How many digits a run's number has in its directory's name.
const DIGITS: usize = 6;

/// The flag that names what an engine runs (srd023-the-run R1.1).
const PROFILE: &str = "--profile";

/// The flag for a check of the profile alone (srd023-the-run R1.7).
const CHECK_ONLY: &str = "--validate-config";

/// The directory of a release that holds its words.
pub const AGENTS: &str = "agents";

/// The line of standard error that begins a run's last two (srd023-the-run
/// R2.2).
const STATUS_LINE: &str = "terminal state: ";

/// The last of them, which sdlc-manager reads.
const STATE_LINE: &str = "final machine state: ";

/// Whether a line of standard error is one of the two that end it.
pub fn is_last_line(line: &str) -> bool {
    line.starts_with(STATUS_LINE) || line.starts_with(STATE_LINE)
}

/// The files of one run, as the wrapper writes them.
pub struct Recording {
    dir: PathBuf,
}

impl Recording {
    /// Takes the next number under `runs`, so that the numbers are the order the
    /// engines were started in, whichever process started them.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory cannot be read or written.
    pub fn begin(runs: &Path, started: &Started, engine: &Engine) -> Result<Self> {
        let mut number = fs::read_dir(runs)?.count();
        let dir = loop {
            let dir = runs.join(format!("{number:0DIGITS$}"));
            match fs::create_dir(&dir) {
                Ok(()) => break dir,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) => return Err(error.into()),
            }
        };
        let begun = Begun {
            started: started.clone(),
            engine: engine.clone(),
        };
        fs::write(dir.join(STARTED), serde_json::to_vec(&begun)?)?;
        Ok(Self { dir })
    }

    /// The file the engine writes its transitions to.
    pub fn transitions(&self) -> PathBuf {
        self.dir.join(TRANSITIONS)
    }

    /// The file of the run's standard output.
    pub fn report(&self) -> PathBuf {
        self.dir.join(REPORT)
    }

    /// The file of the run's standard error, without what the recording adds.
    pub fn diagnostics(&self) -> PathBuf {
        self.dir.join(DIAGNOSTICS)
    }

    /// The directory of the requests that the run sends to its model
    /// ([`Request`]).
    pub fn sent(&self) -> PathBuf {
        self.dir.join(SENT)
    }

    /// Writes why the run's requests to its model are not kept.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn not_kept(&self, why: &str) -> Result<()> {
        fs::write(self.dir.join(NOT_KEPT), why)?;
        Ok(())
    }

    /// Writes how the engine ended.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn end(&self, exit: Exit) -> Result<()> {
        fs::write(self.dir.join(ENDED), serde_json::to_vec(&exit)?)?;
        Ok(())
    }
}

/// What is known of a run before it starts, in one file.
#[derive(Serialize, Deserialize)]
struct Begun {
    #[serde(flatten)]
    started: Started,
    /// The engine the run is on, which writes its transitions in its own way.
    engine: Engine,
}

/// What an engine was started with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    pub arguments: Vec<String>,
    /// The directory the command was started in.
    pub directory: String,
    /// The content of the request file, read before the run: most callers
    /// remove the file when the run has ended.
    pub request: Option<String>,
}

impl Started {
    /// The profile the engine was started for. There is none beside `--version`.
    pub fn profile(&self) -> Option<&str> {
        self.value(PROFILE)
    }

    /// Which of `words` the engine was started for, by its profile's path: the
    /// release and each copy that a test makes hold it as
    /// agents/<word>/profile.yaml.
    pub fn word<'a>(&self, words: &'a [String]) -> Option<&'a String> {
        let directory = Path::new(self.profile()?).parent()?;
        if directory.parent()?.file_name()? != AGENTS {
            return None;
        }
        let name = directory.file_name()?;
        words.iter().find(|word| name == word.as_str())
    }

    /// Whether the engine only checks the profile and runs nothing.
    pub fn only_checks(&self) -> bool {
        self.has(CHECK_ONLY)
    }

    /// Whether a flag without a value is there.
    pub fn has(&self, flag: &str) -> bool {
        self.arguments.iter().any(|argument| argument == flag)
    }

    /// The value of a flag, after a space or after `=` (srd023-the-run R1.1).
    /// The last one counts.
    pub fn value(&self, flag: &str) -> Option<&str> {
        let mut value = None;
        let mut arguments = self.arguments.iter();
        while let Some(argument) = arguments.next() {
            if argument == flag {
                value = arguments.next().map(String::as_str);
            } else if let Some(given) = argument
                .strip_prefix(flag)
                .and_then(|rest| rest.strip_prefix('='))
            {
                value = Some(given);
            }
        }
        value
    }
}

/// A request that a run sent to its model. In its file the first line is the
/// target, and the rest is the body as it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The method and the path.
    pub target: String,
    pub body: String,
}

impl Request {
    /// Writes the request to its file in the directory. `number` is how many were
    /// sent before it.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn write(&self, directory: &Path, number: usize) -> io::Result<()> {
        let path = directory.join(format!("{number:0DIGITS$}"));
        fs::write(path, format!("{}\n{}", self.target, self.body))
    }

    /// Reads the requests in a directory, in the order they were sent. Where there
    /// is no such directory, none was.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be read.
    pub fn read_all(directory: &Path) -> Result<Vec<Self>> {
        if !directory.exists() {
            return Ok(Vec::new());
        }
        let mut requests = Vec::new();
        for path in in_order(directory)? {
            let written = read_lossy(&path)?.unwrap_or_default();
            let (target, body) = written.split_once('\n').unwrap_or((&written, ""));
            requests.push(Self {
                target: target.to_owned(),
                body: body.to_owned(),
            });
        }
        Ok(requests)
    }
}

/// How an engine ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Exit {
    /// The exit status.
    Status(i32),
    /// The number of the signal that ended it.
    Signal(i32),
}

/// One run as it was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub started: Started,
    /// None where the engine wrote none: `agent-kernel` writes its trace when a
    /// run ends, so a run that was killed has none.
    pub transitions: Option<Vec<Transition>>,
    pub report: String,
    /// The last two lines of standard error, where they are there.
    pub ending: Vec<String>,
    /// None for a run that was killed with its wrapper.
    pub exit: Option<Exit>,
    /// What the run sent to its model, or why that is not kept. A run without a
    /// model sent nothing.
    pub sent: Result<Vec<Request>, String>,
}

impl Run {
    /// Reads the run the directory holds.
    ///
    /// # Errors
    ///
    /// Returns an error when a file is not what the wrapper or the run's engine
    /// writes.
    fn read(dir: &Path) -> Result<Self> {
        let begun = fs::read(dir.join(STARTED)).context("no started.json")?;
        let Begun { started, engine } = serde_json::from_slice(&begun).context("started.json")?;
        let diagnostics = read_lossy(&dir.join(DIAGNOSTICS))?.unwrap_or_default();
        Ok(Self {
            started,
            transitions: read_lossy(&dir.join(TRANSITIONS))?
                .map(|written| engine.transitions(&written))
                .transpose()?,
            report: read_lossy(&dir.join(REPORT))?.unwrap_or_default(),
            ending: diagnostics
                .lines()
                .rev()
                .take_while(|line| is_last_line(line))
                .map(str::to_owned)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect(),
            exit: read_lossy(&dir.join(ENDED))?
                .map(|written| serde_json::from_str(&written).context("ended.json"))
                .transpose()?,
            sent: match read_lossy(&dir.join(NOT_KEPT))? {
                Some(why) => Err(why),
                None => Ok(Request::read_all(&dir.join(SENT))?),
            },
        })
    }

    /// Reads every run under `runs`, in the order they were started.
    ///
    /// # Errors
    ///
    /// Returns an error naming the run that cannot be read.
    pub fn read_all(runs: &Path) -> Result<Vec<Self>> {
        in_order(runs)?
            .iter()
            .map(|dir| Self::read(dir).with_context(|| format!("the run {}", dir.display())))
            .collect()
    }
}

/// What lies in a directory whose names are numbers of [`DIGITS`], in their order.
fn in_order(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(directory)
        .with_context(|| format!("listing {}", directory.display()))?
        .map(|entry| Ok(entry?.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    Ok(paths)
}

/// Reads a file that may not be there. A report can hold any bytes, and the
/// comparison shows text.
fn read_lossy(path: &Path) -> Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}
