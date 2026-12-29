// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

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
