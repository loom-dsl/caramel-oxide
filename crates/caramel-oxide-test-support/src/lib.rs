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
