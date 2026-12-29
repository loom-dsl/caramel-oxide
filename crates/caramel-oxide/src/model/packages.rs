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

//! An index of packages, the file packages.yaml, and where the loading
//! exchange looks for one (srd023-the-run R13).
//!
//! A reference `<package>:<path>` to a package other than agent-core-tools is
//! found through the nearest packages.yaml, from the directory of the file
//! that makes it upwards, whose `image_packages` names the package, and then
//! through the one beside the core root (R13.2). The index is read as data:
//! only each entry's `name`, `dependencies`, and `sources` with their `source`
//! and `prefix` are looked at; `include`, `exclude`, the `packages` list, and
//! every other key are not (R13.3). A text that is not such an index names no
//! package, and is passed over as one that cannot be read.

use std::collections::{BTreeMap, BTreeSet};

use crate::syntax::{Content, Node, parse};

use super::path::{join, normalize, parent};

/// The file name of an index of packages.
pub(super) const INDEX: &str = "packages.yaml";

/// A read index: its packages by name, the first entry of a name kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Index {
    entries: BTreeMap<String, Entry>,
}

/// One package of an index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// The packages a file of this one may name.
    pub(super) dependencies: BTreeSet<String>,
    /// Each source, its directory as written and its prefix.
    pub(super) sources: Vec<(String, String)>,
}

/// Where a package's files are, as an index gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Place {
    /// The directory its files are in, with the packages they may name.
    Directory {
        directory: String,
        dependencies: BTreeSet<String>,
    },
    /// The entry has a prefix that is not empty, or more than one source.
    Unsupported,
}

impl Index {
    /// Reads an index from `text`; `None` when the text is not one.
    pub(super) fn read(text: &str) -> Option<Self> {
        let tree = parse(text).ok()?;
        let packages = field(tree.root()?, "image_packages")?;
        let Content::Sequence(items) = packages.content() else {
            return None;
        };
        let mut entries = BTreeMap::new();
        for item in items {
            let Some(name) = field(item, "name").and_then(scalar) else {
                continue;
            };
            let dependencies = field(item, "dependencies").map(scalars);
            let sources = field(item, "sources").map_or_else(Vec::new, |sources| {
                let Content::Sequence(sources) = sources.content() else {
                    return Vec::new();
                };
                let source = |node: &Node| {
                    let directory = field(node, "source").and_then(scalar)?;
                    let prefix = field(node, "prefix").and_then(scalar).unwrap_or_default();
                    Some((directory, prefix))
                };
                sources.iter().filter_map(source).collect()
            });
            let entry = Entry {
                dependencies: dependencies.unwrap_or_default(),
                sources,
            };
            entries.entry(name).or_insert(entry);
        }
        Some(Self { entries })
    }

    /// Returns where `package` is, the index being the file at `path`, when
    /// the index names it (R13.3).
    pub(super) fn place(&self, path: &str, package: &str) -> Option<Place> {
        let entry = self.entries.get(package)?;
        let place = match entry.sources.as_slice() {
            [(source, prefix)] if prefix.is_empty() => Place::Directory {
                directory: join(parent(path), source),
                dependencies: entry.dependencies.clone(),
            },
            _ => Place::Unsupported,
        };
        Some(place)
    }
}

/// Returns, in the order they are asked for, the indexes a reference written
/// in a file of `directory` is looked up in: one in `directory` and in each
/// directory above it, and then the one beside `core_root` (R13.2).
///
/// A relative directory is walked up to the working directory, and on through
/// `working` when the program handed it in; without it, the walk ends where
/// the path as written ends.
pub(super) fn indexes(
    directory: &str,
    working: Option<&str>,
    core_root: Option<&str>,
) -> Vec<String> {
    let mut directories = Vec::new();
    let mut at = normalize(directory);
    loop {
        directories.push(at.clone());
        if at.starts_with('/') {
            if at == "/" {
                break;
            }
            at = above_absolute(&at);
        } else if at.is_empty() || at.split('/').all(|step| step == "..") {
            match working.filter(|working| working.starts_with('/')) {
                Some(working) => {
                    let absolute = join(working, &at);
                    if absolute == "/" {
                        break;
                    }
                    at = above_absolute(&absolute);
                }
                None => break,
            }
        } else {
            at = parent(&at).to_owned();
        }
    }
    let mut indexes: Vec<String> = directories.iter().map(|at| join(at, INDEX)).collect();
    if let Some(core_root) = core_root {
        let beside = join(&normalize(&format!("{core_root}/..")), INDEX);
        if !indexes.contains(&beside) {
            indexes.push(beside);
        }
    }
    indexes
}

