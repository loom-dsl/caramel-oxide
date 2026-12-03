// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The core of caramel-oxide, the program's Rust engine for Loom 2.0.
//!
//! The core performs no I/O (ARCHITECTURE decision 1): it opens no file, lists
//! no directory, and names no async runtime, so it builds for
//! wasm32-unknown-unknown unmodified. Its components follow the pipeline in
//! build order: [`syntax`] turns YAML text into a tree whose every node keeps
//! its source span; [`model`] maps that tree into the typed Loom kinds,
//! refuses what they cannot represent with a [`Finding`], the data every
//! component's verdict is made of, and gathers a declaration set through the
//! loading exchange; [`check`] decides each static statement over the set;
//! and [`engine`] reads what a run's steps left and builds each tool's input.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod check;
pub mod engine;
pub mod finding;
pub mod model;
pub mod syntax;

pub use finding::{Finding, NodePath, Statement, Step};
