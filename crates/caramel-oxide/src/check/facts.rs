// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What the machine checks read of a machine: the names it declares, its
//! final states, and which state routes which signal.
//!
//! A machine that composes templates is read composed, as one written by hand
//! (R-MODEL-005), and a template also on its own, where a name that references
//! a parameter is open and no rule decides it. A composed machine that lacks a
//! template, one that could not be read, is partial, and what the template
//! might declare or route is not decided either (srd018-the-verdict R1.5).

use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::model::{Body, Document, DocumentSet, Machine, is_open};

/// The signals the loop raises in any state, whatever a word declares
/// (R-MACH-005).
pub(super) const LOOP_SIGNALS: [&str; 2] = ["CommandError", "BudgetExhausted"];

/// The signal the loop raises when a run starts, in the initial state.
pub(super) const SEED: &str = "Seed";

/// The signal a machine routes to suspend for an operator (R-MACH-014).
pub(super) const AWAIT_APPROVAL: &str = "AwaitApproval";

/// The signal the loop raises on every step once the budget is spent.
pub(super) const BUDGET_EXHAUSTED: &str = "BudgetExhausted";

/// The signal the loop raises when a word, or its exchange, fails.
pub(super) const COMMAND_ERROR: &str = "CommandError";

/// The reserved signals the engine raises itself (R-MACH-005, R-MACH-006);
/// a channel's arrival, `<Id>Received`, is one too.
const ENGINE_SIGNALS: [&str; 15] = [
    "Seed",
    "CommandError",
    "BudgetExhausted",
    "ArgumentsRejected",
    "Replied",
    "SendFailed",
    "Sent",
    "Dropped",
    "ChainExhausted",
    "Answers",
    "Deadline",
    "Received",
    "Empty",
    "ToolDone",
    "ToolFailed",
];

/// A machine of the set, with the names it declares.
pub(super) struct Facts<'s> {
    pub(super) machine: &'s Machine,
    pub(super) states: BTreeSet<&'s str>,
    pub(super) signals: BTreeSet<&'s str>,
    pub(super) terminal: BTreeSet<&'s str>,
    /// Whether some template did not go into the machine.
    pub(super) partial: bool,
}

/// Returns the findings `rules` makes of every machine of the set: each as it
/// is used, and one that a profile runs with its parameters at their defaults
/// also so.
///
/// A composed machine repeats what its templates are found wrong in on their
/// own, with composed names in the message. Such a finding is the same one,
/// and is returned once, as the template drew it.
pub(super) fn judge(set: &DocumentSet, rules: impl Fn(&Facts<'_>) -> Vec<Finding>) -> Vec<Finding> {
    let mut own = Vec::new();
    let mut composed = Vec::new();
    for document in set.documents() {
        let used = set.assembled(document);
        let run = Some(set.run(document)).filter(|run| !std::ptr::eq(*run, used));
        for document in [used].into_iter().chain(run) {
            let Body::Machine(machine) = &document.body else {
                continue;
            };
            let facts = Facts::new(set, document, machine);
            for finding in rules(&facts) {
                if finding.file() == document.file {
                    own.push(finding);
                } else {
                    composed.push(finding);
                }
            }
        }
    }
    let known: BTreeSet<_> = own.iter().map(Finding::identity).collect();
    composed.retain(|finding| !known.contains(&finding.identity()));
    own.extend(composed);
    own
}

/// Reports whether the engine raises `signal` itself.
pub(super) fn is_engine_signal(signal: &str) -> bool {
    ENGINE_SIGNALS.contains(&signal) || signal.ends_with("Received")
}

impl<'s> Facts<'s> {
    pub(super) fn new(set: &'s DocumentSet, document: &'s Document, machine: &'s Machine) -> Self {
        let states = machine.states.iter().map(|s| &s.value.name);
        let signals = machine.signals.iter().map(|s| &s.value.name);
        let terminal = machine.terminal_states.iter();
        Self {
            machine,
            states: states.map(|s| s.value.as_str()).collect(),
            signals: signals.map(|s| s.value.as_str()).collect(),
            terminal: terminal.map(|s| s.value.as_str()).collect(),
            partial: !set.is_whole(document),
        }
    }

    /// Reports whether some transition leaves `state` on `signal`, or may.
    pub(super) fn routes(&self, state: &str, signal: &str) -> bool {
        let may_be = |name: &str, wanted: &str| name == wanted || is_open(name) || is_open(wanted);
        self.partial
            || self.machine.transitions.iter().any(|transition| {
                let step = &transition.value;
                may_be(&step.state.value, state) && may_be(&step.signal.value, signal)
            })
    }

    /// Reports whether `state` is final.
    pub(super) fn is_final(&self, state: &str) -> bool {
        self.terminal.contains(state)
    }

    /// Reports whether `state` is known not to be final. A missing template
    /// makes no state of the machine's own final.
    pub(super) fn is_working(&self, state: &str) -> bool {
        let known = !self.partial || self.states.contains(state);
        let written = !is_open(state) && !self.terminal.iter().copied().any(is_open);
        known && written && !self.is_final(state)
    }

    /// Reports whether `state` is declared, or may be.
    pub(super) fn declares_state(&self, state: &str) -> bool {
        self.states.contains(state) || is_open(state) || !self.decides(&self.states)
    }

    /// Reports whether `signal` is declared, or may be.
    pub(super) fn declares_signal(&self, signal: &str) -> bool {
        self.signals.contains(signal) || is_open(signal) || !self.decides(&self.signals)
    }

    /// Reports whether the names the machine declares are all there and all
    /// written out, so a name outside them is none it declares.
    fn decides(&self, names: &BTreeSet<&str>) -> bool {
        !self.partial && !names.iter().copied().any(is_open)
    }
}
