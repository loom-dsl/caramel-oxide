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

//! Shared support: processes of shell scripts, and a mark that says whether any
//! of them is left.

use std::ffi::OsString;
use std::fs::File;
use std::future::Future;
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use tempfile::TempDir;
use tokio::net::unix::pipe;

/// Bounds every wait that no test is about.
pub const HANG_GUARD: Duration = Duration::from_mins(5);

/// Returns the test's own environment without git's variables, which a hook
/// that runs the tests may set, and with git's words in English.
pub fn environment() -> Vec<(OsString, OsString)> {
    let ours = std::env::vars_os().filter(|(name, _)| !name.to_string_lossy().starts_with("GIT_"));
    ours.chain([("LC_ALL".into(), "C".into())]).collect()
}

/// Writes an executable file. A process of its own writes it, because a file
/// that is open for writing here could be held by a process another test
/// starts, and the system runs no such file.
pub fn install(file: &Path, text: &str) -> String {
    let script = r#"printf '%s' "$2" > "$1" && chmod 755 "$1""#;
    let mut sh = Command::new("sh");
    let status = sh.args(["-c", script, "sh"]).arg(file).arg(text).status();
    assert!(status.expect("sh runs").success(), "{}", file.display());
    text_of(file)
}

pub fn text_of(path: &Path) -> String {
    path.to_str().expect("a path in UTF-8").to_owned()
}

/// A named pipe that the processes of a tool hold open, so that its end is the
/// end of the last one.
pub struct Mark {
    directory: TempDir,
    /// Does not block. It is read again and again, because macOS does not wake
    /// a reader that waits for the end of a named pipe.
    reader: File,
    /// Holds the pipe open until the tool's processes do.
    writer: Option<pipe::Sender>,
}

impl Mark {
    pub fn new() -> Self {
        let directory = TempDir::new().expect("a directory");
        let path = directory.path().join("mark");
        let made = Command::new("mkfifo").arg(&path).status();
        assert!(made.expect("mkfifo runs").success());
        let options = pipe::OpenOptions::new();
        let reader = options.open_receiver(&path).expect("a reader");
        Self {
            reader: reader.into_nonblocking_fd().expect("a reader").into(),
            writer: Some(options.open_sender(&path).expect("a writer")),
            directory,
        }
    }

    pub fn path(&self) -> String {
        text_of(&self.directory.path().join("mark"))
    }

    pub async fn started(&mut self) {
        let mut read = Vec::new();
        while !read.ends_with(b"started\n") {
            self.read(&mut read).await;
        }
    }

    /// Waits for the end of every process that holds the mark, and returns what
    /// is still in it.
    pub async fn ended(mut self) -> String {
        self.writer = None;
        let mut rest = Vec::new();
        while self.read(&mut rest).await > 0 {}
        String::from_utf8(rest).expect("a text")
    }

    async fn read(&mut self, to: &mut Vec<u8>) -> usize {
        let mut buffer = [0; 64];
        let read = async {
            loop {
                match self.reader.read(&mut buffer) {
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                    read => return read.expect("a pipe"),
                }
            }
        };
        let read = tokio::time::timeout(HANG_GUARD, read).await;
        let read = read.expect("the processes of the tool go on or end");
        to.extend_from_slice(&buffer[..read]);
        read
    }
}

/// Runs `host` until the script of `mark` has started, and then `interrupt`.
pub async fn interrupted<T>(
    mark: &mut Mark,
    run: impl Future<Output = T>,
    interrupt: impl Fn(),
) -> T {
    let interrupt = async {
        mark.started().await;
        interrupt();
    };
    tokio::join!(run, interrupt).0
}
