// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The binary `caramel`.

use std::process::ExitCode;

fn main() -> ExitCode {
    caramel_oxide_cli::caramel()
}
