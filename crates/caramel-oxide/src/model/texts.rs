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

//! A declaration set gathered from texts its host already holds, such as a
//! wasm32 host's editor buffers (srd018-the-verdict R1.4, R5.2).
//!
//! The loading exchange runs here with every need answered from the given
//! texts: a read from the text at its path, and a listing from the paths that
//! lie beneath the directory. A path no text is given for could not be read,
//! so a reference to it is unresolved (R1.5). Nothing here reads a file.

use std::collections::BTreeMap;

use super::path::normalize;
use super::set::{DocumentSet, Listed, Loading, Need};

/// Gathers the set `files` make, each a path and its text: every file is an
/// entry document, named in path order, and every document their references
/// reach is answered from `files` too. A path given twice keeps its last
/// text.
#[must_use]
pub fn gather_texts(files: &[(&str, &str)]) -> DocumentSet {
    let texts: BTreeMap<String, &str> = files
        .iter()
        .map(|(path, text)| (normalize(path), *text))
        .collect();
    let mut loading = Loading::new();
    for path in texts.keys() {
        loading.name_file(path);
    }
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => loading.read(&path, texts.get(&path).copied()),
            Need::List(directory) => {
                let entries = listing(&texts, &directory);
                loading.list(&directory, entries.as_deref());
            }
        }
    }
    loading.finish()
}

/// Lists `directory` from the given paths: each name one step beneath it, a
/// directory when a path runs on past it. A directory no given path lies
/// beneath could not be listed.
fn listing(texts: &BTreeMap<String, &str>, directory: &str) -> Option<Vec<Listed>> {
    let prefix = match directory {
        "" => String::new(),
        _ if directory.ends_with('/') => directory.to_owned(),
        _ => format!("{directory}/"),
    };
    let mut names: BTreeMap<&str, bool> = BTreeMap::new();
    for rest in texts.keys().filter_map(|path| path.strip_prefix(&prefix)) {
        let (name, beneath) = match rest.split_once('/') {
            Some((name, _)) => (name, true),
            None => (rest, false),
        };
        *names.entry(name).or_default() |= beneath;
    }
    (!names.is_empty()).then(|| {
        names
            .into_iter()
            .map(|(name, directory)| Listed {
                name: name.to_owned(),
                directory,
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SELECTION: &str = "kind: tool-selection\nschema_version: 1\ntools: [go]\n";

    #[test]
    fn every_text_is_an_entry_and_a_missing_one_is_unresolved() {
        let profile = "kind: agent-profile\nschema_version: 1\nname: p\nmachine: m.yaml\n\
                       tools: [s.yaml]\n";
        let set = gather_texts(&[("./p.yaml", profile), ("s.yaml", SELECTION)]);
        assert_eq!(set.entries(), ["p.yaml", "s.yaml"]);
        let unresolved: Vec<String> = set
            .unresolved()
            .iter()
            .map(|reference| reference.node.to_string())
            .collect();
        assert_eq!(unresolved, ["/machine"]);
    }

    #[test]
    fn a_directory_lists_the_paths_beneath_it() {
        let texts: BTreeMap<String, &str> = [
            ("tools/a.yaml", ""),
            ("tools/deep/b.yaml", ""),
            ("toolsx.yaml", ""),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text))
        .collect();
        let listed = listing(&texts, "tools").expect("tools holds files");
        let names: Vec<(&str, bool)> = listed
            .iter()
            .map(|entry| (entry.name.as_str(), entry.directory))
            .collect();
        assert_eq!(names, [("a.yaml", false), ("deep", true)]);
        assert!(listing(&texts, "missing").is_none());
        assert_eq!(listing(&texts, "").map(|listed| listed.len()), Some(2));
    }
}
