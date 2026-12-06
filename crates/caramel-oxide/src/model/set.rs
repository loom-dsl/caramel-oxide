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
//!
//! The standard library's files are found through its root, the directory
//! [`Loading::core_root`] takes: a path under `/opt/agent-core/` lies there,
//! and the package `agent-core-tools` is its `tools` directory. Once nothing
//! is outstanding the set's machines are composed and its units expanded
//! ([`super::assemble`]).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::finding::{Finding, NodePath, Statement, Step};
use crate::syntax::{Node, Span};

use super::assemble::{Assembled, Assembler};
use super::compose::TEMPLATE;
use super::document::{Body, Document, Kind, map_in};
use super::environment::{self, Variables};
use super::expand::{REST_UNIT, UNIT};
use super::located::Located;
use super::path::{Written, join, normalize, parent};
use super::profile::{Profile, STANDARD_LIBRARY};
use super::tool::ToolKind;

/// The standard library's package, and its directory below the core root.
const CORE_PACKAGE: &str = "agent-core-tools";
const CORE_PACKAGE_DIRECTORY: &str = "tools";

/// The keyname whose library paths R-PROF-008 holds to a declared root.
const IMPORTS: &str = "imports";

/// The extensions of the files a listed directory contributes (R1.1).
const YAML_EXTENSIONS: [&str; 2] = [".yaml", ".yml"];

/// The kinds each reference's position accepts (R-INTRO-004).
const AGENT_PROFILE: &[Kind] = &[Kind::AgentProfile];
const SELECTION: &[Kind] = &[Kind::ToolSelection];
const CHANNEL_SCHEMA: &[Kind] = &[Kind::ChannelSchema];
const DIALECT: &[Kind] = &[Kind::LlmConfiguration];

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
    /// Nowhere: the path is in a package no profile of the set declares.
    UndeclaredPackage(String),
    /// Nowhere: the standard library's root, or the package, is named by no
    /// directory in this run.
    NoDirectory(String),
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
    assembled: Assembled,
    /// What a path that is no reference of the set resolves against.
    paths: Roots,
    /// By file, the value of each set variable its text took in, with the
    /// reference as it is written (srd023-the-run R11.4).
    values: BTreeMap<String, Vec<(String, String)>>,
}

/// The exchange that gathers a declaration set.
#[derive(Debug, Default)]
pub struct Loading {
    set: DocumentSet,
    /// The trees of the documents that declare parameters, by path.
    sources: BTreeMap<String, Node>,
    roots: Roots,
    /// The references a root or a package no profile has declared yet leaves
    /// nowhere to lead.
    waiting: Vec<Waiting>,
    outstanding: VecDeque<Need>,
    requested: BTreeSet<Need>,
    /// The paths named as entries, files or directories.
    named: BTreeSet<String>,
    /// The variables the program handed the core (srd023-the-run R11.7).
    variables: Variables,
    /// The default variants of paths with references, by the directory
    /// whose listing says whether each exists (R11.6).
    variants: BTreeMap<String, Vec<Variant>>,
    /// The names of the files in each directory listed so far.
    listed: BTreeMap<String, BTreeSet<String>>,
    /// Each reached directory's reference, whose files it accepts as kinds.
    reached: BTreeMap<String, Reference>,
}

/// The directories that paths in a document's library and package forms
/// resolve against.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Roots {
    /// Library roots by name: the run's overrides first, then the roots
    /// profiles declare, relative to their files.
    overrides: BTreeMap<String, String>,
    declared: BTreeMap<String, Target>,
    /// The directory of each package the run names, and the packages profiles
    /// declare.
    directories: BTreeMap<String, String>,
    packages: BTreeSet<String>,
}

/// A reference as it was written, before it leads anywhere.
#[derive(Debug, Clone)]
struct Waiting {
    at: Located<()>,
    written: Written,
    accepts: &'static [Kind],
    directory: bool,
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

