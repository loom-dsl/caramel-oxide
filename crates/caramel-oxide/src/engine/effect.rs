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

//! What the engine asks of a host, and what a host gives back (ARCHITECTURE
//! interface "Effects").

use std::fmt;
use std::time::Duration;

use super::chat::{ChatEnd, ChatRequest};
use super::child::{ChildEnd, ChildRequest};
use super::exec::{ExecEnd, ExecRequest};
use super::file::{FileEnd, FileRequest};
use super::resource::{ResourceEnd, ResourceRequest};
use super::rest::{RestEnd, RestRequest};

/// Names one effect of a run, so that a result reaches the step it is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectId(pub(super) u64);

impl fmt::Display for EffectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// What a host performs for one step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    /// Its id, which the result names.
    pub id: EffectId,
    /// The tool whose step it is.
    pub tool: String,
    /// How long it may take at the most, the machine's `command_timeout`
    /// (srd023-the-run R4.5).
    pub limit: Duration,
    /// What is to be done.
    pub request: Request,
}

/// The kinds of effect, one for each kind of tool that needs a host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Run a program (srd024-the-tool-kinds R1).
    Exec(ExecRequest),
    /// Run a child (srd024-the-tool-kinds R4).
    Child(ChildRequest),
    /// Work on a file, or search the files (srd024-the-tool-kinds R10).
    File(FileRequest),
    /// List or read the files of a corpus (srd024-the-tool-kinds R12).
    Resource(ResourceRequest),
    /// Send a REST request (srd024-the-tool-kinds R5).
    Rest(RestRequest),
    /// Ask a model (srd024-the-tool-kinds R7).
    Chat(ChatRequest),
}

/// What became of an effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// How a program ended, for [`Request::Exec`].
    Exec(ExecEnd),
    /// How a child ended, for [`Request::Child`].
    Child(ChildEnd),
    /// What became of the work on a file, for [`Request::File`].
    File(FileEnd),
    /// What is at the paths of a corpus, for [`Request::Resource`].
    Resource(ResourceEnd),
    /// How a request ended, for [`Request::Rest`].
    Rest(RestEnd),
    /// How the request to a model ended, for [`Request::Chat`].
    Chat(ChatEnd),
    /// The signal and the output of the step, for an effect of any kind that
    /// the host did not perform: one it replays from a script, or one it
    /// refuses, with `CommandError` and the reason.
    Raised {
        /// The signal the step raised.
        signal: String,
        /// Its output.
        output: Vec<u8>,
    },
}
