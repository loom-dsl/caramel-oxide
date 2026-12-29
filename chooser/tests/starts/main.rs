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

//! The program under the name `agent-kernel` in a prefix of the test's own, with a
//! shell script in the place of each engine (st030-tpm-starts-the-rust-engine,
//! st038-a-published-release R2.3).
//!
//! The deadlines here only end a test that hangs.

mod choice;
mod faults;
mod home;
mod passes;
