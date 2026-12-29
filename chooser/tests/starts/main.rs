// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The program under the name `agent-kernel` in a prefix of the test's own, with a
//! shell script in the place of each engine (st030-tpm-starts-the-rust-engine,
//! st038-a-published-release R2.3).
//!
//! The deadlines here only end a test that hangs.

mod choice;
mod faults;
mod home;
mod passes;
