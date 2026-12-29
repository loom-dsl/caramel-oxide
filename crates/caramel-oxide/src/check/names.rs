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

//! The names a machine declares and the transitions that use them:
//! R-MACH-011, R-MACH-012, and R-MACH-014.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::Located;

use super::facts::{AWAIT_APPROVAL, Facts, judge};
use super::index::Index;

/// R-MACH-001: a machine that declares its body carries `name`. A template
/// that a compose entry includes is not judged alone, so it needs none, and
/// its host is judged with its own (srd023-the-run R12.1).
pub(super) fn named(index: &Index<'_>) -> Vec<Finding> {
    judge(index, |facts| {
        let message = "a machine that declares its body lacks `name`";
        let unnamed = facts.machine.unnamed.iter();
        unnamed
            .map(|at| at.finding(Statement::Mach001, message.to_owned()))
            .collect()
    })
}

/// R-MACH-011: each transition names declared states and signals, no two
/// leave one state on one signal, and one without an action moves to a final
/// state unless it fans out or leaves on `AwaitApproval`. A compose `enter`
/// is a transition of the composed machine, and is held as any other.
pub(super) fn transitions(index: &Index<'_>) -> Vec<Finding> {
    judge(index, transition_rules)
}

fn transition_rules(facts: &Facts<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut pairs = BTreeSet::new();
    for transition in &facts.machine.transitions {
        let step = &transition.value;
        for state in [&step.state, &step.next] {
            findings.extend(undeclared(facts, state, "state", Statement::Mach011));
        }
        findings.extend(undeclared(
            facts,
            &step.signal,
            "signal",
            Statement::Mach011,
        ));
        if !pairs.insert((step.state.value.as_str(), step.signal.value.as_str())) {
            let message = format!(
                "a second transition leaves `{}` on `{}`",
                step.state.value, step.signal.value
            );
            findings.push(transition.finding(Statement::Mach011, message));
        }
        let suspends = step.signal.value == AWAIT_APPROVAL;
        let moves = step.action.is_none() && step.for_each.is_none() && !suspends;
        if moves && facts.declares_state(&step.next.value) && facts.is_working(&step.next.value) {
            let message = format!(
                "the transition runs nothing, so nothing could leave `{}`, which is not final",
                step.next.value
            );
            findings.push(transition.finding(Statement::Mach011, message));
        }
    }
    findings
}

/// R-MACH-012: names unique, the initial and terminal states declared, each
/// terminal state once, and `run_status` exactly on the terminal states.
pub(super) fn states(index: &Index<'_>) -> Vec<Finding> {
    judge(index, state_rules)
}

fn state_rules(facts: &Facts<'_>) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach012;
    let mut findings = Vec::new();
    let machine = facts.machine;
    let states = machine.states.iter().map(|state| &state.value.name);
    findings.extend(repeated(states, "state"));
    let signals = machine.signals.iter().map(|signal| &signal.value.name);
    findings.extend(repeated(signals, "signal"));
    findings.extend(repeated(machine.terminal_states.iter(), "terminal state"));
    if let Some(initial) = &machine.initial_state {
        findings.extend(undeclared(facts, initial, "state", STATEMENT));
    }
    for terminal in &machine.terminal_states {
        findings.extend(undeclared(facts, terminal, "state", STATEMENT));
    }
    for state in &machine.states {
        let name = &state.value.name.value;
        let terminal = machine.terminal_states.iter().any(|t| t.value == *name);
        let message = match (&state.value.run_status, terminal) {
            (Some(_), false) if facts.is_working(name) => {
                format!("`{name}` carries `run_status` and is not terminal")
            }
            (None, true) => format!("`{name}` is terminal and carries no `run_status`"),
            _ => continue,
        };
        findings.push(state.finding(STATEMENT, message));
    }
    findings
}

