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

//! The agent-profile and tool-selection kinds: what an agent runs, what it
//! loads, and which of its actions leave their implied transport (the shape
//! of R-PROF-001, R-PROF-005, R-PROF-007, R-PROF-008, and R-PROF-009).
//!
//! Left to check, because each relates the profile to its closure or its
//! application: R-PROF-005 (an action in at most one entry), R-PROF-007 (a
//! selected name some declaration provides), R-PROF-008 (a root declared in
//! the closure that reaches it, no override and no escape under a root),
//! R-PROF-004, R-PROF-006, R-PROF-009's handoff proof, R-REST-001's supply of
//! rest-definitions, and R-APP-018.

use crate::finding::Statement;

use super::located::Located;
use super::read::{Fields, Reader, is_kebab};
use super::transport::{ACTION, Transport, rate_limit};

/// The standard library's root, implicit and never declared (R-PROF-008).
pub(crate) const STANDARD_LIBRARY: &str = "agent-core";

/// The one value `assurance` takes (R-PROF-009).
const ASSURANCES: [(&str, Assurance); 1] = [("static", Assurance::Static)];

/// An agent-profile document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// The agent's name.
    pub name: Option<Located<String>>,
    /// The path of the machine the agent-instance executes.
    pub machine: Option<Located<String>>,
    /// The paths of the tool selections the agent loads.
    pub tools: Vec<Located<String>>,
    /// The paths of the declaration units the closure loads.
    pub tool_declarations: Vec<Located<String>>,
    /// The directories whose declaration units the closure loads.
    pub tool_config_dirs: Vec<Located<String>>,
    /// The paths of the rest-definitions the closure loads.
    pub rest_definitions: Vec<Located<String>>,
    /// The directories whose rest-definitions the closure loads.
    pub rest_config_dirs: Vec<Located<String>>,
    /// The default workspace.
    pub directory: Option<Located<String>>,
    /// The library roots the profile declares.
    pub libraries: Vec<Library>,
    /// The packages whose files the closure names as `<package>:<path>`.
    pub packages: Vec<Located<String>>,
    /// The actions moved off their implied transport.
    pub action_channels: Vec<Located<ActionChannel>>,
    /// The proof the profile asks for before a run.
    pub assurance: Option<Located<Assurance>>,
}

/// One library root a profile declares (R-PROF-008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    /// The root's lowercase-kebab name, which `/opt/<name>/` resolves to.
    pub name: Located<String>,
    /// The root's directory, relative to the profile's file.
    pub path: Located<String>,
}

/// One `action_channels` entry (R-PROF-005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionChannel {
    /// The action the entry moves.
    pub action: Located<String>,
    /// The transport it moves the action to.
    pub transport: Option<Located<Transport>>,
    /// The channel a network entry's action is carried on.
    pub channel: Option<Located<String>>,
    /// A local entry's rate limit, in items per second.
    pub rate_limit: Option<Located<u64>>,
}

/// What a profile's `assurance` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assurance {
    /// Every handoff proved before a run.
    Static,
}

/// A tool-selection document's body: the names of the tools it selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// The selected tools' names.
    pub tools: Vec<Located<String>>,
}

/// Reads an agent-profile document's body from its root mapping.
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> Profile {
    const STATEMENT: Statement = Statement::Prof001;
    let what = "an agent-profile";
    Profile {
        name: reader.required_text(fields, "name", STATEMENT, what),
        machine: reader.required_text(fields, "machine", STATEMENT, what),
        tools: selections(reader, fields),
        tool_declarations: reader.texts_at(fields, "tool_declarations", Statement::Prof007),
        tool_config_dirs: reader.texts_at(fields, "tool_config_dirs", Statement::Prof007),
        rest_definitions: reader.texts_at(fields, "rest_definitions", Statement::Rest001),
        rest_config_dirs: reader.texts_at(fields, "rest_config_dirs", Statement::Rest001),
        directory: reader.text_at(fields, "directory", Statement::Prof007),
        libraries: libraries(reader, fields),
        packages: packages(fields),
        action_channels: reader.each_at(
            fields,
            "action_channels",
            Statement::Prof005,
            action_channel,
        ),
        assurance: reader.pick_at(fields, "assurance", Statement::Prof009, &ASSURANCES),
    }
}

/// Reads a tool-selection document's body: `tools`, a list of names
/// (R-PROF-007).
pub(super) fn selection(reader: &mut Reader, fields: &Fields<'_>) -> Selection {
    reader.require(fields, "tools", Statement::Prof007, "a tool selection");
    Selection {
        tools: reader.texts_at(fields, "tools", Statement::Prof007),
    }
}

