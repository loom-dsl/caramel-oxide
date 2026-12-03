// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The binary `caramel-oxide`. It is this program under any name, for it runs as
//! `agent-kernel` where words start it so.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    caramel_oxide_cli::caramel_oxide()
}