/// R-MACH-014: `summary_signal` and `resume_signal` name declared signals,
/// and a machine that declares `AwaitApproval` declares `resume_signal`.
pub(super) fn run_signals(index: &Index<'_>) -> Vec<Finding> {
    judge(index, run_signal_rules)
}

fn run_signal_rules(facts: &Facts<'_>) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach014;
    let mut findings = Vec::new();
    let machine = facts.machine;
    for signal in machine.summary_signal.iter().chain(&machine.resume_signal) {
        findings.extend(undeclared(facts, signal, "signal", STATEMENT));
    }
    let suspends = machine
        .signals
        .iter()
        .find(|s| s.value.name.value == AWAIT_APPROVAL);
    if let (Some(suspends), None) = (suspends, &machine.resume_signal) {
        let message = "the machine declares `AwaitApproval` and no `resume_signal` to continue on";
        findings.push(suspends.finding(STATEMENT, message.to_owned()));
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
        name.finding(statement, message)
    })
}

/// Refuses each name after its first occurrence among `names`.
fn repeated<'n>(names: impl Iterator<Item = &'n Located<String>>, what: &str) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    names
        .filter(|name| !seen.insert(name.value.as_str()))
        .map(|name| {
            let message = format!("the {what} `{}` is declared twice", name.value);
            name.finding(Statement::Mach012, message)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{MACHINE, found};
    use crate::finding::Statement;
    use crate::model::{Body, gather};

    /// agent-core's templates without a name, as sprint-weaver vendors them.
    const EMBED_QUERY: &str =
        include_str!("../../../../.sdlc-workflows/agent-core/tools/machines/embed-query.yaml");
    const EMBED_DOCUMENT: &str =
        include_str!("../../../../.sdlc-workflows/agent-core/tools/machines/embed-document.yaml");
    const RERANK: &str =
        include_str!("../../../../.sdlc-workflows/agent-core/tools/machines/rerank.yaml");

    /// The template signals a host declares, as the applications' hosts do.
    const SIGNALS: &str = "Seed, Ran, QueryEmbedded, ProviderUnauthorized, ProviderThrottled, \
                           ProviderUnavailable, ProviderRefused, CommandError, \
                           QueryEmbeddingNormalized, DocumentEmbedded, DocumentEmbeddingNormalized, Reranked";

    /// A host that composes the three templates as corpus-reader, corpus-ingest,
    /// and chatbot do, without a prefix, each `exit` mapping `Done` and
    /// `Failed`; `signals` is the host's own list.
    fn host(signals: &str) -> String {
        format!(
            "kind: machine\nschema_version: 1\nname: h\ninitial_state: Idle\n\
             states: [Idle, AfterQuery, AfterDocument, {{name: Shown, run_status: succeeded}}, \
             {{name: Failed, run_status: failed}}]\nterminal_states: [Shown, Failed]\n\
             signals: [{signals}]\ntransitions:\n  \
             - {{state: AfterQuery, signal: Ran, next: AfterDocument, action: show}}\n  \
             - {{state: AfterQuery, signal: CommandError, next: Failed}}\n  \
             - {{state: AfterDocument, signal: CommandError, next: Failed}}\ncompose:\n  \
             - {{template: eq.yaml, args: {{next_action: show}}, enter: {{from: Idle, on: Seed, action: show}}, \
             exit: {{Done: AfterQuery, Failed: Failed}}}}\n  \
             - {{template: ed.yaml, args: {{next_action: show}}, enter: {{from: AfterDocument, on: Ran, action: show}}, \
             exit: {{Done: Reranking, Failed: Failed}}}}\n  \
             - {{template: rr.yaml, exit: {{Done: Shown, Failed: Failed}}}}\n"
        )
    }

    #[test]
    fn compose_unnamed_templates() {
        let host = host(SIGNALS);
        let files = [
            ("h.yaml", host.as_str()),
            ("eq.yaml", EMBED_QUERY),
            ("ed.yaml", EMBED_DOCUMENT),
            ("rr.yaml", RERANK),
        ];
        let set = gather("h.yaml", &files);
        let findings: Vec<String> = crate::check::findings(&set)
            .iter()
            .map(|finding| {
                format!(
                    "{} {} {}",
                    finding.statement(),
                    finding.file(),
                    finding.message()
                )
            })
            .collect();
        assert_eq!(
            findings, [""; 0],
            "the templates are judged within their host"
        );
        let Some(document) = set.document("h.yaml") else {
            panic!("the host is in the set");
        };
        let Body::Machine(machine) = &set.assembled(document).body else {
            panic!("the host is a machine");
        };
        let states: Vec<&str> = machine
            .states
            .iter()
            .map(|s| s.value.name.value.as_str())
            .collect();
        let terminal: Vec<&str> = machine
            .terminal_states
            .iter()
            .map(|s| s.value.as_str())
            .collect();
        let transitions: Vec<String> = machine
            .transitions
            .iter()
            .map(|t| {
                format!(
                    "{} -{}-> {}",
                    t.value.state.value, t.value.signal.value, t.value.next.value
                )
            })
            .collect();
        // air-apparent v0.20261203.0's `--dump-config` of the same host, with
        // the templates at agent-core-tools:machines/ (srd023-the-run R12.2).
        let dumped_states = [
            "Idle",
            "AfterQuery",
            "AfterDocument",
            "Shown",
            "Failed",
            "EmbeddingQuery",
            "NormalizingQueryEmbedding",
            "EmbeddingDocument",
            "NormalizingDocumentEmbedding",
            "Reranking",
        ];
        let dumped_transitions = [
            "AfterQuery -Ran-> AfterDocument",
            "AfterQuery -CommandError-> Failed",
            "AfterDocument -CommandError-> Failed",
            "EmbeddingQuery -QueryEmbedded-> NormalizingQueryEmbedding",
            "EmbeddingQuery -ProviderUnauthorized-> Failed",
            "EmbeddingQuery -ProviderThrottled-> Failed",
            "EmbeddingQuery -ProviderUnavailable-> Failed",
            "EmbeddingQuery -ProviderRefused-> Failed",
            "EmbeddingQuery -CommandError-> Failed",
            "NormalizingQueryEmbedding -QueryEmbeddingNormalized-> AfterQuery",
            "NormalizingQueryEmbedding -CommandError-> Failed",
            "Idle -Seed-> EmbeddingQuery",
            "EmbeddingDocument -DocumentEmbedded-> NormalizingDocumentEmbedding",
            "EmbeddingDocument -ProviderUnauthorized-> Failed",
            "EmbeddingDocument -ProviderThrottled-> Failed",
            "EmbeddingDocument -ProviderUnavailable-> Failed",
            "EmbeddingDocument -ProviderRefused-> Failed",
            "EmbeddingDocument -CommandError-> Failed",
            "NormalizingDocumentEmbedding -DocumentEmbeddingNormalized-> Reranking",
            "NormalizingDocumentEmbedding -CommandError-> Failed",
            "AfterDocument -Ran-> EmbeddingDocument",
            "Reranking -Reranked-> Shown",
            "Reranking -ProviderUnauthorized-> Failed",
            "Reranking -ProviderThrottled-> Failed",
            "Reranking -ProviderUnavailable-> Failed",
            "Reranking -ProviderRefused-> Failed",
            "Reranking -CommandError-> Failed",
        ];
        assert_eq!(states, dumped_states);
        assert_eq!(terminal, ["Shown", "Failed"]);
        assert_eq!(transitions, dumped_transitions);
    }

    #[test]
    fn compose_unnamed_refusals() {
        // A template's own final state that `exit` does not map stays, and
        // one without `run_status` is refused on the composed machine.
        let template = "kind: machine\nschema_version: 1\ninitial_state: W\nstates: [W, Done, Gone]\n\
                        terminal_states: [Done, Gone]\ntransitions: [{state: W, signal: S, next: Done}, \
                        {state: W, signal: F, next: Gone}]\n";
        let own = format!(
            "{MACHINE}signals: [S, F, R]\ntransitions: []\n\
             compose: [{{template: t.yaml, enter: {{from: A, on: R, action: go}}, exit: {{Done: B}}}}]\n"
        );
        let files = [("h.yaml", own.as_str()), ("t.yaml", template)];
        assert_eq!(
            found(Statement::Mach012, "h.yaml", &files),
            ["t.yaml 4:19 /states/2"],
            "the unmapped `Gone` lacks `run_status`, and the mapped `Done` is gone"
        );
        assert_eq!(found(Statement::Mach001, "h.yaml", &files), [""; 0]);
        // A host that leaves a signal of the template undeclared.
        let host = host(
            "Seed, Ran, CommandError, QueryEmbedded, QueryEmbeddingNormalized, \
                         ProviderUnauthorized, ProviderThrottled, ProviderUnavailable, \
                         DocumentEmbedded, DocumentEmbeddingNormalized, Reranked",
        );
        let files = [
            ("h.yaml", host.as_str()),
            ("eq.yaml", EMBED_QUERY),
            ("ed.yaml", EMBED_DOCUMENT),
            ("rr.yaml", RERANK),
        ];
        let refused = found(Statement::Mach011, "h.yaml", &files);
        assert_eq!(
            refused.len(),
            3,
            "`ProviderRefused`, once in each template: {refused:?}"
        );
        assert!(refused.iter().all(|at| !at.starts_with("h.yaml")));
        // The same template, checked alone, is judged alone.
        let files = [("t.yaml", template)];
        assert_eq!(
            found(Statement::Mach001, "t.yaml", &files),
            ["t.yaml 1:1 /"]
        );
    }

    #[test]
    fn a_host_names_a_composed_state_by_its_prefix() {
        let template = "kind: machine\nschema_version: 1\nname: t\ninitial_state: Reviewing\n\
                        terminal_states: [Approved]\nstates: [Reviewing, {name: Approved, run_status: succeeded}]\n\
                        signals: [S]\ntransitions: [{state: Reviewing, signal: S, next: Approved}]\n";
        let host = format!(
            "{MACHINE}signals: [R, S]\ntransitions: [{{state: A, signal: S, next: FinalReviewing, action: go}}]\n\
             compose:\n  - {{template: t.yaml, as: Final, enter: {{from: A, on: R}}}}\n"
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

    #[test]
    fn a_templates_fault_is_found_once_and_an_open_name_where_it_is_bound() {
        let template = "kind: machine\nschema_version: 1\nname: t\nparams: [{name: to}]\n\
                        initial_state: M\nterminal_states: [N]\n\
                        states: [M, {name: N, run_status: succeeded}]\nsignals: [S, F]\ntransitions:\n  \
                        - {state: M, signal: S, next: Gone, action: go}\n  \
                        - {state: M, signal: F, next: $param(to), action: go}\n";
        let host = |to: &str| {
            format!(
                "{MACHINE}signals: [S]\ntransitions: []\n\
                 compose: [{{template: t.yaml, as: T, args: {{to: {to}}}, enter: {{from: A, on: S, action: go}}}}]\n"
            )
        };
        let own = "t.yaml 10:33 /transitions/0/next";
        let cases = [
            ("a state of the template", "N", vec![own]),
            (
                "no state of it",
                "Z",
                vec![own, "t.yaml 11:33 /transitions/1/next"],
            ),
        ];
        for (name, to, want) in cases {
            let host = host(to);
            let files = [("h.yaml", host.as_str()), ("t.yaml", template)];
            assert_eq!(
                found(Statement::Mach011, "h.yaml", &files),
                want,
                "case: {name}"
            );
        }
    }
}
