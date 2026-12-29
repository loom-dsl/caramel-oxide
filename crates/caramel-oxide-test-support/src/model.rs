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

//! A model's provider on this host ([`Model`]) and the word `design`, whose one
//! tool asks it ([`Design`]), for the tests of `cargo xtask compare`: its unit
//! tests and tests/compare.rs.

use std::fs;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::http::{HANG_GUARD, Request, listener};

/// A provider that hands each connection on to an answer, once it has told of the
/// request.
pub struct Model {
    /// Its host and its port.
    pub address: String,
    asked: Receiver<String>,
}

impl Model {
    /// Starts one that reads each request whole, tells of it, and then gives the
    /// connection to `answer`, while the test is there to be told.
    ///
    /// # Panics
    ///
    /// Panics when there is no free port, and in its own thread when a request
    /// cannot be read.
    pub fn new(answer: impl Fn(TcpStream) + Send + 'static) -> Self {
        let listener = listener();
        let address = listener.local_addr().expect("its address").to_string();
        let (tell, asked) = mpsc::channel();
        thread::spawn(move || {
            for connection in listener.incoming() {
                let connection = connection.expect("a connection");
                let request = Request::read(&connection);
                // The test can be over.
                if tell.send(request.text()).is_ok() {
                    answer(connection);
                }
            }
        });
        Self { address, asked }
    }

    /// One that answers each request with `body`.
    #[must_use]
    pub fn answering(body: &str) -> Self {
        let answer = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        Self::new(move |mut connection| {
            // The engine can have broken off.
            let _ = std::io::Write::write_all(&mut connection, answer.as_bytes());
        })
    }

    /// Returns the next request it was asked, as [`Request::text`] writes it.
    ///
    /// # Panics
    ///
    /// Panics when it is asked nothing within [`HANG_GUARD`].
    #[must_use]
    pub fn was_asked(&self) -> String {
        let asked = self.asked.recv_timeout(HANG_GUARD);
        asked.expect("the model is asked")
    }
}

/// The word `design`, whose one tool asks the model at the provider it was given.
pub struct Design {
    /// Its profile.
    pub profile: PathBuf,
    /// The tool declaration that names the provider.
    pub binding: PathBuf,
}

impl Design {
    /// Writes the word under `directory`, in agents/design, with the provider
    /// `provider`, a host and a port, and a comment after it.
    ///
    /// # Panics
    ///
    /// Panics when a file cannot be written.
    #[must_use]
    pub fn new(directory: &Path, provider: &str) -> Self {
        let agent = directory.join("agents/design");
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&agent);
        fs::create_dir_all(agent.join("llm")).expect("make the directory");
        let header = |kind: &str| format!("kind: {kind}\nschema_version: 1\n");
        let files = [
            (
                "profile.yaml",
                header("agent-profile")
                    + "name: design\nmachine: machine.yaml\ntools: [tools.yaml]\n\
                       tool_declarations: [llm/default.yaml]\n",
            ),
            ("tools.yaml", header("tool-selection") + "tools: [ask]\n"),
            (
                "llm/default.yaml",
                header("tool-declaration")
                    + "unit: u\ntools:\n  - name: ask\n    type: builtin\n    init: invoke_llm\n    \
                       config:\n      provider_url: http://"
                    + provider
                    + " # the stand-in\n",
            ),
        ];
        for (file, text) in files {
            fs::write(agent.join(file), text).expect("write the file");
        }
        Self {
            profile: agent.join("profile.yaml"),
            binding: agent.join("llm/default.yaml"),
        }
    }
}
