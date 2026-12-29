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

//! The machine kind: its states, signals, budget, failure policy, and compose
//! entries (R-MODEL-001, R-MODEL-004, R-MACH-001, R-MACH-004, R-MACH-012 to
//! R-MACH-014, R-MACH-025); its transitions are in [`super::transition`].
//!
//! Only shape is refused here. Whether a name a field holds is declared,
//! unique, reachable, or routed is the check component's question: R-MACH-012
//! (declared and unique states, `run_status` exactly on terminal states),
//! R-MACH-013 (a positive `max_iterations` to run, exhaustion cycles),
//! R-MACH-014 (`summary_signal` and `resume_signal` declared, `resume_signal`
//! present beside `AwaitApproval`), R-MACH-025 (the routes `require_routes`
//! demands), and how an entry binds its template's parameters (R-MODEL-005).
//! Composition itself is [`super::compose`]'s.

use crate::finding::Statement;
use crate::syntax::{Content, Node};

use super::located::{Located, Value};
use super::parameter::{Argument, Param, arguments, params, references};
use super::read::{Fields, Reader, prose_at};
use super::transition::{Action, Transition, action_at, label_at, transition};

/// The keynames a machine is read for; every other is kept as written.
const KEYS: [&str; 17] = [
    "kind",
    "schema_version",
    "unit",
    "name",
    "purpose",
    "params",
    "initial_state",
    "terminal_states",
    "states",
    "signals",
    "transitions",
    "summary_signal",
    "resume_signal",
    "budget",
    "on_failure",
    "compose",
    "imports",
];

/// The limits a budget may carry, and nothing else (R-MACH-013).
const BUDGET_LIMITS: [&str; 5] = [
    "max_iterations",
    "command_timeout",
    "max_tokens",
    "max_duration",
    "max_consecutive_parse_errors",
];

/// The booleans a failure policy holds, and nothing else (R-MACH-025).
const FAILURE_POLICY: [&str; 2] = ["require_routes", "rollback"];

/// A machine document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    /// Which of R-MODEL-001's two forms the machine takes, or `None` when it
    /// takes neither and is refused.
    pub form: Option<Form>,
    /// The unit a template names itself with.
    pub unit: Option<Located<String>>,
    /// The machine's name, which a machine declaring its body must carry.
    pub name: Option<Located<String>>,
    /// Where a machine that declares its body and carries no `name` is
    /// written: its root mapping. The model does not refuse it, since a
    /// template that a compose entry includes needs no name (srd023-the-run
    /// R12.1); the check judges it on each machine judged alone (R-MACH-001).
    pub unnamed: Option<Located<()>>,
    /// Prose about the machine.
    pub purpose: Option<Located<String>>,
    /// The parameters a template declares.
    pub params: Vec<Located<Param>>,
    /// The state a run starts in.
    pub initial_state: Option<Located<String>>,
    /// The final states a run ends in.
    pub terminal_states: Vec<Located<String>>,
    /// The states the machine declares.
    pub states: Vec<Located<State>>,
    /// The signals the machine declares.
    pub signals: Vec<Located<Signal>>,
    /// The transitions, in the order written.
    pub transitions: Vec<Located<Transition>>,
    /// The signal whose step's output becomes the run's summary.
    pub summary_signal: Option<Located<String>>,
    /// The signal a run suspended on `AwaitApproval` resumes on.
    pub resume_signal: Option<Located<String>>,
    /// The run's limits.
    pub budget: Option<Located<Budget>>,
    /// The failure policy.
    pub on_failure: Option<Located<FailurePolicy>>,
    /// The templates the machine composes, in order.
    pub compose: Vec<Located<Compose>>,
    /// Every `$param(name)` written inside a scalar, by the parameter's name.
    pub references: Vec<Located<String>>,
    /// Every other keyname the machine carries, such as `external_labels`,
    /// as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// R-MODEL-001's two forms of a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// The machine declares `states` and `transitions` of its own.
    Body,
    /// The machine declares neither and adopts its one compose entry whole.
    Adoption,
}

/// A state, written as its name alone or as a mapping (R-MACH-012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The state's name.
    pub name: Located<String>,
    /// Prose about the state.
    pub meaning: Option<Located<String>>,
    /// How a run that ends in the state ended.
    pub run_status: Option<Located<String>>,
}

/// A signal, written as its name alone or as a mapping (R-MACH-012).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    /// The signal's name.
    pub name: Located<String>,
    /// Prose about what raises it.
    pub trigger: Option<Located<String>>,
}

