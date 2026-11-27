// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The graph questions, each a small search over the machine's own state
//! names (decision 5): the cycles an exhausted budget would walk forever
//! (R-MACH-013), and the states a run can reach from its start (R-MACH-025).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::finding::{Finding, Statement};
use crate::model::{DocumentSet, Machine};

use super::facts::{BUDGET_EXHAUSTED, COMMAND_ERROR, Facts, machines};

/// The loop signals a machine that requires its routes routes everywhere.
const REQUIRED_ROUTES: [&str; 2] = [COMMAND_ERROR, BUDGET_EXHAUSTED];

/// R-MACH-013's last sentence: once the budget is spent a run walks only the
/// `BudgetExhausted` transitions, so those transitions must not cycle through
/// working states. A depth-first search over that subgraph finds each cycle,
/// reported once at the transition that closes it.
///
/// Its first sentence, the budget's five limits and nothing else, is the
/// model's refusal. Its run conditions, a positive `max_iterations` and a
/// `command_timeout`, bind running a machine, not loading one, and are the
/// engine's.
pub(super) fn exhaustion_cycles(set: &DocumentSet) -> Vec<Finding> {
    let mut findings = Vec::new();
    for facts in machines(set) {
        let mut edges: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (index, transition) in facts.machine.transitions.iter().enumerate() {
            let step = &transition.value;
            let working = !facts.is_final(&step.state.value) && !facts.is_final(&step.next.value);
            if step.signal.value == BUDGET_EXHAUSTED && working {
                edges
                    .entry(step.state.value.as_str())
                    .or_default()
                    .push(index);
            }
        }
        let mut done = BTreeSet::new();
        for state in edges.keys().copied().collect::<Vec<_>>() {
            let mut path = Vec::new();
            close_cycles(&facts, &edges, state, &mut path, &mut done, &mut findings);
        }
    }
    findings
}

/// Walks the exhaustion edges from `state`, refusing each edge that returns
/// to a state on the current path.
fn close_cycles<'m>(
    facts: &Facts<'m>,
    edges: &BTreeMap<&'m str, Vec<usize>>,
    state: &'m str,
    path: &mut Vec<&'m str>,
    done: &mut BTreeSet<&'m str>,
    findings: &mut Vec<Finding>,
) {
    if done.contains(state) {
        return;
    }
    path.push(state);
    for &index in edges.get(state).map_or(&[][..], Vec::as_slice) {
        let transition = &facts.machine.transitions[index];
        let next = transition.value.next.value.as_str();
        if let Some(start) = path.iter().position(|on_path| *on_path == next) {
            let mut cycle: Vec<&str> = path[start..].to_vec();
            cycle.push(next);
            let message = format!(
                "the `BudgetExhausted` transitions cycle through working states, {}, so a spent \
                 budget would never end the run",
                cycle.join(" -> ")
            );
            findings.push(facts.finding(
                Statement::Mach013,
                transition.span,
                &transition.node,
                message,
            ));
        } else {
            close_cycles(facts, edges, next, path, done, findings);
        }
    }
    path.pop();
    done.insert(state);
}

/// R-MACH-025's second sentence: a machine that sets `require_routes` routes
/// `CommandError` and `BudgetExhausted` from every non-final state it can
/// reach from its start, and runs no action and joins no fan-out on a
/// transition into a final state. A breadth-first search from the initial
/// state over every transition and join finds the reachable states.
///
/// Its first sentence, the two booleans and nothing else, is the model's
/// refusal.
pub(super) fn failure_policy(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach025;
    let mut findings = Vec::new();
    for facts in machines(set) {
        let machine = facts.machine;
        let required = machine
            .on_failure
            .as_ref()
            .and_then(|policy| policy.value.require_routes.as_ref())
            .is_some_and(|flag| flag.value);
        if !required {
            continue;
        }
        let reachable = reachable(machine);
        for state in &machine.states {
            let name = state.value.name.value.as_str();
            if !reachable.contains(name) || facts.is_final(name) {
                continue;
            }
            for signal in REQUIRED_ROUTES
                .iter()
                .filter(|signal| !facts.routes(name, signal))
            {
                let message = format!(
                    "the machine requires its routes, and `{name}`, reachable from its start, \
                     does not route `{signal}`"
                );
                findings.push(facts.finding(STATEMENT, state.span, &state.node, message));
            }
        }
        for transition in &machine.transitions {
            let step = &transition.value;
            let joins_final = step
                .for_each
                .as_ref()
                .and_then(|each| each.value.join.as_ref())
                .and_then(|join| join.value.next.as_ref())
                .is_some_and(|next| facts.is_final(&next.value));
            let acts_into_final = step.action.is_some() && facts.is_final(&step.next.value);
            if acts_into_final || joins_final {
                let message = "the machine requires its routes, and this transition's outcome \
                               lands in a final state, where nothing reads it";
                findings.push(facts.finding(
                    STATEMENT,
                    transition.span,
                    &transition.node,
                    message.to_owned(),
                ));
            }
        }
    }
    findings
}

/// Returns the states a run can reach from the initial state, through every
/// transition and every fan-out's join.
pub(super) fn reachable(machine: &Machine) -> BTreeSet<&str> {
    let mut reached = BTreeSet::new();
    let mut queue: VecDeque<&str> = machine
        .initial_state
        .iter()
        .map(|s| s.value.as_str())
        .collect();
    while let Some(state) = queue.pop_front() {
        if !reached.insert(state) {
            continue;
        }
        for transition in machine
            .transitions
            .iter()
            .filter(|t| t.value.state.value == state)
        {
            let step = &transition.value;
            queue.push_back(&step.next.value);
            let join = step
                .for_each
                .as_ref()
                .and_then(|each| each.value.join.as_ref());
            if let Some(next) = join.and_then(|join| join.value.next.as_ref()) {
                queue.push_back(&next.value);
            }
        }
    }
    reached
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{MACHINE, found};
    use crate::finding::Statement;

    #[test]
    fn required_routes_bind_only_the_states_a_run_reaches() {
        let text = format!(
            "{MACHINE}on_failure: {{require_routes: true}}\nsignals: [S, CommandError, BudgetExhausted]\n\
             transitions:\n  - {{state: A, signal: S, next: B}}\n  - {{state: A, signal: CommandError, next: B}}\n"
        );
        let text = text.replace(
            "states: [A, {name: B, run_status: succeeded}]",
            "states: [A, C, {name: B, run_status: succeeded}]",
        );
        let files = [("m.yaml", text.as_str())];
        assert_eq!(
            found(Statement::Mach025, "m.yaml", &files),
            ["m.yaml 6:10 /states/0"],
            "A lacks BudgetExhausted; C, which no transition reaches, is not held"
        );
    }

    #[test]
    fn an_exhaustion_cycle_is_refused_once() {
        let text = format!(
            "{MACHINE}signals: [BudgetExhausted]\ntransitions:\n  - {{state: A, signal: BudgetExhausted, next: C, action: x}}\n\
             \x20 - {{state: C, signal: BudgetExhausted, next: D, action: y}}\n\
             \x20 - {{state: D, signal: BudgetExhausted, next: A, action: z}}\n"
        );
        let text = text.replace(
            "states: [A, {name: B, run_status: succeeded}]",
            "states: [A, C, D, {name: B, run_status: succeeded}]",
        );
        let files = [("m.yaml", text.as_str())];
        assert_eq!(
            found(Statement::Mach013, "m.yaml", &files),
            ["m.yaml 11:5 /transitions/2"]
        );
    }
}