    /// Puts each variable's value that a finding of `findings` quotes back
    /// as the reference it came from, so that no value is in a finding
    /// (srd023-the-run R11.4).
    pub fn quote_as_written(&self, findings: &mut [Finding]) {
        for finding in findings {
            if let Some(values) = self.values.get(finding.file()) {
                finding.quote_as_written(values);
            }
        }
    }

    /// Returns `document` as it is used: composed or expanded, with any
    /// parameter of its own open, or as it was loaded when it has no template
    /// and no fragment.
    #[must_use]
    pub fn assembled<'s>(&'s self, document: &'s Document) -> &'s Document {
        let assembled = self.assembled.documents.get(&document.file);
        assembled.unwrap_or(document)
    }

    /// Returns the machine document `document` as a run executes it: as
    /// [`DocumentSet::assembled`] gives it, with each parameter at its
    /// default.
    #[must_use]
    pub fn run<'s>(&'s self, document: &'s Document) -> &'s Document {
        let run = self.assembled.runs.get(&document.file);
        run.unwrap_or_else(|| self.assembled(document))
    }

    /// Reports whether every template and fragment `document` names went into
    /// its assembled form.
    #[must_use]
    pub fn is_whole(&self, document: &Document) -> bool {
        !self.assembled.partial.contains(&document.file)
    }

    /// Returns the document the reference written at `at` reaches, when the
    /// set holds it.
    #[must_use]
    pub fn target<T>(&self, at: &Located<T>) -> Option<&Document> {
        self.targets(at).next()
    }

    /// Returns every document the reference written at `at` reaches: one for
    /// a file, each file the listing gave for a directory.
    pub fn targets<T>(&self, at: &Located<T>) -> impl Iterator<Item = &Document> {
        self.written_at(at)
            .filter_map(|reference| match &reference.target {
                Target::Path(path) => self.documents.get(path),
                _ => None,
            })
    }

    /// Returns where the workspace that a profile names at `at` is, as
    /// [`Loading::finish`] resolved it, or `None` when it leads nowhere.
    pub(crate) fn workspace(&self, at: &Located<String>) -> Option<&str> {
        self.written_at(at)
            .find_map(|reference| match &reference.target {
                Target::Path(path) => Some(path.as_str()),
                _ => None,
            })
    }

    /// Returns where the path `written` in `file` leads, as a reference written
    /// there would, though the set need hold nothing of it.
    pub(crate) fn resolve(&self, file: &str, written: &str) -> Target {
        self.paths.resolve(file, &Written::read(written))
    }

    /// Reports whether a reference written at `at` leads to no document the
    /// set could read and map.
    pub(crate) fn is_missing<T>(&self, at: &Located<T>) -> bool {
        self.written_at(at).any(|reference| {
            !matches!(&reference.target, Target::Path(path) if self.documents.contains_key(path))
        })
    }

    /// Reports whether the exchange followed a reference written at `at`.
    pub(super) fn is_reference<T>(&self, at: &Located<T>) -> bool {
        self.written_at(at).next().is_some()
    }

    fn written_at<T>(&self, at: &Located<T>) -> impl Iterator<Item = &Reference> {
        self.references
            .iter()
            .filter(|reference| *reference.from == *at.file && reference.node == at.node)
    }

