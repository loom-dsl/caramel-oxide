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

//! The wasm32 smoke test's crate, which holds no code of its own: its tests,
//! under tests/, call the core's checker (st008 R1.3, srd018-the-verdict R5.2)
//! and run a machine with its engine (ft002-the-scripted-run R1.3) from a wasm32
//! build. `cargo xtask ci` runs them for wasm32-wasip1 under wasmtime; natively
//! they run with the rest of `cargo test`.
