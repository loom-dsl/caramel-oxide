// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Build automation for agent-machine.
//!
//! xtask is a convention rather than a dependency: a workspace binary invoked
//! through the `xtask` cargo alias, so automation is written in Rust with no
//! external build tool installed. Native tasks stay plain cargo; this crate
//! owns the composite gates only.

#![warn(clippy::pedantic)]
#![deny(unsafe_code)]

mod audit;

use std::fmt;
use std::str::FromStr;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

fn main() -> Result<()> {
    Cli::parse().command.run()
}

/// Build automation for agent-machine.
#[derive(Debug, Parser)]
#[command(name = "xtask", about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate the docs tree against the formats design.yaml defines.
    Audit,

    /// Run the use-case integration tests for one release gate.
    TestRelease {
        /// Release to test, as NN.N (for example 00.1).
        #[arg(long)]
        rel: ReleaseId,
    },

    /// Run the full gate: fmt, clippy, tests, then audit.
    Ci,
}

impl Command {
    fn run(self) -> Result<()> {
        match self {
            Self::Audit => audit::run(),
            Self::TestRelease { rel } => bail!(
                "test-release is not implemented yet (release {rel}, target {})",
                rel.target_name()
            ),
            Self::Ci => bail!("ci is not implemented yet"),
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

    /// `audit` is implemented and covered by the audit module's own tests;
    /// these two land in GH-22.
    #[test]
    fn the_remaining_subcommands_report_themselves_unimplemented() {
        let rel = "00.0".parse().expect("well-formed release parses");
        let commands = [Command::TestRelease { rel }, Command::Ci];
        for command in commands {
            assert!(command.run().is_err(), "should be unimplemented");
        }
    }

    #[test]
    fn cli_parses_each_subcommand() {
        assert!(Cli::try_parse_from(["xtask", "audit"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "ci"]).is_ok());
        assert!(Cli::try_parse_from(["xtask", "test-release", "--rel", "00.1"]).is_ok());
    }

    #[test]
    fn cli_rejects_a_malformed_rel_at_parse_time() {
        let err = Cli::try_parse_from(["xtask", "test-release", "--rel", "nonsense"])
            .expect_err("malformed release should fail parsing");
        assert!(err.to_string().contains("NN.N"), "message names the format");
    }
}
