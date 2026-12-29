// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What the workspace's tests share, so that no test keeps a copy of its own
//! (GH-310): the loading exchange a test drives for the core ([`loading`]), a
//! server on this host that stands in for one a request goes to ([`http`]), and
//! the model and the word that asks it, for the tests of `cargo xtask compare`
//! ([`model`]).
//!
//! Each crate whose tests use it has it as a dev-dependency only.

pub mod http;
pub mod loading;
pub mod model;
