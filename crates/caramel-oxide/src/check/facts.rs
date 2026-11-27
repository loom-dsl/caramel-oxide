// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What the machine checks read of a machine: the names it declares, its
//! final states, and which state routes which signal.
//!
//! A machine that composes templates also declares what they bring: each
//! template's signals, which composition joins to the host's, and each of its
//! states, by its own name and by the entry's `as` prefix written before it.
//! R-MODEL-005 does not say how a prefix joins a name (loom-specification#47),
//! so a host may name a composed state either way.

use std::collections::BTreeSet;

use crate::finding::{Finding, NodePath, Statement};
use crate::model::{Body, Document, DocumentSet, Machine};
use crate::syntax::Span;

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
    pub(super) document: &'s Document,
    pub(super) machine: &'s Machine,
    pub(super) states: BTreeSet<&'s str>,
    pub(super) signals: BTreeSet<&'s str>,
    pub(super) terminal: BTreeSet<&'s str>,
}

/// Returns every machine document of the set, with its facts.
pub(super) fn machines(set: &DocumentSet) -> Vec<Facts<'_>> {
    set.documents()
        .filter_map(|document| match &document.body {
            Body::Machine(machine) => Some(Facts::new(set, document, machine)),
            _ => None,
        })
        .collect()
}

/// Reports whether the engine raises `signal` itself.
pub(super) fn is_engine_signal(signal: &str) -> bool {
    ENGINE_SIGNALS.contains(&signal) || signal.ends_with("Received")
}

impl<'s> Facts<'s> {
    pub(super) fn new(set: &'s DocumentSet, document: &'s Document, machine: &'s Machine) -> Self {
        let mut facts = Self {
            document,
            machine,
            states: machine
                .states
                .iter()
                .map(|s| s.value.name.value.as_str())
                .collect(),
            signals: machine
                .signals
                .iter()
                .map(|s| s.value.name.value.as_str())
                .collect(),
            terminal: machine
                .terminal_states
                .iter()
                .map(|s| s.value.as_str())
                .collect(),
        };
        for entry in &machine.compose {
            let template = set.target(&document.file, &entry.value.template.node);
            if let Some(Body::Machine(included)) = template.map(|template| &template.body) {
                let redirected: BTreeSet<&str> = entry
                    .value
                    .exit
                    .iter()
                    .map(|exit| exit.from.value.as_str())
                    .collect();
                facts.compose(included, &redirected);
            }
        }
        facts
    }

    /// Adds what a composed template declares; a final state its entry's
    /// `exit` redirects is final no longer.
    fn compose(&mut self, included: &'s Machine, redirected: &BTreeSet<&str>) {
        self.signals
            .extend(included.signals.iter().map(|s| s.value.name.value.as_str()));
        self.states
            .extend(included.states.iter().map(|s| s.value.name.value.as_str()));
        let finals = included.terminal_states.iter().map(|s| s.value.as_str());
        self.terminal
            .extend(finals.filter(|state| !redirected.contains(state)));
    }

    /// Reports whether some transition leaves `state` on `signal`.
    pub(super) fn routes(&self, state: &str, signal: &str) -> bool {
        self.machine.transitions.iter().any(|transition| {
            transition.value.state.value == state && transition.value.signal.value == signal
        })
    }

    /// Reports whether `state` is final.
    pub(super) fn is_final(&self, state: &str) -> bool {
        self.terminal.contains(state)
    }

    /// Reports whether `state` is declared, by the machine or a template.
    pub(super) fn declares_state(&self, state: &str) -> bool {
        self.states.contains(state) || self.prefixed(state)
    }

    /// Reports whether `signal` is declared, by the machine or a template.
    pub(super) fn declares_signal(&self, signal: &str) -> bool {
        self.signals.contains(signal)
    }

    /// Reports whether `state` is a composed template's state under its
    /// entry's prefix.
    fn prefixed(&self, state: &str) -> bool {
        self.machine.compose.iter().any(|entry| {
            entry.value.prefix.as_ref().is_some_and(|prefix| {
                state
                    .strip_prefix(prefix.value.as_str())
                    .is_some_and(|rest| self.states.contains(rest.trim_start_matches(['.', '_'])))
            })
        })
    }

    /// Builds a finding of `statement` in this machine's document.
    pub(super) fn finding(
        &self,
        statement: Statement,
        span: Span,
        node: &NodePath,
        message: String,
    ) -> Finding {
        Finding::new(statement, &self.document.file, span, node.clone(), message)
    }
}
