// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The engine: what a run of a checked machine does between two effects.
//!
//! The engine performs no I/O (ARCHITECTURE decision 1). [`json`] writes values
//! as agent-kernel does, [`log`] holds the steps a run has taken, [`selector`]
//! reads them, and [`predicate`] and [`compose`] are the two kinds of tool the
//! core decides by itself (srd024-the-tool-kinds R2, R3).

pub mod compose;
pub mod json;
pub mod log;
pub mod predicate;
pub mod selector;
