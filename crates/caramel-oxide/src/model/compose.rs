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

//! Composition: a machine with its templates in it (R-MODEL-005).
//!
//! The composed machine is a [`Machine`] with no compose entry. A host that
//! declares its body keeps its own fields and gains each template's states,
//! signals, and transitions; a host that declares none adopts its one
//! template's fields too, in place of those it does not write (R-MODEL-001).
//!
//! The statement leaves three points open, and each is read as agent-kernel
//! reads it when it runs (loom-specification#47): a prefix is written
//! directly before the name, so `Tag` and `Tree` make `TagTree`; a key of
//! `exit` is the final state's own name in the template; and the host's
//! transitions name a composed state by its prefixed name. A final state that
//! `exit` maps is no state of the result, as air-apparent composes it
//! (srd023-the-run R12.2): each transition into it leads to the mapped state,
//! and nothing else is left of it. A final state that `exit` does not map
//! stays a final state of the result.
//!
//! Refused here, under R-MODEL-005: a state name two sources declare, and an
//! `exit` or an `enter.from` naming a state the result lacks. What an entry
//! binds, and how deep inclusion goes, are the check component's; a template
//! an entry binds wrongly, or one that cannot be read, leaves the result
//! partial, and then no name it might declare is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::finding::Statement;

use super::assemble::Assembler;
use super::bind::Values;
use super::document::{Body, Kind};
use super::located::Located;
use super::machine::{Compose, Form, Machine, State};
use super::parameter::is_open;
use super::transition::Transition;

/// The kinds a template's position accepts (R-INTRO-004).
pub(super) const TEMPLATE: &[Kind] = &[Kind::Machine];

/// The deepest an inclusion chain may go (R-MODEL-005).
pub(crate) const MAX_DEPTH: usize = 4;

