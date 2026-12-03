// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The engine: what a run of a checked machine does between two effects.
//!
//! The engine performs no I/O (ARCHITECTURE decision 1). [`json`] writes values
//! as agent-kernel does, [`log`] holds the steps a run has taken, and
//! [`selector`] reads them. [`predicate`] and [`compose`] are the two kinds of
//! tool the core decides by itself (srd024-the-tool-kinds R2, R3). For a tool
//! that runs a program, [`exec`] builds the whole effect and reads how the
//! program ended (R1 there), and for one that calls a REST operation [`rest`]
//! does the same with a request and its answer (R5).

mod argv;
pub mod compose;
pub mod exec;
pub mod json;
pub mod log;
pub mod predicate;
pub mod rest;
pub mod selector;

#[cfg(test)]
mod tests_support;
