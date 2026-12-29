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

//! Shared support: an agent from the vendored release or from texts, and a
//! host that gives an engine results from a script.

use std::fmt::Write as _;
use std::time::Duration;

use caramel_oxide::check::{self, Agent, Checked};
use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::{Effect, Engine, EngineError, Finished, Outcome, Step};
use caramel_oxide::model::{DocumentSet, Listed, Loading, gather_texts};
use caramel_oxide_test_support::loading::{self, Disk, Files};

/// The repository's root, which the vendored release lies under.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// How long each step of a script took, so that a join is the same each time.
const TOOK: Duration = Duration::from_micros(1500);

/// The result of one step.
#[derive(Debug, Clone)]
pub struct Scripted {
    tool: String,
    pub outcome: Outcome,
}

impl Scripted {
    /// Creates the result of a step of the tool named.
    pub fn new(tool: &str, outcome: Outcome) -> Self {
        Self {
            tool: tool.to_owned(),
            outcome,
        }
    }
}

/// The result of a step whose program exited with `status`.
pub fn exit(tool: &str, status: i32, output: &str) -> Scripted {
    let output = output.as_bytes().to_owned();
    Scripted {
        tool: tool.to_owned(),
        outcome: Outcome::Exec(ExecEnd::Exited { status, output }),
    }
}

/// The result of a step of any kind, which raised `signal`.
pub fn raised(tool: &str, signal: &str, output: &str) -> Scripted {
    Scripted {
        tool: tool.to_owned(),
        outcome: Outcome::Raised {
            signal: signal.to_owned(),
            output: output.as_bytes().to_owned(),
        },
    }
}

/// Returns the steps of a script with `last` as its end, in place of the step of
/// that tool and of every one after it.
pub fn until(mut script: Vec<Scripted>, last: Scripted) -> Vec<Scripted> {
    let step = script.iter().position(|step| step.tool == last.tool);
    script.truncate(step.expect("the script has a step of the tool"));
    script.push(last);
    script
}

/// A run that has ended, and what it did.
pub struct Played {
    pub finished: Finished,
    /// Its record as JSON Lines.
    pub record: String,
    /// The effects it asked for, in order.
    pub effects: Vec<Effect>,
}

impl Played {
    /// Returns the end as `<status> in <state> after <iterations>`.
    pub fn end(&self) -> String {
        let Finished {
            status,
            state,
            iterations,
            ..
        } = &self.finished;
        format!("{status} in {state} after {iterations}")
    }

    /// Returns the report as text.
    pub fn report(&self) -> String {
        String::from_utf8(self.finished.report()).expect("the report is text")
    }

    /// Returns each line the run said to its reader.
    pub fn notes(&self) -> Vec<String> {
        self.finished
            .notes
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// Returns the transitions as `<state>-<signal>-><next>`.
    pub fn path(&self) -> Vec<String> {
        let lines = self.record.lines().map(|line| {
            serde_json::from_str::<serde_json::Value>(line).expect("a line of the record is JSON")
        });
        lines
            .filter(|entry| entry["type"] == "transition")
            .map(|entry| {
                let field = |name: &str| {
                    entry[name]
                        .as_str()
                        .expect("a transition's field")
                        .to_owned()
                };
                format!("{}-{}->{}", field("state"), field("signal"), field("next"))
            })
            .collect()
    }
}

/// Runs an agent to its end with the results of a script, which fit the run one
/// by one.
pub fn play(agent: Checked<Agent>, request: Option<&str>, script: &[Scripted]) -> Played {
    let request = request.map(str::as_bytes);
    let mut engine = Engine::new(agent, request).expect("the engine runs the agent");
    let mut script = script.iter();
    let mut effects = Vec::new();
    loop {
        match engine.next_step() {
            Step::Finished(finished) => {
                let played = Played {
                    finished,
                    record: engine.record().to_string(),
                    effects,
                };
                if let Some(left) = script.next() {
                    let (end, notes) = (played.end(), played.notes());
                    panic!("{} is left over: {end}, {notes:?}", left.tool);
                }
                return played;
            }
            Step::Effect(effect) => {
                let result = script.next().cloned();
                let Some(Scripted { tool, outcome }) = result else {
                    panic!("the run waits for {effect:?}\n{}", engine.record());
                };
                assert_eq!(tool, effect.tool, "{}", engine.record());
                let given = engine.resume(effect.id, outcome, TOOK);
                given.expect("the outcome is of the effect's kind");
                effects.push(effect);
            }
        }
    }
}

/// Returns the agent of the profile that `texts` begin with, as [`texts`] does,
/// with the vendored release's agent-core as the core root.
pub fn with_core(texts: &[(&str, &str)]) -> Checked<Agent> {
    let mut loading = Loading::new();
    loading.core_root(".sdlc-workflows/agent-core");
    for (path, _) in texts {
        loading.name_file(path);
    }
    let files = Given {
        texts,
        disk: Disk::at(ROOT),
    };
    agent(loading::gather(loading, &files), texts[0].0)
}

/// Texts that a test gives, and the repository's files beside them.
struct Given<'t> {
    texts: &'t [(&'t str, &'t str)],
    disk: Disk,
}

