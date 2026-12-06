// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Build automation for caramel-oxide.
//!
//! xtask is a convention rather than a dependency: a workspace binary invoked
//! through the `xtask` cargo alias, so automation is written in Rust with no
//! external build tool installed. Native tasks stay plain cargo; this crate
//! owns the composite gates only.

mod canary;
mod compare;
mod git;
mod release;
mod tasks;
mod vendor;
mod version;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

fn main() -> Result<ExitCode> {
    // The comparison's suite starts this binary under the engine's name.
    if compare::wrapper::is_called() {
        return Ok(compare::wrapper::main());
    }
    Cli::parse().command.run().map(|()| ExitCode::SUCCESS)
}

/// Returns the workspace root, one level above the xtask crate.
///
/// It is resolved from the manifest directory at compile time rather than
/// from the working directory, so a task reads the same tree whichever
/// subdirectory cargo was invoked from. This is a compile-time constant, not
/// a runtime environment read.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the xtask crate always sits one level below the workspace root")
        .to_path_buf()
}

/// Build automation for caramel-oxide.
#[derive(Debug, Parser)]
#[command(name = "xtask", about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run the full gate: fmt, clippy, the spec pin, tests, the wasm32 build,
    /// the wasm32 smoke test, then advisories. The corpus under docs/ is
    /// sdlc-manager's check's to gate, not xtask's (GH-141).
    Ci,

    /// Check the dependency tree against the `RustSec` advisory database.
    Advisories,

    /// Vendor the Loom specification's v2.0/ at its frozen tag and write its pin.
    VendorSpec {
        /// The loom-specification checkout to take it from, read with git at
        /// the tag and never through its working tree [default: the
        /// loom-specification checkout beside this repository].
        #[arg(long)]
        checkout: Option<PathBuf>,
    },

    /// Check the vendored Loom specification against its pin.
    SpecPin,

    /// Build caramel-oxide's release for macOS on arm64: the engine and the
    /// choosing program, with the version of the tag `caramel-oxide/v*` at HEAD
    /// or none, and SHA256SUMS of them, under target/release-files
    /// (ARCHITECTURE decision 17, GH-328).
    Release {
        /// Then make the GitHub release of the tag at HEAD with the four files.
        /// It needs the tag and an unchanged checkout.
        #[arg(long)]
        publish: bool,
    },

    /// Run sdlc-manager's suite on two engines and say for each word whether its
    /// runs do the same on both.
    Compare(compare::Options),

    /// Turn the canary on or off, move a repository to caramel-oxide or back, or say
    /// where it stands.
    ///
    /// While it is on, a program has the name `agent-kernel`. It starts
    /// caramel-oxide for a word of the repositories on its list and the Go engine for
    /// any other (st030-tpm-starts-the-rust-engine, st042-the-repositories-move).
    #[command(subcommand)]
    Canary(canary::Command),

    /// Try to leave the fence that `compare` puts around the suite, which starts
    /// this before any test.
    #[command(name = compare::TRIAL, hide = true)]
    TryTheFence,
}

impl Command {
    fn run(self) -> Result<()> {
        match self {
            Self::Ci => tasks::ci(),
            Self::Advisories => tasks::advisories(),
            Self::VendorSpec { checkout } => vendor::vendor_spec(checkout),
            Self::SpecPin => vendor::check_pin(),
            Self::Release { publish } => release::release(publish),
            Self::Compare(options) => compare::compare(&options),
            Self::Canary(command) => command.run(),
            Self::TryTheFence => compare::try_from_behind(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_release() {
        assert!(Cli::try_parse_from(["xtask", "release"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "release", "--publish"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "release", "--tag", "x"]).is_err());
    }

    // Every subcommand is implemented, so no test asserts otherwise. Each is
    // covered where it lives: `ci` and `advisories` in `tasks`, `vendor-spec` and
    // `spec-pin` in `vendor`, `compare` in `compare` and in tests/compare.rs,
    // `canary` in `canary` and in tests/canary.rs. A test
    // here that called `Command::Ci.run()` would spawn the whole pipeline, including
    // a nested `cargo test`.

    #[test]
    fn cli_parses_each_subcommand() {
        assert!(Cli::try_parse_from(["xtask", "ci"]).is_ok());
        assert!(
            Cli::try_parse_from(["xtask", "audit"]).is_err(),
            "the corpus audit is gone (GH-141)"
        );
        assert!(
            Cli::try_parse_from(["xtask", "test-release", "--rel", "00.1"]).is_err(),
            "no release has tests of its own (GH-310)"
        );
        assert!(Cli::try_parse_from(["xtask", "spec-pin"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "vendor-spec"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "vendor-spec", "--checkout", "../spec"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "compare"]).is_ok());
        let all = "xtask compare --sdlc-manager suite --home home --engine one --engine other \
                   --word close --word merge";
        assert!(Cli::try_parse_from(all.split_whitespace()).is_ok());
        let renamed = "xtask compare --sprint-weaver suite --home home";
        assert!(Cli::try_parse_from(renamed.split_whitespace()).is_ok());
        for canary in [
            "xtask canary on --commit 569c1d6",
            "xtask canary on --commit 569c1d6 --prefix home",
            "xtask canary off --prefix home",
            "xtask canary status",
            "xtask canary status --directory ../tpm --since 2026-12-03T14:00:00Z",
            "xtask canary move ../tpm",
            "xtask canary move ../tpm ../paperkit --prefix home",
            "xtask canary back ../tpm mesh-intelligence/paperkit --prefix home",
            "xtask canary back --all",
        ] {
            assert!(Cli::try_parse_from(canary.split(' ')).is_ok(), "{canary}");
        }
        for refused in [
            "xtask canary on",
            "xtask canary on --commit main",
            "xtask canary status --since today",
            "xtask canary move",
            "xtask canary back",
            "xtask canary back --all ../tpm",
        ] {
            assert!(
                Cli::try_parse_from(refused.split(' ')).is_err(),
                "{refused}"
            );
        }
    }
}
