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

//! What an engine reads of a checked set: for each agent-profile its machine
//! with the templates composed, the tools it selects with their units'
//! fragments expanded, the types they name, and its rest-definitions, every
//! parameter bound.
//!
//! Each part comes out as a [`Checked`] value of its own, so an engine's
//! constructor takes one and holds the set's verdict with it
//! (srd018-the-verdict R5.3). Nothing is checked or read again here.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::model::{
    Body, Dialect, Document, DocumentSet, Located, Machine, Profile, RestDefinition, Target, Tool,
    ToolKind, TypeDecl, normalize,
};

use super::closure::Closure;
use super::gate::Checked;
use super::index::Index;

/// What the agent of one profile runs with.
///
/// Every field names the file it was written in, so an exec tool's paths
/// resolve against the unit that declares it, and no `$param` reference is
/// left in any of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    /// The resolved path of the agent-profile.
    pub file: String,
    /// The profile, with the actions it moves to a channel.
    pub profile: Profile,
    /// The path of the workspace the profile names, resolved, when it names
    /// one: empty for the directory the run starts in (R-PROF-007).
    pub workspace: Option<String>,
    /// The machine it names, composed: its states and transitions are the
    /// host's and every template's, and it has no compose entry. It is the
    /// set's own, shared and not copied (srd018-the-verdict R7.2).
    pub machine: Arc<Machine>,
    /// Each tool its selections list, by name.
    pub tools: BTreeMap<String, Located<Tool>>,
    /// Where the profile leads that each of them names which runs a child, by
    /// the tool's name. A child has a closure of its own, so its profile is no
    /// document of this set (srd024-the-tool-kinds R4.2).
    pub children: BTreeMap<String, Target>,
    /// The model dialect that each of them asks with which asks a model, by the
    /// tool's name (R-MODEL-007).
    pub dialects: BTreeMap<String, Dialect>,
    /// Each type its declaration units declare, by qualified name,
    /// `<unit>.<Name>`.
    pub types: BTreeMap<String, Located<TypeDecl>>,
    /// The rest-definitions it lists, expanded, in the order listed.
    pub rest: Vec<RestDefinition>,
}

impl Checked<DocumentSet> {
    /// Returns the agent of the profile at the path `profile`, as the loading
    /// was given it, or `None` when the set holds no agent-profile there, or
    /// the profile names a document of a kind its position does not accept,
    /// which no check refuses yet (R-INTRO-004).
    #[must_use]
    pub fn agent(&self, profile: &str) -> Option<Checked<Agent>> {
        let profile = normalize(profile);
        self.agents()
            .into_iter()
            .find(|agent| agent.get().file == profile)
    }

    /// Returns the agent of every profile in the set, in path order.
    #[must_use]
    pub fn agents(&self) -> Vec<Checked<Agent>> {
        Index::new(self.get())
            .closures()
            .iter()
            .filter_map(|closure| agent(self.get(), closure))
            .map(|agent| self.part(|_| agent))
            .collect()
    }
}

impl Checked<Agent> {
    /// Returns the agent's machine, composed, as the checked value an engine
    /// is built from.
    #[must_use]
    pub fn machine(&self) -> Checked<Machine> {
        self.part(|agent| (*agent.machine).clone())
    }
}

/// Returns the machine of `document` as the set holds it, shared and not
/// copied, when it is `machine` (srd018-the-verdict R7.2); any other machine,
/// one that was composed, is copied.
fn shared(document: &Document, machine: &Machine) -> Arc<Machine> {
    match &document.body {
        Body::Machine(held) if std::ptr::eq(Arc::as_ptr(held), machine) => Arc::clone(held),
        _ => Arc::new(machine.clone()),
    }
}

