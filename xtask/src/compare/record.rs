// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What is kept of one start of an engine, as files in a directory of its own.
//!
//! The wrapper writes a file as soon as it knows what is in it, so a run that is
//! killed leaves what it did until then. A run that has no `ended.json` was
//! killed together with its wrapper.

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
const ENDED: &str = "ended.json";

/// How many digits a run's number has in its directory's name.
const DIGITS: usize = 6;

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
    /// engine was started in, whichever process started it.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory cannot be read or written.
    pub fn begin(runs: &Path, started: &Started) -> Result<Self> {
        let mut number = fs::read_dir(runs)?.count();
        let dir = loop {
            let dir = runs.join(format!("{number:0DIGITS$}"));
            match fs::create_dir(&dir) {
                Ok(()) => break dir,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => number += 1,
                Err(error) => return Err(error.into()),
            }
        };
        fs::write(dir.join(STARTED), serde_json::to_vec(started)?)?;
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
}

impl Run {
    /// Reads the run the directory holds, which `engine` wrote.
    ///
    /// # Errors
    ///
    /// Returns an error when a file is not what the wrapper or the engine
    /// writes.
    fn read(dir: &Path, engine: &Engine) -> Result<Self> {
        let started = fs::read(dir.join(STARTED)).context("no started.json")?;
        let diagnostics = read_lossy(&dir.join(DIAGNOSTICS))?.unwrap_or_default();
        Ok(Self {
            started: serde_json::from_slice(&started).context("started.json")?,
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
        })
    }

    /// Reads every run under `runs`, in the order they were started.
    ///
    /// # Errors
    ///
    /// Returns an error naming the run that cannot be read.
    pub fn read_all(runs: &Path, engine: &Engine) -> Result<Vec<Self>> {
        let mut dirs = fs::read_dir(runs)
            .with_context(|| format!("listing {}", runs.display()))?
            .map(|entry| Ok(entry?.path()))
            .collect::<io::Result<Vec<_>>>()?;
        dirs.sort();
        dirs.iter()
            .map(|dir| {
                Self::read(dir, engine).with_context(|| format!("the run {}", dir.display()))
            })
            .collect()
    }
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
