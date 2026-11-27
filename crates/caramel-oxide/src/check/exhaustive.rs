// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! R-MACH-015: a machine checked against the tools its profile selects, both
//! ways. Each state's arrivals are gathered in one pass over the transitions;
//! a transition on a signal that cannot arrive is dead, and a signal an action
//! emits into a state that is not final must be routed there.
//!
//! A signal can arrive in a state when an action whose transition enters it
//! emits it, a fan-out joining there produces it, an expectation on a
//! transition entering it raises it, or the loop raises it: `CommandError`
//! and `BudgetExhausted` anywhere, and `Seed` in the initial state. Three
//! readings the statement leaves open: a channel's arrival, `<Id>Received`,
//! is injected from outside (R-PROF-004) and may arrive anywhere; so may
//! `AwaitApproval` and the machine's `resume_signal`, which the run's
//! suspension and an operator raise (R-MACH-014); and a state entered by an
//! action whose signals the closure does not decide, `$tool`, a template's
//! parameter, a tool it does not declare, or an action moved onto a network
//! channel, may receive anything. A machine that composes templates is left
//! unchecked, since its composed result is not built yet
//! (loom-specification#47). A transition into a state the machine does not
//! declare is R-MACH-011's finding alone: no routes are checked in it.

use std::collections::{BTreeMap, BTreeSet};

use crate::finding::{Finding, Statement};
use crate::model::{DocumentSet, Transition};

use super::closure::{Closure, closures, emits};
use super::facts::{AWAIT_APPROVAL, Facts, LOOP_SIGNALS, SEED};

/// The signals that can arrive in one state.
#[derive(Default)]
struct Arrivals<'s> {
    signals: BTreeSet<&'s str>,
    /// Whether some producer's signals are not decided.
    open: bool,
}

/// Checks each profile's machine against its closure's tools.
pub(super) fn exhaustiveness(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach015;
    let mut findings = Vec::new();
    for closure in closures(set) {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        if !machine.compose.is_empty() {
            continue;
        }
        let facts = Facts::new(set, document, machine);
        let arrivals = arrivals(&closure, &facts);
        for transition in &machine.transitions {
            let step = &transition.value;
            if !arrives(&facts, &arrivals, &step.state.value, &step.signal.value) {
                let message = format!(
                    "`{}` cannot arrive in `{}`: no action entering it emits it, and the loop does not raise it there",
                    step.signal.value, step.state.value
                );
                findings.push(facts.finding(
                    STATEMENT,
                    step.signal.span,
                    &step.signal.node,
                    message,
                ));
            }
            findings.extend(unrouted(&closure, &facts, step));
        }
    }
    findings
}

/// Each signal the transition's action emits into its `next` that `next`
/// does not route, when `next` is a declared state that is not final.
fn unrouted(closure: &Closure<'_>, facts: &Facts<'_>, step: &Transition) -> Vec<Finding> {
    // A `next` the machine does not declare is R-MACH-011's finding, and
    // names no state whose routes could be checked.
    let next = &step.next.value;
    if step.for_each.is_some() || facts.is_final(next) || !facts.declares_state(next) {
        return Vec::new();
    }
    let (Some(tool), Some(action)) = (closure.tool(step.action.as_ref()), &step.action) else {
        return Vec::new();
    };
    emits(tool)
        .into_iter()
        .filter(|signal| !facts.routes(next, signal))
        .map(|signal| {
            let message = format!(
                "the action emits `{signal}` into `{next}`, which does not route it and is not final"
            );
            facts.finding(Statement::Mach015, action.span, &action.node, message)
        })
        .collect()
}

