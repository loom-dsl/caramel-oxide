// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Which engine a repository's words run on.

use std::path::Path;
use std::process::Command;

use crate::engine::Engine;

/// The repository whose words run on caramel-oxide, in lower case.
const ON_CARAMEL_OXIDE: &str = "mesh-intelligence/tpm";

const HOST: &str = "github.com";
const SCHEMES: [&str; 2] = ["https", "ssh"];

const GIT: &str = "git";

/// Prints the address of the remote `origin`, out of the repository's own
/// configuration alone. A worktree has its checkout's.
const ORIGIN: [&str; 4] = ["config", "--local", "--get", "remote.origin.url"];

/// The variables by which git would look at another place than the directory it
/// is asked about. A hook of git has them.
const ELSEWHERE: [&str; 3] = ["GIT_DIR", "GIT_COMMON_DIR", "GIT_CONFIG"];

/// Returns the engine for a word over `directory`: caramel-oxide where its Git
/// remote `origin` is mesh-intelligence/tpm, and the Go engine anywhere else, also
/// where git can read no repository.
#[must_use]
pub fn engine_for(directory: &Path) -> Engine {
    match origin(directory) {
        Some(address) if is_on_caramel_oxide(&address) => Engine::CaramelOxide,
        _ => Engine::AgentKernel,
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

/// Whether `address` is the repository, as `https://`, as `ssh://`, or as
/// `git@github.com:`. GitHub's names do not depend on the case.
fn is_on_caramel_oxide(address: &str) -> bool {
    let address = address.to_ascii_lowercase();
    let (host, path) = match address.split_once("://") {
        Some((scheme, rest)) if SCHEMES.contains(&scheme) => {
            let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
            let host = without_user(host);
            // A port may follow the host.
            (host.split_once(':').map_or(host, |(host, _)| host), path)
        }
        Some(_) => return false,
        None => {
            let (host, path) = address.split_once(':').unwrap_or(("", &address));
            (without_user(host), path)
        }
    };
    let path = path.trim_matches('/');
    host == HOST && path.strip_suffix(".git").unwrap_or(path) == ON_CARAMEL_OXIDE
}

/// Returns the host without the user, or the user and the password, before it.
fn without_user(host: &str) -> &str {
    host.rsplit_once('@').map_or(host, |(_, host)| host)
}

#[cfg(test)]
mod tests {
    use super::is_on_caramel_oxide;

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
            assert!(is_on_caramel_oxide(address), "{address}");
        }
    }

    #[test]
    fn another_address_is_not() {
        for address in [
            "",
            "https://github.com/mesh-intelligence/tpm-reports",
            "https://github.com/mesh-intelligence/tpm-reports.git",
            "https://github.com/mesh-intelligence/tpm.github.io",
            "https://github.com/mesh-intelligence/tpm/wiki",
            "https://github.com/mesh-intelligence",
            "https://github.com",
            "https://github.com/another/mesh-intelligence/tpm",
            "https://github.com/another/tpm",
            "https://github.com.example.org/mesh-intelligence/tpm",
            "https://example.org/github.com/mesh-intelligence/tpm",
            "https://example.org/mesh-intelligence/tpm",
            "https://github.com@example.org/mesh-intelligence/tpm",
            "file://github.com/mesh-intelligence/tpm",
            "git@github.com:mesh-intelligence/tpm-reports.git",
            "git@example.org:mesh-intelligence/tpm.git",
            "/srv/git/mesh-intelligence/tpm.git",
            "mesh-intelligence/tpm",
            "../tpm",
        ] {
            assert!(!is_on_caramel_oxide(address), "{address}");
        }
    }
}