/// Returns the directory that holds the absolute directory `at`.
fn above_absolute(at: &str) -> String {
    match parent(at) {
        "" => "/".to_owned(),
        above => above.to_owned(),
    }
}

/// Returns the value of the mapping `node`'s key `name`.
fn field<'n>(node: &'n Node, name: &str) -> Option<&'n Node> {
    let Content::Mapping(entries) = node.content() else {
        return None;
    };
    let entry = entries
        .iter()
        .find(|entry| scalar(entry.key()).as_deref() == Some(name))?;
    Some(entry.value())
}

/// Returns a scalar node's text.
fn scalar(node: &Node) -> Option<String> {
    match node.content() {
        Content::Scalar(scalar) => Some(scalar.text().to_owned()),
        _ => None,
    }
}

/// Returns the texts of a sequence's scalars.
fn scalars(node: &Node) -> BTreeSet<String> {
    match node.content() {
        Content::Sequence(items) => items.iter().filter_map(scalar).collect(),
        _ => BTreeSet::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX_TEXT: &str = "\
artifact_type: x
packages: [listed]
image_packages:
  - name: pk
    kind: agent
    dependencies: [agent-core-tools, shared]
    sources:
      - source: lib/pk
        prefix: \"\"
        include: [\"declarations.yaml\"]
  - name: prefixed
    sources:
      - source: lib/p
        prefix: sub
  - name: twice
    sources:
      - source: a
      - source: b
  - name: pk
    sources:
      - source: later
";

    #[test]
    fn an_index_gives_a_package_one_source_with_no_prefix() {
        let index = Index::read(INDEX_TEXT).expect("an index");
        let place = index.place("app/packages.yaml", "pk");
        let dependencies = ["agent-core-tools", "shared"].map(str::to_owned).into();
        assert_eq!(
            place,
            Some(Place::Directory {
                directory: "app/lib/pk".into(),
                dependencies
            }),
            "the first entry of a name, its source from the index's directory"
        );
        assert_eq!(
            index.place("packages.yaml", "prefixed"),
            Some(Place::Unsupported)
        );
        assert_eq!(
            index.place("packages.yaml", "twice"),
            Some(Place::Unsupported)
        );
        assert_eq!(
            index.place("packages.yaml", "listed"),
            None,
            "the packages list is not looked at"
        );
        assert_eq!(index.place("packages.yaml", "none"), None);
        assert_eq!(Index::read("[a, b]"), None);
        assert_eq!(Index::read("a: ["), None);
    }

    #[test]
    fn the_indexes_run_up_the_tree_and_then_beside_the_core_root() {
        let up = |directory, working, core_root| indexes(directory, working, core_root);
        assert_eq!(
            up("app/agents/x", None, Some("core/agent-core")),
            [
                "app/agents/x/packages.yaml",
                "app/agents/packages.yaml",
                "app/packages.yaml",
                "packages.yaml",
                "core/packages.yaml"
            ]
        );
        assert_eq!(
            up("../le/x", Some("/home/u/co"), None),
            [
                "../le/x/packages.yaml",
                "../le/packages.yaml",
                "../packages.yaml",
                "/home/packages.yaml",
                "/packages.yaml"
            ]
        );
        assert_eq!(
            up("x", Some("/w"), Some("agent-core")),
            ["x/packages.yaml", "packages.yaml", "/packages.yaml"],
            "the index beside the core root is asked for once"
        );
        assert_eq!(
            up("/a/b", None, Some("/a/b/core")),
            ["/a/b/packages.yaml", "/a/packages.yaml", "/packages.yaml"]
        );
        assert_eq!(
            up("", None, Some("..")),
            ["packages.yaml", "../../packages.yaml"]
        );
    }
}
