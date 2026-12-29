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

//! The built `caramel` binary, run in a directory, and what it wrote.

use std::process::Output;

/// The vendored v2.0/ of loom-specification, which every fixture path is
/// relative to, so findings name the paths language.yaml writes.
pub const SPEC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../caramel-oxide/tests/loom-specification/v2.0"
);

/// The declaration sets these tests write themselves.
pub const SETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/ft001_the_verdict/sets");

/// The set no fixture covers, under [`SETS`].
pub const REVIEW_DESK: &str = "review-desk";

/// A fixture set that loads completely and draws no finding.
pub const PASSING: &str = "fixtures/specification/compose-binding/valid.yaml";

/// A fixture set that loads completely and draws one R-MACH-011 finding.
pub const FAILING: &str = "fixtures/specification/machine-transitions/undeclared-next.yaml";

/// One run of `caramel`: its exit status and what it wrote to each stream.
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Runs `caramel` with `arguments` in `directory`.
pub fn caramel(directory: &str, arguments: &[&str]) -> Run {
    let mut command = assert_cmd::cargo::cargo_bin_cmd!("caramel");
    let output = command
        .current_dir(directory)
        .args(arguments)
        .output()
        .expect("the built caramel binary runs");
    run(&output)
}

/// Reads a finished run's status and streams.
pub fn run(output: &Output) -> Run {
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout.clone()).expect("standard output is UTF-8"),
        stderr: String::from_utf8(output.stderr.clone()).expect("standard error is UTF-8"),
    }
}
