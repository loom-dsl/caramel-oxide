// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! One run of `caramel check`: the set loaded and checked, its findings
//! written to standard output in R3.3's order, its I/O errors and unresolved
//! references reported on standard error, the references in the order of
//! their files and spans, and the exit status (srd018-the-verdict R3, R4).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use anyhow::{Context, Result};
use caramel_oxide::Finding;
use caramel_oxide::check;
use caramel_oxide::model::{Reference, Target};

use crate::args::{Check, Format};
use crate::load::{self, Failure, Loaded, Operation};
use crate::render::{self, Theme};

/// What each message on standard error opens with.
const PREFIX: &str = "caramel";

/// What a failure to write the findings is reported as.
const WRITING: &str = "cannot write standard output";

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

/// Runs `caramel check` with `arguments`, returning how it exits.
pub(crate) fn run(arguments: &Check) -> Status {
    let Loaded {
        set,
        texts,
        failures,
    } = load::load(&arguments.paths, &arguments.roots);
    let Err(refusal) = check::check(set) else {
        return Status::Clean;
    };
    let mut status = if refusal.findings().is_empty() {
        Status::Clean
    } else {
        Status::Findings
    };
    if let Err(error) = write_findings(refusal.findings(), &texts, arguments.format) {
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
    status
}

/// Writes every finding to standard output in `format`, rendering text with
/// colour only for a terminal.
fn write_findings(
    findings: &[Finding],
    texts: &BTreeMap<String, String>,
    format: Format,
) -> Result<()> {
    let stdout = standard_output().context(WRITING)?;
    let theme = if stdout.is_terminal() {
        Theme::Colour
    } else {
        Theme::Plain
    };
    let mut out = io::BufWriter::new(stdout);
    for finding in findings {
        match format {
            Format::Json => writeln!(out, "{}", render::json(finding)?),
            Format::Text => {
                let text = texts.get(finding.file()).map(String::as_str);
                writeln!(out, "{}", render::text(finding, text, theme))
            }
        }
        .context(WRITING)?;
    }
    out.flush().context(WRITING)
}

/// Returns standard output as a file of its own, so that a write its
/// descriptor refuses is an error: std's handle passes over the errors of a
/// closed descriptor as if the write had been made (R4.3).
#[cfg(unix)]
fn standard_output() -> io::Result<impl Write + IsTerminal> {
    use std::os::fd::AsFd;
    io::stdout().as_fd().try_clone_to_owned().map(File::from)
}

/// Returns standard output, where no descriptor of its own can be taken.
#[cfg(not(unix))]
fn standard_output() -> io::Result<impl Write + IsTerminal> {
    Ok(io::stdout())
}

/// Writes one message to standard error.
fn report(message: &str) {
    // Best effort: when standard error cannot be written, nothing is left to
    // tell, and the exit status still says the run did not finish.
    let _ = writeln!(io::stderr(), "{PREFIX}: {message}");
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
    };
    format!("unresolved reference: {at} names {names}")
}

fn verb(operation: Operation) -> &'static str {
    match operation {
        Operation::Read => "read",
        Operation::List => "list",
    }
}
