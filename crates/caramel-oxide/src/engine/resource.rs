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

//! `list_resource` and `read_resource`: the files of a corpus, a directory that
//! the profile names, and nothing outside it (srd024-the-tool-kinds R12).
//!
//! The core opens nothing. It reads the paths from the output of the step that
//! ended last, holds them to the corpus as texts, and leaves out what the
//! config does not allow. [`ResourceTool::request`] then says what a host is to
//! look at, the host follows the links of each path inside the corpus, and
//! [`ResourceTool::decide`] makes the step's end from the [`ResourceEnd`] it
//! gives back. Every text of a step is made here.

mod glob;

use std::time::Duration;

use thiserror::Error;

use super::config;
use super::file::LinkFault;
use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::signal::{
    DOCUMENT_LIST_READY, DOCUMENT_MISSING, DOCUMENT_READY, DOCUMENT_RESOURCE_DENIED,
};

use glob::Pattern;

/// The fields of a `config`, of a resource, and of a rule of categories.
const FIELDS: [&str; 2] = [RESOURCE, RESOURCES];
const RESOURCE: &str = "resource";
const RESOURCES: &str = "resources";
const OF_A_RESOURCE: [&str; 6] = [ROOT, INCLUDE, EXTENSIONS, MODES, MAX_BYTES, CATEGORY_RULES];
const ROOT: &str = "root";
const INCLUDE: &str = "include";
const EXTENSIONS: &str = "extensions";
const MODES: &str = "modes";
const MAX_BYTES: &str = "max_bytes";
const CATEGORY_RULES: &str = "category_rules";
const OF_A_RULE: [&str; 2] = [PATTERN, CATEGORY];
const PATTERN: &str = "pattern";
const CATEGORY: &str = "category";

/// The one mode of a read: the file's text (R12.1).
const RAW: &str = "raw";

/// The field of a read's message.
const PATH: &str = "path";

/// The category of a file at the root that no rule names.
const AT_THE_ROOT: &str = "root";

/// How many bytes of a file say whether it is binary (R12.3).
const HEAD: usize = 512;

/// The texts of a denial.
const INVALID_PATH: &str = "resource_denied: invalid_path";
const PATH_REQUIRED: &str = "resource_denied: path_required";
const NOT_ALLOWED: &str = "resource_denied: resource path is not allowed";
const DIRECTORY: &str = "resource_denied: directory reads are not allowed";
const BINARY: &str = "resource_denied: binary files are not allowed";
const NOT_FOUND: &str = "resource not found";

/// Why a resource tool is refused when the profile is loaded (R12.1).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ResourceConfigError {
    /// A field is none a resource tool has.
    #[error("config: unknown field {0:?}")]
    Unknown(String),
    /// A field has another type than its own.
    #[error("config field {0:?} is of another type")]
    Field(String),
    /// `resources` does not name the `resource`.
    #[error("resource {0:?} is not configured")]
    NotConfigured(String),
    /// A mode is not `raw`.
    #[error("resource mode {0:?} is none that caramel-oxide reads: raw is the one")]
    Mode(String),
}

/// The two tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// `list_resource`, which lists files.
    List,
    /// `read_resource`, which reads one.
    Read,
}

/// What a host looks at for a step. A path is clean, relative, and does not
/// leave the root as a text. The host takes `root` from the run's directory
/// when it is relative, follows the links of the root and of each path, and
/// does nothing outside the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceRequest {
    /// Say what is at each path, without reading it.
    List {
        /// The corpus.
        root: String,
        /// The paths, in the order of the output they were read from.
        paths: Vec<String>,
    },
    /// Read the file at a path.
    Read {
        /// The corpus.
        root: String,
        /// The path.
        path: String,
        /// The most bytes it may have, when there is a limit.
        most: Option<u64>,
    },
}

/// What a host found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceEnd {
    /// For [`ResourceRequest::List`]: what is at each path, in the same order.
    Listed(Vec<Found>),
    /// For [`ResourceRequest::Read`]: what is at the path.
    Read(Found),
    /// The links of the root cannot be followed to a directory.
    NoRoot(LinkFault),
    /// The host gave the work up at the time limit.
    TimedOut,
}

/// What is at a path of the corpus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// Nothing, or a link to nothing.
    Missing,
    /// A directory.
    Directory,
    /// A link whose target is outside the root.
    Outside,
    /// The links of the path cannot be followed, or the system refused to look.
    Unresolved(LinkFault),
    /// A file of this many bytes, which is not read: for a list, and for a read
    /// of a file over its limit.
    File(u64),
    /// For a read: all of the file.
    Read(Vec<u8>),
}

