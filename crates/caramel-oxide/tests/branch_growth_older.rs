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

//! How loading grows where roads branch and meet (srd018-the-verdict R7.1,
//! AC8): a generated machine whose roads part and meet at each of 400
//! decisions, each of which reads the label with a signal that only the first
//! step to publish it ends with and the newest do not, allocates in all and
//! keeps at the most about twice the bytes of one of 200.
//!
//! It counts bytes and not time, with cap's allocator (ARCHITECTURE,
//! technology choices), so a slow host or the debug build passes as a fast one
//! does. The core reads no file: the texts go through `check_texts`.

use std::alloc::System;

use cap::Cap;

#[path = "growth/branching.rs"]
mod branching;

use branching::Reads;

/// The system's allocator, counting the bytes it holds.
#[global_allocator]
static ALLOCATOR: Cap<System> = Cap::new(System, usize::MAX);

// One test alone in this binary, so that no other thread allocates while it
// counts.
#[test]
fn a_branching_machine_twice_as_large_allocates_about_twice_the_bytes_also_reading_an_older_step() {
    branching::twice_as_large_takes_about_twice_the_bytes(&ALLOCATOR, Reads::Older);
}
