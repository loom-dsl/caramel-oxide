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

//! One run of `caramel-oxide`: a word's profile loaded and checked as `caramel
//! check` does, its machine run on the native host, its report written to
//! standard output, and everything else to standard error (srd023-the-run R1
//! and R2).

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result, anyhow};
use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::chat::Tokens;
use caramel_oxide::engine::child::{ChildError, check_children};
use caramel_oxide::engine::{self, Engine, Finished, LastStep, json};
use caramel_oxide_host::child::ChildHost;
use caramel_oxide_host::exec::ExecHost;
use caramel_oxide_host::rest::RestHost;
use caramel_oxide_host::{Host, RunError};
use clap::CommandFactory;

use crate::args::{Format, Roots, Word};
use crate::moment;
use crate::record::RecordFile;
use crate::verdict::{self, Stream, WRITING, say};
use crate::version;

/// What a message opens with that says why there is no run.
const PREFIX: &str = "Error";

/// What clap opens such a message with.
const PREFIX_OF_CLAP: &str = "error: ";

/// The most bytes of an output that the line about a failed run holds, without
/// the white space around it, and what stands after a longer one
/// (srd023-the-run R2.3).
const SHOWN_MAX: usize = 400;
const CUT: &str = "...";

/// The program's name, which a child is started by when the system does not say
/// where the program is.
const PROGRAM: &str = "caramel-oxide";

/// How `caramel-oxide` exits (srd023-the-run R2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// The run ended as `succeeded`, or the command did what it was asked for
    /// without one.
    Succeeded,
    /// No run started.
    NoRun,
    /// The run ended with another status, or its report could not be written.
    Other,
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> Self {
        Self::from(match status {
            Status::Succeeded => 0,
            Status::NoRun => 1,
            Status::Other => 2,
        })
    }
}

/// Runs `caramel-oxide` with `arguments`, returning how it exits.
pub(crate) fn run(arguments: &Word) -> Status {
    let done = if arguments.help {
        let help = Word::command().render_long_help().to_string();
        print(help.trim_end())
    } else if arguments.version {
        print(&version::line())
    } else {
        start(arguments)
    };
    done.unwrap_or_else(|error| {
        report(&format!("{error:#}"));
        Status::NoRun
    })
}

/// Says what is wrong with arguments that clap refuses.
pub(crate) fn usage(error: &clap::Error) -> Status {
    let text = error.to_string();
    report(
        text.strip_prefix(PREFIX_OF_CLAP)
            .unwrap_or(&text)
            .trim_end(),
    );
    Status::NoRun
}

/// Runs the word that `arguments` name, or checks it only.
///
/// # Errors
///
/// Returns why no run started.
fn start(arguments: &Word) -> Result<Status> {
    let profile = given(arguments.profile.as_ref()).context("--profile is required")?;
    let core_root = given(arguments.core_root.as_ref());
    let agent = agent(profile, core_root)?;
    let engine = |agent, request| {
        let engine = Engine::new(agent, request).map_err(|error| anyhow!(error));
        let engine = engine.and_then(|engine| {
            children(profile, &engine, core_root)?;
            Ok(engine)
        });
        engine.with_context(|| format!("{profile} is refused"))
    };
    if arguments.validate_config {
        engine(agent, None)?;
        say(&format!("config valid: profile {profile}"));
        return Ok(Status::Succeeded);
    }
    let request = given(arguments.request.as_ref()).map(|path| {
        let path = Path::new(path);
        fs::read(path).with_context(|| format!("cannot read the request {}", path.display()))
    });
    let programs = programs(arguments, agent.get());
    let children = ChildHost::new(programs.clone(), child_program(arguments))
        .with_core_root(core_root.map(PathBuf::from));
    let host = Host::new(programs, children, RestHost::new(env::vars_os()));
    let engine = engine(agent, request.transpose()?.as_deref())?;
    let record = given(arguments.record.as_ref());
    let record = record.map(|path| RecordFile::create(path.into(), &version::line()));
    let record = record.transpose()?;
    go(&host, engine, record)
}

/// Runs `engine` to its end and writes what a run leaves.
///
/// # Errors
///
/// Returns why it did not start.
fn go(host: &Host, engine: Engine, mut record: Option<RecordFile>) -> Result<Status> {
    let begun = Instant::now();
    let finished = host.run(engine, |progress| {
        if let Some(record) = &mut record {
            record.write(progress.entries, report);
        }
        for note in progress.notes {
            say(&note.to_string());
        }
    });
    match finished {
        Ok(finished) => Ok(end(&finished, begun.elapsed())),
        Err(error @ RunError::Start(_)) => Err(error.into()),
        Err(error @ RunError::Outcome(_)) => {
            report(&format!("{:#}", anyhow!(error)));
            Ok(Status::Other)
        }
    }
}