/// A resource tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceTool {
    kind: ResourceKind,
    root: String,
    include: Vec<Pattern>,
    /// Each with its dot.
    extensions: Vec<String>,
    /// Whether a read gives the file's text.
    raw: bool,
    most: Option<u64>,
    rules: Vec<(Pattern, String)>,
}

/// A resource of the `config`.
struct Resource {
    root: String,
    include: Vec<String>,
    extensions: Vec<String>,
    modes: Vec<String>,
    most: Option<u64>,
    rules: Vec<(String, String)>,
}

impl ResourceKind {
    /// Returns the tool that the builtin `init` is, when it is one of them.
    #[must_use]
    pub fn of(init: &str) -> Option<Self> {
        Some(match init {
            "list_resource" => Self::List,
            "read_resource" => Self::Read,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::List => "list_resource",
            Self::Read => "read_resource",
        }
    }
}

impl ResourceTool {
    /// Creates the tool that `config` declares.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(kind: ResourceKind, config: &Value) -> Result<Self, ResourceConfigError> {
        config::known(config, &FIELDS).map_err(ResourceConfigError::Unknown)?;
        let name = optional(config, RESOURCE, Value::as_str)?.unwrap_or_default();
        let mut resources = optional(config, RESOURCES, Value::as_object)?
            .into_iter()
            .flatten()
            .map(|(named, resource)| Ok((named, Resource::new(resource)?)))
            .collect::<Result<Vec<_>, ResourceConfigError>>()?;
        let at = resources.iter().position(|(named, _)| *named == name);
        let Some(at) = at else {
            return Err(ResourceConfigError::NotConfigured(name.to_owned()));
        };
        let resource = resources.swap_remove(at).1;
        if let Some(mode) = resource.modes.iter().find(|mode| *mode != RAW) {
            return Err(ResourceConfigError::Mode(mode.clone()));
        }
        let dotted = |extension: String| {
            if extension.starts_with('.') {
                extension
            } else {
                format!(".{extension}")
            }
        };
        Ok(Self {
            kind,
            root: resource.root,
            include: resource
                .include
                .iter()
                .map(|text| Pattern::new(text))
                .collect(),
            extensions: resource.extensions.into_iter().map(dotted).collect(),
            raw: !resource.modes.is_empty(),
            most: resource.most,
            rules: resource
                .rules
                .into_iter()
                .map(|(pattern, category)| (Pattern::new(&pattern), category))
                .collect(),
        })
    }

    /// Builds the effect of a step from the output of the step that ended last.
    ///
    /// # Errors
    ///
    /// Returns the end of the step when the core decides it: a path that is
    /// denied, or a list of no path that is left.
    pub fn request(&self, log: &StepLog) -> Result<ResourceRequest, Decided> {
        let output = log.last().map_or(&[][..], |step| &step.output);
        match self.kind {
            ResourceKind::List => {
                let mut paths = Vec::new();
                // Each line without the `\r` at its end.
                for line in json::text(output).trim().lines() {
                    if line.is_empty() {
                        continue;
                    }
                    let path = held(line)?;
                    if self.allows(&path) {
                        paths.push(path);
                    }
                }
                if paths.is_empty() {
                    return Err(self.listed(&[], Vec::new()));
                }
                Ok(ResourceRequest::List {
                    root: self.root.clone(),
                    paths,
                })
            }
            ResourceKind::Read => {
                let message = json::parse(output);
                let path = message.as_ref().and_then(|message| message.get(PATH));
                let path = path.and_then(Value::as_str).filter(|path| !path.is_empty());
                let path = held(path.ok_or_else(|| denied(PATH_REQUIRED))?)?;
                if !self.allows(&path) {
                    return Err(denied(NOT_ALLOWED));
                }
                Ok(ResourceRequest::Read {
                    root: self.root.clone(),
                    path,
                    most: self.most,
                })
            }
        }
    }

    /// Decides how the step ended from what the host found, which took `limit`
    /// at the most. `log` is the one the request was built from. Returns `None`
    /// for an end that no work of this tool has.
    #[must_use]
    pub fn decide(&self, log: &StepLog, end: ResourceEnd, limit: Duration) -> Option<Decided> {
        if end == ResourceEnd::TimedOut {
            return Some(Decided::timed_out(self.kind.name(), limit));
        }
        let request = match self.request(log) {
            Ok(request) => request,
            Err(decided) => return Some(decided),
        };
        Some(match (request, end) {
            (ResourceRequest::List { paths, .. }, ResourceEnd::Listed(found)) => {
                self.listed(&paths, found)
            }
            (ResourceRequest::List { .. }, ResourceEnd::NoRoot(_)) => self.listed(&[], Vec::new()),
            (ResourceRequest::Read { path, .. }, ResourceEnd::Read(found)) => {
                self.read(&path, found)
            }
            (ResourceRequest::Read { .. }, ResourceEnd::NoRoot(fault)) => {
                broken(format!("cannot resolve workspace root: {fault}"))
            }
            _ => return None,
        })
    }

