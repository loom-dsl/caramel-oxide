// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The files and the records of the canary, in which the words of one repository
//! run on caramel-oxide and all others on the Go engine
//! (st030-tpm-starts-the-rust-engine).
//!
//! The package's program takes the name `agent-kernel` and starts one of the two
//! engines. This library holds what the program shares with `cargo xtask canary`,
//! which puts it in place and says where it stands: where the files lie
//! ([`Prefix`]), which engines lie there ([`State`]), which one a start gets
//! ([`choose`]), and the log of the starts ([`log`]). Whether a file is the program
//! or an engine is told by [`is_program`].

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod choice;
mod engine;
pub mod log;
mod moment;
mod prefix;
mod program;
mod repository;
mod state;

pub use choice::choose;
pub use engine::{Engine, INHERITED, NAMED};
pub use prefix::Prefix;
pub use program::is_program;
pub use repository::ON_CARAMEL_OXIDE;
pub use state::{CaramelOxide, GoEngine, State};
