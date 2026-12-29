// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The binary `caramel-oxide`. It is this program under any name, for it runs as
//! `agent-kernel` where words start it so.

use std::process::ExitCode;

fn main() -> ExitCode {
    caramel_oxide_cli::caramel_oxide()
}