fn agent(set: &DocumentSet, closure: &Closure<'_>) -> Option<Agent> {
    let Body::Profile(profile) = &closure.profile.body else {
        return None;
    };
    let (document, machine) = closure.machine?;
    if closure.partial || !set.is_whole(document) {
        return None;
    }
    let mut tools = BTreeMap::new();
    let mut children = BTreeMap::new();
    let mut dialects = BTreeMap::new();
    for name in &closure.selected {
        let tool = *closure.tools.get(name)?;
        tools.insert((*name).to_owned(), tool.clone());
        if let Some(child) = child(set, &tool.value) {
            children.insert((*name).to_owned(), child);
        }
        if let Some(dialect) = dialect(set, &tool.value) {
            dialects.insert((*name).to_owned(), dialect.clone());
        }
    }
    let mut types = BTreeMap::new();
    for document in &closure.units {
        let Body::Declarations(unit) = &document.body else {
            continue;
        };
        for declared in &unit.types {
            let name = &declared.value.name.value;
            let unit = unit.unit.as_ref().map_or("", |unit| unit.value.as_str());
            types.insert(format!("{unit}.{name}"), declared.clone());
        }
    }
    let mut rest = Vec::new();
    for document in &closure.rest {
        match &document.body {
            // A fragment is expanded where it is used, and is no definition.
            Body::Rest(definition) if !definition.params.is_empty() => {}
            Body::Rest(definition) if set.is_whole(document) => {
                rest.push(definition.as_ref().clone());
            }
            _ => return None,
        }
    }
    let named = profile.directory.as_ref();
    Some(Agent {
        file: closure.profile.file.clone(),
        profile: profile.as_ref().clone(),
        workspace: named.and_then(|at| set.workspace(at)).map(str::to_owned),
        machine: shared(document, machine),
        tools,
        children,
        dialects,
        types,
        rest,
    })
}

/// Returns where the profile leads that `tool` runs a child of, if it does. A
/// relative path starts at the file that declares the tool.
fn child(set: &DocumentSet, tool: &Tool) -> Option<Target> {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return None;
    };
    let profile = builtin.child()?;
    Some(set.resolve(&profile.file, profile.value.text()?))
}

