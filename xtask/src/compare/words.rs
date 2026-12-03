// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The words of a release, and which of them have a model.
//!
//! The release's own declarations say it: a word has a model when a tool that its
//! profile selects is the builtin that asks one. The core reads them, and does not
//! check them here: a word that caramel-oxide refuses by mistake is a difference
//! that the comparison has to show, and no reason to run nothing.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use anyhow::{Context, Result};
use caramel_oxide::model::{
    Body, Document, DocumentSet, Listed, Loading, Need, Profile, Tool, ToolKind,
};

use super::record::AGENTS;

/// The engine's library in a home, which every word is run with.
pub const LIBRARY: &str = "agent-core";

/// The file of a word that names everything else in it.
const PROFILE: &str = "profile.yaml";

/// The builtin that sends a conversation to a model.
const ASKS_A_MODEL: &str = "invoke_llm";

/// The names of a release's words, in order.
#[derive(Debug, Clone, Default)]
pub struct Words {
    pub all: Vec<String>,
    /// Those that have a model.
    pub with_model: Vec<String>,
}

impl Words {
    /// Reads the words of a home: the name of each directory under agents/ with a
    /// profile.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory cannot be listed, and when its path is
    /// not UTF-8, which the core's paths are.
    pub fn of(home: &Path) -> Result<Self> {
        // The core knows a file by its path without a step back in it.
        let home = home
            .canonicalize()
            .with_context(|| format!("no release at {}", home.display()))?;
        let root = home
            .to_str()
            .with_context(|| format!("{} is not UTF-8", home.display()))?;
        let agents = home.join(AGENTS);
        let mut all = Vec::new();
        for entry in
            fs::read_dir(&agents).with_context(|| format!("listing {}", agents.display()))?
        {
            let entry = entry?;
            if entry.path().join(PROFILE).is_file() {
                all.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        all.sort();

        let profile = |word: &str| format!("{root}/{AGENTS}/{word}/{PROFILE}");
        let mut loading = Loading::new();
        loading.core_root(&format!("{root}/{LIBRARY}"));
        for word in &all {
            loading.name_file(&profile(word));
        }
        let set = load(loading);
        let has_a_model = |word: &str| match set.document(&profile(word)).map(|found| &found.body) {
            Some(Body::Profile(profile)) => selects_a_model(&set, profile),
            _ => false,
        };
        Ok(Self {
            with_model: all
                .iter()
                .filter(|word| has_a_model(word))
                .cloned()
                .collect(),
            all,
        })
    }

    /// Whether words are named and each of them has a model, so that there is
    /// nothing to compare.
    pub fn leaves_nothing_of(&self, named: &[String]) -> bool {
        !named.is_empty() && named.iter().all(|word| self.with_model.contains(word))
    }
}

/// Answers what the core needs from the file system. What cannot be read is left
/// out, and an engine that is started for it says so.
fn load(mut loading: Loading) -> DocumentSet {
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

/// Whether a name that the profile selects is declared, in a unit that it
/// reaches, as the builtin that asks a model.
fn selects_a_model(set: &DocumentSet, profile: &Profile) -> bool {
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
    let mut seen = BTreeSet::new();
    while let Some(unit) = units.pop() {
        let Body::Declarations(declared) = &set.assembled(unit).body else {
            continue;
        };
        if !seen.insert(unit.file.as_str()) {
            continue;
        }
        let mut tools = declared.tools.iter().map(|tool| &tool.value);
        if tools.any(|tool| selected.contains(tool.name.value.as_str()) && asks_a_model(tool)) {
            return true;
        }
        units.extend(declared.imports.iter().filter_map(|path| set.target(path)));
    }
    false
}

fn asks_a_model(tool: &Tool) -> bool {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return false;
    };
    builtin
        .init
        .as_ref()
        .is_some_and(|init| init.value == ASKS_A_MODEL)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    const UNIT: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\n";

    /// A release with the files given, each a path and its text.
    fn release(name: &str, files: &[(&str, String)]) -> PathBuf {
        let home = crate::workspace_root()
            .join("target/compare-fixtures/releases")
            .join(name);
        // Best effort: a leftover of an earlier run may not be there.
        let _ = fs::remove_dir_all(&home);
        for (path, text) in files {
            let path = home.join(path);
            let directory = path.parent().expect("a file lies in a directory");
            fs::create_dir_all(directory).expect("make the directory");
            fs::write(&path, text).expect("write the file");
        }
        home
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

    #[test]
    fn a_word_has_a_model_by_the_builtin_among_the_tools_it_selects() {
        let tools = format!(
            "{UNIT}tools:\n  \
             - {{name: ask, type: builtin, init: invoke_llm}}\n  \
             - {{name: invoke_llm, type: exec, binary: jq}}\n  \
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
            ("agents/no-word/README.md", String::new()),
        ];
        let files: Vec<(&str, String)> = words
            .iter()
            .flatten()
            .map(|(path, text)| (path.as_str(), text.clone()))
            .chain(shared)
            .collect();
        let found = Words::of(&release("words", &files)).expect("the release is read");
        assert_eq!(
            found.with_model,
            ["asks", "asks-by-an-import", "asks-by-the-library"]
        );
        assert_eq!(found.all.len(), words.len(), "{:?}", found.all);
    }

    #[test]
    fn nothing_is_compared_when_every_word_named_has_a_model() {
        let words = Words {
            all: ["close", "design", "draft"].map(str::to_owned).to_vec(),
            with_model: ["design", "draft"].map(str::to_owned).to_vec(),
        };
        let nothing = |named: &[&str]| {
            let named: Vec<String> = named.iter().map(|&name| name.to_owned()).collect();
            words.leaves_nothing_of(&named)
        };
        assert!(nothing(&["design"]) && nothing(&["design", "draft"]));
        assert!(!nothing(&["design", "close"]));
        assert!(!nothing(&[]), "no name is every word");
    }
}
