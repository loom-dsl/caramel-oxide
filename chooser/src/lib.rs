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

//! The files and the records of the choosing program of caramel-oxide's release, by
//! which the words of some repositories run on caramel-oxide and all others on the
//! Go engine, `air-apparent` (ARCHITECTURE decisions 16 and 17,
//! st042-the-repositories-move, st038-a-published-release).
//!
//! The package's program takes the name `agent-kernel` and starts one of the two
//! engines, and under its own name it moves a repository onto its list and back.
//! This library holds what the program shares with xtask: where the files of an
//! install lie ([`Prefix`]), which release is installed ([`release`]), which
//! repositories run on caramel-oxide ([`Repositories`]), which engine a start gets
//! ([`choose`]), and the log of the starts ([`log`]). Whether a file is the program
//! or an engine is told by [`is_program`]. The program passes signals on to the
//! engine as the wrapper of `cargo xtask compare` does, with [`signals`].

mod choice;
mod engine;
mod json;
pub mod log;
mod moment;
mod prefix;
mod program;
pub mod release;
mod repositories;
mod repository;
pub mod signals;

pub use choice::choose;
pub use engine::{Engine, INHERITED, INHERITED_BEFORE, NAMED};
pub use prefix::Prefix;
pub use program::is_program;
pub use repositories::Repositories;
pub use repository::Repository;
