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

//! One run of `caramel run`: the profile loaded and checked as `caramel check`
//! does, its machine run against a script, and the record written to standard
//! output (ft002-the-scripted-run R1.2).

use std::fs;
use std::io::Write;
use std::process::ExitCode;
use std::slice;

use anyhow::{Context, Result, anyhow};
use caramel_oxide::engine::{self, Engine, Record};

use crate::args::{Format, Run};
use crate::script::Script;
use crate::verdict::{self, Stream, WRITING, report};

/// How a command exits that ran a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// The run ended as `succeeded`.
    Succeeded,
    /// The run ended with another status.
    Other,
    /// No run ended: the profile is refused, a file cannot be read or written,
    /// or the script is of another run. clap exits with the same status.
    Error,
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> Self {
        Self::from(match status {
            Status::Succeeded => 0,
            Status::Other => 1,
            Status::Error => 2,
        })
    }
}

/// Runs `caramel run` with `arguments`, returning how it exits.
pub(crate) fn run(arguments: &Run) -> Status {
    let profile = slice::from_ref(&arguments.profile);
    let roots = &arguments.roots;
    let Ok(set) = verdict::checked(profile, roots, Format::Text, Stream::Error, report) else {
        return Status::Error;
    };
    let agent = set.agent(&arguments.profile);
    let played = agent
        .with_context(|| format!("{} is no agent-profile", arguments.profile))
        .and_then(|agent| {
            let request = arguments.request.as_ref().map(|path| read(path));
            let script = String::from_utf8(read(&arguments.script)?)
                .map_err(anyhow::Error::from)
                .and_then(|text| Script::parse(&text))
                .with_context(|| arguments.script.clone())?;
            let mut engine = Engine::new(agent, request.transpose()?.as_deref())
                .map_err(|error| anyhow!(error))
                .with_context(|| arguments.profile.clone())?;
            let finished = script.play(&mut engine, |note| report(&note));
            write(engine.record())?;
            finished.with_context(|| arguments.script.clone())
        });
    match played {
        Ok(finished) if finished.status == engine::Status::Succeeded => Status::Succeeded,
        Ok(_) => Status::Other,
        Err(error) => {
            report(&format!("{error:#}"));
            Status::Error
        }
    }
}

fn read(path: &str) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("cannot read {path}"))
}

/// Writes a run's record to standard output.
fn write(record: &Record) -> Result<()> {
    let mut out = verdict::standard_output().context(WRITING)?;
    out.write_all(record.to_string().as_bytes())
        .context(WRITING)
}