    /// Returns each reference that leads to no document of the set and is not
    /// a finding (R1.5): its file could not be read, its package or the
    /// standard library has no directory, or its root or package is declared
    /// nowhere. An import under an undeclared root is R-PROF-008's finding.
    #[must_use]
    pub fn unresolved(&self) -> Vec<&Reference> {
        self.references
            .iter()
            .filter(|reference| match &reference.target {
                Target::Path(path) => {
                    self.unreadable.contains(path) && !self.entries.contains(path)
                }
                Target::UndeclaredRoot(_) => !reference.is_import(),
                Target::UndeclaredPackage(_) | Target::NoDirectory(_) => true,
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

impl Reference {
    /// Reports whether the reference is an entry of a unit's `imports`.
    fn is_import(&self) -> bool {
        self.node.steps().first() == Some(&Step::Key(IMPORTS.to_owned()))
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
        let root = (name.to_owned(), normalize(path));
        self.roots.overrides.extend([root]);
    }

    /// Resolves the standard library against the directory `path`
    /// (`--core-root <dir>`): a path under `/opt/agent-core/` lies in it,
    /// unless [`Loading::library`] names that root too, and the package
    /// `agent-core-tools` is its `tools` directory.
    pub fn core_root(&mut self, path: &str) {
        let path = normalize(path);
        let tools = join(&path, CORE_PACKAGE_DIRECTORY);
        self.roots
            .directories
            .insert(CORE_PACKAGE.to_owned(), tools);
        self.roots
            .overrides
            .entry(STANDARD_LIBRARY.to_owned())
            .or_insert(path);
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

    /// Hands the core the variables that `${}` references take their values
    /// from, before the first read; with none handed in, each
    /// `${NAME:-default}` takes its default and each `${NAME}` is the empty
    /// text (srd023-the-run R11.7).
    pub fn environment(&mut self, variables: Variables) {
        self.variables = variables;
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
        let mut mapped = map_in(&path, text, &self.variables);
        let values = mapped.take_values();
        if !values.is_empty() {
            self.set.values.insert(path.clone(), values);
        }
        let source = mapped.take_source();
        self.sources
            .extend(source.map(|source| (path.clone(), source)));
        let (document, findings) = mapped.into_parts();
        self.set.findings.extend(findings);
        if let Some(document) = document {
            if let Body::Profile(profile) = &document.body {
                self.roots.declare(&document.file, profile);
                for waiting in std::mem::take(&mut self.waiting) {
                    self.follow(waiting);
                }
            }
            let Found {
                waiting,
                refused,
                variants,
                ..
            } = references(&document, &self.variables);
            self.set.findings.extend(refused);
            for variant in variants {
                self.probe(variant);
            }
            for written in waiting {
                self.follow(written);
            }
            self.set.documents.insert(path, document);
        }
    }

    /// Answers a listing: the directory's entries, or `None` when it could
    /// not be listed. Its YAML files join the set, passing over names that
    /// begin with a dot, and its subdirectories are listed in turn.
    pub fn list(&mut self, directory: &str, entries: Option<&[Listed]>) {
        let directory = normalize(directory);
        let files = entries
            .into_iter()
            .flatten()
            .filter(|entry| !entry.directory);
        let files: BTreeSet<String> = files.map(|entry| entry.name.clone()).collect();
        let variants = self.variants.remove(&directory).unwrap_or_default();
        let probed = !variants.is_empty();
        for variant in &variants {
            self.judge_variant(variant, &files);
        }
        self.listed.insert(directory.clone(), files);
        if probed && !self.named.contains(&directory) && !self.reached.contains_key(&directory) {
            return;
        }
        let Some(entries) = entries else {
            if self.named.contains(&directory) {
                self.set.entries.push(directory.clone());
            }
            self.set
                .references
                .extend(self.reached.get(&directory).cloned());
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

    /// Ends the exchange and assembles the set's documents; a need never
    /// answered counts as unreadable.
    #[must_use]
    pub fn finish(mut self) -> DocumentSet {
        for need in std::mem::take(&mut self.outstanding) {
            let (Need::Read(path) | Need::List(path)) = need;
            self.set.unreadable.insert(path);
        }
        for waiting in std::mem::take(&mut self.waiting) {
            let target = self.roots.resolve(&waiting.at.file, &waiting.written);
            let left = reference(&waiting.at, target, waiting.accepts);
            self.set.references.push(left);
        }
        let resolve = |from: &str, written: &Written| self.roots.resolve(from, written);
        let mut assembler = Assembler::new(&self.set, &self.sources, &resolve);
        let whole = assembler.assemble();
        let Assembler {
            findings,
            references,
            ..
        } = assembler;
        for reference in &references {
            if let Target::Path(path) = &reference.target
                && !self.set.documents.contains_key(path)
            {
                self.set.unreadable.insert(path.clone());
            }
        }
        self.set.assembled = whole;
        self.set.findings.extend(findings);
        self.set.references.extend(references);
        let named = self.set.documents.values().filter_map(workspace);
        let workspaces: Vec<Reference> = named
            .map(|at| reference(at, self.roots.workspace(at), &[]))
            .collect();
        self.set.references.extend(workspaces);
        self.set.roots = self.roots.directories();
        self.set.paths = self.roots;
        self.set
    }

    /// Asks whether a path's default variant exists, through the listing of
    /// its directory (srd023-the-run R11.6).
    fn probe(&mut self, variant: Variant) {
        let target = self.roots.resolve(&variant.at.file, &variant.default);
        let Target::Path(path) = target else {
            return;
        };
        let directory = parent(&path).to_owned();
        if let Some(files) = self.listed.get(&directory) {
            let files = files.clone();
            self.judge_variant(&variant, &files);
            return;
        }
        self.variants
            .entry(directory.clone())
            .or_default()
            .push(variant);
        self.need(Need::List(directory));
    }

    /// Refuses a path whose default variant is not among `files`.
    fn judge_variant(&mut self, variant: &Variant, files: &BTreeSet<String>) {
        let target = self.roots.resolve(&variant.at.file, &variant.default);
        let Target::Path(path) = target else {
            return;
        };
        let name = path.rsplit('/').next().unwrap_or_default();
        if !files.contains(name) {
            let message = format!("`{}`: default variant {name} is missing", variant.at.value);
            let finding = variant.at.finding(variant.statement, message);
            self.set.findings.push(finding);
        }
    }

    fn need(&mut self, need: Need) {
        if self.requested.insert(need.clone()) {
            self.outstanding.push_back(need);
        }
    }

    /// Records a reference and asks for what it reaches; a reference to a
    /// directory asks for its listing, and one with nowhere to lead waits for
    /// a profile to declare its root or package.
    fn follow(&mut self, written: Waiting) {
        let target = self.roots.resolve(&written.at.file, &written.written);
        let Target::Path(path) = &target else {
            self.waiting.push(written);
            return;
        };
        let path = path.clone();
        let reference = reference(&written.at, target, written.accepts);
        if written.directory {
            self.reached.insert(path.clone(), reference);
            self.need(Need::List(path));
        } else {
            self.set.references.push(reference);
            self.need(Need::Read(path));
        }
    }
}

impl Roots {
    /// Records the library roots a profile declares, relative to its file, and
    /// the packages it names.
    fn declare(&mut self, file: &str, profile: &Profile) {
        let packages = profile.packages.iter().map(|name| name.value.clone());
        self.packages.extend(packages);
        for library in &profile.libraries {
            let directory = self.resolve(file, &Written::read(&library.path.value));
            self.declared
                .entry(library.name.value.clone())
                .or_insert(directory);
        }
    }

    /// Resolves a path the document `from` writes, lexically (R1.3).
    fn resolve(&self, from: &str, written: &Written) -> Target {
        match written {
            Written::Plain(path) => Target::Path(join(parent(from), path)),
            Written::Library { root, below } => {
                let given = self.overrides.get(root).cloned().map(Target::Path);
                match given.as_ref().or_else(|| self.declared.get(root)) {
                    Some(Target::Path(directory)) => Target::Path(join(directory, below)),
                    Some(nowhere) => nowhere.clone(),
                    None if root == STANDARD_LIBRARY => Target::NoDirectory(root.clone()),
                    None => Target::UndeclaredRoot(root.clone()),
                }
            }
            Written::Package { package, below } => {
                if !self.packages.contains(package) {
                    return Target::UndeclaredPackage(package.clone());
                }
                match self.directories.get(package) {
                    Some(directory) => Target::Path(join(directory, below)),
                    None => Target::NoDirectory(package.clone()),
                }
            }
        }
    }

    /// Resolves the workspace a profile names at `at`, as any path in it
    /// (R-PROF-007). No document is there, so nothing is read. An absolute path
    /// that lies in no library stays as it is written, because the system
    /// follows its links, and `/opt/<name>/` may be a directory like any other.
    fn workspace(&self, at: &Located<String>) -> Target {
        let written = Written::read(&at.value);
        match (&written, self.resolve(&at.file, &written)) {
            (Written::Library { .. }, Target::Path(path)) => Target::Path(path),
            _ if at.value.starts_with('/') => Target::Path(at.value.clone()),
            (_, target) => target,
        }
    }

    /// Returns each library root that has a directory, by name.
    fn directories(&self) -> BTreeMap<String, String> {
        let declared = self.declared.iter().filter_map(|(name, target)| {
            let Target::Path(directory) = target else {
                return None;
            };
            Some((name.clone(), directory.clone()))
        });
        let mut directories: BTreeMap<String, String> = declared.collect();
        directories.extend(self.overrides.clone());
        directories
    }
}

/// Returns the workspace `document` names when it is a profile that names one.
/// An empty text names none, as agent-kernel reads it.
fn workspace(document: &Document) -> Option<&Located<String>> {
    match &document.body {
        Body::Profile(profile) => profile.directory.as_ref(),
        _ => None,
    }
    .filter(|at| !at.value.is_empty())
}

/// Returns every reference `document` writes out, at the positions
/// R-INTRO-004 lists. A path a parameter writes is followed where the
/// parameter is bound.
fn references<'v>(document: &Document, variables: &'v Variables) -> Found<'v> {
    let mut found = Found {
        waiting: Vec::new(),
        variables,
        refused: Vec::new(),
        variants: Vec::new(),
    };
    match &document.body {
        Body::Application(application) => {
            for service in &application.services {
                found.paths(&service.value.source, AGENT_PROFILE, false);
            }
            for channel in &application.channels {
                found.paths(&channel.value.schema, CHANNEL_SCHEMA, false);
            }
        }
        Body::Profile(profile) => {
            found.paths(&profile.machine, TEMPLATE, false);
            found.paths(&profile.tools, SELECTION, false);
            found.paths(&profile.tool_declarations, UNIT, false);
            found.paths(&profile.tool_config_dirs, UNIT, true);
            found.paths(&profile.rest_definitions, REST_UNIT, false);
            found.paths(&profile.rest_config_dirs, REST_UNIT, true);
        }
        Body::Machine(machine) => {
            let templates = machine.compose.iter().map(|entry| &entry.value.template);
            found.variants(templates, TEMPLATE, Statement::Model005);
        }
        Body::Declarations(unit) => {
            for import in &unit.imports {
                found.push(import, import.value.written(), UNIT, false);
            }
            let fragments = unit.expand.iter().map(|entry| &entry.value.fragment);
            found.variants(fragments, UNIT, Statement::Model002);
            for tool in &unit.tools {
                if let Some(ToolKind::Builtin(builtin)) = &tool.value.kind
                    && let Some(dialect) = builtin.dialect()
                    && let Some(path) = dialect.value.text()
                {
                    found.push(dialect, Written::read(path), DIALECT, false);
                }
            }
        }
        Body::Rest(rest) => {
            for import in &rest.imports {
                found.push(import, import.value.written(), REST_UNIT, false);
            }
            let fragments = rest.expand.iter().map(|entry| &entry.value.fragment);
            found.variants(fragments, REST_UNIT, Statement::Model002);
        }
        Body::Selection(_) | Body::Dialect(_) | Body::ChannelSchema(_) | Body::Deprecated => {}
    }
    found
}

/// The references found in one document.
struct Found<'v> {
    waiting: Vec<Waiting>,
    /// The variables a template's or a fragment's path takes (R11.6).
    variables: &'v Variables,
    /// The refusal of each such path whose reference has another form.
    refused: Vec<Finding>,
    /// Each such path whose default variant has to exist.
    variants: Vec<Variant>,
}

/// A template's or a fragment's path with references, whose default variant
/// has to exist although the variables chose another (srd023-the-run R11.6).
#[derive(Debug)]
struct Variant {
    at: Located<String>,
    default: Written,
    statement: Statement,
}

impl Found<'_> {
    /// Finds a template's or a fragment's path, the one its variables choose
    /// when it holds `${NAME:-default}`, and refuses one with a reference of
    /// another form, with `statement` (srd023-the-run R11.6).
    fn variants<'p>(
        &mut self,
        paths: impl IntoIterator<Item = &'p Located<String>>,
        accepts: &'static [Kind],
        statement: Statement,
    ) {
        for path in paths {
            match environment::variant(&path.value, self.variables) {
                Ok(None) => self.push(path, Written::read(&path.value), accepts, false),
                Ok(Some(variant)) => {
                    self.push(path, Written::read(&variant.chosen), accepts, false);
                    if variant.default != variant.chosen {
                        self.variants.push(Variant {
                            at: path.clone(),
                            default: Written::read(&variant.default),
                            statement,
                        });
                    }
                }
                Err(message) => self.refused.push(path.finding(statement, message)),
            }
        }
    }

    fn paths<'p>(
        &mut self,
        paths: impl IntoIterator<Item = &'p Located<String>>,
        accepts: &'static [Kind],
        directory: bool,
    ) {
        for path in paths {
            self.push(path, Written::read(&path.value), accepts, directory);
        }
    }

    fn push<T>(
        &mut self,
        at: &Located<T>,
        written: Written,
        accepts: &'static [Kind],
        directory: bool,
    ) {
        if !written.is_open() {
            self.waiting.push(Waiting {
                at: at.with(()),
                written,
                accepts,
                directory,
            });
        }
    }
}

/// Returns the reference written at `at`.
pub(super) fn reference<T>(at: &Located<T>, target: Target, accepts: &'static [Kind]) -> Reference {
    Reference {
        from: at.file.to_string(),
        span: at.span,
        node: at.node.clone(),
        target,
        accepts,
    }
}

/// Gathers the set `entry` reaches, answering every read from `files`, path
/// and text, and every listing as one that could not be made.
#[cfg(test)]
pub(crate) fn gather(entry: &str, files: &[(&str, &str)]) -> DocumentSet {
    let mut loading = Loading::new();
    loading.name_file(entry);
    answer(loading, files)
}

/// Answers an exchange from `files`, as [`gather`] does, and ends it.
#[cfg(test)]
fn answer(mut loading: Loading, files: &[(&str, &str)]) -> DocumentSet {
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

    /// A declaration unit that declares nothing.
    const UNIT: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\ntools: []\n";

    /// A profile whose one declaration unit is `unit`, with `fields` beside.
    fn profile(unit: &str, fields: &str) -> String {
        format!(
            "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\ntools: [s.yaml]\n\
             tool_declarations: [{unit}]\n{fields}\n"
        )
    }

    /// Returns where the reference at `node` leads.
    fn target(set: &DocumentSet, node: &str) -> Target {
        let at = |reference: &&Reference| reference.node.to_string() == node;
        let Some(reference) = set.references().iter().find(at) else {
            panic!("no reference at {node}");
        };
        reference.target.clone()
    }

    #[test]
    fn the_core_root_places_the_standard_library_and_its_package() {
        let declared = "packages: [agent-core-tools]";
        let other = "packages: [other]";
        let cases = [
            (
                "a package path",
                "agent-core-tools:u.yaml",
                declared,
                Some("core"),
                Target::Path("core/tools/u.yaml".into()),
            ),
            (
                "a path under the standard library",
                "/opt/agent-core/tools/u.yaml",
                "",
                Some("core"),
                Target::Path("core/tools/u.yaml".into()),
            ),
            (
                "a package this run places nowhere",
                "agent-core-tools:u.yaml",
                declared,
                None,
                Target::NoDirectory("agent-core-tools".into()),
            ),
            (
                "the standard library placed nowhere",
                "/opt/agent-core/tools/u.yaml",
                "",
                None,
                Target::NoDirectory("agent-core".into()),
            ),
            (
                "a package the profile does not declare",
                "agent-core-tools:u.yaml",
                other,
                Some("core"),
                Target::UndeclaredPackage("agent-core-tools".into()),
            ),
        ];
        for (name, unit, fields, core, want) in cases {
            let text = profile(unit, fields);
            let mut loading = Loading::new();
            loading.name_file("p.yaml");
            if let Some(core) = core {
                loading.core_root(core);
            }
            let set = answer(loading, &[("p.yaml", &text), ("core/tools/u.yaml", UNIT)]);
            assert_eq!(target(&set, "/tool_declarations/0"), want, "case: {name}");
            let found = matches!(want, Target::Path(_));
            assert_eq!(
                set.document("core/tools/u.yaml").is_some(),
                found,
                "case: {name}"
            );
        }
    }

    #[test]
    fn a_workspace_is_resolved_as_any_path_of_its_profile() {
        let path = |path: &str| Target::Path(path.to_owned());
        for (written, want) in [
            (".", path("p")),
            ("../w", path("w")),
            ("/a/./b/..", path("/a/./b/..")),
            ("/opt/agent-core/w", path("core/w")),
            ("agent-core-tools:w", path("core/tools/w")),
            ("/opt/gone/./w", path("/opt/gone/./w")),
            ("gone:w", Target::UndeclaredPackage("gone".into())),
        ] {
            let mut loading = Loading::new();
            loading.core_root("core");
            loading.name_file("p/p.yaml");
            let fields = format!("packages: [agent-core-tools]\ndirectory: {written}");
            let text = profile("u.yaml", &fields);
            let set = answer(loading, &[("p/p.yaml", &text)]);
            assert_eq!(target(&set, "/directory"), want, "{written}");
        }
        let text = profile("u.yaml", "directory: ''");
        let set = gather("p.yaml", &[("p.yaml", &text)]);
        let none = set
            .references()
            .iter()
            .all(|it| it.node.to_string() != "/directory");
        assert!(none, "an empty text names no workspace");
    }

    #[test]
    fn a_library_named_for_the_run_wins_over_the_core_root() {
        let text = profile("/opt/agent-core/u.yaml", "");
        for core_first in [true, false] {
            let mut loading = Loading::new();
            loading.name_file("p.yaml");
            if core_first {
                loading.core_root("core");
            }
            loading.library("agent-core", "own");
            if !core_first {
                loading.core_root("core");
            }
            let set = answer(loading, &[("p.yaml", &text)]);
            assert_eq!(
                target(&set, "/tool_declarations/0"),
                Target::Path("own/u.yaml".into())
            );
        }
    }

    #[test]
    fn a_unit_read_before_its_profile_waits_for_what_the_profile_declares() {
        let unit = "kind: tool-declaration\nschema_version: 1\nunit: w\n\
                    imports: [/opt/lib/x.yaml, \"agent-core-tools:u.yaml\"]\ntools: []\n";
        let text = profile(
            "a.yaml",
            "packages: [agent-core-tools]\nlibraries: {lib: shared}",
        );
        let mut loading = Loading::new();
        loading.core_root("core");
        loading.name_file("a.yaml");
        loading.name_file("p.yaml");
        let files = [
            ("a.yaml", unit),
            ("p.yaml", text.as_str()),
            ("shared/x.yaml", UNIT),
            ("core/tools/u.yaml", UNIT),
        ];
        let set = answer(loading, &files);
        assert_eq!(
            target(&set, "/imports/0"),
            Target::Path("shared/x.yaml".into())
        );
        assert_eq!(
            target(&set, "/imports/1"),
            Target::Path("core/tools/u.yaml".into())
        );
    }

    #[test]
    fn a_reached_directory_that_cannot_be_listed_is_an_unresolved_reference() {
        let text = profile("u.yaml", "tool_config_dirs: [none]");
        let machine = "kind: machine\nschema_version: 1\nname: m\n";
        let files = [
            ("p.yaml", text.as_str()),
            ("u.yaml", UNIT),
            ("m.yaml", machine),
        ];
        let set = gather("p.yaml", &files);
        let unresolved: Vec<String> = set
            .unresolved()
            .iter()
            .map(|reference| reference.node.to_string())
            .collect();
        assert_eq!(unresolved, ["/tools/0", "/tool_config_dirs/0"]);
        assert!(set.unreadable_entries().is_empty(), "it is no named path");
    }
}
