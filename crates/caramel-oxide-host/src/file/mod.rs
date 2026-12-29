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

//! `file_read`, `file_write`, `file_edit`, and `file_find`: does the work of a
//! tool on the files of the workspace, and says what became of it
//! (srd024-the-tool-kinds R10).
//!
//! [`FileHost::perform`] takes the [`FileRequest`] the core built and gives back
//! the [`FileEnd`] the core decides the step from. `place` says where a path
//! leads, and `disk` reads and writes there. [`FileHost::look`] does the same
//! for `list_resource` and `read_resource` (R12), in the corpus that `resource`
//! holds them to.

mod disk;
mod place;
mod resource;

use std::ffi::OsStr;
use std::panic::resume_unwind;
use std::path::Path;
use std::time::Duration;

use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::file::{FileEnd, FileRequest};
use caramel_oxide::engine::resource::{ResourceEnd, ResourceRequest};
use tokio::task::spawn_blocking;
use tokio_util::sync::CancellationToken;

use crate::bounds::{Bounds, Stopped};
use crate::exec::{Captured, ExecHost, Interrupted};

use disk::Disk;

/// Performs the effects of tools that work on files.
#[derive(Debug, Clone)]
pub struct FileHost {
    programs: ExecHost,
}

impl FileHost {
    /// Creates the host of the files in the workspace of `programs`, which also
    /// runs the program of a search.
    #[must_use]
    pub fn new(programs: ExecHost) -> Self {
        Self { programs }
    }

    /// Does the work of `request`, for as long as `limit`.
    ///
    /// A file is read and written by a thread of its own, because a named pipe,
    /// for one, blocks whoever opens it. At the limit, and when `interrupt` is
    /// cancelled, such a thread is left behind, and it begins to write nothing
    /// then. The program of a search is ended as that of an exec tool is.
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
        request: &FileRequest,
        limit: Duration,
        interrupt: &CancellationToken,
    ) -> Result<FileEnd, Interrupted> {
        let bounds = Bounds::new(limit, interrupt);
        match self.run(request, &bounds).await {
            Ok(end) => Ok(end),
            Err(Stopped::AtLimit) => Ok(FileEnd::TimedOut),
            Err(Stopped::Interrupted) => Err(Interrupted),
        }
    }

    /// Looks at the paths of a corpus, or reads a file of it, for as long as
    /// `limit`, as [`FileHost::perform`] does the work on a file.
    ///
    /// # Errors
    ///
    /// Returns [`Interrupted`] when `interrupt` is cancelled before the end.
    ///
    /// # Panics
    ///
    /// Panics outside a tokio runtime that has its time enabled.
    pub async fn look(
        &self,
        request: &ResourceRequest,
        limit: Duration,
        interrupt: &CancellationToken,
    ) -> Result<ResourceEnd, Interrupted> {
        let bounds = Bounds::new(limit, interrupt);
        let workspace = self.programs.workspace().to_owned();
        let request = request.clone();
        let look = move |_: &Disk| resource::look(&workspace, request);
        match self.on_disk(&bounds, look).await {
            Ok(end) => Ok(end),
            Err(Stopped::AtLimit) => Ok(ResourceEnd::TimedOut),
            Err(Stopped::Interrupted) => Err(Interrupted),
        }
    }

    async fn run(&self, request: &FileRequest, bounds: &Bounds<'_>) -> Result<FileEnd, Stopped> {
        let done = match request.clone() {
            FileRequest::Read { path } => {
                let read = move |disk: &Disk| disk.read(&path);
                self.on_disk(bounds, read).await?
            }
            FileRequest::Write { path, content } => {
                let write = move |disk: &Disk| disk.write(&path, content.as_bytes());
                self.on_disk(bounds, write).await?
            }
            FileRequest::Edit { path, edit } => {
                let edit = move |disk: &Disk| disk.edit(&path, &edit);
                self.on_disk(bounds, edit).await?
            }
            FileRequest::Find {
                program,
                arguments,
                path,
            } => return self.find(&program, &arguments, path, bounds).await,
        };
        let (Ok(end) | Err(end)) = done;
        Ok(end)
    }

    /// Runs the program of a search (R10.7).
    async fn find(
        &self,
        program: &str,
        arguments: &[String],
        path: Option<String>,
        bounds: &Bounds<'_>,
    ) -> Result<FileEnd, Stopped> {
        let searched = match path {
            None => None,
            Some(path) => {
                let find = move |disk: &Disk| disk.find(&path);
                match self.on_disk(bounds, find).await? {
                    Ok(searched) => Some(searched),
                    Err(fault) => return Ok(FileEnd::Rejected(fault)),
                }
            }
        };
        let arguments = arguments.iter().map(OsStr::new);
        let arguments = arguments.chain(searched.as_deref().map(Path::as_os_str));
        let directory = self.programs.workspace();
        bounds.check()?;
        let started = self.programs.start(
            program.as_ref(),
            arguments,
            directory,
            &[],
            Captured::Output,
        );
        Ok(FileEnd::Found(match started {
            Err(error) => ExecEnd::NotStarted(error),
            Ok(program) => program.end(&[], bounds).await?.into(),
        }))
    }

    /// Does `work` in a thread of its own and waits for it.
    async fn on_disk<T: Send + 'static>(
        &self,
        bounds: &Bounds<'_>,
        work: impl FnOnce(&Disk) -> T + Send + 'static,
    ) -> Result<T, Stopped> {
        bounds.check()?;
        let workspace = self.programs.workspace().to_owned();
        // It is cancelled when nothing waits for the work any more.
        let given_up = CancellationToken::new();
        let _waiting = given_up.clone().drop_guard();
        let work = spawn_blocking(move || work(&Disk::new(workspace, given_up)));
        let done = bounds.within(work).await?;
        // A panic there is a fault of this crate, and goes on here.
        Ok(done.unwrap_or_else(|error| resume_unwind(error.into_panic())))
    }
}