impl Assembler<'_> {
    /// Composes `host`'s templates into it, `depth` inclusions below the
    /// machine being composed, and says whether every one went in; `open`
    /// says whether that machine has parameters nothing has bound.
    pub(super) fn compose(
        &mut self,
        mut host: Machine,
        open: bool,
        depth: usize,
    ) -> (Machine, bool) {
        let mut whole = true;
        let mut parts = Vec::new();
        for entry in std::mem::take(&mut host.compose) {
            let Some((template, complete)) = self.template(&entry.value, open, depth) else {
                whole = false;
                continue;
            };
            whole &= complete;
            parts.push((entry, template));
        }
        if host.form == Some(Form::Adoption)
            && let [(_, template)] = parts.as_slice()
        {
            adopt(&mut host, template);
        }
        host.form = Some(Form::Body);
        for (entry, template) in &parts {
            self.declare(&mut host, entry, template);
        }
        let names: Vec<&str> = host
            .states
            .iter()
            .map(|state| state.value.name.value.as_str())
            .collect();
        // What a missing template or an open name would declare is not known.
        let decided = whole && !names.iter().copied().any(is_open);
        let names: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        for (entry, template) in parts {
            let mut entry = entry;
            self.drop_lacking(&mut entry, &template, &names, decided);
            join(&mut host, &entry, template);
        }
        (host, whole)
    }

    /// Returns the template an entry includes, with its parameters bound, its
    /// own templates composed, and its states under the entry's prefix, or
    /// `None` when it is not there to include.
    fn template(&mut self, entry: &Compose, open: bool, depth: usize) -> Option<(Machine, bool)> {
        if depth == MAX_DEPTH {
            return None;
        }
        let document = self.reached(&entry.template, TEMPLATE)?;
        let values = Values::new(document.body.params(), &entry.args);
        if !values.unbound.is_empty() {
            return None;
        }
        let Body::Machine(machine) = self.bound(document, &values, open) else {
            return None;
        };
        let (mut machine, whole) = self.compose(Arc::unwrap_or_clone(machine), open, depth + 1);
        if let Some(prefix) = &entry.prefix {
            rename_states(&mut machine, &prefix.value);
        }
        Some((machine, whole))
    }

    /// Declares the template's states and signals in the host, refusing a
    /// state another source declared; a signal both declare is one signal. A
    /// final state that the entry's `exit` maps is left out (srd023-the-run
    /// R12.2).
    fn declare(&mut self, host: &mut Machine, entry: &Located<Compose>, template: &Machine) {
        let mapped = |name: &str| {
            let last = template
                .terminal_states
                .iter()
                .any(|last| last.value == name);
            let prefix = entry.value.prefix.as_ref();
            last && entry
                .value
                .exit
                .iter()
                .any(|exit| prefixed(prefix, &exit.from.value) == name)
        };
        for state in &template.states {
            let name = &state.value.name;
            if mapped(&name.value) {
                continue;
            }
            if declares(&host.states, &name.value) {
                let message = format!(
                    "the template {} brings the state `{}`, which the machine has already, and one \
                     source declares a state",
                    entry.value.template.value, name.value
                );
                self.findings
                    .push(entry.finding(Statement::Model005, message));
            } else {
                host.states.push(state.clone());
            }
        }
        for last in &template.terminal_states {
            let known = host.terminal_states.iter().any(|s| s.value == last.value);
            if !known && !mapped(&last.value) {
                host.terminal_states.push(last.clone());
            }
        }
        for signal in &template.signals {
            let name = &signal.value.name.value;
            if !host.signals.iter().any(|s| s.value.name.value == *name) {
                host.signals.push(signal.clone());
            }
        }
    }

    /// Refuses, when the result's states are `decided`, each `exit` and the
    /// `enter.from` that names a state the result lacks, and takes it from
    /// the entry, so nothing else is refused for it.
    fn drop_lacking(
        &mut self,
        entry: &mut Located<Compose>,
        template: &Machine,
        names: &BTreeSet<String>,
        decided: bool,
    ) {
        const STATEMENT: Statement = Statement::Model005;
        let prefix = entry.value.prefix.clone();
        let mut findings = Vec::new();
        let lacks = |name: &Located<String>| !names.contains(&name.value) && !is_open(&name.value);
        entry.value.exit.retain(|exit| {
            let state = prefixed(prefix.as_ref(), &exit.from.value);
            let ends = |last: &Located<String>| last.value == state;
            let finding = if !template.terminal_states.iter().any(ends) {
                let message = format!(
                    "`{}` is no final state of the template, and `exit` maps its final states",
                    exit.from.value
                );
                exit.from.finding(STATEMENT, message)
            } else if lacks(&exit.to) {
                let message = format!("`{}` names no state of the composed machine", exit.to.value);
                exit.to.finding(STATEMENT, message)
            } else {
                return true;
            };
            findings.push(finding);
            false
        });
        entry.value.enter = entry.value.enter.take().filter(|enter| {
            let from = &enter.value.from;
            let finding = if template.initial_state.is_none() {
                let message = "the template names no start state for `enter` to lead to";
                enter.finding(STATEMENT, message.to_owned())
            } else if lacks(from) {
                let message = format!("`{}` names no state of the composed machine", from.value);
                from.finding(STATEMENT, message)
            } else {
                return true;
            };
            findings.push(finding);
            false
        });
        if decided {
            self.findings.extend(findings);
        }
    }
}

/// Gives a host that declares no body the template's fields it does not write
/// itself.
fn adopt(host: &mut Machine, template: &Machine) {
    fn or<T: Clone>(own: &mut Option<T>, adopted: Option<&T>) {
        if own.is_none() {
            *own = adopted.cloned();
        }
    }
    or(&mut host.name, template.name.as_ref());
    or(&mut host.purpose, template.purpose.as_ref());
    or(&mut host.initial_state, template.initial_state.as_ref());
    or(&mut host.summary_signal, template.summary_signal.as_ref());
    or(&mut host.resume_signal, template.resume_signal.as_ref());
    or(&mut host.budget, template.budget.as_ref());
    or(&mut host.on_failure, template.on_failure.as_ref());
    for (key, value) in &template.other {
        if !host.other.iter().any(|(own, _)| own.value == key.value) {
            host.other.push((key.clone(), value.clone()));
        }
    }
}

