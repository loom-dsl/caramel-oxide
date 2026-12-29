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

//! The data words of st048-data-words-and-the-models-inputs on caramel-oxide
//! beside air-apparent's: the same output of the step before gives the same
//! output and the same end (srd024-the-tool-kinds R11 to R13).
//!
//! Each file of cases holds what air-apparent v0.20261203.0, which is
//! agent-kernel v0.20261203.0 under the name the applications give it, did in
//! offline runs of 2026-12-06, made as a black box: nobody read its source.
//! Where there is a Go engine, it goes through the same cases.

mod applications;
#[path = "../../../caramel-oxide/tests/go_engine/mod.rs"]
mod go_engine;
mod resource;
mod structured;
mod vector;
