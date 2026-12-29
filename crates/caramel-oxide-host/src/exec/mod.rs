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

//! `exec`: runs the program of an exec tool and says how it ended
//! (srd024-the-tool-kinds R1).
//!
//! [`ExecHost::perform`] takes the [`ExecRequest`] the core built and gives
//! back the [`ExecEnd`] the core decides the step from. `place` says where a
//! process runs, `find` looks for its program, and `program` runs it.

mod find;
pub(crate) mod place;
mod program;

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use caramel_oxide::engine::exec::{ExecEnd, ExecRequest, Precondition, StartError};
use rustix::io::Errno;
use thiserror::Error;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

use crate::bounds::{Bounds, Stopped};

pub(crate) use program::{Captured, Ended, Program};

const GIT: &str = "git";
/// What `git_repo` asks of git (srd024-the-tool-kinds R1.8).
const GIT_DIR: [&str; 2] = ["rev-parse", "--git-dir"];
const PATH: &str = "PATH";
pub(crate) const PWD: &str = "PWD";

/// The command was interrupted before the effect ended. What ran for it has
/// been ended, and there is no result to resume the engine with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("interrupted")]
pub struct Interrupted;

/// Performs the effects of exec tools.
#[derive(Debug, Clone)]
pub struct ExecHost {
    workspace: PathBuf,
    environment: BTreeMap<OsString, OsString>,
}

impl ExecHost {
    /// Creates the host of the tools that run in `workspace`, which stays as it
    /// is written, and is empty for the directory the command was started in
    /// (srd023-the-run R1.3). `environment` is the command's own, as
    /// [`std::env::vars_os`] gives it: every process gets it, and its `PATH`
    /// says where programs are (R1.9 there).
    pub fn new(
        workspace: impl Into<PathBuf>,
        environment: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Self {
        Self {
            workspace: workspace.into(),
            environment: environment.into_iter().collect(),
        }
    }

    /// Creates the host of the tools that run in the workspace a profile names,
    /// for a command that names none. The tools get it as an absolute path, also
    /// when `workspace` is relative to the directory the command was started in,
    /// and an empty path is that directory itself.
    pub fn in_profile_workspace(
        workspace: &Path,
        environment: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Self {
        let mut host = Self::new(workspace, environment);
        if !workspace.is_absolute()
            && let Some(absolute) = place::absolute(workspace, host.variable(PWD))
        {
            host.workspace = absolute;
        }
        host
    }

    /// Runs the program of `request` and waits for its end, for as long as
    /// `limit`, which holds for the precondition and the program together
    /// (srd024-the-tool-kinds R1.10).
    ///
    /// The program leads a process group of its own. At the limit, and when
    /// `interrupt` is cancelled, the group is killed, as agent-kernel does it,
    /// and the result is there when no process of it is left. A process that
    /// has made a group of its own is out of reach. A future that is dropped
    /// kills the group too, but waits for nothing.
    ///
    /// # Errors
    ///
    /// Returns [`Interrupted`] when `interrupt` is cancelled before the end.
    ///
    /// # Panics
    ///
    /// Panics outside a tokio runtime that has its I/O and its time enabled.
    pub async fn perform(
        &self,
        request: &ExecRequest,
        limit: Duration,
        interrupt: &CancellationToken,
    ) -> Result<ExecEnd, Interrupted> {
        let bounds = Bounds::new(limit, interrupt);
        match self.run(request, &bounds).await {
            Ok(end) => Ok(end),
            Err(Stopped::AtLimit) => Ok(ExecEnd::TimedOut),
            Err(Stopped::Interrupted) => Err(Interrupted),
        }
    }

    async fn run(&self, request: &ExecRequest, bounds: &Bounds<'_>) -> Result<ExecEnd, Stopped> {
        let directory = place::directory(&self.workspace, request.directory.as_deref());
        let refused = match request.precondition {
            None => None,
            Some(Precondition::GitRepo) => self.outside_git_repo(&directory, bounds).await?,
        };
        if let Some(end) = refused {
            return Ok(end);
        }
        let arguments = request.arguments.iter().map(|arg| OsStr::from_bytes(arg));
        let input = &request.stdin;
        let streams = Captured::Both;
        bounds.check()?;
        match self.start(
            request.program.as_ref(),
            arguments,
            &directory,
            input,
            streams,
        ) {
            Err(error) => Ok(ExecEnd::NotStarted(error)),
            Ok(program) => Ok(program.end(input, bounds).await?.into()),
        }
    }

    /// Returns the end of a step whose directory is in no git repository
    /// (srd024-the-tool-kinds R1.8).
    async fn outside_git_repo(
        &self,
        directory: &Path,
        bounds: &Bounds<'_>,
    ) -> Result<Option<ExecEnd>, Stopped> {
        let arguments = GIT_DIR.map(OsStr::new);
        let written = directory.to_string_lossy().into_owned();
        bounds.check()?;
        let git = match self.start(GIT.as_ref(), arguments, directory, &[], Captured::Error) {
            Ok(git) => git.end(&[], bounds).await?,
            Err(error) => {
                return Ok(Some(ExecEnd::GitNotStarted {
                    directory: written,
                    error,
                }));
            }
        };
        Ok((git.status != Some(0)).then_some(ExecEnd::NotGitRepo {
            directory: written,
            stderr: git.output,
        }))
    }

    /// Starts a program in `directory`, with `input` to read when there is any.
    pub(crate) fn start<'a>(
        &self,
        program: &OsStr,
        arguments: impl IntoIterator<Item = &'a OsStr>,
        directory: &Path,
        input: &[u8],
        captured: Captured,
    ) -> Result<Program, StartError> {
        let path = find::on_path(program, self.variable(PATH))?;
        let mut command = Command::new(&path);
        command
            .args(arguments)
            .env_clear()
            .envs(&self.environment)
            .stdin(match input {
                [] => Stdio::null(),
                _ => Stdio::piped(),
            });
        if !directory.as_os_str().is_empty() {
            command.current_dir(directory);
            if let Some(pwd) = place::absolute(directory, self.variable(PWD)) {
                command.env(PWD, pwd);
            }
        }
        find::is_startable(&directory.join(&path))
            .and_then(|()| Program::start(command, captured))
            .map_err(|error| refused(&path, &error))
    }

    /// Returns the workspace as a child of the run gets it.
    pub(crate) fn workspace(&self) -> &Path {
        &self.workspace
    }

    /// Returns a variable of the command's environment.
    pub(crate) fn variable(&self, name: &str) -> Option<&OsStr> {
        self.environment
            .get(OsStr::new(name))
            .map(OsString::as_os_str)
    }
}

/// Returns the failure of a program the system did not start
/// (srd024-the-tool-kinds R1.9).
fn refused(path: &Path, error: &io::Error) -> StartError {
    StartError::Refused {
        path: path.to_string_lossy().into_owned(),
        reason: reason(error),
    }
}

/// Returns the system's own words for an error as agent-kernel writes them, with
/// a small letter in front and without the number.
pub(crate) fn reason(error: &io::Error) -> String {
    // The standard library itself refuses a text with a NUL in it, without a
    // number. The system calls that an invalid argument.
    let code = error.raw_os_error().unwrap_or(Errno::INVAL.raw_os_error());
    let mut reason = io::Error::from_raw_os_error(code).to_string();
    if let Some(end) = reason.rfind(" (os error ") {
        reason.truncate(end);
    }
    if let Some(first) = reason.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    reason
}
