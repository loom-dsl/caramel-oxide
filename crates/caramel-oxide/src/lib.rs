// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The core of caramel-oxide, the program's Rust engine for Loom 2.0.
//!
//! The core performs no I/O (ARCHITECTURE decision 1): it opens no file, lists
//! no directory, and names no async runtime, so it builds for
//! wasm32-unknown-unknown unmodified. Its components follow the pipeline in
//! build order. This release carries the first two: [`syntax`], which turns
//! YAML text into a tree whose every node keeps its source span, and
//! [`model`], which maps that tree into the typed Loom kinds and refuses what
//! they cannot represent with a [`Finding`], the data every component's
//! verdict is made of.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod finding;
pub mod model;
pub mod syntax;

pub use finding::{Finding, NodePath, Statement, Step};