    /// Whether the config allows the clean path `path`: its extension is one of
    /// `extensions`, and a pattern of `include` matches it.
    fn allows(&self, path: &str) -> bool {
        let extension = extension(path);
        let extension = self.extensions.is_empty()
            || self.extensions.iter().any(|allowed| allowed == extension);
        let included = self.include.is_empty() || self.include.iter().any(|at| at.matches(path));
        extension && included
    }

    /// Returns the list of the files among `paths`, of which `found` says what
    /// is at each (R12.2).
    fn listed(&self, paths: &[String], found: Vec<Found>) -> Decided {
        let mut files = Vec::new();
        for (path, found) in paths.iter().zip(found) {
            match found {
                Found::File(size) => files.push((path, size)),
                Found::Missing | Found::Directory | Found::Read(_) => {}
                Found::Outside => return outside(path),
                Found::Unresolved(fault) => return unresolved(path, &fault),
            }
        }
        files.sort_by_key(|(path, _)| *path);
        let items = files.into_iter().map(|(path, size)| {
            format!(
                r#"{{"path":{},"name":{},"category":{},"extension":{},"size":{size}}}"#,
                json::quoted(path),
                json::quoted(name(path)),
                json::quoted(self.category(path)),
                json::quoted(extension(path).trim_start_matches('.')),
            )
        });
        let items: Vec<_> = items.collect();
        Decided::json(DOCUMENT_LIST_READY, format!("[{}]", items.join(",")))
    }

    /// Returns the end of a read of `path`, at which the host found `found`
    /// (R12.3).
    fn read(&self, path: &str, found: Found) -> Decided {
        let content = match found {
            Found::Read(content) => content,
            Found::File(_) => return broken(format!("size_limit_exceeded: {path}")),
            Found::Directory => return denied(DIRECTORY),
            Found::Missing => return Decided::raised(DOCUMENT_MISSING, NOT_FOUND),
            Found::Outside => return outside(path),
            Found::Unresolved(fault) => return unresolved(path, &fault),
        };
        if content.iter().take(HEAD).any(|byte| *byte == 0) {
            return denied(BINARY);
        }
        let extension = extension(path);
        let raw = if self.raw && !content.is_empty() {
            format!(r#""raw":{},"#, json::quoted(&json::text(&content)))
        } else {
            String::new()
        };
        Decided::json(
            DOCUMENT_READY,
            format!(
                r#"{{"path":{},{raw}"content_type":{},"extension":{},"size":{}}}"#,
                json::quoted(path),
                json::quoted(content_type(extension)),
                json::quoted(extension.trim_start_matches('.')),
                content.len(),
            ),
        )
    }

    /// Returns the category of the clean path `path`: that of the first rule
    /// whose pattern matches it, else `root` for a file at the root and the
    /// first directory for another.
    fn category<'a>(&'a self, path: &'a str) -> &'a str {
        let rule = self.rules.iter().find(|(pattern, _)| pattern.matches(path));
        match rule {
            Some((_, category)) => category,
            None => path.split_once('/').map_or(AT_THE_ROOT, |(first, _)| first),
        }
    }
}

impl Resource {
    /// Reads a resource of the `config`, the zero of each field where it is
    /// not there.
    fn new(value: &Value) -> Result<Self, ResourceConfigError> {
        config::known(value, &OF_A_RESOURCE).map_err(ResourceConfigError::Unknown)?;
        if !value.is_object() && !value.is_null() {
            return Err(ResourceConfigError::Field(RESOURCES.to_owned()));
        }
        let most = optional(value, MAX_BYTES, Value::as_i64)?;
        let rules = optional(value, CATEGORY_RULES, Value::as_array)?;
        let rules = rules.into_iter().flatten().map(|rule| {
            config::known(rule, &OF_A_RULE).map_err(ResourceConfigError::Unknown)?;
            let text = |field| optional(rule, field, Value::as_str).map(Option::unwrap_or_default);
            Ok((text(PATTERN)?.to_owned(), text(CATEGORY)?.to_owned()))
        });
        Ok(Self {
            root: optional(value, ROOT, Value::as_str)?
                .unwrap_or_default()
                .to_owned(),
            include: texts(value, INCLUDE)?,
            extensions: texts(value, EXTENSIONS)?,
            modes: texts(value, MODES)?,
            most: most.and_then(|most| u64::try_from(most).ok().filter(|most| *most > 0)),
            rules: rules.collect::<Result<_, ResourceConfigError>>()?,
        })
    }
}

/// Returns the field of a mapping as `read` reads it, or `None` when it is not
/// there or null.
fn optional<'v, T>(
    mapping: &'v Value,
    field: &str,
    read: impl Fn(&'v Value) -> Option<T>,
) -> Result<Option<T>, ResourceConfigError> {
    match mapping.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => read(value)
            .map(Some)
            .ok_or_else(|| ResourceConfigError::Field(field.to_owned())),
    }
}

