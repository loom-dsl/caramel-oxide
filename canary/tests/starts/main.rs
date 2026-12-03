// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The program under the name `agent-kernel` in a prefix of the test's own, with a
//! shell script in the place of each engine (st030-tpm-starts-the-rust-engine).
//!
//! The deadlines here only end a test that hangs.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

mod choice;
mod faults;
mod home;
mod passes;
