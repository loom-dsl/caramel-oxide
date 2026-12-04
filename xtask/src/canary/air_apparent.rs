// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The name `air-apparent`, which an application that needs the Go engine starts it
//! by (eng05-two-engines-in-one-repository). It is the engine itself, with no choosing
//! program before it, and hands no engine on: an `agent-kernel` that the application
//! starts is chosen by the directory of that start.
//!
//! The name is a symbolic link to the Go engine that was put aside, and no copy:
//!
//! - That file is there at every moment while the canary is on, because `on` replaces
//!   it by a rename, and only for another Go engine. So the link stays as it is when
//!   `on` takes a new build. It leads to the engine of the words without a second
//!   copy to keep in step, and what runs keeps the file that it has.
//! - A link that leads there is this command's, and nobody else has one. A copy could
//!   not be told from the same release that a person installed under the name.
//!
//! What speaks against it is that whoever writes into the file under the name, as `cp`
//! does, writes into the engine of the words. An install replaces the file, and then
//! the name is no longer this command's. The link is no second name of the file itself,
//! for the reason in place.rs.

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ::canary::{Engine, Prefix};
use anyhow::{Context, Result};

/// Puts the name there, unless a file has it already, and says which of the two.
///
/// # Errors
///
/// Returns an error when the name cannot be made.
pub fn put(prefix: &Prefix) -> Result<String> {
    let name = prefix.air_apparent();
    let leads_to = leads_to(prefix);
    if let Err(error) = symlink(&leads_to, &name)
        && error.kind() != io::ErrorKind::AlreadyExists
    {
        let what = format!("putting {} at {}", leads_to.display(), name.display());
        return Err(error).context(what);
    }
    Ok(if is_ours(prefix) {
        format!("{} is the Go engine itself.", name.display())
    } else {
        stays(&name)
    })
}

/// Takes the name away when [`put`] made it, and says so, or that another file has it.
/// It says nothing where there is none.
///
/// # Errors
///
/// Returns an error when the name cannot be taken away.
pub fn take_away(prefix: &Prefix) -> Result<String> {
    let name = prefix.air_apparent();
    Ok(if is_ours(prefix) {
        fs::remove_file(&name).with_context(|| format!("taking {} away", name.display()))?;
        format!("{} is gone.", name.display())
    } else if fs::symlink_metadata(&name).is_ok() {
        stays(&name)
    } else {
        String::new()
    })
}

/// Whether [`put`] made what has the name.
pub fn is_ours(prefix: &Prefix) -> bool {
    // It fails for a file that is no link, and where there is none.
    fs::read_link(prefix.air_apparent()).is_ok_and(|target| target == leads_to(prefix))
}

/// The Go engine that was put aside, from the directory of the name.
fn leads_to(prefix: &Prefix) -> PathBuf {
    let aside = prefix.engine(Engine::AgentKernel);
    let below = aside.strip_prefix(prefix.path()).unwrap_or(&aside);
    Path::new("..").join(below)
}

fn stays(name: &Path) -> String {
    format!(
        "{} is a file that this command did not put there, and it stays.",
        name.display()
    )
}
