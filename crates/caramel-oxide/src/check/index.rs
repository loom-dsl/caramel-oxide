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

//! The one index of a set that every check reads (decision 5,
//! srd018-the-verdict R7.1): each machine's states with the transitions that
//! leave them and the signals they route, built in one pass over its
//! transitions before any check runs, so that no check searches the
//! transitions again for each state or transition it looks at, and the
//! closures of the set's profiles and its types, each built once.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Body, Document, DocumentSet, Machine, Target, is_open};

use super::closure::{Closure, Types, closures};
use super::facts::Facts;

/// One index of a document set, built before any check runs, which each
/// check takes and reads instead of searching the set again.
///
/// It holds each machine as the checks judge it: every machine document as it
/// is used, composed, and, where it differs, as a profile runs it, with its
/// parameters at their defaults. A template that a compose entry includes,
/// and no profile runs, is judged only within its hosts (srd023-the-run
/// R12.1). Each comes with its states, the transitions
/// that leave each one, and the signals they route. Beside them it holds the
/// closure of each agent-profile and the types the set's units declare.
pub struct Index<'s> {
    set: &'s DocumentSet,
    /// Each machine, in the set's order: as it is used, then as it runs.
    machines: Vec<Facts<'s>>,
    /// Where each machine's document is in `machines`, by its file.
    by_file: BTreeMap<&'s str, Vec<usize>>,
    /// The closure of each agent-profile, in the set's order.
    closures: Vec<Closure<'s>>,
    /// The types every declaration unit of the set declares.
    types: Types<'s>,
}

impl<'s> Index<'s> {
    /// Builds the index of `set`.
    #[must_use]
    pub fn new(set: &'s DocumentSet) -> Self {
        let mut machines = Vec::new();
        let mut by_file: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let included = included(set);
        for document in set.documents() {
            if included.contains(document.file.as_str()) {
                continue;
            }
            let used = set.assembled(document);
            let run = Some(set.run(document)).filter(|run| !std::ptr::eq(*run, used));
            for document in [used].into_iter().chain(run) {
                let Body::Machine(machine) = &document.body else {
                    continue;
                };
                by_file
                    .entry(document.file.as_str())
                    .or_default()
                    .push(machines.len());
                machines.push(Facts::new(set, document, machine));
            }
        }
        Self {
            set,
            machines,
            by_file,
            closures: closures(set),
            types: Types::new(set),
        }
    }

    /// Returns the set the index is of.
    #[must_use]
    pub fn set(&self) -> &'s DocumentSet {
        self.set
    }

    /// Returns each machine as the checks judge it, in the set's order.
    pub(super) fn machines(&self) -> &[Facts<'s>] {
        &self.machines
    }

    /// Returns the closure of every agent-profile in the set, in its order.
    pub(super) fn closures(&self) -> &[Closure<'s>] {
        &self.closures
    }

    /// Returns the types every declaration unit of the set declares.
    pub(super) fn types(&self) -> &Types<'s> {
        &self.types
    }

    /// Returns the machine that `document` holds, one of the set's machine
    /// documents as it is used or as it runs, or `None` for any other.
    pub(super) fn facts(&self, document: &Document) -> Option<&Facts<'s>> {
        let indexed = self.by_file.get(document.file.as_str())?;
        let mut facts = indexed.iter().map(|at| &self.machines[*at]);
        facts.find(|facts| std::ptr::eq(facts.document, document))
    }
}

/// Returns the machine documents that a compose entry of `set` includes and
/// no profile runs. Each is judged only within the machines that compose it,
/// whose findings reach its own text, and alone only for its shape, which the
/// model refuses (srd023-the-run R12.1).
fn included(set: &DocumentSet) -> BTreeSet<&str> {
    let mut included = BTreeSet::new();
    let mut run = BTreeSet::new();
    for reference in set.references() {
        let Target::Path(path) = &reference.target else {
            continue;
        };
        match set.document(&reference.from).map(|document| &document.body) {
            Some(Body::Machine(_)) => included.insert(path.as_str()),
            Some(Body::Profile(_)) => run.insert(path.as_str()),
            _ => false,
        };
    }
    included.retain(|path| !run.contains(path));
    included
}

/// One machine's states with the transitions that leave them and the signals
/// they route, built in one pass over its transitions.
///
/// A state or a signal is taken by the name its transition writes. Where a
/// name references a parameter, [`Routes::may_route`] also says which routes
/// the place a template is used may make.
#[derive(Debug, Default)]
pub(crate) struct Routes<'m> {
    /// Each state some transition leaves, with what leaves it.
    leaving: BTreeMap<&'m str, Leaving<'m>>,
    /// Each signal some transition leaves on.
    signals: BTreeSet<&'m str>,
    /// The signals of the transitions whose state references a parameter.
    open_state_signals: BTreeSet<&'m str>,
    /// The states of the transitions whose signal references a parameter.
    open_signal_states: BTreeSet<&'m str>,
    /// Whether some transition's state and signal both reference one.
    open_both: bool,
}

/// The transitions that leave one state.
#[derive(Debug, Default)]
struct Leaving<'m> {
    /// The transitions, by their index in the machine, in order.
    transitions: Vec<usize>,
    /// The signals they leave on.
    signals: BTreeSet<&'m str>,
}

