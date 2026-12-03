// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The arguments of `caramel`, parsed once by clap (srd018-the-verdict R1.1).
//!
//! clap reports a usage error, no path, an unknown flag, an unknown
//! `--format`, or a `--library` argument not of the form `<name>=<path>`, on
//! standard error and exits 2, its own usage-error status, which R4.3 keeps.

use std::str::FromStr;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// What separates a library root's name from its path.
const LIBRARY_SEPARATOR: char = '=';

/// caramel-oxide, the Rust engine for Loom 2.0.
#[derive(Debug, Parser)]
#[command(name = "caramel", version)]
pub(crate) struct Cli {
    /// The command to run.
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// The commands `caramel` runs, one per verb.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Check one declaration set against Loom 2.0.0's static statements.
    Check(Check),
    /// Run one profile against the results a script holds, and write the run's
    /// record: no program starts, and no request is sent.
    ///
    /// A script is JSON Lines, one object for each step that a host would
    /// perform, in order: `tool`, the step's tool; then `exit`, the status its
    /// program exits with, or `signal`, the signal the step raises, whatever
    /// its kind; and `output`, a text, or any other JSON value, which stands
    /// for its compact text. A step that the engine decides by itself, as a
    /// `value_predicate` or a `compose`, has no line.
    ///
    /// The record goes to standard output as JSON Lines, up to where the
    /// script and the run part, and everything else to standard error. The
    /// exit status is 0 for a run that succeeded, 1 for one that ended with any
    /// other status, and 2 when none ran to its end.
    Run(Run),
}

/// The arguments of `caramel check`.
#[derive(Debug, Args)]
pub(crate) struct Check {
    /// How findings are written to standard output: text for a reader, or
    /// json, one JSON object per finding per line, for a program.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub(crate) format: Format,

    /// Where libraries and packages lie.
    #[command(flatten)]
    pub(crate) roots: Roots,

    /// The files and directories whose documents, and every document they
    /// reach, form the set. A directory contributes every `.yaml` and `.yml`
    /// file beneath it.
    #[arg(required = true, value_name = "PATH")]
    pub(crate) paths: Vec<String>,
}

/// The arguments of `caramel run`.
#[derive(Debug, Args)]
pub(crate) struct Run {
    /// The file that holds the results.
    #[arg(long, value_name = "FILE")]
    pub(crate) script: String,

    /// The file that holds the run's request, which the step `seed` has as its
    /// output.
    #[arg(long, value_name = "FILE")]
    pub(crate) request: Option<String>,

    /// Where libraries and packages lie.
    #[command(flatten)]
    pub(crate) roots: Roots,

    /// The agent-profile whose machine runs.
    #[arg(value_name = "PROFILE")]
    pub(crate) profile: String,
}

/// The directories that a path in a library or a package resolves against,
/// which every command that loads a profile takes.
#[derive(Debug, Default, Args)]
pub(crate) struct Roots {
    /// A library root, `<name>=<path>`: a path under `/opt/<name>/` resolves
    /// against `<path>`, over any root a profile declares. Repeat it for each
    /// root.
    #[arg(long = "library", value_name = "NAME=PATH")]
    pub(crate) libraries: Vec<Library>,

    /// The standard library's directory: a path under `/opt/agent-core/`
    /// resolves against it, unless `--library agent-core=<path>` names
    /// another, and `agent-core-tools:<path>` against its `tools` directory.
    #[arg(long = "core-root", value_name = "DIR")]
    pub(crate) core_root: Option<String>,
}

/// How a run's findings are written (srd018-the-verdict R3.1, R3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Format {
    /// Rendered for a terminal through miette.
    Text,
    /// JSON Lines, one object per finding.
    Json,
}

/// A library root named on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Library {
    /// The root's name, as `/opt/<name>/` writes it.
    pub(crate) name: String,
    /// The directory it resolves to.
    pub(crate) path: String,
}

impl FromStr for Library {
    type Err = String;

    fn from_str(argument: &str) -> Result<Self, Self::Err> {
        match argument.split_once(LIBRARY_SEPARATOR) {
            Some((name, path)) if !name.is_empty() && !path.is_empty() => Ok(Self {
                name: name.to_owned(),
                path: path.to_owned(),
            }),
            _ => Err(format!("`{argument}` is not of the form <name>=<path>")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_is_a_name_and_a_path() {
        let library: Library = "agent-core=/srv/agent-core".parse().expect("well formed");
        assert_eq!(library.name, "agent-core");
        assert_eq!(library.path, "/srv/agent-core");
        let library: Library = "lib=a=b".parse().expect("the first `=` separates");
        assert_eq!(library.path, "a=b");
    }

    #[test]
    fn a_library_without_a_name_or_a_path_is_refused() {
        for argument in ["agent-core", "=path", "name=", "="] {
            assert!(argument.parse::<Library>().is_err(), "{argument}");
        }
    }
}
