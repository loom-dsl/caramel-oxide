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

//! How a repository comes on the list of those whose words run on caramel-oxide, and
//! off it again (st042-the-repositories-move, st038-a-published-release R3.2).
//!
//! The way back is for the moment in which something goes wrong, so it checks nothing
//! and does what it can.

use std::fs::{self, File};
use std::io;
use std::path::{self, Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use caramel_oxide_chooser::{Engine, Prefix, Repositories, Repository};

use super::held::{self, Held};
use super::version;

/// Where a checkout has the words of its sprint-weaver release, and what they share.
/// A checkout that has not taken the rename of 2026-12-05 keeps them under the old name.
const VENDORED: &str = ".sprint-weaver";
const VENDORED_BEFORE_RENAME: &str = ".sdlc-manager";
const WORDS: &str = "agents";
const CORE_ROOT: &str = "agent-core";
const PROFILE: &str = "profile.yaml";

/// What was done, and for each repository that it was not done for, why not.
pub struct Done {
    pub said: String,
    pub left: Vec<String>,
}

/// Puts the repositories of `checkouts` on the list, each one whose words all load on
/// the caramel-oxide that is installed.
///
/// # Errors
///
/// Returns an error when `agent-kernel` is no choosing program, by which the list
/// would choose nothing, when the installed caramel-oxide does not start, and when
/// the list cannot be read or written. No repository has moved then.
pub fn to_caramel_oxide(prefix: &Prefix, checkouts: &[PathBuf]) -> Result<Done> {
    let program = prefix.program();
    let held = held::by(&program)?;
    ensure!(
        held == Held::Program,
        "{} is {held}, and no choosing program, so the list chooses no engine: run \
         caramel-oxide's install.sh, which puts the choosing program there and keeps the Go \
         engine as air-apparent",
        program.display()
    );
    let engine = prefix.engine(Engine::CaramelOxide);
    let version = version::of(&engine)?;
    let (mut pass, mut left) = (Vec::new(), Vec::new());
    for checkout in checkouts {
        match loads(&engine, &path::absolute(checkout)?) {
            Ok(passed) => pass.push(passed),
            Err(error) => left.push(format!("{}: {error:#}", checkout.display())),
        }
    }
    let mut said = Vec::new();
    let list = change(prefix, |list| {
        for (repository, words) in pass {
            let runs = if list.insert(repository.clone()) {
                "runs"
            } else {
                "was on the list already and runs"
            };
            said.push(format!(
                "{repository} {runs} on {version}, which loads each of its {words} words."
            ));
        }
    })?;
    said.push(format!("On the list: {list}."));
    Ok(Done {
        said: said.join("\n"),
        left,
    })
}

/// Takes `repositories` off the list, each of them a checkout or a name.
///
/// # Errors
///
/// Returns an error when the list cannot be read or written. No repository is back
/// then.
pub fn back(prefix: &Prefix, repositories: &[PathBuf]) -> Result<Done> {
    let (mut named, mut left) = (Vec::new(), Vec::new());
    for repository in repositories {
        // A checkout counts first, since `owner/name` can be the path of one.
        let name = || repository.to_str()?.parse().ok();
        match Repository::of(repository).or_else(name) {
            Some(repository) => named.push(repository),
            None => left.push(format!(
                "{} is no checkout of a repository on github.com, and no owner/name",
                repository.display()
            )),
        }
    }
    let mut said = Vec::new();
    let list = change(prefix, |list| {
        for repository in named {
            said.push(if list.remove(&repository) {
                format!("{repository} runs on the Go engine again.")
            } else {
                format!("{repository} was not on the list.")
            });
        }
    })
    .context("`caramel-oxide-chooser back --all` needs no list")?;
    said.push(format!("On the list: {list}."));
    Ok(Done {
        said: said.join("\n"),
        left,
    })
}

/// Takes every repository off the list, also off one that does not read.
///
/// # Errors
///
/// Returns an error when the list cannot be written.
pub fn all_back(prefix: &Prefix) -> Result<Done> {
    let _alone = alone(prefix)?;
    write(prefix, &Repositories::none())?;
    Ok(Done {
        said: "Every repository runs on the Go engine again.".to_owned(),
        left: Vec::new(),
    })
}

/// Lets `change` change the list, replaces the file when the list is another one then,
/// and returns it.
fn change(prefix: &Prefix, change: impl FnOnce(&mut Repositories)) -> Result<Repositories> {
    let _alone = alone(prefix)?;
    let before = Repositories::read(&prefix.repositories())?;
    let mut list = before.clone();
    change(&mut list);
    if list != before {
        write(prefix, &list)?;
    }
    Ok(list)
}

/// Waits until no other of these commands changes the list, and holds the others up
/// while the returned file is open. One would else undo what the other did. A word
/// that starts does not wait.
fn alone(prefix: &Prefix) -> Result<File> {
    let share = prefix.share();
    let open = File::open(&share).and_then(|share| share.lock().map(|()| share));
    open.with_context(|| {
        format!(
            "there is no install of caramel-oxide at {}",
            share.display()
        )
    })
}

fn write(prefix: &Prefix, list: &Repositories) -> Result<()> {
    let path = prefix.repositories();
    let written = list.write(&path);
    written.with_context(|| format!("writing {}", path.display()))
}

/// Returns the directory of `checkout` that holds the vendored release: the one of
/// the old name only when the new one is not there.
fn vendored(checkout: &Path) -> PathBuf {
    let new = checkout.join(VENDORED);
    let old = checkout.join(VENDORED_BEFORE_RENAME);
    if !new.exists() && old.exists() {
        old
    } else {
        new
    }
}

/// Returns the repository of `checkout` and how many words it has, when `engine` loads
/// each of them.
///
/// # Errors
///
/// Returns an error that names the words that do not load, or says that there is no
/// word or no repository.
fn loads(engine: &Path, checkout: &Path) -> Result<(Repository, usize)> {
    let repository =
        Repository::of(checkout).context("it is no checkout of a repository on github.com")?;
    let words = words(checkout)?;
    ensure!(
        !words.is_empty(),
        "{repository} has no word in {VENDORED}/{WORDS}"
    );
    let mut refused = Vec::new();
    for word in &words {
        if !load(engine, checkout, word).output()?.status.success() {
            refused.push(word.as_str());
        }
    }
    let Some(first) = refused.first() else {
        return Ok((repository, words.len()));
    };
    bail!(
        "{} of the {} words of {repository} do not load: {}. This says why for the first one: {:?}",
        refused.len(),
        words.len(),
        refused.join(", "),
        load(engine, checkout, first)
    )
}

/// Returns the names of the words that `checkout` vendors, in their order.
fn words(checkout: &Path) -> Result<Vec<String>> {
    let directory = vendored(checkout).join(WORDS);
    let entries = match fs::read_dir(&directory) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.with_context(|| format!("reading {}", directory.display()))?,
    };
    let mut words = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.path().join(PROFILE).is_file() {
            words.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    words.sort();
    Ok(words)
}

/// The command that loads a word as a skill starts it, and runs nothing.
fn load(engine: &Path, checkout: &Path, word: &str) -> Command {
    let mut command = Command::new(engine);
    command
        .arg("--profile")
        .arg(vendored(checkout).join(WORDS).join(word).join(PROFILE))
        .arg("--core-root")
        .arg(vendored(checkout).join(CORE_ROOT))
        .arg("--directory")
        .arg(checkout)
        .arg("--validate-config")
        .stdin(Stdio::null());
    command
}
