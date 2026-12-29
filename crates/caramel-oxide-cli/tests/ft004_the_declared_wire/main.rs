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

//! REST tools of ft004-the-declared-wire in runs of `caramel-oxide`, over the
//! vendored .sdlc-workflows/units/github.yaml and a server on this host
//! (srd024-the-tool-kinds R5, and st026).
//!
//! The cases, the profile they run, and the server are those of the core's tests,
//! which hold the core to the same record.

#[path = "../../../caramel-oxide/tests/rest_client/cases.rs"]
mod cases;
#[path = "../../../caramel-oxide/tests/rest_client/documents.rs"]
mod documents;
#[path = "../../../caramel-oxide/tests/go_engine/mod.rs"]
mod go_engine;
mod native;
mod operations;
#[path = "../../../caramel-oxide/tests/rest_client/program.rs"]
mod program;
mod runs;
mod talk;
mod users_turn;
