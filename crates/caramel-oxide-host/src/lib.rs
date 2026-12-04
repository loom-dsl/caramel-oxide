// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The host of caramel-oxide: it performs the effects the engine asks for.
//!
//! The core performs no I/O (ARCHITECTURE decision 1). It hands out an effect
//! as data, and this crate performs it on tokio and gives back how it ended,
//! which the core reads. The host decides nothing that the declaration did not
//! state. [`Host`] takes a run from its first effect to its end, [`exec`] runs
//! the program of an exec tool (srd024-the-tool-kinds R1), [`child`] runs a child
//! (R4 there), [`rest`] sends the request of a REST tool (R5), and [`file`](mod@file)
//! does the work of a tool on files (R10).

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod bounds;
pub mod child;
pub mod exec;
pub mod file;
pub mod rest;
mod run;

pub use run::{Host, Progress, RunError};
/// What a command interrupts an effect in flight with.
pub use tokio_util::sync::CancellationToken;
