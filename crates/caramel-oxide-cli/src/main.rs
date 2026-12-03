// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The binary `caramel`.

#![warn(clippy::pedantic)]
#![warn(missing_docs)]
#![deny(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    caramel_oxide_cli::caramel()
}