/// A machine's limits (R-MACH-013).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    /// How many steps a run may take.
    pub max_iterations: Option<Located<u64>>,
    /// How long one dispatch may take, as written.
    pub command_timeout: Option<Located<String>>,
    /// How many model tokens a run may spend.
    pub max_tokens: Option<Located<u64>>,
    /// How long a run may take, as written.
    pub max_duration: Option<Located<String>>,
    /// How many parse failures in a row a run tolerates.
    pub max_consecutive_parse_errors: Option<Located<u64>>,
}

/// A machine's failure policy, each flag false when absent (R-MACH-025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailurePolicy {
    /// Whether every reachable state must route the loop's failure signals.
    pub require_routes: Option<Located<bool>>,
    /// Whether a failed run's effects are reversed.
    pub rollback: Option<Located<bool>>,
}

/// One compose entry (R-MODEL-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compose {
    /// The path of the machine document the entry includes.
    pub template: Located<String>,
    /// The prefix the included states take, written under `as`.
    pub prefix: Option<Located<String>>,
    /// The values the entry binds the template's parameters to.
    pub args: Vec<Argument>,
    /// The transition that leads into the template.
    pub enter: Option<Located<Enter>>,
    /// The template's final states mapped to states of the result.
    pub exit: Vec<Exit>,
}

/// A compose entry's `enter`: the transition it adds into the template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enter {
    /// The state of the result the transition leaves.
    pub from: Located<String>,
    /// The signal it leaves on.
    pub on: Located<String>,
    /// What the transition runs.
    pub action: Option<Located<Action>>,
    /// The label its step publishes.
    pub label: Option<Located<String>>,
}

/// One entry of a compose entry's `exit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    /// A final state of the template.
    pub from: Located<String>,
    /// The state of the result it is redirected to.
    pub to: Located<String>,
}

/// Reads a machine document's body from its root mapping.
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> Machine {
    let references = references(reader, fields.node, &fields.path);
    for key in ["imports", "expand"] {
        let why = "a machine reuses other machines only by composing them";
        reader.forbid(fields, key, Statement::Mach004, why);
    }
    let form = form(reader, fields);
    Machine {
        form,
        unit: prose_at(fields, "unit"),
        name: reader.text_at(fields, "name", Statement::Mach001),
        unnamed: unnamed(reader, fields),
        purpose: prose_at(fields, "purpose"),
        params: params(reader, fields),
        initial_state: reader.text_at(fields, "initial_state", Statement::Mach012),
        terminal_states: reader.texts_at(fields, "terminal_states", Statement::Mach012),
        states: states(reader, fields),
        signals: signals(reader, fields),
        transitions: reader.each_at(fields, "transitions", Statement::Mach001, transition),
        summary_signal: reader.text_at(fields, "summary_signal", Statement::Mach014),
        resume_signal: reader.text_at(fields, "resume_signal", Statement::Mach014),
        budget: budget(reader, fields),
        on_failure: failure_policy(reader, fields),
        compose: reader.each_at(fields, "compose", Statement::Model004, compose_entry),
        references,
        other: fields.others(&KEYS),
    }
}

/// Decides R-MODEL-001's form: both `states` and `transitions`, or neither
/// and exactly one compose entry without `enter`.
fn form(reader: &mut Reader, fields: &Fields<'_>) -> Option<Form> {
    let (states, transitions) = (fields.has("states"), fields.has("transitions"));
    if states && transitions {
        return Some(Form::Body);
    }
    let message = if states || transitions {
        let declared = if states { "states" } else { "transitions" };
        format!(
            "the machine declares `{declared}` without its partner; it declares both or neither"
        )
    } else {
        let entries = fields.get("compose").map(|field| field.value.content());
        match entries {
            Some(Content::Sequence(items)) if items.len() == 1 && !has_enter(&items[0]) => {
                return Some(Form::Adoption);
            }
            Some(Content::Sequence(items)) if items.len() == 1 => {
                "the machine adopts its one compose entry whole, and that entry carries `enter`"
                    .to_owned()
            }
            Some(Content::Sequence(items)) => format!(
                "the machine declares no body and carries {} compose entries; it adopts exactly one",
                items.len()
            ),
            _ => "the machine declares neither a body nor a compose entry to adopt".to_owned(),
        }
    };
    reader.refuse(Statement::Model001, fields.span(), &fields.path, message);
    None
}

