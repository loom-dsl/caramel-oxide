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

//! The arguments of `caramel` and of `caramel-oxide`, parsed once by clap
//! (srd018-the-verdict R1.1, srd023-the-run R1.1).
//!
//! clap reports a usage error of `caramel`, no path, an unknown flag, an unknown
//! `--format`, or a `--library` argument not of the form `<name>=<path>`, on
//! standard error and exits 2, its own usage-error status, which R4.3 keeps.

use std::ffi::OsString;
use std::str::FromStr;

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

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

/// Runs one word of sdlc-manager and prints its report, as `agent-kernel` does.
///
/// The exit status is 0 for a run that succeeded, 2 for one that ended with any
/// other status, and 1 when none started. An argument that is no flag is
/// ignored, an empty value is none, and the last of two values counts.
// clap's own help and version flags would hide a wrong flag after them. Each
// truth here is a flag of its own, and no two make one state.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Parser)]
#[command(
    name = "caramel-oxide",
    args_override_self = true,
    disable_help_flag = true
)]
pub(crate) struct Word {
    /// The word's agent-profile.
    #[arg(long, value_name = "FILE", allow_hyphen_values = true)]
    pub(crate) profile: Option<String>,

    /// The standard library's directory, which paths under `/opt/agent-core/`
    /// lie in, and `agent-core-tools:<path>` in its `tools`.
    #[arg(long, value_name = "DIR", allow_hyphen_values = true)]
    pub(crate) core_root: Option<String>,

    /// The workspace, which the tools run in [default: the profile's
    /// `directory`, or else the directory the command is started in].
    #[arg(long, value_name = "DIR", allow_hyphen_values = true)]
    pub(crate) directory: Option<OsString>,

    /// The file that holds the run's request, which the step `seed` has as its
    /// output.
    #[arg(long, value_name = "FILE", allow_hyphen_values = true)]
    pub(crate) request: Option<OsString>,

    /// The program that a child run is started with [default: this one].
    #[arg(long, value_name = "FILE", allow_hyphen_values = true)]
    pub(crate) child_agent_binary: Option<OsString>,

    /// The file that the run's record is written to as it grows, as JSON Lines.
    #[arg(long, value_name = "FILE", allow_hyphen_values = true)]
    pub(crate) record: Option<OsString>,

    /// Check the profile as before a run, and run nothing.
    #[arg(long, value_name = "TRUTH", value_parser = truth, action = ArgAction::Set)]
    #[arg(num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    #[arg(default_value = "false", hide_default_value = true)]
    pub(crate) validate_config: bool,

    /// Print the program's name and version, and run nothing.
    #[arg(long, short = 'v', value_name = "TRUTH", value_parser = truth, action = ArgAction::Set)]
    #[arg(num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    #[arg(default_value = "false", hide_default_value = true)]
    pub(crate) version: bool,

    /// Print this help, and run nothing.
    #[arg(long, short = 'h', value_name = "TRUTH", value_parser = truth, action = ArgAction::Set)]
    #[arg(num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    #[arg(default_value = "false", hide_default_value = true)]
    pub(crate) help: bool,

    /// Every argument that is no flag.
    #[expect(dead_code, reason = "agent-kernel ignores them, too")]
    #[arg(hide = true)]
    pub(crate) ignored: Vec<OsString>,
}

/// Reads the value of a flag that needs none, in the words agent-kernel takes.
fn truth(text: &str) -> Result<bool, String> {
    match text {
        "1" | "t" | "T" | "true" | "True" | "TRUE" => Ok(true),
        "0" | "f" | "F" | "false" | "False" | "FALSE" => Ok(false),
        _ => Err("it is neither true nor false".to_owned()),
    }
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
