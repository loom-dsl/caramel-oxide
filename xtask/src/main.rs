// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Build automation for caramel-oxide.
//!
//! xtask is a convention rather than a dependency: a workspace binary invoked
//! through the `xtask` cargo alias, so automation is written in Rust with no
//! external build tool installed. Native tasks stay plain cargo; this crate
//! owns the composite gates only.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

mod canary;
mod compare;
mod git;
mod tasks;
mod vendor;
mod version;

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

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
    /// Run the use-case integration tests for one release gate.
    TestRelease {
        /// Release to test, as NN.N (for example 00.1).
        #[arg(long)]
        rel: ReleaseId,
    },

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
            Self::TestRelease { rel } => tasks::test_release(rel),
            Self::Ci => tasks::ci(),
            Self::Advisories => tasks::advisories(),
            Self::VendorSpec { checkout } => vendor::vendor_spec(checkout),
            Self::SpecPin => vendor::check_pin(),
            Self::Compare(options) => compare::compare(&options),
            Self::Canary(command) => command.run(),
            Self::TryTheFence => compare::try_from_behind(),
        }
    }
}

/// A release identifier in the roadmap's `NN.N` form.
///
/// Parsing rejects anything else, so a malformed release never reaches a
/// subcommand body. The cargo test target for a release replaces the dot with
/// an underscore, because neither cargo target names nor Rust identifiers
/// accept dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ReleaseId {
    major: u8,
    minor: u8,
}

impl ReleaseId {
    /// Returns the cargo integration-test target name for this release.
    fn target_name(self) -> String {
        format!("rel{:02}_{}", self.major, self.minor)
    }
}

impl FromStr for ReleaseId {
    type Err = ParseReleaseIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (major, minor) = s.split_once('.').ok_or(ParseReleaseIdError)?;
        if major.len() != 2 || minor.len() != 1 {
            return Err(ParseReleaseIdError);
        }
        Ok(Self {
            major: major.parse().map_err(|_| ParseReleaseIdError)?,
            minor: minor.parse().map_err(|_| ParseReleaseIdError)?,
        })
    }
}

impl fmt::Display for ReleaseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}.{}", self.major, self.minor)
    }
}

/// Returned when a `--rel` value is not in the `NN.N` form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParseReleaseIdError;

impl fmt::Display for ParseReleaseIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a release in the form NN.N, for example 00.1")
    }
}

impl std::error::Error for ParseReleaseIdError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_well_formed_release() {
        let cases = [
            ("00.0", 0, 0),
            ("00.9", 0, 9),
            ("01.0", 1, 0),
            ("99.0", 99, 0),
        ];
        for (input, major, minor) in cases {
            let parsed: ReleaseId = input.parse().expect("well-formed release parses");
            assert_eq!(parsed, ReleaseId { major, minor }, "case: {input}");
            assert_eq!(parsed.to_string(), input, "round trip: {input}");
        }
    }

    #[test]
    fn rejects_a_malformed_release() {
        let cases = [
            "nonsense", // no separator at all
            "0.0",      // major is one digit
            "000.0",    // major is three digits
            "00.10",    // minor is two digits
            "00.",      // minor missing
            ".0",       // major missing
            "aa.b",     // not numeric
            "00.0.0",   // trailing component
        ];
        for input in cases {
            assert!(
                input.parse::<ReleaseId>().is_err(),
                "should reject: {input}"
            );
        }
    }

    #[test]
    fn target_name_replaces_the_dot() {
        let cases = [
            ("00.0", "rel00_0"),
            ("00.9", "rel00_9"),
            ("99.0", "rel99_0"),
        ];
        for (input, want) in cases {
            let parsed: ReleaseId = input.parse().expect("well-formed release parses");
            assert_eq!(parsed.target_name(), want, "case: {input}");
        }
    }

    // Every subcommand is implemented, so no test asserts otherwise. Each is
    // covered where it lives: `test-release` and `ci` in `tasks`, `vendor-spec` and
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
        assert!(Cli::try_parse_from(["xtask", "test-release", "--rel", "00.1"]).is_ok());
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

    #[test]
    fn cli_rejects_a_malformed_rel_at_parse_time() {
        let err = Cli::try_parse_from(["xtask", "test-release", "--rel", "nonsense"])
            .expect_err("malformed release should fail parsing");
        assert!(err.to_string().contains("NN.N"), "message names the format");
    }
}
