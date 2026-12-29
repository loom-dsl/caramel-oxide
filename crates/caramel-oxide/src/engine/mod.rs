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

//! The engine: the loop that runs a checked agent's machine, and what it does
//! between two effects.
//!
//! The engine performs no I/O (ARCHITECTURE decision 1). [`Engine`] gives a
//! host an [`Effect`] at a time and takes its [`Outcome`], and at the end it has
//! the [`Finished`] run. It keeps the run's [`Record`] as it goes
//! (srd023-the-run).
//!
//! [`json`] writes values as agent-kernel does, [`log`] holds the steps a run
//! has taken, and [`selector`] reads them. [`predicate`] and [`compose`] are the
//! two kinds of tool the core decides by itself (srd024-the-tool-kinds R2, R3).
//! For a tool that runs a program, [`exec`] builds the whole effect and reads
//! how the program ended (R1 there). For one that runs a child [`child`] does the
//! same with the child (R4), and for one that calls a REST operation [`rest`] does
//! with a request and its answer (R5). [`chat`] has the builtins of a conversation
//! with a model, of which one alone needs a host (R7 to R9), and
//! [`file`](mod@file) the four tools that work on files (R10). [`vector`] makes
//! a vector flat (R11), and [`resource`] lists and reads the files of a corpus
//! (R12). [`structured`] reads a text as JSON and holds it to a schema (R13).

mod argv;
pub mod chat;
pub mod child;
pub mod compose;
mod config;
mod duration;
mod effect;
pub mod exec;
mod fan_out;
pub mod file;
mod finished;
mod go;
pub mod json;
mod lines;
pub mod log;
mod message;
pub mod predicate;
mod program;
mod record;
pub mod resource;
pub mod rest;
mod run;
pub mod selector;
mod signal;
pub mod structured;
pub mod vector;

#[cfg(test)]
mod tests_support;

pub use config::ConfigError;
pub use effect::{Effect, EffectId, Outcome, Request};
pub use finished::{Finished, LastStep, Note, Status};
pub use program::EngineError;
pub use record::{Entry, Record};
pub use run::{Engine, ResumeError, Step};
