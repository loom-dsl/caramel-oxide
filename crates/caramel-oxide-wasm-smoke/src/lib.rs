// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The wasm32 smoke test's crate, which holds no code of its own: its tests,
//! under tests/, call the core's checker from a wasm32 build (st008 R1.3,
//! srd018-the-verdict R5.2). `cargo xtask ci` runs them for wasm32-wasip1
//! under wasmtime; natively they run with the rest of `cargo test`.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]
