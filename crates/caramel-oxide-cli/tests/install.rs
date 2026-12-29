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

//! In an empty home, install.sh gives an `agent-kernel` that runs the check word:
//! the first half of st038-a-published-release AC1, and ep009-the-engine-is-released
//! AC2 (ARCHITECTURE decision 17, GH-329). The release that it installs is served
//! from a file:// mirror and holds this build of caramel-oxide. The choosing
//! program's tests install over the Go engine and over a canary
//! (chooser/tests/install.rs).
//!
//! The word runs with an environment of its own: the home, and a `PATH` of its
//! `bin`, the system's directories, and a directory with the programs that the word
//! calls, which the test takes from its own `PATH`. It fails, and does not skip,
//! where one of them is missing, as the wasm32 smoke stage of `cargo xtask ci` does
//! without wasmtime.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The installer, at the root of this repository.
const INSTALL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../install.sh");

const CARAMEL_OXIDE: &str = env!("CARGO_BIN_EXE_caramel-oxide");

/// The programs that the check word calls, beside the system's.
const TOOLS: [&str; 4] = ["spec-corpus", "jv", "yq", "gh"];

/// The credential that the word's calls of GitHub take, where the test has one.
const CREDENTIAL: &str = "GH_TOKEN";

/// What the word's report holds where the corpus passed its gate.
const PASSED: &str = r#""verdict":"passed""#;

/// Returns the directory of this repository.
fn repository() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().expect("the repository is there")
}

/// Makes `directory` hold a link to each of [`TOOLS`] as the `PATH` of the test
/// finds it.
///
/// # Panics
///
/// Panics naming the programs that are not on the `PATH`.
fn tools(directory: &Path) {
    let path = env::var_os("PATH").unwrap_or_default();
    let mut missing = Vec::new();
    for tool in TOOLS {
        let found = env::split_paths(&path)
            .map(|place| place.join(tool))
            .find(|program| program.is_file());
        match found {
            Some(program) => symlink(&program, directory.join(tool)).expect("link to it"),
            None => missing.push(tool),
        }
    }
    assert!(
        missing.is_empty(),
        "the check word calls {}, which are not on the PATH: install them (README, Build and \
         test) and put them on the PATH",
        missing.join(", ")
    );
}

/// Writes a release to `place` as a mirror has it: this build of caramel-oxide, a
/// choosing program, and SHA256SUMS of both.
fn release(place: &Path) {
    fs::create_dir_all(place).expect("make the mirror");
    fs::copy(CARAMEL_OXIDE, place.join("caramel-oxide")).expect("copy the engine");
    // Any file serves as the choosing program: the installer checks it and puts it
    // in the install's directory, and it starts it in no home that has no engine.
    fs::write(place.join("caramel-oxide-chooser"), "not started\n").expect("write it");
    let output = Command::new("/usr/bin/shasum")
        .args(["-a", "256", "caramel-oxide", "caramel-oxide-chooser"])
        .current_dir(place)
        .output()
        .expect("shasum runs");
    assert!(output.status.success(), "{}", shown(&output));
    fs::write(place.join("SHA256SUMS"), output.stdout).expect("write the sums");
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("a text")
}

fn shown(output: &Output) -> String {
    format!(
        "{:?}\n{}{}",
        output.status,
        text(&output.stdout),
        text(&output.stderr)
    )
}

#[test]
fn an_empty_home_gets_an_agent_kernel_that_runs_the_check_word() {
    let dir = tempfile::tempdir().expect("a directory");
    let root = dir.path().canonicalize().expect("it is there");
    let (home, mirror, tools_dir) = (root.join("home"), root.join("mirror"), root.join("tools"));
    for directory in [&home, &tools_dir] {
        fs::create_dir(directory).expect("make a directory");
    }
    tools(&tools_dir);
    release(&mirror.join("latest/download"));
    let bin = home.join(".local/bin");
    let path = format!("{}:/usr/bin:/bin:{}", bin.display(), tools_dir.display());
    let credential: Option<OsString> = env::var_os(CREDENTIAL).filter(|value| !value.is_empty());
    let prepare = |command: &mut Command| {
        command
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &path)
            .current_dir(repository());
        if let Some(credential) = &credential {
            command.env(CREDENTIAL, credential);
        }
    };

    let mut install = Command::new("/bin/sh");
    install
        .arg(INSTALL)
        .arg(format!("--url=file://{}", mirror.display()));
    prepare(&mut install);
    let output = install.output().expect("the installer runs");
    assert!(output.status.success(), "{}", shown(&output));
    let agent_kernel = bin.join("agent-kernel");
    let said = text(&output.stdout);
    let itself = format!("{} is caramel-oxide itself", agent_kernel.display());
    assert!(said.contains(&itself), "{said}");
    let spec_corpus = format!("spec-corpus is on the PATH, at {}", tools_dir.display());
    assert!(said.contains(&spec_corpus), "{said}");
    let engine = fs::read(&agent_kernel).expect("agent-kernel is there");
    assert!(
        engine == fs::read(CARAMEL_OXIDE).expect("the engine"),
        "a copy of the engine"
    );

    let mut word = Command::new("agent-kernel");
    word.args([
        "--profile",
        ".sdlc-workflows/agents/check/profile.yaml",
        "--core-root",
        ".sdlc-workflows/agent-core",
        "--directory",
    ])
    .arg(repository());
    prepare(&mut word);
    let output = word.output().expect("agent-kernel runs");
    let (report, run) = (text(&output.stdout), text(&output.stderr));
    assert!(report.contains(PASSED), "{}", shown(&output));
    if credential.is_some() {
        assert_eq!(output.status.code(), Some(0), "{}", shown(&output));
        assert!(run.ends_with("final machine state: Done\n"), "{run}");
    } else {
        // Without a credential the word's view of GitHub differs, and the check can
        // end drifted for that alone: the word ran to its end, and the corpus passed.
        assert!(
            matches!(output.status.code(), Some(0 | 2)),
            "{}",
            shown(&output)
        );
        assert!(run.contains("\nfinal machine state: "), "{run}");
    }
}
