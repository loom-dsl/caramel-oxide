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

//! Where a word says which provider its model is at, and how a run is made to
//! ask a relay there instead (st036-every-word-the-same R1.2).
//!
//! A word has a model when a tool that its profile selects is the builtin that
//! asks one, and the declaration of that tool, the word's binding, names the
//! provider's address. The core reads the declarations, as the engine does, and
//! does not check them here: a word that caramel-oxide refuses by mistake is a
//! difference that the comparison has to show.
//!
//! The suite points a copy of the binding at its stand-in, in a directory for
//! temporary files. The recorder puts another file in the place of that copy for
//! the length of a run, and the copy itself back afterwards. It touches no other
//! file: not that of the release, which other tests read at the same time, and
//! none in a repository, where a word could commit the change.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::ops::Range;
use std::path::{Path, PathBuf};

use caramel_oxide::model::{
    Body, Builtin, Document, DocumentSet, Listed, Loading, Located, Need, Profile, Tool, ToolKind,
    Value,
};

use super::record::Started;

/// The builtin that sends a conversation to a model.
const ASKS_A_MODEL: &str = "invoke_llm";

/// The key of its configuration that names the provider.
const PROVIDER: &str = "provider_url";

/// The flag that names the engine's library (srd023-the-run R1.2).
const LIBRARY_FLAG: &str = "--core-root";

/// What an address begins with that a relay can stand at.
const SCHEME: &str = "http://";

/// Where the binding of a run names an address of this machine.
#[derive(Debug, PartialEq, Eq)]
pub struct Binding {
    file: PathBuf,
    /// Its path from the test's directory.
    inside: PathBuf,
    text: String,
    /// The host and the port in the text.
    address: Range<usize>,
}

impl Binding {
    /// Finds the binding of the run that `started` asks for, in a test whose files
    /// lie under `root`. There is none where the run asks no model.
    ///
    /// # Errors
    ///
    /// Returns why the run's requests cannot be kept.
    pub fn of(started: &Started, root: &Path) -> Result<Option<Self>, String> {
        let Some(profile) = started.profile().filter(|_| !started.only_checks()) else {
            return Ok(None);
        };
        // The core knows a file by its path without a step back in it. What cannot
        // be read is the engine's to refuse.
        let Some(profile) = canonical(profile) else {
            return Ok(None);
        };
        let set = load(&profile, started.value(LIBRARY_FLAG).and_then(canonical));
        let tools = match set.document(&profile).map(|found| &found.body) {
            Some(Body::Profile(profile)) => asking_a_model(&set, profile),
            _ => Vec::new(),
        };
        let provider = match tools.as_slice() {
            [] => return Ok(None),
            [tool] => tool
                .config
                .as_ref()
                .and_then(|config| config.value.get(PROVIDER))
                .ok_or_else(|| format!("its binding has no {PROVIDER}"))?,
            more => return Err(format!("it has {} tools that ask a model", more.len())),
        };
        Self::at(provider, root).map(Some)
    }

    fn at(provider: &Located<Value>, root: &Path) -> Result<Self, String> {
        let unread =
            |error: io::Error| format!("its binding {} is not read: {error}", provider.file);
        let file = fs::canonicalize(&*provider.file).map_err(unread)?;
        let root = root.canonicalize().map_err(unread)?;
        let Ok(inside) = file.strip_prefix(&root) else {
            return Err(format!(
                "its binding {} is no file of the test's own",
                file.display()
            ));
        };
        if let Some(repository) = inside
            .ancestors()
            .skip(1)
            .map(|directory| root.join(directory))
            .find(|directory| directory.join(".git").exists())
        {
            return Err(format!(
                "its binding {} lies in the repository {}",
                file.display(),
                repository.display()
            ));
        }
        let text = fs::read_to_string(&file).map_err(unread)?;
        let written = provider.span.bytes();
        // The address itself can hold a password, so no reason repeats it.
        let address = text
            .get(written.clone())
            .and_then(local_address)
            .map(|address| written.start + address.start..written.start + address.end)
            .ok_or_else(|| format!("its {PROVIDER} names no port of this machine over http"))?;
        Ok(Self {
            inside: inside.to_owned(),
            file,
            text,
            address,
        })
    }

    /// The host and the port of the provider.
    pub fn provider(&self) -> &str {
        &self.text[self.address.clone()]
    }

