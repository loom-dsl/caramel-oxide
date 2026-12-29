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

//! `self_invoke`: runs a child, another profile in a process of its own, and
//! says how it ended (srd024-the-tool-kinds R4).
//!
//! [`ChildHost::perform`] takes the [`ChildRequest`] the core built and gives
//! back the [`ChildEnd`] the core decides the step from.

use std::collections::hash_map::RandomState;
use std::ffi::{OsStr, OsString};
use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use caramel_oxide::engine::child::{ChildEnd, ChildInput, ChildRequest};
use tokio_util::sync::CancellationToken;

use crate::bounds::{Bounds, Stopped};
use crate::exec::{Captured, Ended, ExecHost, Interrupted, PWD, place, reason};

/// How long a child has to end what it has started once it is asked to end. A
/// child that is an engine ends its own step at once.
const GRACE: Duration = Duration::from_secs(10);

/// The variable that names the directory of a child's request, and the directory
/// without one (srd023-the-run R1.9).
const TMPDIR: &str = "TMPDIR";
const TMP: &str = "/tmp";

/// Who may read and write a child's request: its owner alone (R4.3).
const OWNER_ONLY: u32 = 0o600;

/// Performs the effects of tools that run a child.
#[derive(Debug, Clone)]
pub struct ChildHost {
    parent: ExecHost,
    program: OsString,
    core_root: Option<PathBuf>,
    grace: Duration,
}

impl ChildHost {
    /// Creates the host of the children that `program` runs. One without a slash
    /// is looked for on the `PATH`, and any other is a path from where the
    /// command was started. The children have the environment and the workspace
    /// of `parent`, and no standard library's root.
    pub fn new(parent: ExecHost, program: impl Into<OsString>) -> Self {
        Self {
            parent,
            program: program.into(),
            core_root: None,
            grace: GRACE,
        }
    }

    /// Gives the children the standard library's root of their parent, as it is
    /// written.
    #[must_use]
    pub fn with_core_root(self, core_root: Option<PathBuf>) -> Self {
        Self { core_root, ..self }
    }

    /// Gives a child another time than ten seconds to end in when it is asked to.
    #[must_use]
    pub fn with_grace(self, grace: Duration) -> Self {
        Self { grace, ..self }
    }

    /// Runs the child of `request` and waits for its end, for as long as the
    /// request says.
    ///
    /// The child starts where the command was started, with nothing to read. It
    /// leads a process group of its own, and so does each program it runs, so
    /// killing its group would leave those behind. At the limit, and when
    /// `interrupt` is cancelled, the group gets SIGTERM, by which an engine ends
    /// its own step. What is left of the group after a grace is killed, and the
    /// result is there when no process of it is left. A future that is dropped
    /// kills the group at once.
    ///
    /// The file of a request is gone when this returns, or is dropped.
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
        request: &ChildRequest,
        interrupt: &CancellationToken,
    ) -> Result<ChildEnd, Interrupted> {
        let bounds = Bounds::new(request.limit, interrupt);
        if bounds.check().is_err() {
            return Err(Interrupted);
        }
        // The file is there for as long as this is.
        let mut file = None;
        let input = match &request.request {
            None => None,
            Some(ChildInput::At(path)) => Some(OsStr::from_bytes(path)),
            Some(ChildInput::Bytes(bytes)) => match RequestFile::create(&self.temporary(), bytes) {
                Ok(written) => Some(file.insert(written).path.as_os_str()),
                Err(end) => return Ok(end),
            },
        };
        let arguments = self.arguments(&request.profile, input);
        let arguments = arguments.iter().map(OsString::as_os_str);
        let here = Path::new("");
        let started = self
            .parent
            .start(&self.program, arguments, here, &[], Captured::Output);
        let child = match started {
            Ok(child) => child,
            Err(error) => return Ok(ChildEnd::NotStarted(error)),
        };
        let (ended, stopped) = child.end_in(&bounds, self.grace).await;
        let Ended {
            status,
            held,
            output,
        } = ended;
        match (stopped, status) {
            (Some(Stopped::Interrupted), _) => Err(Interrupted),
            (Some(Stopped::AtLimit), _) => Ok(ChildEnd::TimedOut { output }),
            (None, Some(status)) if !held => Ok(ChildEnd::Exited { status, output }),
            (None, _) => Ok(ChildEnd::Broken { output }),
        }
    }

    /// Returns the arguments of a child, in the order of srd024-the-tool-kinds
    /// R4.1. A profile is named from the root, and the parent's own paths as
    /// they are written.
    fn arguments(&self, profile: &str, request: Option<&OsStr>) -> Vec<OsString> {
        let profile = Path::new(profile);
        let pwd = self.parent.variable(PWD);
        let profile = place::absolute(profile, pwd).unwrap_or_else(|| profile.to_owned());
        let workspace = self.parent.workspace().as_os_str();
        let flags = [
            ("--profile", Some(profile.as_os_str())),
            (
                "--core-root",
                self.core_root.as_deref().map(Path::as_os_str),
            ),
            ("--request", request),
            ("--directory", (!workspace.is_empty()).then_some(workspace)),
        ];
        let given = flags
            .iter()
            .filter_map(|(flag, value)| Some((flag, (*value)?)));
        given
            .flat_map(|(flag, value)| [OsString::from(flag), value.to_owned()])
            .collect()
    }

    /// Returns the directory of a child's request.
    fn temporary(&self) -> PathBuf {
        let named = self.parent.variable(TMPDIR);
        named
            .filter(|path| !path.is_empty())
            .map_or_else(|| TMP.into(), PathBuf::from)
    }
}

/// The file of a child's request, which is removed when this is dropped.
#[derive(Debug)]
struct RequestFile {
    path: PathBuf,
}

impl RequestFile {
    /// Writes `bytes` to a new file in `directory`, or returns the end of a step
    /// whose child has no request.
    fn create(directory: &Path, bytes: &[u8]) -> Result<Self, ChildEnd> {
        // The seed of a hasher is the random number of the standard library.
        let number = RandomState::new().build_hasher().finish();
        let path = directory.join(format!("agent-seed-{number}.json"));
        let unwritten = |error: &io::Error| ChildEnd::NoRequest {
            path: path.to_string_lossy().into_owned(),
            reason: reason(error),
        };
        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(OWNER_ONLY);
        let mut file = options.open(&path).map_err(|error| unwritten(&error))?;
        let written = file.write_all(bytes).map_err(|error| unwritten(&error));
        // From here on the file is removed, also when not all of it is there.
        let request = Self { path };
        written.map(|()| request)
    }
}

impl Drop for RequestFile {
    fn drop(&mut self) {
        // A child may have removed it, and nothing is to be done when the system
        // refuses to.
        let _ = fs::remove_file(&self.path);
    }
}