/// Reads `tools`, which lists at least one tool selection; a single path
/// stands for a list of one, as the specification's own fixtures write it.
fn selections(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<String>> {
    const STATEMENT: Statement = Statement::Prof007;
    let Some(field) = reader.require(fields, "tools", STATEMENT, "an agent-profile") else {
        return Vec::new();
    };
    if let crate::syntax::Content::Scalar(_) = field.value.content() {
        return reader
            .text(field.value, &field.path, STATEMENT, "`tools`")
            .into_iter()
            .collect();
    }
    let selections = reader.texts_at(fields, "tools", STATEMENT);
    if selections.is_empty() {
        let message = "`tools` lists no tool selection, and it lists at least one".to_owned();
        reader.refuse(STATEMENT, field.value.span(), &field.path, message);
    }
    selections
}

/// Reads `packages`, the names of the packages the closure may name. Loom 2.0
/// gives a profile no such keyname, so no form of it is refused; a name read
/// here is one a package path may carry.
fn packages(fields: &Fields<'_>) -> Vec<Located<String>> {
    fields
        .written_at("packages")
        .iter()
        .flat_map(|packages| packages.value.items())
        .filter_map(|item| Some(item.with(item.value.text()?.to_owned())))
        .collect()
}

/// Reads `libraries`, lowercase-kebab root names mapped to directories, none
/// of them the standard library's implicit root (R-PROF-008).
fn libraries(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Library> {
    const STATEMENT: Statement = Statement::Prof008;
    let Some(field) = fields.get("libraries") else {
        return Vec::new();
    };
    let Some(roots) = reader.fields(field.value, &field.path, STATEMENT, "`libraries`") else {
        return Vec::new();
    };
    let mut libraries = Vec::new();
    for (name, root) in roots.each() {
        let Some(name) = name else { continue };
        let message = if name == STANDARD_LIBRARY {
            Some(format!(
                "`{name}` is the standard library's implicit root, never declared"
            ))
        } else if is_kebab(name) {
            None
        } else {
            Some(format!(
                "the library root `{name}` is not a lowercase-kebab name"
            ))
        };
        if let Some(message) = message {
            reader.refuse(STATEMENT, root.key.span(), &root.path, message);
        }
        let what = format!("the directory of `{name}`");
        if let Some(path) = reader.text(root.value, &root.path, STATEMENT, &what) {
            let name = root.keyed(name.to_owned());
            libraries.push(Library { name, path });
        }
    }
    libraries
}

/// Reads one entry of `action_channels`, a sequence of entries (R-PROF-005):
/// an action and its transport, a network entry naming its channel and a
/// local entry naming none.
fn action_channel(
    reader: &mut Reader,
    node: &crate::syntax::Node,
    path: &crate::finding::NodePath,
) -> Option<Located<ActionChannel>> {
    const STATEMENT: Statement = Statement::Prof005;
    let what = "an action channel";
    let entry = reader.fields(node, path, STATEMENT, what)?;
    let action = reader.required_text(&entry, "action", STATEMENT, what);
    reader.require(&entry, "transport", STATEMENT, what);
    let transport = reader.pick_at(&entry, "transport", STATEMENT, &ACTION);
    match transport
        .as_ref()
        .map(|transport| transport.value.is_network())
    {
        Some(true) if !entry.has("channel") => {
            let message = "a network entry names the channel that carries its action";
            reader.refuse(STATEMENT, node.span(), path, message.to_owned());
        }
        Some(false) => reader.forbid(
            &entry,
            "channel",
            STATEMENT,
            "a local entry names no channel",
        ),
        _ => {}
    }
    let entry = ActionChannel {
        channel: reader.text_at(&entry, "channel", STATEMENT),
        rate_limit: rate_limit(reader, &entry, STATEMENT),
        transport,
        action: action?,
    };
    Some(reader.located(node, path, entry))
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::findings;

    /// An agent-profile's first four lines; a case's text starts on line 5.
    const HEAD: &str = "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\n";

    #[test]
    fn profile_shapes_are_refused_where_they_are_written() {
        let cases: [(&str, String, &[&str]); 5] = [
            (
                "tools listing no selection",
                format!("{HEAD}tools: []\n"),
                &["R-PROF-007 5:8-5:10 /tools"],
            ),
            (
                "a library root that is not kebab",
                format!("{HEAD}tools: [t.yaml]\nlibraries: {{Demo_Lib: lib}}\n"),
                &["R-PROF-008 6:13-6:21 /libraries/Demo_Lib"],
            ),
            (
                "an assurance other than static",
                format!("{HEAD}tools: [t.yaml]\nassurance: proven\n"),
                &["R-PROF-009 6:12-6:18 /assurance"],
            ),
            (
                "a rate limit of zero",
                format!(
                    "{HEAD}tools: [t.yaml]\naction_channels:\n  \
                     - {{action: a, transport: function, policy: {{rate_limit: 0/s}}}}\n"
                ),
                &["R-PROF-005 7:59-7:62 /action_channels/0/policy/rate_limit"],
            ),
            (
                "a selection without tools",
                "kind: tool-selection\nschema_version: 1\n".to_owned(),
                &["R-PROF-007 1:1-2:18 /"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }
}
