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

//! The repository that a word is over, by its owner and its name.

use std::fmt::{self, Display, Formatter};
use std::path::Path;
use std::process::Command;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

const HOST: &str = "github.com";
const SCHEMES: [&str; 2] = ["https", "ssh"];

/// What an address may have after the name, and no name ends with.
const SUFFIX: &str = ".git";

const GIT: &str = "git";

/// Prints the address of the remote `origin`, out of the repository's own
/// configuration alone. A worktree has its checkout's.
const ORIGIN: [&str; 4] = ["config", "--local", "--get", "remote.origin.url"];

/// The variables by which git would look at another place than the directory it
/// is asked about. A hook of git has them.
const ELSEWHERE: [&str; 3] = ["GIT_DIR", "GIT_COMMON_DIR", "GIT_CONFIG"];

/// A repository on GitHub, as `owner/name`. It is in lower case, because GitHub's
/// names do not depend on the case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct Repository(String);

impl Repository {
    /// Returns the repository that the Git remote `origin` of `directory` is, and
    /// none where git can read no repository or the remote is not on GitHub.
    #[must_use]
    pub fn of(directory: &Path) -> Option<Self> {
        Self::at(&origin(directory)?)
    }

    /// Returns the repository at `address`, which is written as `https://`, as
    /// `ssh://`, or as `git@github.com:`.
    fn at(address: &str) -> Option<Self> {
        let address = address.to_ascii_lowercase();
        let (host, path) = match address.split_once("://") {
            Some((scheme, rest)) if SCHEMES.contains(&scheme) => {
                let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
                let host = without_user(host);
                // A port may follow the host.
                (host.split_once(':').map_or(host, |(host, _)| host), path)
            }
            Some(_) => return None,
            None => {
                let (host, path) = address.split_once(':').unwrap_or(("", &address));
                (without_user(host), path)
            }
        };
        let path = path.trim_matches('/');
        let path = path.strip_suffix(SUFFIX).unwrap_or(path);
        path.parse().ok().filter(|_| host == HOST)
    }
}

impl FromStr for Repository {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let is_name = |part: &str| {
            let known = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
            part.bytes().all(known) && !["", ".", ".."].contains(&part)
        };
        let repository = text.to_ascii_lowercase();
        match repository.split_once('/') {
            Some((owner, name)) if is_name(owner) && is_name(name) && !name.ends_with(SUFFIX) => {
                Ok(Self(repository))
            }
            _ => Err(format!("`{text}` is no repository, as owner/name is one")),
        }
    }
}

impl TryFrom<String> for Repository {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl Display for Repository {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn origin(directory: &Path) -> Option<String> {
    let mut git = Command::new(GIT);
    git.arg("-C").arg(directory).args(ORIGIN);
    for variable in ELSEWHERE {
        git.env_remove(variable);
    }
    let output = git.output().ok()?;
    let printed = String::from_utf8_lossy(&output.stdout);
    output.status.success().then(|| printed.trim().to_owned())
}

/// Returns the host without the user, or the user and the password, before it.
fn without_user(host: &str) -> &str {
    host.rsplit_once('@').map_or(host, |(_, host)| host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_form_of_the_address_is_the_repository() {
        for address in [
            "https://github.com/mesh-intelligence/tpm",
            "https://github.com/mesh-intelligence/tpm.git",
            "https://github.com/mesh-intelligence/tpm/",
            "https://github.com/mesh-intelligence/tpm.git/",
            "https://GitHub.com/Mesh-Intelligence/TPM.git",
            "https://someone@github.com/mesh-intelligence/tpm.git",
            "https://someone:secret@github.com/mesh-intelligence/tpm.git",
            "https://github.com:443/mesh-intelligence/tpm",
            "ssh://git@github.com/mesh-intelligence/tpm.git",
            "ssh://git@github.com:22/mesh-intelligence/tpm",
            "git@github.com:mesh-intelligence/tpm.git",
            "git@github.com:mesh-intelligence/tpm",
            "git@github.com:/mesh-intelligence/tpm.git/",
            "github.com:mesh-intelligence/tpm",
        ] {
            let repository = Repository::at(address).expect(address);
            assert_eq!(repository.to_string(), "mesh-intelligence/tpm", "{address}");
        }
    }

    #[test]
    fn another_address_is_not() {
        for (address, want) in [
            ("", None),
            (
                "https://github.com/mesh-intelligence/tpm-reports",
                Some("mesh-intelligence/tpm-reports"),
            ),
            (
                "https://github.com/mesh-intelligence/tpm-reports.git",
                Some("mesh-intelligence/tpm-reports"),
            ),
            (
                "https://github.com/mesh-intelligence/tpm.github.io",
                Some("mesh-intelligence/tpm.github.io"),
            ),
            ("https://github.com/mesh-intelligence/tpm/wiki", None),
            ("https://github.com/mesh-intelligence/tpm.git.git", None),
            ("https://github.com/mesh-intelligence", None),
            ("https://github.com", None),
            ("https://github.com/another/mesh-intelligence/tpm", None),
            ("https://github.com/another/tpm", Some("another/tpm")),
            ("https://github.com.example.org/mesh-intelligence/tpm", None),
            ("https://example.org/github.com/mesh-intelligence/tpm", None),
            ("https://example.org/mesh-intelligence/tpm", None),
            ("https://github.com@example.org/mesh-intelligence/tpm", None),
            ("file://github.com/mesh-intelligence/tpm", None),
            (
                "git@github.com:mesh-intelligence/tpm-reports.git",
                Some("mesh-intelligence/tpm-reports"),
            ),
            ("git@example.org:mesh-intelligence/tpm.git", None),
            ("/srv/git/mesh-intelligence/tpm.git", None),
            ("mesh-intelligence/tpm", None),
            ("../tpm", None),
        ] {
            let got = Repository::at(address).map(|repository| repository.to_string());
            assert_eq!(got.as_deref(), want, "{address}");
        }
    }

    #[test]
    fn a_repository_is_written_as_its_owner_and_its_name() {
        let repository: Repository = "Mesh-Intelligence/tpm.io_2".parse().expect("one");
        assert_eq!(repository.to_string(), "mesh-intelligence/tpm.io_2");
        for none in [
            "", "tpm", "/tpm", "a/", "a/b/c", "a/b.git", "../tpm", "a/..", "./a", "a b/c", "a/b\n",
        ] {
            let error = none.parse::<Repository>().expect_err(none);
            assert!(error.starts_with(&format!("`{none}` is no ")), "{error}");
        }
    }
}