impl<'m> Routes<'m> {
    /// Indexes the transitions of `machine`.
    pub(crate) fn new(machine: &'m Machine) -> Self {
        let mut routes = Self::default();
        for (index, transition) in machine.transitions.iter().enumerate() {
            let step = &transition.value;
            let (state, signal) = (step.state.value.as_str(), step.signal.value.as_str());
            let leaving = routes.leaving.entry(state).or_default();
            leaving.transitions.push(index);
            leaving.signals.insert(signal);
            routes.signals.insert(signal);
            let (open_state, open_signal) = (is_open(state), is_open(signal));
            if open_state {
                routes.open_state_signals.insert(signal);
            }
            if open_signal {
                routes.open_signal_states.insert(state);
            }
            routes.open_both |= open_state && open_signal;
        }
        routes
    }

    /// Reports whether some transition leaves `state` on `signal`, by the
    /// names it writes.
    pub(crate) fn routes(&self, state: &str, signal: &str) -> bool {
        let leaving = self.leaving.get(state);
        leaving.is_some_and(|leaving| leaving.signals.contains(signal))
    }

    /// Reports whether some transition leaves `state` on `signal`, or may
    /// where a name, of the transition's or the one asked of, references a
    /// parameter.
    pub(super) fn may_route(&self, state: &str, signal: &str) -> bool {
        match (is_open(state), is_open(signal)) {
            (true, true) => !self.leaving.is_empty(),
            (true, false) => self.signals.contains(signal) || !self.open_signal_states.is_empty(),
            (false, true) => {
                self.leaving.contains_key(state) || !self.open_state_signals.is_empty()
            }
            (false, false) => {
                self.routes(state, signal)
                    || self.open_signal_states.contains(state)
                    || self.open_state_signals.contains(signal)
                    || self.open_both
            }
        }
    }

    /// Returns each state some transition leaves, with the transitions that
    /// leave it, by their index in the machine, in order.
    pub(crate) fn states(&self) -> impl Iterator<Item = (&'m str, &[usize])> {
        let leaving = self.leaving.iter();
        leaving.map(|(state, leaving)| (*state, leaving.transitions.as_slice()))
    }

    /// Returns the transitions that leave `state`, by their index in the
    /// machine, in order.
    pub(super) fn leaving(&self, state: &str) -> &[usize] {
        let leaving = self.leaving.get(state);
        leaving.map_or(&[], |leaving| leaving.transitions.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::gather;

    /// Answers `may_route` for each pair as the search over every transition
    /// that it replaces does.
    fn searched(machine: &Machine, state: &str, signal: &str) -> bool {
        let may_be = |name: &str, wanted: &str| name == wanted || is_open(name) || is_open(wanted);
        machine.transitions.iter().any(|transition| {
            let step = &transition.value;
            may_be(&step.state.value, state) && may_be(&step.signal.value, signal)
        })
    }

    #[test]
    fn the_routes_answer_as_a_search_of_every_transition_does() {
        let transitions = [
            "[]",
            "[{state: A, signal: S, next: B}]",
            "[{state: A, signal: S, next: B}, {state: B, signal: T, next: A}]",
            "[{state: $param(s), signal: S, next: B}]",
            "[{state: A, signal: $param(t), next: B}]",
            "[{state: $param(s), signal: $param(t), next: B}]",
            "[{state: A, signal: S, next: B}, {state: x$param(s), signal: T, next: B}]",
        ];
        let names = [
            "A",
            "B",
            "C",
            "S",
            "T",
            "U",
            "$param(s)",
            "$param(t)",
            "y$param(z)",
        ];
        for transitions in transitions {
            let text = format!(
                "kind: machine\nschema_version: 1\nname: m\nparams: [{{name: s}}, {{name: t}}]\n\
                 initial_state: A\nterminal_states: [B]\n\
                 states: [A, {{name: B, run_status: succeeded}}]\nsignals: [S, T]\n\
                 transitions: {transitions}\n"
            );
            let set = gather("m.yaml", &[("m.yaml", &text)]);
            let Some(Body::Machine(machine)) = set.documents().next().map(|at| &at.body) else {
                panic!("the set holds the machine");
            };
            let routes = Routes::new(machine);
            for state in names {
                for signal in names {
                    assert_eq!(
                        routes.may_route(state, signal),
                        searched(machine, state, signal),
                        "{transitions}: {state} on {signal}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_state_lists_the_transitions_that_leave_it_in_order() {
        let text = "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\n\
                    terminal_states: [C]\nstates: [A, B, {name: C, run_status: succeeded}]\n\
                    signals: [S, T]\ntransitions:\n  - {state: A, signal: S, next: B}\n  \
                    - {state: B, signal: S, next: C}\n  - {state: A, signal: T, next: C}\n";
        let set = gather("m.yaml", &[("m.yaml", text)]);
        let index = Index::new(&set);
        let [facts] = index.machines() else {
            panic!("one machine");
        };
        assert_eq!(facts.leaving("A"), [0, 2]);
        assert_eq!(facts.leaving("B"), [1]);
        assert!(facts.leaving("C").is_empty());
        assert!(facts.routes("A", "T") && !facts.routes("B", "T"));
        let Some(document) = set.documents().next() else {
            panic!("the set holds the machine");
        };
        assert!(index.facts(document).is_some());
    }
}
