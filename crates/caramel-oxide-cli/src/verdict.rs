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

//! One run of `caramel check`: the set loaded and checked, its findings
//! written to standard output in R3.3's order, its I/O errors and unresolved
//! references reported on standard error, the references in the order of
//! their files and spans, and the exit status (srd018-the-verdict R3, R4).
//! `caramel run` and `caramel-oxide` check their profile in the same way before
//! they run it.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use anyhow::Context;
use caramel_oxide::Finding;
use caramel_oxide::check::{self, Checked};
use caramel_oxide::model::{DocumentSet, Reference, Target};

use crate::args::{Check, Format, Roots};
use crate::load::{self, Failure, Loaded, Operation};
use crate::render::{self, Theme};

/// What each message on standard error opens with.
const PREFIX: &str = "caramel";

/// What a failure to write standard output is reported as.
pub(crate) const WRITING: &str = "cannot write standard output";

/// How a run exits (srd018-the-verdict R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// The set loaded completely and yielded no finding (R4.1).
    Clean,
    /// The set yielded a finding, and no error occurred (R4.2).
    Findings,
    /// An I/O error occurred, an unresolved reference among them; it takes
    /// precedence over a finding (R4.3). clap exits with the same status on
    /// a usage error before a run starts.
    Error,
}

impl From<Status> for ExitCode {
    fn from(status: Status) -> Self {
        Self::from(match status {
            Status::Clean => 0,
            Status::Findings => 1,
            Status::Error => 2,
        })
    }
}

/// Where a command writes the findings of a set that is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stream {
    /// Standard output, for a command whose result they are.
    Output,
    /// Standard error.
    Error,
}

/// Runs `caramel check` with `arguments`, returning how it exits.
pub(crate) fn run(arguments: &Check) -> Status {
    let Check {
        format,
        roots,
        paths,
    } = arguments;
    checked(paths, roots, *format, Stream::Output, report)
        .err()
        .unwrap_or(Status::Clean)
}

/// Loads and checks the set that `paths` name. The findings of a set that is
/// refused go to `stream` in `format`, and each error to `report`.
///
/// # Errors
///
/// Returns how a command exits that is given such a set: `Findings` or
/// `Error`.
pub(crate) fn checked(
    paths: &[String],
    roots: &Roots,
    format: Format,
    stream: Stream,
    report: fn(&str),
) -> Result<Checked<DocumentSet>, Status> {
    let Loaded {
        set,
        texts,
        failures,
    } = load::load(paths, roots);
    let refusal = match check::check(set) {
        Ok(set) => return Ok(set),
        Err(refusal) => refusal,
    };
    let mut status = Status::Findings;
    let findings = refusal.findings();
    let written = match stream {
        Stream::Output => standard_output()
            .and_then(|out| write_findings(findings, &texts, format, out))
            .context(WRITING),
        Stream::Error => write_findings(findings, &texts, format, io::stderr())
            .context("cannot write standard error"),
    };
    if let Err(error) = written {
        report(&format!("{error:#}"));
        status = Status::Error;
    }
    for path in refusal.unreadable() {
        report(&unreadable(path, failures.get(path)));
        status = Status::Error;
    }
    let mut references: Vec<&Reference> = refusal.unresolved().iter().collect();
    references.sort_by(|a, b| (&a.from, a.span, &a.node).cmp(&(&b.from, b.span, &b.node)));
    for reference in references {
        report(&unresolved(reference, &failures));
        status = Status::Error;
    }
    Err(status)
}

/// Writes every finding to `out` in `format`, rendering text with colour only
/// for a terminal.
fn write_findings(
    findings: &[Finding],
    texts: &BTreeMap<String, String>,
    format: Format,
    out: impl Write + IsTerminal,
) -> io::Result<()> {
    let theme = if out.is_terminal() {
        Theme::Colour
    } else {
        Theme::Plain
    };
    let mut out = io::BufWriter::new(out);
    for finding in findings {
        match format {
            Format::Json => writeln!(out, "{}", check::json_line(finding)),
            Format::Text => {
                let text = texts.get(finding.file()).map(String::as_str);
                writeln!(out, "{}", render::text(finding, text, theme))
            }
        }?;
    }
    out.flush()
}

/// Returns standard output as a file of its own, so that a write its
/// descriptor refuses is an error: std's handle passes over the errors of a
/// closed descriptor as if the write had been made (R4.3).
#[cfg(unix)]
pub(crate) fn standard_output() -> io::Result<impl Write + IsTerminal> {
    use std::os::fd::AsFd;
    io::stdout().as_fd().try_clone_to_owned().map(File::from)
}

/// Returns standard output, where no descriptor of its own can be taken.
#[cfg(not(unix))]
pub(crate) fn standard_output() -> io::Result<impl Write + IsTerminal> {
    Ok(io::stdout())
}

/// Writes one message of `caramel` to standard error.
pub(crate) fn report(message: &str) {
    say(&format!("{PREFIX}: {message}"));
}

/// Writes one line to standard error, at once, so that another process which
/// writes there too does not cut it.
pub(crate) fn say(line: &str) {
    // Best effort: when standard error cannot be written, nothing is left to
    // tell, and the exit status still says how the command ended.
    let _ = io::stderr().write_all(format!("{line}\n").as_bytes());
}

/// The message for a named path that could not be read or listed.
fn unreadable(path: &str, failure: Option<&Failure>) -> String {
    match failure {
        Some(failure) => format!(
            "cannot {} {path}: {}",
            verb(failure.operation),
            failure.error
        ),
        None => format!("cannot read {path}"),
    }
}

/// The message for a reference that leads to no document: the referring file,
/// the reference's span and node path, and the resolved path with why it could
/// not be read, or why there is no path (R1.5).
fn unresolved(reference: &Reference, failures: &BTreeMap<String, Failure>) -> String {
    let (start, end) = (reference.span.start(), reference.span.end());
    let at = format!(
        "{}:{}:{}-{}:{} {}",
        reference.from,
        start.line(),
        start.column(),
        end.line(),
        end.column(),
        reference.node
    );
    let names = match &reference.target {
        Target::Path(path) => {
            let why = match failures.get(path) {
                Some(failure) => {
                    format!("cannot {} it: {}", verb(failure.operation), failure.error)
                }
                None => "it cannot be read".to_owned(),
            };
            format!("{path}, and {why}")
        }
        Target::UndeclaredRoot(root) => {
            format!("the library root {root}, which no profile's `libraries` declares")
        }
        Target::UndeclaredPackage(package) => {
            format!("the package {package}, which no profile's `packages` declares")
        }
        Target::NoDirectory(name) => {
            format!(
                "{name}, which has no directory in this run; --core-root <dir> gives the standard library's"
            )
        }
        Target::UnknownPackage(package) => {
            format!(
                "the package {package}, which no packages.yaml names, up the tree from the file or beside the core root"
            )
        }
        Target::PackageSource { package, index } => {
            format!(
                "the package {package}, whose entry in {index} has a prefix that is not empty or more than one source"
            )
        }
        Target::NotADependency { package, of } => {
            format!(
                "the package {package}, which is not among the dependencies of the package {of}"
            )
        }
    };
    format!("unresolved reference: {at} names {names}")
}

fn verb(operation: Operation) -> &'static str {
    match operation {
        Operation::Read => "read",
        Operation::List => "list",
    }
}
