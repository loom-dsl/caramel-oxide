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

//! The applications' REST operations and compose in runs of `caramel-oxide`,
//! against a server on this host (st047-the-rest-client-and-compose-widened
//! R2.2, srd024-the-tool-kinds R5 and R6.1).
//!
//! The cases, the profile they run, and the server are those of the core's
//! tests, which hold the core to the same record of air-apparent's runs.

#[path = "../../../caramel-oxide/tests/rest_applications/cases.rs"]
mod cases;
#[path = "../../../caramel-oxide/tests/rest_applications/documents.rs"]
mod documents;
#[path = "../../../caramel-oxide/tests/rest_applications/program.rs"]
mod program;

use std::net::TcpListener;

use caramel_oxide::engine::json;

use cases::{PORT, cases, recorded};

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");

#[test]
fn rest_applications_record() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("a free port");
    let port = listener.local_addr().expect("an address").port();
    let recorded = recorded();
    let ours = program::run(CARAMEL_OXIDE, &listener, &cases());
    let problems = ours.into_iter().filter_map(|(name, ours)| {
        let want = json::json(&recorded[&name]).replace(&PORT.to_string(), &port.to_string());
        let want = json::parse(want.as_bytes()).expect("an entry of the record");
        (ours != want).then(|| format!("{name}: {ours}\n  air-apparent: {want}"))
    });
    let problems: Vec<String> = problems.collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
