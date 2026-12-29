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

//! The host of caramel-oxide: it performs the effects the engine asks for.
//!
//! The core performs no I/O (ARCHITECTURE decision 1). It hands out an effect
//! as data, and this crate performs it on tokio and gives back how it ended,
//! which the core reads. The host decides nothing that the declaration did not
//! state. [`Host`] takes a run from its first effect to its end, [`exec`] runs
//! the program of an exec tool (srd024-the-tool-kinds R1), [`child`] runs a child
//! (R4 there), [`rest`] sends the request of a REST tool (R5), and [`file`](mod@file)
//! does the work of a tool on files (R10).

mod bounds;
pub mod child;
pub mod exec;
pub mod file;
pub mod rest;
mod run;

pub use run::{Host, Progress, RunError};
/// What a command interrupts an effect in flight with.
pub use tokio_util::sync::CancellationToken;
