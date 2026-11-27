// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The names a machine declares and the transitions that use them:
//! R-MACH-011, R-MACH-012, and R-MACH-014.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::{Body, DocumentSet, Located};

use super::facts::{AWAIT_APPROVAL, Facts, machines};

/// R-MACH-011: each transition names declared states and signals, no two
/// leave one state on one signal, and one without an action moves to a final
/// state unless it fans out or leaves on `AwaitApproval`; a compose `enter`
/// is such a transition too.
pub(super) fn transitions(set: &DocumentSet) -> Vec<Finding> {
    let mut findings = Vec::new();
    for facts in machines(set) {
        let mut pairs = BTreeSet::new();
        for transition in &facts.machine.transitions {
            let step = &transition.value;
            for state in [&step.state, &step.next] {
                findings.extend(undeclared(&facts, state, "state", Statement::Mach011));
            }
            findings.extend(undeclared(
                &facts,
                &step.signal,
                "signal",
                Statement::Mach011,
            ));
            if !pairs.insert((step.state.value.as_str(), step.signal.value.as_str())) {
                let message = format!(
                    "a second transition leaves `{}` on `{}`",
                    step.state.value, step.signal.value
                );
                findings.push(facts.finding(
                    Statement::Mach011,
                    transition.span,
                    &transition.node,
                    message,
                ));
            }
            let suspends = step.signal.value == AWAIT_APPROVAL;
            let moves = step.action.is_none() && step.for_each.is_none() && !suspends;
            if moves && facts.declares_state(&step.next.value) && !facts.is_final(&step.next.value)
            {
                let message = format!(
                    "the transition runs nothing, so nothing could leave `{}`, which is not final",
                    step.next.value
                );
                findings.push(facts.finding(
                    Statement::Mach011,
                    transition.span,
                    &transition.node,
                    message,
                ));
            }
        }
        findings.extend(actionless_enters(set, &facts));
    }
    findings
}

/// Refuses a compose `enter` that runs nothing into a template's start state
/// that is not final.
fn actionless_enters(set: &DocumentSet, facts: &Facts<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for entry in &facts.machine.compose {
        let Some(enter) = entry
            .value
            .enter
            .as_ref()
            .filter(|enter| enter.value.action.is_none())
        else {
            continue;
        };
        let template = set.target(&facts.document.file, &entry.value.template.node);
        let Some(Body::Machine(included)) = template.map(|template| &template.body) else {
            continue;
        };
        let Some(start) = &included.initial_state else {
            continue;
        };
        if !included
            .terminal_states
            .iter()
            .any(|state| state.value == start.value)
        {
            let message = format!(
                "the `enter` runs nothing into the template's start state `{}`, which is not final",
                start.value
            );
            findings.push(facts.finding(Statement::Mach011, enter.span, &enter.node, message));
        }
    }
    findings
}

/// R-MACH-012: names unique, the initial and terminal states declared, each
/// terminal state once, and `run_status` exactly on the terminal states.
pub(super) fn states(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach012;
    let mut findings = Vec::new();
    for facts in machines(set) {
        let machine = facts.machine;
        let states = machine.states.iter().map(|state| &state.value.name);
        findings.extend(repeated(&facts, states, "state"));
        let signals = machine.signals.iter().map(|signal| &signal.value.name);
        findings.extend(repeated(&facts, signals, "signal"));
        findings.extend(repeated(
            &facts,
            machine.terminal_states.iter(),
            "terminal state",
        ));
        if let Some(initial) = &machine.initial_state {
            findings.extend(undeclared(&facts, initial, "state", STATEMENT));
        }
        for terminal in &machine.terminal_states {
            findings.extend(undeclared(&facts, terminal, "state", STATEMENT));
        }
        for state in &machine.states {
            let name = &state.value.name.value;
            let terminal = machine.terminal_states.iter().any(|t| t.value == *name);
            let message = match (&state.value.run_status, terminal) {
                (Some(_), false) => format!("`{name}` carries `run_status` and is not terminal"),
                (None, true) => format!("`{name}` is terminal and carries no `run_status`"),
                _ => continue,
            };
            findings.push(facts.finding(STATEMENT, state.span, &state.node, message));
        }
    }
    findings
}

/// R-MACH-014: `summary_signal` and `resume_signal` name declared signals,
/// and a machine that declares `AwaitApproval` declares `resume_signal`.
pub(super) fn run_signals(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach014;
    let mut findings = Vec::new();
    for facts in machines(set) {
        let machine = facts.machine;
        for signal in machine.summary_signal.iter().chain(&machine.resume_signal) {
            findings.extend(undeclared(&facts, signal, "signal", STATEMENT));
        }
        let suspends = machine
            .signals
            .iter()
            .find(|s| s.value.name.value == AWAIT_APPROVAL);
        if let (Some(suspends), None) = (suspends, &machine.resume_signal) {
            let message =
                "the machine declares `AwaitApproval` and no `resume_signal` to continue on";
            findings.push(facts.finding(
                STATEMENT,
                suspends.span,
                &suspends.node,
                message.to_owned(),
            ));
        }
    }
    findings
}

/// Refuses a name the machine does not declare.
pub(super) fn undeclared(
    facts: &Facts<'_>,
    name: &Located<String>,
    what: &str,
    statement: Statement,
) -> Option<Finding> {
    let declared = if what == "signal" {
        facts.declares_signal(&name.value)
    } else {
        facts.declares_state(&name.value)
    };
    (!declared).then(|| {
        let message = format!("`{}` names no {what} the machine declares", name.value);
        facts.finding(statement, name.span, &name.node, message)
    })
}

/// Refuses each name after its first occurrence among `names`.
fn repeated<'n>(
    facts: &Facts<'_>,
    names: impl Iterator<Item = &'n Located<String>>,
    what: &str,
) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    names
        .filter(|name| !seen.insert(name.value.as_str()))
        .map(|name| {
            let message = format!("the {what} `{}` is declared twice", name.value);
            facts.finding(Statement::Mach012, name.span, &name.node, message)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{MACHINE, found};
    use crate::finding::Statement;

    #[test]
    fn a_host_names_a_composed_state_by_its_prefix() {
        let template = "kind: machine\nschema_version: 1\nname: t\ninitial_state: Reviewing\n\
                        terminal_states: [Approved]\nstates: [Reviewing, {name: Approved, run_status: succeeded}]\n\
                        signals: [S]\ntransitions: [{state: Reviewing, signal: S, next: Approved}]\n";
        let host = format!(
            "{MACHINE}signals: [S]\ntransitions: [{{state: A, signal: S, next: FinalReviewing, action: go}}]\n\
             compose:\n  - {{template: t.yaml, as: Final, enter: {{from: A, on: S}}}}\n"
        );
        let files = [("h.yaml", host.as_str()), ("t.yaml", template)];
        assert_eq!(
            found(Statement::Mach011, "h.yaml", &files),
            ["h.yaml 10:42 /compose/0/enter"],
            "the prefixed name is declared, and the enter that runs nothing is refused"
        );
    }

    #[test]
    fn terminal_states_carry_run_status_and_approval_resumes() {
        let text = "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\nterminal_states: [B]\n\
                    states: [A, B]\nsignals: [S, AwaitApproval]\ntransitions: [{state: A, signal: S, next: B}]\n";
        let files = [("m.yaml", text)];
        assert_eq!(
            found(Statement::Mach012, "m.yaml", &files),
            ["m.yaml 6:13 /states/1"]
        );
        assert_eq!(
            found(Statement::Mach014, "m.yaml", &files),
            ["m.yaml 7:14 /signals/1"]
        );
    }
}