impl Files for Given<'_> {
    fn read(&self, path: &str) -> Option<String> {
        let given = self.texts.iter().find(|(given, _)| *given == path);
        given.map_or_else(
            || self.disk.read(path),
            |(_, text)| Some((*text).to_owned()),
        )
    }

    fn list(&self, path: &str) -> Option<Vec<Listed>> {
        self.disk.list(path)
    }
}

/// Returns the agent of a word of the vendored release.
pub fn word(name: &str) -> Checked<Agent> {
    let profile = format!(".sdlc-workflows/agents/{name}/profile.yaml");
    let mut loading = Loading::new();
    loading.core_root(".sdlc-workflows/agent-core");
    loading.name_file(&profile);
    agent(loading::gather(loading, &Disk::at(ROOT)), &profile)
}

fn agent(set: DocumentSet, profile: &str) -> Checked<Agent> {
    match check::check(set) {
        Ok(set) => set.agent(profile).expect("the profile has an agent"),
        Err(refusal) => panic!("{profile} is refused: {refusal:#?}"),
    }
}

/// Returns the agent of the profile that `texts`, each a path and its file's
/// text, begin with.
pub fn texts(texts: &[(&str, &str)]) -> Checked<Agent> {
    agent(gather_texts(texts), texts[0].0)
}

/// What a small machine's document begins with. `S0` to `S3` and `J` are its
/// states, and each terminal one is named for what led to it.
const MACHINE: &str = "kind: machine
schema_version: 1
name: small
purpose: A small machine.
external_labels: [seed]
initial_state: S0
states:
  - S0
  - S1
  - S2
  - J
  - {name: Done, run_status: succeeded}
  - {name: Refused, run_status: failed}
  - {name: Failed, run_status: failed}
  - {name: Spent, run_status: budget_exceeded}
terminal_states: [Done, Refused, Failed, Spent]
signals: [Seed, ToolDone, ToolFailed, Skip, CommandError, BudgetExhausted, All, Bad, Part, None]
";

/// The budget of a small machine that no test of a budget runs.
pub const BUDGET: &str = "budget: {command_timeout: 1m30s, max_iterations: 20}";

/// The types of a small machine's messages: `list` publishes a `List`, `item`
/// runs for an `Item` of it, and `needs` for a message with a `Text`'s field.
const TYPES: &str = "kind: tool-declaration
schema_version: 1
unit: types
types:
  - name: Item
    schema: {type: object, properties: {n: {type: string}, op: {type: string, enum: [x, y]}}}
  - name: Text
    schema: {type: object, required: [s], properties: {s: {type: string}, l: {type: array}}}
  - name: List
    schema:
      type: object
      required: [l]
      properties: {l: {type: array, items: {type: object, required: [op], properties: {n: {type: string}, op: {type: string, enum: [x, y]}}}}, m: {type: array, items: {type: string}}, o: {type: array, items: {type: object, properties: {n: {type: string}}}}, s: {type: string}, n: {type: integer}, ok: {type: boolean}}
";