/// Gathers what can arrive in each state from the transitions entering it.
fn arrivals<'s>(closure: &Closure<'s>, facts: &Facts<'s>) -> BTreeMap<&'s str, Arrivals<'s>> {
    let mut arrivals: BTreeMap<&str, Arrivals<'_>> = BTreeMap::new();
    for transition in &facts.machine.transitions {
        let step = &transition.value;
        if let Some(each) = &step.for_each {
            let each = &each.value;
            let join = each.join.as_ref().map(|join| &join.value);
            let next = join
                .and_then(|join| join.next.as_ref())
                .unwrap_or(&step.next);
            let entry = arrivals.entry(next.value.as_str()).or_default();
            if let Some(join) = join {
                let signals = [&join.all_success, &join.failed, &join.empty, &join.partial];
                entry.signals.extend(
                    signals
                        .into_iter()
                        .flatten()
                        .map(|signal| signal.value.as_str()),
                );
            }
            let refused = each
                .order
                .as_ref()
                .and_then(|order| order.value.refused.as_ref());
            entry
                .signals
                .extend(refused.map(|signal| signal.value.as_str()));
            continue;
        }
        let entry = arrivals.entry(step.next.value.as_str()).or_default();
        if step.action.is_some() {
            match closure.tool(step.action.as_ref()) {
                Some(tool) => entry.signals.extend(emits(tool)),
                None => entry.open = true,
            }
        }
        let otherwise = step
            .expect
            .as_ref()
            .and_then(|expect| expect.value.otherwise.as_ref());
        if let Some(signal) = otherwise.and_then(|otherwise| otherwise.value.signal.as_ref()) {
            entry.signals.insert(&signal.value);
        }
    }
    arrivals
}

/// Reports whether `signal` can arrive in `state`.
fn arrives(
    facts: &Facts<'_>,
    arrivals: &BTreeMap<&str, Arrivals<'_>>,
    state: &str,
    signal: &str,
) -> bool {
    let machine = facts.machine;
    let initial = machine
        .initial_state
        .as_ref()
        .is_some_and(|initial| initial.value == state);
    let resumes = machine
        .resume_signal
        .as_ref()
        .is_some_and(|resume| resume.value == signal);
    LOOP_SIGNALS.contains(&signal)
        || (signal == SEED && initial)
        || signal == AWAIT_APPROVAL
        || resumes
        || signal.ends_with("Received")
        || arrivals
            .get(state)
            .is_some_and(|arrivals| arrivals.open || arrivals.signals.contains(signal))
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    /// A profile whose one tool, `go`, emits `Went`.
    const FILES: [(&str, &str); 3] = [
        (
            "p.yaml",
            "kind: agent-profile\nschema_version: 1\nname: p\nmachine: m.yaml\ntools: [s.yaml]\n\
             tool_declarations: [d.yaml]\n",
        ),
        (
            "s.yaml",
            "kind: tool-selection\nschema_version: 1\ntools: [go]\n",
        ),
        (
            "d.yaml",
            "kind: tool-declaration\nschema_version: 1\nunit: u\ntools:\n  - {name: go, type: builtin, \
             init: normalize_vector, category: word, visibility: internal, description: Go., \
             config: {path: vector, signal: Went}, signature: {input: builtin.Message, \
             emits: [{signal: Went, message: builtin.Message<builtin.Text>}]}}\n",
        ),
    ];

    /// Returns R-MACH-015's findings when `go` leads from `Idle` to `next`.
    fn into(next: &str) -> Vec<String> {
        let machine = format!(
            "kind: machine\nschema_version: 1\nname: m\ninitial_state: Idle\nterminal_states: [Done]\n\
             states: [Idle, {{name: Done, run_status: succeeded}}]\nsignals: [Seed, Went]\n\
             transitions:\n  - {{state: Idle, signal: Seed, next: {next}, action: go}}\n"
        );
        let mut files = FILES.to_vec();
        files.push(("m.yaml", &machine));
        found(Statement::Mach015, "p.yaml", &files)
    }

    #[test]
    fn an_emit_into_a_declared_state_that_does_not_route_it_is_found() {
        assert_eq!(into("Idle"), ["m.yaml 9:53 /transitions/0/action"]);
        assert_eq!(into("Done"), Vec::<String>::new());
    }

    #[test]
    fn an_emit_into_an_undeclared_state_is_left_to_r_mach_011() {
        assert_eq!(into("Gone"), Vec::<String>::new());
    }
}