    /// Points the binding at `relay` until what is returned goes. The file itself
    /// is put `aside` for that time, so it comes back with its bytes, its mode, and
    /// its time.
    ///
    /// # Errors
    ///
    /// Returns an error when a file cannot be made or moved, as when another run
    /// has put this one aside.
    pub fn point_at(&self, relay: SocketAddr, aside: &Path) -> io::Result<Repointed> {
        let mut text = self.text.clone();
        text.replace_range(self.address.clone(), &relay.to_string());
        // Each file has its own place there, so that one is put aside only once.
        let original = aside.join(&self.inside);
        let new = original.with_extension("new");
        if let Some(directory) = original.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::hard_link(&self.file, &original)?;
        let repointed = Repointed {
            file: self.file.clone(),
            original,
        };
        fs::write(&new, text)?;
        fs::set_permissions(&new, fs::metadata(&self.file)?.permissions())?;
        // At no moment is there no binding.
        fs::rename(&new, &self.file)?;
        Ok(repointed)
    }
}

/// A binding that names a relay for as long as this is kept.
#[derive(Debug)]
pub struct Repointed {
    pub file: PathBuf,
    /// Where the file itself is in the meantime.
    pub original: PathBuf,
}

impl Drop for Repointed {
    fn drop(&mut self) {
        // It fails when the test has removed its directory, and then there is
        // nothing to put back.
        let _ = fs::rename(&self.original, &self.file);
        // Where nothing was put in its place both names are one file, and that
        // move did nothing.
        let _ = fs::remove_file(&self.original);
    }
}

fn canonical(path: &str) -> Option<String> {
    fs::canonicalize(path).ok()?.to_str().map(str::to_owned)
}

/// Finds the host and the port of an address as it is written in a declaration,
/// where the host is this machine.
fn local_address(written: &str) -> Option<Range<usize>> {
    let start = written.find(SCHEME)? + SCHEME.len();
    let address = &written[start..];
    let address = &address[..address
        .find(|c: char| c.is_whitespace() || "/?#'\"".contains(c))
        .unwrap_or(address.len())];
    let (host, port) = address.rsplit_once(':')?;
    let ip = host.trim_start_matches('[').trim_end_matches(']');
    let is_local = host == "localhost" || ip.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    (is_local && port.parse::<u16>().is_ok()).then(|| start..start + address.len())
}

/// Reads what a profile reaches. What cannot be read is left out, and an engine
/// that is started for it says so.
fn load(profile: &str, library: Option<String>) -> DocumentSet {
    let mut loading = Loading::new();
    if let Some(library) = library {
        loading.core_root(&library);
    }
    loading.name_file(profile);
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => loading.read(&path, fs::read_to_string(&path).ok().as_deref()),
            Need::List(path) => loading.list(&path, list(&path).ok().as_deref()),
        }
    }
    loading.finish()
}

fn list(directory: &str) -> io::Result<Vec<Listed>> {
    fs::read_dir(directory)?
        .map(|entry| {
            let entry = entry?;
            Ok(Listed {
                name: entry.file_name().to_string_lossy().into_owned(),
                directory: entry.path().is_dir(),
            })
        })
        .collect()
}

/// The tools that the profile selects and that are declared, in a unit that it
/// reaches, as the builtin that asks a model.
fn asking_a_model<'s>(set: &'s DocumentSet, profile: &'s Profile) -> Vec<&'s Builtin> {
    let selected: BTreeSet<&str> = profile
        .tools
        .iter()
        .flat_map(|path| set.targets(path))
        .filter_map(|document| match &document.body {
            Body::Selection(selection) => Some(&selection.tools),
            _ => None,
        })
        .flatten()
        .map(|name| name.value.as_str())
        .collect();
    let mut units: Vec<&Document> = profile
        .tool_declarations
        .iter()
        .chain(&profile.tool_config_dirs)
        .flat_map(|path| set.targets(path))
        .collect();
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    while let Some(unit) = units.pop() {
        let Body::Declarations(declared) = &set.assembled(unit).body else {
            continue;
        };
        if !seen.insert(unit.file.as_str()) {
            continue;
        }
        found.extend(
            declared
                .tools
                .iter()
                .map(|tool| &tool.value)
                .filter(|tool| selected.contains(tool.name.value.as_str()))
                .filter_map(asks_a_model),
        );
        units.extend(declared.imports.iter().filter_map(|path| set.target(path)));
    }
    found
}

