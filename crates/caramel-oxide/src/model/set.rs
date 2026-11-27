// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The loading exchange: a declaration set gathered with no I/O in the core
//! (srd018-the-verdict R1.2 to R1.5, ARCHITECTURE decision 1).
//!
//! The caller names the set's entries and then answers what [`Loading`]
//! needs, each a file to read or a directory to list, until nothing is
//! outstanding. Each document read is mapped, its references are resolved
//! lexically, and every file they reach becomes a need of its own; a document
//! belongs to the set once, however many references reach it. The caller is
//! the CLI natively, the fixture harness in tests, and a wasm32 host that
//! holds the texts already; the exchange cannot tell them apart.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::finding::{Finding, NodePath};
use crate::syntax::Span;

use super::document::{Body, Document, Kind, map};
use super::located::Located;
use super::tool::Import;

/// The directory library roots stand under, `/opt/<root>/...` (R1.3).
const LIBRARY_PREFIX: &str = "/opt/";

/// How a parameter reference opens; a path holding one resolves only after
/// substitution, so the exchange does not follow it.
const PARAMETER: &str = "$param(";

/// The extensions of the files a listed directory contributes (R1.1).
const YAML_EXTENSIONS: [&str; 2] = [".yaml", ".yml"];

/// The kinds each reference's position accepts (R-INTRO-004).
const MACHINE: &[Kind] = &[Kind::Machine];
const AGENT_PROFILE: &[Kind] = &[Kind::AgentProfile];
const SELECTION: &[Kind] = &[Kind::ToolSelection];
const DECLARATIONS: &[Kind] = &[Kind::ToolDeclaration];
const REST_DEFINITION: &[Kind] = &[Kind::RestDefinition];
const CHANNEL_SCHEMA: &[Kind] = &[Kind::ChannelSchema];

/// What the exchange needs from its caller next.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    /// The text of the file at this path.
    Read(String),
    /// The entries of the directory at this path.
    List(String),
}

/// One entry of a listed directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The entry's name, without its directory.
    pub name: String,
    /// Whether the entry is a directory.
    pub directory: bool,
}

/// Where a reference leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The document at this resolved path.
    Path(String),
    /// Nowhere: the path is under a library root no profile declares.
    UndeclaredRoot(String),
}

/// A reference one document makes to another, where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// The resolved path of the document that makes it.
    pub from: String,
    /// The span of the reference as written.
    pub span: Span,
    /// The node path of the reference in its document.
    pub node: NodePath,
    /// Where it leads.
    pub target: Target,
    /// The kinds its position accepts (R-INTRO-004).
    pub accepts: &'static [Kind],
}

/// A gathered declaration set: its documents, the model's refusals of them,
/// and every reference between them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentSet {
    entries: Vec<String>,
    documents: BTreeMap<String, Document>,
    findings: Vec<Finding>,
    references: Vec<Reference>,
    unreadable: BTreeSet<String>,
    roots: BTreeMap<String, String>,
    positions: BTreeMap<String, &'static [Kind]>,
}

/// The exchange that gathers a declaration set.
#[derive(Debug, Default)]
pub struct Loading {
    set: DocumentSet,
    /// Library roots by name: `--library` overrides first, then the roots
    /// profiles declare, relative to their files.
    overrides: BTreeMap<String, String>,
    declared: BTreeMap<String, String>,
    outstanding: VecDeque<Need>,
    requested: BTreeSet<Need>,
    /// The paths named as entries, files or directories.
    named: BTreeSet<String>,
    /// Each reached directory's reference, whose files it accepts as kinds.
    reached: BTreeMap<String, Reference>,
}

impl DocumentSet {
    /// Returns the resolved paths of the set's entry documents, in the
    /// order they were named or listed.
    #[must_use]
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// Returns every mapped document of the set, in path order.
    pub fn documents(&self) -> impl Iterator<Item = &Document> {
        self.documents.values()
    }

    /// Returns the document at the resolved `path`, when the set holds it.
    #[must_use]
    pub fn document(&self, path: &str) -> Option<&Document> {
        self.documents.get(path)
    }

    /// Returns the model's refusals of every document of the set.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Returns each library root the set resolved, by name, to its
    /// directory: a `--library` override, or else the first profile's
    /// declaration.
    #[must_use]
    pub fn library_roots(&self) -> &BTreeMap<String, String> {
        &self.roots
    }

    /// Returns every named entry that stands at a position, with the kinds
    /// that position accepts (R-INTRO-004).
    pub fn entry_positions(&self) -> impl Iterator<Item = (&str, &'static [Kind])> {
        self.positions
            .iter()
            .map(|(path, kinds)| (path.as_str(), *kinds))
    }

