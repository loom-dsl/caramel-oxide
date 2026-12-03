// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The checkout that a build is made from, and the build.
//!
//! The canary runs what was merged: a commit of main, and nothing that is not in it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use anyhow::{Context, Result, bail, ensure};

use crate::{git, version};

/// Where this checkout knows the main branch of the repository from.
pub const MAIN: &str = "refs/remotes/origin/main";

/// The variable that tells the build of caramel-oxide which commit it is of.
const TOLD: &str = "CARAMEL_OXIDE_COMMIT";

/// The packages and the programs of the build, under cargo's target directory.
const PACKAGES: [&str; 2] = ["caramel-oxide-cli", "canary"];
const CARAMEL_OXIDE: &str = "caramel-oxide";
const PROGRAM: &str = "canary";

/// The fewest digits a commit is named by, as git itself shortens it.
const FEWEST_DIGITS: usize = 7;

/// A commit's name, or the beginning of it. A branch is none: the one who turns the
/// canary on says what is built, and not what it is that day.
#[derive(Debug, Clone)]
pub struct Commit(String);

/// The programs that a build has made.
pub struct Built {
    pub caramel_oxide: PathBuf,
    pub program: PathBuf,
}

impl Commit {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Commit {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.bytes().all(|byte| byte.is_ascii_hexdigit());
        if digits && text.len() >= FEWEST_DIGITS {
            Ok(Self(text.to_owned()))
        } else {
            Err(format!(
                "a commit is named by at least {FEWEST_DIGITS} of its hexadecimal digits"
            ))
        }
    }
}

impl Built {
    /// Returns what the built caramel-oxide says of its version, which names
    /// `commit`.
    ///
    /// # Errors
    ///
    /// Returns an error when it does not, or when the other program is not the
    /// canary's, which would then not be known again.
    pub fn version(&self, commit: &str) -> Result<String> {
        let line = version::of(&self.caramel_oxide)?;
        ensure!(
            line.starts_with(CARAMEL_OXIDE) && line.contains(commit),
            "{} --version says `{line}`, and not that it was built from {commit}",
            self.caramel_oxide.display()
        );
        let is_program = |path: &Path| {
            let read = ::canary::is_program(path);
            read.with_context(|| format!("reading {}", path.display()))
        };
        ensure!(
            is_program(&self.program)? && !is_program(&self.caramel_oxide)?,
            "{} and {} cannot be told apart by what is in them",
            self.program.display(),
            self.caramel_oxide.display()
        );
        Ok(line)
    }
}

/// Returns the full name of `commit`, which `checkout` is at.
///
/// # Errors
///
/// Returns an error when the checkout is at another commit or is changed, and when
/// the commit is not in origin/main.
pub fn at(checkout: &Path, commit: &str) -> Result<String> {
    let place = checkout.display();
    let peeled = format!("{commit}^{{commit}}");
    let full =
        ask(checkout, &["rev-parse", "--verify", "--quiet", &peeled]).with_context(|| {
            format!(
                "{place} has no commit {commit}, or more than one: run `git fetch origin` there"
            )
        })?;
    let head = ask(checkout, &["rev-parse", "HEAD"])?;
    ensure!(
        head == full,
        "{place} is at {head}, and not at {full}: switch to it first"
    );
    let changed = ask(
        checkout,
        &["status", "--porcelain", "--untracked-files=normal"],
    )?;
    ensure!(
        changed.is_empty(),
        "{place} is changed, and a build of it would be of no commit:\n{changed}"
    );
    let beside = format!("^{MAIN}");
    let outside = ask(checkout, &["rev-list", "--max-count=1", &full, &beside])
        .with_context(|| format!("{place} has no origin/main: run `git fetch origin` there"))?;
    ensure!(
        outside.is_empty(),
        "{full} is not in origin/main as {place} knows it: merge it, or run `git fetch origin` there \
         when it is merged"
    );
    Ok(full)
}

/// Asks git, and returns what it printed without the last line's end.
fn ask(checkout: &Path, arguments: &[&str]) -> Result<String> {
    let printed = git::run(checkout, arguments)?;
    Ok(String::from_utf8_lossy(&printed).trim_end().to_owned())
}

/// Builds both programs of `checkout`, and tells caramel-oxide that it is of
/// `commit`.
///
/// # Errors
///
/// Returns an error when cargo cannot be started or the build fails.
pub fn build(checkout: &Path, commit: &str) -> Result<Built> {
    let target = checkout.join("target");
    let mut cargo = Command::new("cargo");
    cargo
        .args(["build", "--release", "--locked", "--target-dir"])
        .arg(&target)
        .args(PACKAGES.iter().flat_map(|package| ["--package", package]))
        .args(["--bin", CARAMEL_OXIDE, "--bin", PROGRAM])
        .env(TOLD, commit)
        .current_dir(checkout);
    let status = cargo.status().context("running cargo: is it on PATH?")?;
    if !status.success() {
        bail!("the build of {commit} failed, and nothing was put in place");
    }
    let made = target.join("release");
    Ok(Built {
        caramel_oxide: made.join(CARAMEL_OXIDE),
        program: made.join(PROGRAM),
    })
}
