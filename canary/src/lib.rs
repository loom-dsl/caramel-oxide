// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The files and the records of the canary, in which the words of one repository
//! run on caramel-oxide and all others on the Go engine
//! (st030-tpm-starts-the-rust-engine).
//!
//! The package's program takes the name `agent-kernel` and starts one of the two
//! engines. This library holds what the program shares with the command that puts
//! it in place and says where it stands: where the files lie ([`Prefix`]), which
//! engines lie there ([`State`]), which one a repository's words run on
//! ([`engine_for`]), and the log of the starts ([`log`]).

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

mod engine;
pub mod log;
mod moment;
mod prefix;
mod repository;
mod state;

pub use engine::{Engine, INHERITED, NAMED};
pub use prefix::Prefix;
pub use repository::engine_for;
pub use state::{CaramelOxide, GoEngine, State};