    /// Returns every reference between the set's documents.
    #[must_use]
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// Returns the document the reference written at `node` of `from`
    /// reaches, when the set holds it.
    #[must_use]
    pub fn target(&self, from: &str, node: &NodePath) -> Option<&Document> {
        self.references
            .iter()
            .find(|reference| reference.from == from && reference.node == *node)
            .and_then(|reference| match &reference.target {
                Target::Path(path) => self.documents.get(path),
                Target::UndeclaredRoot(_) => None,
            })
    }

    /// Returns every document the reference written at `node` of `from`
    /// reaches: one for a file, each file the listing gave for a directory.
    pub fn targets<'s>(
        &'s self,
        from: &'s str,
        node: &'s NodePath,
    ) -> impl Iterator<Item = &'s Document> + 's {
        self.references
            .iter()
            .filter(move |reference| reference.from == from && reference.node == *node)
            .filter_map(|reference| match &reference.target {
                Target::Path(path) => self.documents.get(path),
                Target::UndeclaredRoot(_) => None,
            })
    }

    /// Returns each reference whose file could not be read: unresolved, and
    /// not a finding (R1.5).
    #[must_use]
    pub fn unresolved(&self) -> Vec<&Reference> {
        self.references
            .iter()
            .filter(|reference| {
                matches!(&reference.target, Target::Path(path)
                    if self.unreadable.contains(path) && !self.entries.contains(path))
            })
            .collect()
    }

    /// Returns each named path, file or directory, that could not be read
    /// or listed: an I/O error (R1.5).
    #[must_use]
    pub fn unreadable_entries(&self) -> Vec<&str> {
        self.unreadable
            .iter()
            .filter(|path| self.entries.contains(path))
            .map(String::as_str)
            .collect()
    }
}

impl Loading {
    /// Starts an exchange with no entry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolves library root `name` to `path` for this set, over any root a
    /// profile declares (`--library <name>=<path>`).
    pub fn library(&mut self, name: &str, path: &str) {
        self.overrides.insert(name.to_owned(), normalize(path));
    }

    /// Names a file as an entry document, whatever its name (R1.1).
    pub fn name_file(&mut self, path: &str) {
        let path = normalize(path);
        self.named.insert(path.clone());
        self.need(Need::Read(path));
    }

    /// Names a file as an entry document standing at a position that
    /// accepts `kinds`, as a document a reference reaches is held to its
    /// position's kinds (srd018-the-verdict R1.2). A host that checks one
    /// document in the place another would name it, such as a channel's
    /// schema, names it so.
    pub fn name_file_at(&mut self, path: &str, kinds: &'static [Kind]) {
        self.set.positions.insert(normalize(path), kinds);
        self.name_file(path);
    }

    /// Names a directory, every YAML file beneath which is an entry (R1.1).
    pub fn name_directory(&mut self, path: &str) {
        let path = normalize(path);
        self.named.insert(path.clone());
        self.need(Need::List(path));
    }

    /// Returns the next need the caller is to answer, or `None` when nothing
    /// is outstanding and the set is complete.
    pub fn next_need(&mut self) -> Option<Need> {
        self.outstanding.pop_front()
    }

    /// Answers a read: the file's text, or `None` when it could not be read.
    pub fn read(&mut self, path: &str, text: Option<&str>) {
        let path = normalize(path);
        if self.named.contains(&path) {
            self.set.entries.push(path.clone());
        }
        let Some(text) = text else {
            self.set.unreadable.insert(path);
            return;
        };
        let (document, findings) = map(&path, text).into_parts();
        self.set.findings.extend(findings);
        if let Some(document) = document {
            for reference in self.references(&document) {
                self.follow(reference);
            }
            self.set.documents.insert(path, document);
        }
    }

    /// Answers a listing: the directory's entries, or `None` when it could
    /// not be listed. Its YAML files join the set, passing over names that
    /// begin with a dot, and its subdirectories are listed in turn.
    pub fn list(&mut self, directory: &str, entries: Option<&[Listed]>) {
        let directory = normalize(directory);
        let Some(entries) = entries else {
            if self.named.contains(&directory) {
                self.set.entries.push(directory.clone());
            }
            self.set.unreadable.insert(directory);
            return;
        };
        let named = self.named.contains(&directory);
        let reached = self.reached.get(&directory).cloned();
        for entry in entries.iter().filter(|entry| !entry.name.starts_with('.')) {
            let path = join(&directory, &entry.name);
            if entry.directory {
                if named {
                    self.named.insert(path.clone());
                }
                if let Some(reached) = &reached {
                    self.reached.insert(path.clone(), reached.clone());
                }
                self.need(Need::List(path));
            } else if YAML_EXTENSIONS.iter().any(|ext| entry.name.ends_with(ext)) {
                if named {
                    self.named.insert(path.clone());
                }
                if let Some(reached) = &reached {
                    let target = Target::Path(path.clone());
                    self.set.references.push(Reference {
                        target,
                        ..reached.clone()
                    });
                }
                self.need(Need::Read(path));
            }
        }
    }