fn has_enter(entry: &Node) -> bool {
    match entry.content() {
        Content::Mapping(entries) => entries
            .iter()
            .any(|entry| super::read::key_text(entry.key()) == Some("enter")),
        _ => false,
    }
}

/// Returns the root mapping of a machine that declares its own body and
/// carries no `name`, which R-MACH-001 asks of it unless a compose entry
/// includes it (srd023-the-run R12.1).
fn unnamed(reader: &Reader, fields: &Fields<'_>) -> Option<Located<()>> {
    let declares_body = fields.has("states") || fields.has("transitions");
    (declares_body && !fields.has("name")).then(|| reader.located(fields.node, &fields.path, ()))
}

fn states(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<State>> {
    declared(
        reader,
        fields,
        "states",
        Statement::Mach001,
        |reader, name, entry| State {
            name,
            meaning: entry.and_then(|entry| prose_at(entry, "meaning")),
            run_status: entry
                .and_then(|entry| reader.text_at(entry, "run_status", Statement::Mach012)),
        },
    )
}

fn signals(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<Signal>> {
    declared(
        reader,
        fields,
        "signals",
        Statement::Mach012,
        |_, name, entry| Signal {
            name,
            trigger: entry.and_then(|entry| prose_at(entry, "trigger")),
        },
    )
}

/// Reads a sequence of states or signals, each its name alone or a mapping
/// with `name` (R-MACH-012); `list` names the statement fixing the sequence.
fn declared<T>(
    reader: &mut Reader,
    fields: &Fields<'_>,
    key: &str,
    list: Statement,
    mut build: impl FnMut(&mut Reader, Located<String>, Option<&Fields<'_>>) -> T,
) -> Vec<Located<T>> {
    const STATEMENT: Statement = Statement::Mach012;
    let what = format!("an entry of `{key}`");
    reader.each_at(fields, key, list, |reader, item, path| {
        let entry = match item.content() {
            Content::Mapping(_) => reader.fields(item, path, STATEMENT, "an entry"),
            _ => None,
        };
        let name = match &entry {
            Some(entry) => reader.required_text(entry, "name", STATEMENT, "an entry"),
            None => reader.text(item, path, STATEMENT, &what),
        };
        let value = build(reader, name?, entry.as_ref());
        Some(reader.located(item, path, value))
    })
}

fn budget(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<Budget>> {
    const STATEMENT: Statement = Statement::Mach013;
    let field = fields.get("budget")?;
    let limits = reader.fields(field.value, &field.path, STATEMENT, "`budget`")?;
    reader.only(&limits, &BUDGET_LIMITS, STATEMENT, "`budget`");
    let budget = Budget {
        max_iterations: reader.integer_at(&limits, "max_iterations", STATEMENT),
        command_timeout: reader.text_at(&limits, "command_timeout", STATEMENT),
        max_tokens: reader.integer_at(&limits, "max_tokens", STATEMENT),
        max_duration: reader.text_at(&limits, "max_duration", STATEMENT),
        max_consecutive_parse_errors: reader.integer_at(
            &limits,
            "max_consecutive_parse_errors",
            STATEMENT,
        ),
    };
    Some(field.located(budget))
}

fn failure_policy(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<FailurePolicy>> {
    const STATEMENT: Statement = Statement::Mach025;
    let field = fields.get("on_failure")?;
    let policy = reader.fields(field.value, &field.path, STATEMENT, "`on_failure`")?;
    reader.only(&policy, &FAILURE_POLICY, STATEMENT, "`on_failure`");
    let policy = FailurePolicy {
        require_routes: reader.boolean_at(&policy, "require_routes", STATEMENT),
        rollback: reader.boolean_at(&policy, "rollback", STATEMENT),
    };
    Some(field.located(policy))
}

fn compose_entry(
    reader: &mut Reader,
    node: &Node,
    path: &crate::finding::NodePath,
) -> Option<Located<Compose>> {
    const STATEMENT: Statement = Statement::Model004;
    let entry = reader.fields(node, path, STATEMENT, "a compose entry")?;
    let template = reader.required_text(&entry, "template", STATEMENT, "a compose entry");
    let prefix = reader.text_at(&entry, "as", STATEMENT);
    let args = arguments(reader, &entry, "args", STATEMENT);
    let enter = enter(reader, &entry);
    let exit = exits(reader, &entry);
    let compose = Compose {
        template: template?,
        prefix,
        args,
        enter,
        exit,
    };
    Some(reader.located(node, path, compose))
}

fn enter(reader: &mut Reader, entry: &Fields<'_>) -> Option<Located<Enter>> {
    const STATEMENT: Statement = Statement::Model004;
    let field = entry.get("enter")?;
    let enter = reader.fields(field.value, &field.path, STATEMENT, "`enter`")?;
    let from = reader.required_text(&enter, "from", STATEMENT, "`enter`");
    let on = reader.required_text(&enter, "on", STATEMENT, "`enter`");
    let action = action_at(reader, &enter);
    let label = label_at(reader, &enter);
    let enter = Enter {
        from: from?,
        on: on?,
        action,
        label,
    };
    Some(field.located(enter))
}

fn exits(reader: &mut Reader, entry: &Fields<'_>) -> Vec<Exit> {
    const STATEMENT: Statement = Statement::Model004;
    let Some(field) = entry.get("exit") else {
        return Vec::new();
    };
    let Some(exit) = reader.fields(field.value, &field.path, STATEMENT, "`exit`") else {
        return Vec::new();
    };
    let mut exits = Vec::new();
    for (key, field) in exit.each() {
        let Some(key) = key else { continue };
        let what = format!("the state `{key}` maps to");
        if let Some(to) = reader.text(field.value, &field.path, STATEMENT, &what) {
            let from = field.keyed(key.to_owned());
            exits.push(Exit { from, to });
        }
    }
    exits
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{MACHINE_HEAD, findings, machine};
    use super::*;

    #[test]
    fn a_machine_maps_each_field_with_its_span_and_path() {
        let text = format!(
            "{MACHINE_HEAD}transitions: [{{state: A, signal: S, next: B, action: $tool}}]\n"
        );
        let machine = machine(&text);
        assert_eq!(machine.form, Some(Form::Body));
        assert_eq!(machine.states.len(), 2);
        let done = &machine.states[1].value;
        assert_eq!(
            done.run_status.as_ref().map(|status| status.value.as_str()),
            Some("succeeded")
        );
        let transition = &machine.transitions[0].value;
        assert_eq!(
            transition.action.as_ref().map(|action| &action.value),
            Some(&Action::Chosen)
        );
        let next = &transition.next;
        assert_eq!(next.value, "B");
        assert_eq!(next.node.to_string(), "/transitions/0/next");
        let (start, end) = (next.span.start(), next.span.end());
        assert_eq!((start.line(), start.column(), end.column()), (8, 43, 44));
    }

    #[test]
    fn machine_shapes_are_refused_where_they_are_written() {
        let bound = "for_each: {items: $from(l).xs, as: x, mode: parallel, max_concurrency: 0, \
                     continue_on: [S], join: {next: B, signals: {all_success: S, failed: S, empty: S}}}";
        let crossed = "expect: {where: {xs: {min_items: 3, max_items: 1}}, otherwise: {signal: S}}";
        let cases: [(&str, String, &[&str]); 6] = [
            (
                "a transition lacks next",
                format!("{MACHINE_HEAD}transitions: [{{state: A, signal: S}}]\n"),
                &["R-MACH-011 8:15-8:36 /transitions/0"],
            ),
            (
                "a state written as a sequence",
                "kind: machine\nschema_version: 1\nname: m\nstates: [[A]]\ntransitions: []\n"
                    .to_owned(),
                &["R-MACH-012 4:10-4:13 /states/0"],
            ),
            (
                "an enter label with a dot",
                format!(
                    "{MACHINE_HEAD}transitions: [{{state: A, signal: S, next: B}}]\ncompose:\n  \
                     - {{template: t.yaml, enter: {{from: B, on: S, label: a.b}}}}\n"
                ),
                &["R-MACH-011 10:55-10:58 /compose/0/enter/label"],
            ),
            (
                "a parallel bound of zero",
                format!(
                    "{MACHINE_HEAD}transitions:\n  - {{state: A, signal: S, next: B, action: run, {bound}}}\n"
                ),
                &["R-MACH-016 9:120-9:121 /transitions/0/for_each/max_concurrency"],
            ),
            (
                "a lower item bound above the upper",
                format!(
                    "{MACHINE_HEAD}transitions:\n  - {{state: A, signal: S, next: B, action: run, {crossed}}}\n"
                ),
                &["R-MACH-021 9:70-9:98 /transitions/0/expect/where/xs"],
            ),
            (
                "a machine that imports",
                format!(
                    "{MACHINE_HEAD}imports: [x.yaml]\ntransitions: [{{state: A, signal: S, next: B}}]\n"
                ),
                &["R-MACH-004 8:1-8:8 /imports"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }
}