/// Writes the end of a run that took so long: what a reader is told of it, the
/// report, and then the two lines that sdlc-manager reads (srd023-the-run R2.1
/// to R2.3).
fn end(finished: &Finished, took: Duration) -> Status {
    let now = moment::utc(SystemTime::now());
    let Finished {
        status,
        state,
        iterations,
        tokens: Tokens { input, output },
        ..
    } = finished;
    say(&format!(
        "{now} run complete: status={status} iterations={iterations} tokens_in={input} \
         tokens_out={output} duration={took:?}"
    ));
    if let (engine::Status::Failed, Some(last)) = (status, &finished.last) {
        say(&format!("{now} run failed at {}", failure(last)));
    }
    let written = write(&finished.report());
    if let Err(error) = &written {
        report(&format!("{error:#}"));
    }
    say(&format!("terminal state: {status}"));
    say(&format!("final machine state: {state}"));
    match (status, written) {
        (engine::Status::Succeeded, Ok(())) => Status::Succeeded,
        _ => Status::Other,
    }
}

/// Returns what is said of the step that a failed run ended with.
fn failure(last: &LastStep) -> String {
    let LastStep {
        tool,
        state,
        signal,
        next,
        output,
    } = last;
    let output = json::text(output);
    let whole = output.trim();
    let shown = &whole[..whole.floor_char_boundary(SHOWN_MAX)];
    let cut = if shown == whole { "" } else { CUT };
    format!("{tool}: {state} -> {next} on {signal}: {shown}{cut}")
}

/// Loads and checks the agent of `profile`, whose findings go to standard error
/// when it is refused (srd023-the-run R2.5).
fn agent(profile: &str, core_root: Option<&String>) -> Result<Checked<Agent>> {
    let roots = Roots {
        libraries: Vec::new(),
        core_root: core_root.cloned(),
    };
    let paths = [profile.to_owned()];
    verdict::checked(&paths, &roots, Format::Text, Stream::Error, report)
        .map_err(|_| anyhow!("{profile} is refused"))?
        .agent(profile)
        .with_context(|| format!("{profile} is no agent-profile"))
}

/// Checks the profile of each child that a run of `engine` would start, and of
/// each that those would, as that of the run itself (srd024-the-tool-kinds R4.2).
fn children(profile: &str, engine: &Engine, core_root: Option<&String>) -> Result<()> {
    let checked = check_children(profile, engine, |child| agent(child, core_root));
    checked.map_err(|error| match error {
        ChildError::Profile { error, .. } => error.context("it starts a child"),
        ChildError::Engine { .. } | ChildError::Cycle(_) => anyhow!("{error}"),
    })
}

/// Returns the program that children are started with: the one the command
/// names, or else its own (srd024-the-tool-kinds R4.1).
fn child_program(arguments: &Word) -> OsString {
    let named = given(arguments.child_agent_binary.as_ref()).cloned();
    named.unwrap_or_else(|| env::current_exe().map_or_else(|_| PROGRAM.into(), PathBuf::into))
}

/// Returns the host of the run's programs, in the directory that the command
/// names, or else the profile, or else in the one the command was started in
/// (srd023-the-run R1.3).
fn programs(arguments: &Word, agent: &Agent) -> ExecHost {
    // Every program gets the environment as the command got it (R1.9 there).
    let environment = env::vars_os();
    match (given(arguments.directory.as_ref()), &agent.workspace) {
        (Some(named), _) => ExecHost::new(named, environment),
        (None, Some(workspace)) => {
            ExecHost::in_profile_workspace(Path::new(workspace), environment)
        }
        (None, None) => ExecHost::new(PathBuf::new(), environment),
    }
}

/// Returns the value of a flag, unless it is empty, which is as if the flag were
/// not there.
fn given<T: AsRef<OsStr>>(value: Option<&T>) -> Option<&T> {
    value.filter(|value| !value.as_ref().is_empty())
}

/// Prints what a command asked for in place of a run.
fn print(text: &str) -> Result<Status> {
    write(format!("{text}\n").as_bytes()).map(|()| Status::Succeeded)
}

/// Writes to standard output.
fn write(text: &[u8]) -> Result<()> {
    let mut out = verdict::standard_output().context(WRITING)?;
    out.write_all(text).context(WRITING)
}

/// Says on standard error why there is no run, or no report.
fn report(message: &str) {
    say(&format!("{PREFIX}: {message}"));
}