fn asks_a_model(tool: &Tool) -> Option<&Builtin> {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return None;
    };
    let init = builtin.init.as_ref()?;
    (init.value == ASKS_A_MODEL).then_some(builtin)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    use super::*;

    const UNIT: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\n";

    /// A tool that asks the model at port 5.
    const ASK: &str = "  - name: ask\n    type: builtin\n    init: invoke_llm\n    \
        config: {model: m, provider_url: 'http://127.0.0.1:5/v1'}\n";

    /// A directory of one test with the files given, each a path and its text.
    fn test_directory(name: &str, files: &[(&str, String)]) -> PathBuf {
        let directory = crate::workspace_root()
            .join("target/compare-fixtures/bindings")
            .join(name);
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&directory);
        for (path, text) in files {
            let path = directory.join(path);
            let parent = path.parent().expect("a file lies in a directory");
            fs::create_dir_all(parent).expect("make the directory");
            fs::write(&path, text).expect("write the file");
        }
        directory.canonicalize().expect("it is there")
    }

    /// The files of a word that selects one tool and lists one unit.
    fn word(name: &str, selected: &str, unit: &str) -> [(String, String); 2] {
        [
            (
                format!("agents/{name}/profile.yaml"),
                format!(
                    "kind: agent-profile\nschema_version: 1\nname: {name}\n\
                     packages: [agent-core-tools]\nmachine: machine.yaml\n\
                     tools: [tools.yaml]\ntool_declarations: ['{unit}']\n"
                ),
            ),
            (
                format!("agents/{name}/tools.yaml"),
                format!("kind: tool-selection\nschema_version: 1\ntools: [{selected}]\n"),
            ),
        ]
    }

    fn started(test: &Path, word: &str) -> Started {
        let profile = test.join(format!("agents/{word}/profile.yaml"));
        Started {
            arguments: vec![
                "--profile".to_owned(),
                profile.to_string_lossy().into_owned(),
                format!("--core-root={}", test.join("agent-core").display()),
            ],
            ..Started::default()
        }
    }

    /// One word with a binding of its own that holds `provider`.
    fn bound(name: &str, provider: &str) -> PathBuf {
        let binding = format!(
            "{UNIT}tools:\n  - name: ask\n    type: builtin\n    init: invoke_llm\n    \
             config:\n      model: m\n{provider}"
        );
        let [profile, tools] = word("design", "ask", "llm/default.yaml");
        let files = [
            (profile.0.as_str(), profile.1),
            (tools.0.as_str(), tools.1),
            ("agents/design/llm/default.yaml", binding),
        ];
        test_directory(name, &files)
    }

    fn refused(test: &Path, word: &str) -> String {
        let found = Binding::of(&started(test, word), test);
        found.expect_err("its requests cannot be kept")
    }

    #[test]
    fn a_run_asks_a_model_by_the_builtin_among_the_tools_its_profile_selects() {
        let tools = format!(
            "{UNIT}tools:\n{ASK}  - {{name: invoke_llm, type: exec, binary: jq}}\n  \
             - {{name: other, type: builtin, init: compose}}\n"
        );
        let words = [
            word("asks", "ask", "../../units/tools.yaml"),
            word("asks-by-an-import", "ask", "../../units/imports.yaml"),
            word("asks-by-the-library", "ask", "agent-core-tools:tools.yaml"),
            word("declares-it-only", "other", "../../units/tools.yaml"),
            word(
                "has-a-tool-of-its-name",
                "invoke_llm",
                "../../units/tools.yaml",
            ),
            word("lists-no-unit-there-is", "ask", "../../units/gone.yaml"),
        ];
        let shared = [
            ("units/tools.yaml", tools.clone()),
            (
                "units/imports.yaml",
                format!("{UNIT}imports: [tools.yaml]\ntools: []\n"),
            ),
            ("agent-core/tools/tools.yaml", tools),
        ];
        let files: Vec<(&str, String)> = words
            .iter()
            .flatten()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .chain(shared)
            .collect();
        let test = test_directory("finds", &files);
        for (word, want) in [
            ("asks", Some("units/tools.yaml")),
            ("asks-by-an-import", Some("units/tools.yaml")),
            ("asks-by-the-library", Some("agent-core/tools/tools.yaml")),
            ("declares-it-only", None),
            ("has-a-tool-of-its-name", None),
            ("lists-no-unit-there-is", None),
            ("is-not-there", None),
        ] {
            let found = Binding::of(&started(&test, word), &test).expect("no reason against it");
            let found = found
                .as_ref()
                .map(|found| (&*found.inside, found.provider()));
            let want = want.map(|file| (Path::new(file), "127.0.0.1:5"));
            assert_eq!(found, want, "{word}");
        }
        let mut check = started(&test, "asks");
        check.arguments.push("--validate-config".to_owned());
        assert_eq!(Binding::of(&check, &test), Ok(None), "a check asks nothing");
        assert_eq!(Binding::of(&Started::default(), &test), Ok(None));
    }

    #[test]
    fn a_binding_names_a_port_of_this_machine_over_http() {
        for (written, want) in [
            ("http://127.0.0.1:61744", Some("127.0.0.1:61744")),
            ("'http://localhost:11434/v1'", Some("localhost:11434")),
            ("\"http://[::1]:8?x\"", Some("[::1]:8")),
            // The suite's own way to a provider that is gone.
            (
                "http://127.0.0.2:5 # http://localhost:11434",
                Some("127.0.0.2:5"),
            ),
            ("http://localhost", None),
            ("http://localhost:port", None),
            ("https://localhost:8", None),
            ("http://localhost.example.com:8", None),
            ("http://api.example.com:80", None),
            ("http://10.0.0.1:80", None),
            ("http://user:secret@localhost:8", None),
            ("${OLLAMA_URL:-http://localhost:8}", None),
        ] {
            let found = local_address(written).map(|found| &written[found]);
            assert_eq!(found, want, "{written}");
        }
    }

    #[test]
    fn a_run_whose_requests_cannot_be_kept_says_why() {
        let local = "      provider_url: http://127.0.0.1:5\n";
        assert_eq!(
            refused(&bound("no-provider", ""), "design"),
            "its binding has no provider_url"
        );
        let secret = "      provider_url: http://user:secret@127.0.0.1:5\n";
        assert_eq!(
            refused(&bound("elsewhere", secret), "design"),
            "its provider_url names no port of this machine over http"
        );
        let repository = bound("repository", local);
        fs::create_dir(repository.join("agents/.git")).expect("make a repository");
        let reason = refused(&repository, "design");
        let want = format!("lies in the repository {}/agents", repository.display());
        assert!(reason.ends_with(&want), "{reason}");

        // The release's own file, also by a link to it.
        let release = bound("release", local);
        let other = test_directory("another-test", &[("x", String::new())]);
        std::os::unix::fs::symlink(release.join("agents"), other.join("agents"))
            .expect("link to the release");
        let reason = refused(&other, "design");
        let want = format!(
            "its binding {}/agents/design/llm/default.yaml is no file of the test's own",
            release.display()
        );
        assert_eq!(reason, want);
    }

    #[test]
    fn a_binding_comes_back_as_it_was() {
        let root = bound(
            "comes-back",
            "      provider_url: http://127.0.0.1:5/v1 # http://127.0.0.1:5\n",
        );
        let path = root.join("agents/design/llm/default.yaml");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).expect("chmod");
        let state = || {
            let data = fs::metadata(&path).expect("it is there");
            let text = fs::read_to_string(&path).expect("it is read");
            (data.mode(), data.mtime(), data.mtime_nsec(), text)
        };
        let before = state();
        let binding = Binding::of(&started(&root, "design"), &root)
            .expect("no reason against it")
            .expect("a binding");
        let relay = SocketAddr::from(([127, 0, 0, 1], 61744));
        let aside = root.join("aside");
        let repointed = binding
            .point_at(relay, &aside)
            .expect("it is pointed there");
        let during = state();
        assert_eq!(during.0, before.0);
        assert_eq!(
            during.3,
            before.3.replacen("127.0.0.1:5", "127.0.0.1:61744", 1)
        );
        // Another run would otherwise put back the relay's.
        let error = binding.point_at(relay, &aside).expect_err("it is in use");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(state(), during);
        drop(repointed);
        assert_eq!(state(), before);
        assert!(
            binding.point_at(relay, &aside).is_ok(),
            "it can be used again"
        );
        assert_eq!(state(), before);
    }
}