/// Adds the template's transitions to the host, those into a final state
/// `exit` maps redirected to the mapped state, and the transition `enter`
/// makes, whose `from` state is final no longer.
fn join(host: &mut Machine, entry: &Located<Compose>, template: Machine) {
    let entry = &entry.value;
    let exits: BTreeMap<String, &Located<String>> = entry
        .exit
        .iter()
        .map(|exit| {
            let state = prefixed(entry.prefix.as_ref(), &exit.from.value);
            (state, &exit.to)
        })
        .collect();
    let redirect = |next: &mut Located<String>| {
        if let Some(to) = exits.get(&next.value) {
            *next = (*to).clone();
        }
    };
    for mut transition in template.transitions {
        redirect(&mut transition.value.next);
        if let Some(next) = join_next(&mut transition.value) {
            redirect(next);
        }
        host.transitions.push(transition);
    }
    let (Some(enter), Some(start)) = (&entry.enter, template.initial_state) else {
        return;
    };
    let from = &enter.value.from;
    host.terminal_states.retain(|last| last.value != from.value);
    for state in &mut host.states {
        if state.value.name.value == from.value {
            state.value.run_status = None;
        }
    }
    host.transitions.push(enter.with(Transition {
        state: from.clone(),
        signal: enter.value.on.clone(),
        next: start,
        action: enter.value.action.clone(),
        label: enter.value.label.clone(),
        summary: None,
        report_output: None,
        for_each: None,
        expect: None,
        other: Vec::new(),
    }));
}

/// Writes `prefix` before every state name a machine declares or uses.
fn rename_states(machine: &mut Machine, prefix: &str) {
    let rename = |name: &mut Located<String>| name.value.insert_str(0, prefix);
    for state in &mut machine.states {
        rename(&mut state.value.name);
    }
    machine.initial_state.iter_mut().for_each(rename);
    machine.terminal_states.iter_mut().for_each(rename);
    for transition in &mut machine.transitions {
        rename(&mut transition.value.state);
        rename(&mut transition.value.next);
        if let Some(next) = join_next(&mut transition.value) {
            rename(next);
        }
    }
}

/// Returns the state a transition's fan-out joins in.
fn join_next(transition: &mut Transition) -> Option<&mut Located<String>> {
    let each = transition.for_each.as_mut()?;
    each.value.join.as_mut()?.value.next.as_mut()
}

/// Returns the name a template's state takes under an entry's prefix.
fn prefixed(prefix: Option<&Located<String>>, name: &str) -> String {
    prefix.map_or_else(
        || name.to_owned(),
        |prefix| format!("{}{name}", prefix.value),
    )
}

fn declares(states: &[Located<State>], name: &str) -> bool {
    states.iter().any(|state| state.value.name.value == name)
}

#[cfg(test)]
mod tests {
    use super::super::set::{DocumentSet, gather};
    use super::super::tests_support::{assembled, refused};
    use super::super::transition::Action;
    use super::*;

    /// A host with the states `A` and `B`, its compose entry on line 10.
    const HOST: &str = "kind: machine\nschema_version: 1\nname: h\ninitial_state: A\n\
                        terminal_states: [B]\nstates: [A, {name: B, run_status: succeeded}]\n\
                        signals: [S]\ntransitions: []\ncompose:\n";

    /// A template whose `Work` runs a tool that `p` names.
    const TEMPLATE: &str = "kind: machine\nschema_version: 1\nname: t\nparams: [{name: p}]\n\
                            initial_state: Work\nterminal_states: [Good, Bad]\n\
                            states: [Work, {name: Good, run_status: succeeded}, {name: Bad, run_status: failed}]\n\
                            signals: [S, F]\ntransitions:\n  \
                            - {state: Work, signal: S, next: Good, action: $param(p)}\n  \
                            - {state: Work, signal: F, next: Bad}\n";