/// Returns the model dialect that `tool` asks with, if it asks a model and names
/// one that the set holds.
fn dialect<'s>(set: &'s DocumentSet, tool: &Tool) -> Option<&'s Dialect> {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return None;
    };
    match &set.target(builtin.dialect()?.0)?.body {
        Body::Dialect(dialect) => Some(dialect),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::gate::check;
    use super::*;
    use crate::model::{Action, Value, gather};

    const PROFILE: &str = "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\n\
                           tools: [s.yaml]\ntool_declarations: [u.yaml]\nrest_definitions: [r.yaml]\n\
                           directory: work/.\n";

    const SELECTION: &str = "kind: tool-selection\nschema_version: 1\ntools: [read, git_run]\n";

    /// A machine that composes `t.yaml` over a tool of its own unit.
    const MACHINE: &str = "kind: machine\nschema_version: 1\nname: m\ninitial_state: Idle\n\
                           terminal_states: [Done, Failed]\n\
                           states: [Idle, {name: Done, run_status: succeeded}, {name: Failed, run_status: failed}]\n\
                           signals: [Seed, Read, CommandError]\nbudget: {max_iterations: 4}\ntransitions:\n  \
                           - {state: Idle, signal: Seed, next: Idle, action: read, label: first, report_output: body}\n  \
                           - {state: Idle, signal: CommandError, next: Failed}\n\
                           compose:\n  - template: t.yaml\n    as: Git\n    args: {tool: git_run}\n    \
                           enter: {from: Idle, on: Read, action: git_run, label: enter}\n    \
                           exit: {Ran: Done, Broke: Failed}\n";

    const TEMPLATE: &str = "kind: machine\nschema_version: 1\nname: t\nparams: [{name: tool}]\n\
                            initial_state: Running\nterminal_states: [Ran, Broke]\n\
                            states: [Running, {name: Ran, run_status: succeeded}, {name: Broke, run_status: failed}]\n\
                            signals: [Ok, CommandError]\ntransitions:\n  \
                            - {state: Running, signal: Ok, next: Ran}\n  \
                            - {state: Running, signal: CommandError, next: Broke, action: $param(tool)}\n";

    const UNIT: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\n\
                        expand: [{fragment: f.yaml, as: git, args: {dir: src, cap: 20}}]\ntools:\n  \
                        - name: read\n    type: builtin\n    init: read_file\n    \
                        config: {root: ., limit: 3}\n    \
                        signature: {input: builtin.Message, emits: [{signal: Read, message: builtin.Message}]}\n";

    const FRAGMENT: &str = "kind: tool-declaration\nschema_version: 1\nunit: f\n\
                            params: [{name: dir, type: string}, {name: cap, type: integer}]\ntools:\n  \
                            - name: run\n    binary: git\n    args: [-C, $param(dir), status]\n    \
                            argv: [{field: path}]\n    dir: $param(dir)\n    output_cap: $param(cap)\n    \
                            stdin_source: body\n    \
                            signature: {input: builtin.Message, emits: [{signal: Ok, message: builtin.Message}]}\n";

    /// Returns the agent of the profile at `p.yaml`, which a checked set has.
    fn agent() -> Checked<Agent> {
        let rest = "kind: rest-definition\nschema_version: 1\nunit: r\nrest: {}\n\
                    expand: [{fragment: c.yaml, as: forge, args: {url: \"https://example.com\"}}]\n";
        let client = "kind: rest-definition\nschema_version: 1\nunit: c\nparams: [{name: url}]\nrest:\n  \
                      version: v1\n  clients:\n    issues:\n      base_url: $param(url)\n      operations:\n        \
                      get: {method: GET, path: /issues, response: {body: json}}\n";
        let files = [
            ("p.yaml", PROFILE),
            ("m.yaml", MACHINE),
            ("t.yaml", TEMPLATE),
            ("s.yaml", SELECTION),
            ("u.yaml", UNIT),
            ("f.yaml", FRAGMENT),
            ("r.yaml", rest),
            ("c.yaml", client),
        ];
        let set = match check(gather("p.yaml", &files)) {
            Ok(set) => set,
            Err(refusal) => panic!("refused: {refusal:#?}"),
        };
        assert!(set.agent("m.yaml").is_none(), "a machine is no profile");
        let Some(agent) = set.agent("p.yaml") else {
            panic!("the profile has an agent");
        };
        agent
    }

    #[test]
    fn its_machine_is_composed() {
        let machine = agent().machine();
        let steps: Vec<String> = machine
            .get()
            .transitions
            .iter()
            .map(|step| {
                let step = &step.value;
                let action = match step.action.as_ref().map(|action| &action.value) {
                    Some(Action::Tool(name)) => name.as_str(),
                    _ => "-",
                };
                let (state, signal) = (&step.state.value, &step.signal.value);
                format!("{state} {signal} {} {action}", step.next.value)
            })
            .collect();
        assert_eq!(
            steps,
            [
                "Idle Seed Idle read",
                "Idle CommandError Failed -",
                "GitRunning Ok Done -",
                "GitRunning CommandError Failed git_run",
                "Idle Read GitRunning git_run"
            ]
        );
        let first = &machine.get().transitions[0].value;
        let reported = first.report_output.as_ref().map(|shown| &shown.value);
        assert_eq!(reported.and_then(Value::text), Some("body"));
    }

    #[test]
    fn its_paths_are_resolved_and_its_units_expanded_with_every_field() {
        let agent = agent();
        let agent = agent.get();
        assert_eq!(agent.workspace.as_deref(), Some("work"));
        let names: Vec<&str> = agent.tools.keys().map(String::as_str).collect();
        assert_eq!(names, ["git_run", "read"]);
        let Some(ToolKind::Builtin(read)) = &agent.tools["read"].value.kind else {
            panic!("read is a builtin");
        };
        let config = read.config.as_ref().map(|config| &config.value);
        let limit = config.and_then(|config| config.get("limit"));
        assert_eq!(limit.and_then(|limit| limit.value.integer()), Some(3));
        let run = &agent.tools["git_run"];
        assert_eq!(run.file.as_ref(), "f.yaml", "its paths are relative to it");
        let Some(ToolKind::Exec(run)) = &run.value.kind else {
            panic!("git_run is an exec tool");
        };
        let args: Vec<&str> = run.args.iter().map(|arg| arg.value.as_str()).collect();
        assert_eq!(args, ["-C", "src", "status"]);
        let cap = run.output_cap.as_ref().map(|cap| &cap.value);
        assert_eq!(
            cap.and_then(Value::integer),
            Some(20),
            "bound as an integer"
        );
        assert!(run.argv.is_some() && run.dir.is_some() && run.stdin_source.is_some());
        let client = &agent.rest[0].clients[0].value;
        assert_eq!(client.name.value, "forge_issues");
        let url = client.base_url.as_ref().map(|url| url.value.as_str());
        assert_eq!(url, Some("https://example.com"));
        assert!(client.operations[0].value.response.is_some());
        assert!(
            !format!("{agent:?}").contains("$param("),
            "no reference is left"
        );
    }
}