/// The tools a small machine has, as each transition needs them.
const TOOLS: [(&str, &str, &str); 7] = [
    ("a", TEXT, ""),
    ("b", TEXT, ""),
    (
        "list",
        "{input: builtin.Message, emits: [{signal: ToolDone, message: builtin.Message<types.List>}, \
         {signal: ToolFailed, message: builtin.Message<builtin.Text>}, \
         {signal: CommandError, message: builtin.Message<builtin.Text>}]}",
        "outcomes: [{exit: 0, signal: ToolDone, parse: json}, {default: ToolFailed}],",
    ),
    ("item", ITEM, ELEMENT),
    ("other", ITEM, ELEMENT),
    (
        "scalar",
        ITEM,
        "argv: [{field: n, positional: true, source: $from(it).value}],",
    ),
    (
        "needs",
        "{input: builtin.Message<types.Text>, emits: [{signal: ToolDone, message: builtin.Message<builtin.Text>}, \
         {signal: ToolFailed, message: builtin.Message<builtin.Text>}, \
         {signal: CommandError, message: builtin.Message<builtin.Text>}]}",
        "argv: [{field: s, positional: true}],",
    ),
];

/// The signature of a tool for any message, whose own is a text.
const TEXT: &str = "{input: builtin.Message, emits: [\
                    {signal: ToolDone, message: builtin.Message<builtin.Text>}, \
                    {signal: ToolFailed, message: builtin.Message<builtin.Text>}, \
                    {signal: CommandError, message: builtin.Message<builtin.Text>}]}";

/// The signature of a tool that runs for an element.
const ITEM: &str = "{input: builtin.Message<types.Item>, emits: [\
                    {signal: ToolDone, message: builtin.Message<builtin.Text>}, \
                    {signal: ToolFailed, message: builtin.Message<builtin.Text>}, \
                    {signal: Skip, message: builtin.Message<builtin.Text>}, \
                    {signal: CommandError, message: builtin.Message<builtin.Text>}]}";

/// What such a tool reads, and how its program's status decides.
const ELEMENT: &str = "argv: [{field: n, positional: true, source: $from(it).n}], \
                       outcomes: [{exit: 0, signal: ToolDone}, {exit: 1, signal: ToolFailed}, \
                       {exit: 2, signal: Skip}, {default: CommandError}],";

/// Returns the agent of a small machine, which runs the tools its
/// `transitions` name. `fields` are the machine's own, its budget among them.
pub fn small(fields: &str, transitions: &str) -> Checked<Agent> {
    edited(fields, transitions, ("", ""))
}

/// Returns the agent of a small machine with the first of two texts replaced by
/// the second in every file.
pub fn edited(fields: &str, transitions: &str, (from, to): (&str, &str)) -> Checked<Agent> {
    let named = |name: &str| {
        transitions
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == name)
    };
    let tools = TOOLS.iter().filter(|(name, ..)| named(name));
    let mut selected = Vec::new();
    let mut declared = String::new();
    for (name, signature, fields) in tools {
        selected.push(*name);
        let _ = writeln!(
            declared,
            "  - {{name: {name}, type: exec, binary: {name}, {fields} signature: {signature}, \
             side_effects: [], reversibility: {{classification: reversible}}, undo: {{strategy: noop}}}}"
        );
    }
    let selected = selected.join(", ");
    let imports = if declared.contains("types.") {
        "imports: [types.yaml]\n"
    } else {
        ""
    };
    let files = [
        (
            "profile.yaml",
            "kind: agent-profile\nschema_version: 1\nname: small\nmachine: machine.yaml\n\
             tools: [selection.yaml]\ntool_declarations: [tools.yaml]\n"
                .to_owned(),
        ),
        (
            "machine.yaml",
            format!("{MACHINE}{fields}\ntransitions:\n{transitions}"),
        ),
        (
            "selection.yaml",
            format!("kind: tool-selection\nschema_version: 1\ntools: [{selected}]\n"),
        ),
        (
            "tools.yaml",
            format!(
                "kind: tool-declaration\nschema_version: 1\nunit: tools\n{imports}tools:\n{declared}"
            ),
        ),
        ("types.yaml", TYPES.to_owned()),
    ]
    .map(|(path, text)| match from {
        "" => (path, text),
        from => (path, text.replace(from, to)),
    });
    texts(&files.each_ref().map(|(path, text)| (*path, text.as_str())))
}

/// Returns why the engine refuses the agent, which the checker passed.
pub fn refused(agent: Checked<Agent>) -> EngineError {
    match Engine::new(agent, None) {
        Ok(_) => panic!("the engine runs the agent"),
        Err(error) => error,
    }
}