    /// Returns the set of a host whose one entry is `entry`.
    fn composed(entry: &str) -> DocumentSet {
        let host = format!("{HOST}  - {entry}\n");
        gather("h.yaml", &[("h.yaml", &host), ("t.yaml", TEMPLATE)])
    }

    fn machine<'s>(set: &'s DocumentSet, path: &str) -> &'s Machine {
        match assembled(set, path) {
            Body::Machine(machine) => machine,
            other => panic!("expected a machine, found {other:?}"),
        }
    }

    fn states(machine: &Machine) -> Vec<&str> {
        machine
            .states
            .iter()
            .map(|state| state.value.name.value.as_str())
            .collect()
    }

    /// Returns each transition as `file: state -signal-> next`.
    fn transitions(machine: &Machine) -> Vec<String> {
        machine
            .transitions
            .iter()
            .map(|transition| {
                let step = &transition.value;
                format!(
                    "{}: {} -{}-> {}",
                    transition.file, step.state.value, step.signal.value, step.next.value
                )
            })
            .collect()
    }

    #[test]
    fn a_template_joins_its_host_under_its_prefix() {
        let set = composed(
            "{template: t.yaml, as: T, args: {p: run}, enter: {from: A, on: S}, \
             exit: {Good: B, Bad: A}}",
        );
        assert_eq!(refused(&set), [""; 0]);
        let machine = machine(&set, "h.yaml");
        assert!(machine.compose.is_empty());
        assert_eq!(
            states(machine),
            ["A", "B", "TWork"],
            "a final state that `exit` maps is no state of the result (srd023-the-run R12.2)"
        );
        let terminal: Vec<&str> = machine
            .terminal_states
            .iter()
            .map(|s| s.value.as_str())
            .collect();
        assert_eq!(terminal, ["B"]);
        assert_eq!(
            transitions(machine),
            [
                "t.yaml: TWork -S-> B",
                "t.yaml: TWork -F-> A",
                "h.yaml: A -S-> TWork"
            ],
            "each keeps the file it was written in"
        );
        let signals: Vec<&str> = machine
            .signals
            .iter()
            .map(|signal| signal.value.name.value.as_str())
            .collect();
        assert_eq!(signals, ["S", "F"], "a signal both declare is one signal");
        let action = machine.transitions[0].value.action.as_ref();
        let tool = action.map(|action| &action.value);
        assert_eq!(tool, Some(&Action::Tool("run".into())));
        let source = match set.document("h.yaml").map(|document| &document.body) {
            Some(Body::Machine(source)) => source.compose.len(),
            _ => 0,
        };
        assert_eq!(source, 1, "the document stays as it was written");
    }

    #[test]
    fn a_final_state_the_template_is_entered_from_is_final_no_longer() {
        let set = composed("{template: t.yaml, as: T, args: {p: run}, enter: {from: B, on: S}}");
        assert_eq!(refused(&set), [""; 0]);
        let machine = machine(&set, "h.yaml");
        let last: Vec<&str> = machine
            .terminal_states
            .iter()
            .map(|state| state.value.as_str())
            .collect();
        assert_eq!(last, ["TGood", "TBad"]);
        assert!(machine.states[1].value.run_status.is_none());
    }

    #[test]
    fn what_composition_cannot_join_is_refused() {
        let cases = [
            (
                "a state two sources declare",
                "{template: t.yaml, as: \"\", args: {p: run}}",
                "states: [A, Good, {name: B, run_status: succeeded}]",
                "R-MODEL-005 h.yaml 10:5 /compose/0",
            ),
            (
                "an exit from a state that is not final",
                "{template: t.yaml, as: T, args: {p: run}, exit: {Work: B}}",
                "",
                "R-MODEL-005 h.yaml 10:54 /compose/0/exit/Work",
            ),
            (
                "an exit from a prefixed name",
                "{template: t.yaml, as: T, args: {p: run}, exit: {TGood: B}}",
                "",
                "R-MODEL-005 h.yaml 10:54 /compose/0/exit/TGood",
            ),
            (
                "an exit to no state",
                "{template: t.yaml, as: T, args: {p: run}, exit: {Good: Z}}",
                "",
                "R-MODEL-005 h.yaml 10:60 /compose/0/exit/Good",
            ),
            (
                "an enter from no state",
                "{template: t.yaml, as: T, args: {p: run}, enter: {from: Z, on: S}}",
                "",
                "R-MODEL-005 h.yaml 10:61 /compose/0/enter/from",
            ),
        ];
        for (name, entry, own, want) in cases {
            let own_states = "states: [A, {name: B, run_status: succeeded}]";
            let head = if own.is_empty() {
                HOST.to_owned()
            } else {
                HOST.replace(own_states, own)
            };
            let host = format!("{head}  - {entry}\n");
            let set = gather("h.yaml", &[("h.yaml", &host), ("t.yaml", TEMPLATE)]);
            assert_eq!(refused(&set), [want], "case: {name}");
        }
    }

    #[test]
    fn an_adoption_takes_the_templates_fields() {
        let host = "kind: machine\nschema_version: 1\nname: h\n\
                    compose: [{template: t.yaml, args: {p: run}}]\n";
        let set = gather("h.yaml", &[("h.yaml", host), ("t.yaml", TEMPLATE)]);
        assert_eq!(refused(&set), [""; 0]);
        let machine = machine(&set, "h.yaml");
        let text = |name: &Option<Located<String>>| name.as_ref().map(|name| name.value.clone());
        assert_eq!(
            text(&machine.name).as_deref(),
            Some("h"),
            "its own name stands"
        );
        assert_eq!(text(&machine.initial_state).as_deref(), Some("Work"));
        assert_eq!(machine.form, Some(Form::Body));
        assert_eq!(states(machine), ["Work", "Good", "Bad"]);
    }

    #[test]
    fn a_templates_own_template_is_composed_under_both_prefixes() {
        let middle = "kind: machine\nschema_version: 1\nname: u\nparams: [{name: q}]\n\
                      initial_state: M\nterminal_states: [N]\n\
                      states: [M, {name: N, run_status: succeeded}]\nsignals: [S]\ntransitions: []\ncompose:\n  \
                      - {template: t.yaml, as: T, args: {p: $param(q)}, enter: {from: M, on: S}}\n";
        let host = format!("{HOST}  - {{template: u.yaml, as: U, args: {{q: run}}}}\n");
        let files = [
            ("h.yaml", host.as_str()),
            ("u.yaml", middle),
            ("t.yaml", TEMPLATE),
        ];
        let set = gather("h.yaml", &files);
        assert_eq!(refused(&set), [""; 0]);
        let whole = machine(&set, "h.yaml");
        assert_eq!(
            states(whole),
            ["A", "B", "UM", "UN", "UTWork", "UTGood", "UTBad"]
        );
        let action = |machine: &Machine| match &machine.transitions[0].value.action {
            Some(action) => format!("{:?}", action.value),
            None => String::new(),
        };
        assert!(action(whole).contains("run"), "{}", action(whole));
        let alone = machine(&set, "u.yaml");
        assert!(
            action(alone).contains("$param(q)"),
            "on its own its parameter is open: {}",
            action(alone)
        );
    }

    #[test]
    fn a_missing_template_leaves_its_host_partial_and_judges_no_name_it_might_declare() {
        let host = format!(
            "{HOST}  - {{template: gone.yaml, as: G}}\n  \
             - {{template: t.yaml, as: T, args: {{p: run}}, exit: {{Good: GDone}}}}\n"
        );
        let set = gather("h.yaml", &[("h.yaml", &host), ("t.yaml", TEMPLATE)]);
        assert_eq!(refused(&set), [""; 0]);
        let Some(document) = set.document("h.yaml") else {
            panic!("the set holds its entry");
        };
        assert!(!set.is_whole(document));
    }
}
