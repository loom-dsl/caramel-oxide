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

//! The Go engine, for a test that runs a case on both engines. The tests of
//! caramel-oxide-cli use this file too.

use std::process::Command;

/// The Go engine under a name that it alone has (docs/ARCHITECTURE.md decision 16).
const AIR_APPARENT: &str = "air-apparent";

/// What it says that it is, and its name where it has no other. Where a repository's
/// words run on caramel-oxide, that answers to this name.
const AGENT_KERNEL: &str = "agent-kernel";

/// Returns the name of the Go engine on the PATH, and says so when there is none.
///
/// It starts a child as the `agent-kernel` on the PATH, whichever engine that is, so a
/// test with a child names the program for it too (`--child-agent-binary`).
pub fn go_engine() -> Option<&'static str> {
    let asked = |name| Command::new(name).arg("--version").output();
    if asked(AIR_APPARENT).is_ok() {
        return Some(AIR_APPARENT);
    }
    let says =
        asked(AGENT_KERNEL).is_ok_and(|said| said.stdout.starts_with(AGENT_KERNEL.as_bytes()));
    if !says {
        eprintln!(
            "skipped: no {AIR_APPARENT} on the PATH to compare caramel-oxide with, and no \
             {AGENT_KERNEL} that is the Go engine"
        );
    }
    says.then_some(AGENT_KERNEL)
}