/// Returns a field that is a list of texts.
fn texts(mapping: &Value, field: &str) -> Result<Vec<String>, ResourceConfigError> {
    let items = optional(mapping, field, Value::as_array)?
        .into_iter()
        .flatten();
    let items = items.map(|item| item.as_str().map(str::to_owned));
    let items: Option<_> = items.collect();
    items.ok_or_else(|| ResourceConfigError::Field(field.to_owned()))
}

/// Holds a path to the root as a text, and returns it clean, or the denial of
/// it (R12.2, R12.3).
fn held(path: &str) -> Result<String, Decided> {
    if path.starts_with('/') || path.contains('\0') {
        return Err(denied(INVALID_PATH));
    }
    let clean = clean(path);
    if clean == ".." || clean.starts_with("../") {
        return Err(denied(INVALID_PATH));
    }
    if clean == "." {
        return Err(denied(PATH_REQUIRED));
    }
    Ok(clean)
}

/// Returns a relative path made clean as Go's `path.Clean` makes it: without
/// `.`, without a `..` after a name, and with one slash between two names.
fn clean(path: &str) -> String {
    let mut names: Vec<&str> = Vec::new();
    for name in path.split('/') {
        match name {
            "" | "." => {}
            ".." if names.last().is_some_and(|last| *last != "..") => {
                names.pop();
            }
            name => names.push(name),
        }
    }
    if names.is_empty() {
        ".".to_owned()
    } else {
        names.join("/")
    }
}

/// Returns the extension of a path with its dot, from the last dot of its last
/// name, or the empty text.
fn extension(path: &str) -> &str {
    let last = path.rsplit('/').next().unwrap_or(path);
    last.rfind('.').map_or("", |at| &last[at..])
}

/// Returns the last name of a path without its extension.
fn name(path: &str) -> &str {
    let last = path.rsplit('/').next().unwrap_or(path);
    &last[..last.len() - extension(last).len()]
}

/// Returns the type of a file's content by its extension (R12.3).
fn content_type(extension: &str) -> &'static str {
    match extension {
        ".yaml" | ".yml" => "application/x-yaml",
        ".json" => "application/json",
        ".html" => "text/html; charset=utf-8",
        _ => "text/plain; charset=utf-8",
    }
}

fn denied(text: &str) -> Decided {
    Decided::raised(DOCUMENT_RESOURCE_DENIED, text)
}

/// Returns the end of a step that failed without an output.
fn broken(reason: String) -> Decided {
    Decided::broken(Vec::new(), reason)
}

fn outside(path: &str) -> Decided {
    broken(format!("path {path} is outside the workspace"))
}

fn unresolved(path: &str, fault: &LinkFault) -> Decided {
    broken(format!("cannot resolve path {path}: {fault}"))
}

#[cfg(test)]
mod tests {
    use super::{clean, extension, held, name};

    #[test]
    fn a_path_is_made_clean() {
        for (path, made) in [
            ("./a.md", "a.md"),
            ("sub/../a.md", "a.md"),
            ("sub//b.md", "sub/b.md"),
            ("sub/", "sub"),
            ("sub/..", "."),
            ("./", "."),
            ("a/../../x", "../x"),
            ("../../x", "../../x"),
            ("..foo.md", "..foo.md"),
            ("%2e%2e/x.md", "%2e%2e/x.md"),
        ] {
            assert_eq!(clean(path), made, "{path}");
        }
    }

    #[test]
    fn a_path_is_held_to_the_root_as_a_text() {
        assert!(held("/a.md").is_err());
        assert!(held("a\0.md").is_err());
        assert!(held("sub/../../a.md").is_err());
        assert!(held("sub/..").is_err());
        assert_eq!(held("..foo.md").ok().as_deref(), Some("..foo.md"));
    }

    #[test]
    fn a_name_and_its_extension_are_as_go_cuts_them() {
        for (path, its_name, its_extension) in [
            ("a.md", "a", ".md"),
            ("sub/deep/c.md", "c", ".md"),
            ("..foo.md", "..foo", ".md"),
            ("noext", "noext", ""),
            ("UP.MD", "UP", ".MD"),
            ("a.tar.gz", "a.tar", ".gz"),
            ("v1.0/noext", "noext", ""),
        ] {
            assert_eq!(name(path), its_name, "{path}");
            assert_eq!(extension(path), its_extension, "{path}");
        }
    }
}
