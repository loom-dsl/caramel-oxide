// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The files and the records of the canary, in which the words of some repositories
//! run on caramel-oxide and all others on the Go engine
//! (st030-tpm-starts-the-rust-engine, st042-the-repositories-move).
//!
//! The package's program takes the name `agent-kernel` and starts one of the two
//! engines. This library holds what the program shares with `cargo xtask canary`,
//! which puts it in place and says where it stands: where the files lie
//! ([`Prefix`]), which engines lie there ([`State`]), which repositories run on
//! caramel-oxide ([`Repositories`]), which engine a start gets ([`choose`]), and the
//! log of the starts ([`log`]). Whether a file is the program or an engine is told by
//! [`is_program`]. The program passes signals on to the engine as the wrapper of
//! `cargo xtask compare` does, with [`signals`].

mod choice;
mod engine;
mod json;
pub mod log;
mod moment;
mod prefix;
mod program;
mod repositories;
mod repository;
pub mod signals;
mod state;

pub use choice::choose;
pub use engine::{Engine, INHERITED, NAMED};
pub use prefix::Prefix;
pub use program::is_program;
pub use repositories::Repositories;
pub use repository::Repository;
pub use state::{CaramelOxide, GoEngine, State};