    /// Ends the exchange; a need never answered counts as unreadable.
    #[must_use]
    pub fn finish(mut self) -> DocumentSet {
        for need in std::mem::take(&mut self.outstanding) {
            let (Need::Read(path) | Need::List(path)) = need;
            self.set.unreadable.insert(path);
        }
        let mut roots = self.declared;
        roots.extend(self.overrides);
        self.set.roots = roots;
        self.set
    }

    fn need(&mut self, need: Need) {
        if self.requested.insert(need.clone()) {
            self.outstanding.push_back(need);
        }
    }

    /// Records a reference and asks for what it reaches; a reference to a
    /// directory asks for its listing.
    fn follow(&mut self, (reference, directory): (Reference, bool)) {
        if let Target::Path(path) = &reference.target {
            if directory {
                self.reached.insert(path.clone(), reference.clone());
                self.need(Need::List(path.clone()));
            } else {
                self.need(Need::Read(path.clone()));
            }
        }
        if !directory {
            self.set.references.push(reference);
        }
    }

    /// Returns every reference `document` makes, at the positions R-INTRO-004
    /// lists, each with whether it names a directory.
    fn references(&mut self, document: &Document) -> Vec<(Reference, bool)> {
        let mut written: Vec<(&Located<String>, &'static [Kind], bool)> = Vec::new();
        let mut imports: Vec<&Located<Import>> = Vec::new();
        match &document.body {
            Body::Application(application) => {
                for service in &application.services {
                    written.extend(
                        service
                            .value
                            .source
                            .iter()
                            .map(|s| (s, AGENT_PROFILE, false)),
                    );
                }
                for channel in &application.channels {
                    written.extend(
                        channel
                            .value
                            .schema
                            .iter()
                            .map(|s| (s, CHANNEL_SCHEMA, false)),
                    );
                }
            }
            Body::Profile(profile) => {
                self.declare_libraries(&document.file, profile);
                written.extend(profile.machine.iter().map(|path| (path, MACHINE, false)));
                written.extend(profile.tools.iter().map(|path| (path, SELECTION, false)));
                let files = profile
                    .tool_declarations
                    .iter()
                    .map(|path| (path, DECLARATIONS, false));
                written.extend(files);
                let dirs = profile
                    .tool_config_dirs
                    .iter()
                    .map(|path| (path, DECLARATIONS, true));
                written.extend(dirs);
                let rest = profile
                    .rest_definitions
                    .iter()
                    .map(|path| (path, REST_DEFINITION, false));
                written.extend(rest);
                let dirs = profile
                    .rest_config_dirs
                    .iter()
                    .map(|path| (path, REST_DEFINITION, true));
                written.extend(dirs);
            }
            Body::Machine(machine) => {
                let templates = machine.compose.iter().map(|entry| &entry.value.template);
                written.extend(templates.map(|path| (path, MACHINE, false)));
            }
            Body::Declarations(unit) => {
                imports.extend(&unit.imports);
                let fragments = unit.expand.iter().map(|entry| &entry.value.fragment);
                written.extend(fragments.map(|path| (path, DECLARATIONS, false)));
            }
            Body::Rest(rest) => {
                imports.extend(&rest.imports);
                let fragments = rest.expand.iter().map(|entry| &entry.value.fragment);
                written.extend(fragments.map(|path| (path, DECLARATIONS, false)));
            }
            Body::Selection(_) | Body::Dialect(_) | Body::ChannelSchema(_) | Body::Deprecated => {}
        }
        let mut references: Vec<(Reference, bool)> = written
            .into_iter()
            .filter(|(path, _, _)| !path.value.contains(PARAMETER))
            .map(|(path, accepts, directory)| {
                let target = self.resolve(&document.file, &path.value);
                (reference(document, path, target, accepts), directory)
            })
            .collect();
        for import in imports {
            let target = match &import.value {
                Import::Relative(path) => Target::Path(join(parent(&document.file), path)),
                Import::Library { root, path } => self.library_path(root, path),
            };
            let at = Located::new(String::new(), import.span, import.node.clone());
            references.push((reference(document, &at, target, DECLARATIONS), false));
        }
        references
    }

    /// Records the library roots a profile declares, relative to its file.
    fn declare_libraries(&mut self, file: &str, profile: &super::profile::Profile) {
        for library in &profile.libraries {
            let path = join(parent(file), &library.path.value);
            self.declared
                .entry(library.name.value.clone())
                .or_insert(path);
        }
    }

    /// Resolves a path a document writes, lexically (R1.3).
    fn resolve(&self, from: &str, written: &str) -> Target {
        if let Some(rest) = written.strip_prefix(LIBRARY_PREFIX)
            && let Some((root, below)) = rest.split_once('/')
        {
            return self.library_path(root, below);
        }
        if written.starts_with('/') {
            return Target::Path(normalize(written));
        }
        Target::Path(join(parent(from), written))
    }

    fn library_path(&self, root: &str, below: &str) -> Target {
        let directory = self.overrides.get(root).or_else(|| self.declared.get(root));
        match directory {
            Some(directory) => Target::Path(join(directory, below)),
            None => Target::UndeclaredRoot(root.to_owned()),
        }
    }
}

fn reference(
    document: &Document,
    path: &Located<String>,
    target: Target,
    accepts: &'static [Kind],
) -> Reference {
    Reference {
        from: document.file.clone(),
        span: path.span,
        node: path.node.clone(),
        target,
        accepts,
    }
}

/// Returns the directory of `path`, empty for a path with none.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// Joins `path` to `directory` and normalizes the result; an absolute
/// `path` stands as written.
fn join(directory: &str, path: &str) -> String {
    if path.starts_with('/') || directory.is_empty() {
        return normalize(path);
    }
    normalize(&format!("{directory}/{path}"))
}

/// Normalizes a path lexically: `/` between steps, no `.` step, and each
/// `..` taking the step before it; a `..` with no step before it is kept.
pub(crate) fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut steps: Vec<&str> = Vec::new();
    for step in path.split('/') {
        match step {
            "" | "." => {}
            ".." if steps.last().is_some_and(|last| *last != "..") => {
                steps.pop();
            }
            ".." if absolute => {}
            _ => steps.push(step),
        }
    }
    let joined = steps.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// Gathers the set `entry` reaches, answering every read from `files`, path
/// and text, and every listing as one that could not be made.
#[cfg(test)]
pub(crate) fn gather(entry: &str, files: &[(&str, &str)]) -> DocumentSet {
    let mut loading = Loading::new();
    loading.name_file(entry);
    while let Some(need) = loading.next_need() {
        match need {
            Need::Read(path) => {
                let text = files
                    .iter()
                    .find(|(name, _)| *name == path)
                    .map(|(_, text)| *text);
                loading.read(&path, text);
            }
            Need::List(path) => loading.list(&path, None),
        }
    }
    loading.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_resolve_lexically() {
        let cases = [
            ("fixtures/a/b.yaml", "../../units/c.yaml", "units/c.yaml"),
            ("fixtures/a/b.yaml", "./c.yaml", "fixtures/a/c.yaml"),
            ("b.yaml", "../c.yaml", "../c.yaml"),
            ("fixtures/a/b.yaml", "/etc/c.yaml", "/etc/c.yaml"),
            ("fixtures/a/b.yaml", "x//y/../z.yaml", "fixtures/a/x/z.yaml"),
        ];
        for (from, written, want) in cases {
            assert_eq!(
                join(parent(from), written),
                want,
                "case: {written} from {from}"
            );
        }
        assert_eq!(normalize("/../a"), "/a", "nothing climbs above the root");
    }

    #[test]
    fn a_set_holds_what_its_references_reach_once() {
        let profile = "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\n\
                       tools: [t.yaml, t.yaml]\nlibraries: {lib: shared}\n\
                       tool_declarations: [d.yaml]\n";
        let unit = "kind: tool-declaration\nschema_version: 1\nunit: d\n\
                    imports: [/opt/lib/x.yaml, /opt/other/y.yaml]\ntools: []\n";
        let selection = "kind: tool-selection\nschema_version: 1\ntools: [a]\n";
        let x = "kind: tool-declaration\nschema_version: 1\nunit: x\ntools: []\n";
        let files = [
            ("p/agent.yaml", profile),
            ("p/t.yaml", selection),
            ("p/d.yaml", unit),
            ("p/shared/x.yaml", x),
        ];
        let set = gather("p/agent.yaml", &files);
        let held: Vec<&str> = set
            .documents()
            .map(|document| document.file.as_str())
            .collect();
        assert_eq!(
            held,
            ["p/agent.yaml", "p/d.yaml", "p/shared/x.yaml", "p/t.yaml"]
        );
        assert_eq!(set.entries(), ["p/agent.yaml"]);
        assert_eq!(
            set.unresolved().len(),
            1,
            "m.yaml is unresolved, and only it"
        );
        let missing = &set.unresolved()[0];
        assert_eq!(missing.target, Target::Path("p/m.yaml".into()));
        assert_eq!(missing.node.to_string(), "/machine");
        let undeclared = set
            .references()
            .iter()
            .filter(|reference| reference.target == Target::UndeclaredRoot("other".into()))
            .count();
        assert_eq!(undeclared, 1, "a root no profile declares leads nowhere");
    }
}
