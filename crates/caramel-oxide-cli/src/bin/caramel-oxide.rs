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

//! The binary `caramel-oxide`. It is this program under any name, for it runs as
//! `agent-kernel` where words start it so.

use std::process::ExitCode;

fn main() -> ExitCode {
    caramel_oxide_cli::caramel_oxide()
}
