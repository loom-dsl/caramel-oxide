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

//! The graph questions, each a small search over the machine's own state
//! names and the index of its routes (decision 5): the cycles an exhausted
//! budget would walk forever (R-MACH-013), and the states a run can reach from
//! its start (R-MACH-025).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::finding::{Finding, Statement};
use crate::model::Transition;

use super::facts::{BUDGET_EXHAUSTED, COMMAND_ERROR, Facts, judge};
use super::index::Index;

/// The loop signals a machine that requires its routes routes everywhere.
const REQUIRED_ROUTES: [&str; 2] = [COMMAND_ERROR, BUDGET_EXHAUSTED];

/// R-MACH-013's last sentence: once the budget is spent a run walks only the
/// `BudgetExhausted` transitions, so those transitions must not cycle through
/// working states. A depth-first search over that subgraph finds each cycle,
/// reported once at the transition that closes it. A transition that carries
/// `for_each` leads to its join's state, and to its own `next` when the budget is
/// spent on an element (srd023-the-run R4.4).
///
/// Its first sentence, the budget's five limits and nothing else, is the
/// model's refusal. Its run conditions, a positive `max_iterations` and a
/// `command_timeout`, bind running a machine, not loading one, and are the
/// engine's.
pub(super) fn exhaustion_cycles(index: &Index<'_>) -> Vec<Finding> {
    judge(index, exhaustion_rules)
}

/// The transitions by the state they leave, each with a state it leads to.
type Edges<'m> = BTreeMap<&'m str, Vec<(usize, &'m str)>>;

fn exhaustion_rules(facts: &Facts<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut edges: Edges<'_> = BTreeMap::new();
    for (index, transition) in facts.machine.transitions.iter().enumerate() {
        let step = &transition.value;
        if step.signal.value != BUDGET_EXHAUSTED || !facts.is_working(&step.state.value) {
            continue;
        }
        let working = leads_to(step)
            .into_iter()
            .filter(|next| facts.is_working(next));
        edges
            .entry(step.state.value.as_str())
            .or_default()
            .extend(working.map(|next| (index, next)));
    }
    let leaving = |state| edges.get(state).into_iter().flatten().copied();
    cycles(edges.keys().copied(), leaving, |cycle, index| {
        let message = format!(
            "the `BudgetExhausted` transitions cycle through working states, {}, so a spent \
             budget would never end the run",
            cycle.join(" -> ")
        );
        let transition = &facts.machine.transitions[index];
        findings.push(transition.finding(Statement::Mach013, message));
    });
    findings
}

/// Searches a graph depth first from each of `starts` in turn, calling `close`
/// with each cycle that an edge back onto the current path closes: the nodes
/// on it in order, its first node last again, and that edge. `edges` gives
/// the edges that leave a node, each with the node it leads to; a node is
/// walked from once.
pub(super) fn cycles<N, E, I>(
    starts: impl IntoIterator<Item = N>,
    edges: impl Fn(N) -> I,
    mut close: impl FnMut(&[N], E),
) where
    N: Copy + Ord,
    I: IntoIterator<Item = (E, N)>,
{
    let mut done = BTreeSet::new();
    for start in starts {
        walk(start, &edges, &mut Vec::new(), &mut done, &mut close);
    }
}

/// Walks the edges from `node` depth first, closing each cycle an edge back
/// onto the path makes.
fn walk<N, E, I>(
    node: N,
    edges: &impl Fn(N) -> I,
    path: &mut Vec<N>,
    done: &mut BTreeSet<N>,
    close: &mut impl FnMut(&[N], E),
) where
    N: Copy + Ord,
    I: IntoIterator<Item = (E, N)>,
{
    if done.contains(&node) {
        return;
    }
    path.push(node);
    for (edge, next) in edges(node) {
        if let Some(start) = path.iter().position(|on_path| *on_path == next) {
            let mut cycle = path[start..].to_vec();
            cycle.push(next);
            close(&cycle, edge);
        } else {
            walk(next, edges, path, done, close);
        }
    }
    path.pop();
    done.insert(node);
}

/// R-MACH-025's second sentence: a machine that sets `require_routes` routes
/// `CommandError` and `BudgetExhausted` from every non-final state it can
/// reach from its start, and runs no action and joins no fan-out on a
/// transition into a final state. A breadth-first search from the initial
/// state over every transition and join finds the reachable states.
///
/// Its first sentence, the two booleans and nothing else, is the model's
/// refusal.
pub(super) fn failure_policy(index: &Index<'_>) -> Vec<Finding> {
    judge(index, failure_policy_rules)
}

fn failure_policy_rules(facts: &Facts<'_>) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach025;
    let mut findings = Vec::new();
    let machine = facts.machine;
    let required = machine
        .on_failure
        .as_ref()
        .and_then(|policy| policy.value.require_routes.as_ref())
        .is_some_and(|flag| flag.value);
    if !required {
        return findings;
    }
    let reachable = reachable(facts);
    for state in &machine.states {
        let name = state.value.name.value.as_str();
        if !reachable.contains(name) || !facts.is_working(name) {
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
            findings.push(state.finding(STATEMENT, message));
        }
    }
    for transition in &machine.transitions {
        let step = &transition.value;
        let joins_final = step
            .joins_in()
            .is_some_and(|next| facts.is_final(&next.value));
        let acts_into_final = step.action.is_some() && facts.is_final(&step.next.value);
        if acts_into_final || joins_final {
            let message = "the machine requires its routes, and this transition's outcome \
                           lands in a final state, where nothing reads it";
            findings.push(transition.finding(STATEMENT, message.to_owned()));
        }
    }
    findings
}

/// Returns the states a run can reach from the initial state, through every
/// transition and every fan-out's join, each state's transitions read from
/// the index.
pub(super) fn reachable<'m>(facts: &Facts<'m>) -> BTreeSet<&'m str> {
    let machine = facts.machine;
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
        for index in facts.leaving(state) {
            queue.extend(leads_to(&machine.transitions[*index].value));
        }
    }
    reached
}

/// Returns the states a transition leads to: its own `next`, and that of its join
/// when it carries `for_each`.
fn leads_to(step: &Transition) -> BTreeSet<&str> {
    let next = [&step.next].into_iter().chain(step.joins_in());
    next.map(|next| next.value.as_str()).collect()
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

    // agent-kernel v0.20261203.0 refuses the first three and takes the last one.
    #[test]
    fn an_exhaustion_cycle_may_lead_through_a_join() {
        for (next, joined, after, want) in [
            ("B", "C", "A", &["m.yaml 10:5 /transitions/1"][..]),
            ("A", "B", "B", &["m.yaml 9:5 /transitions/0"]),
            // Both ways are one cycle.
            ("C", "C", "A", &["m.yaml 10:5 /transitions/1"]),
            ("B", "C", "B", &[]),
        ] {
            let text = format!(
                "{MACHINE}signals: [BudgetExhausted]\ntransitions:\n\
                 \x20 - {{state: A, signal: BudgetExhausted, next: {next}, action: x, \
                 for_each: {{items: $from(l).of, as: item, join: {{next: {joined}}}}}}}\n\
                 \x20 - {{state: C, signal: BudgetExhausted, next: {after}, action: y}}\n"
            );
            let text = text.replace("states: [A, {name", "states: [A, C, {name");
            let files = [("m.yaml", text.as_str())];
            let found = found(Statement::Mach013, "m.yaml", &files);
            assert_eq!(found, want, "{next} {joined} {after}");
        }
    }
}
