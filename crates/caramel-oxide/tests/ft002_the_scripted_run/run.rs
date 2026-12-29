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

//! The loop over small machines: the exchange with a host, the messages, the
//! limits, the summary, the reported fields, and the ends (srd023-the-run R2 to
//! R5, and R7).

use std::time::Duration;

use caramel_oxide::engine::exec::ExecEnd;
use caramel_oxide::engine::{Engine, Outcome, Request, ResumeError, Step};

use super::helpers::{BUDGET, edited, exit, play, raised, refused, small};

/// Two steps, and a transition for each signal they end with.
const TWO: &str = "  - {state: S0, signal: Seed, next: S1, action: a, label: one}
  - {state: S0, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolDone, next: S2, action: b}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
  - {state: S2, signal: ToolDone, next: Done}
  - {state: S2, signal: ToolFailed, next: Refused}
  - {state: S2, signal: CommandError, next: Failed}
";

/// A step that is repeated until it fails.
const LOOP: &str = "  - {state: S0, signal: Seed, next: S1, action: a}
  - {state: S0, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolDone, next: S1, action: a, summary: true}
  - {state: S1, signal: ToolFailed, next: Done}
  - {state: S1, signal: CommandError, next: Failed}
";

/// A step that publishes a list, and one that reads it.
const LIST: &str = "  - {state: S0, signal: Seed, next: S1, action: list, label: l}
  - {state: S0, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolDone, next: S2, action: needs, summary: true}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
  - {state: S2, signal: ToolDone, next: Done}
  - {state: S2, signal: ToolFailed, next: Refused}
  - {state: S2, signal: CommandError, next: Failed}
";

#[test]
fn a_run_takes_the_transition_of_each_signal_to_a_terminal_state() {
    for (script, end, path) in [
        (
            vec![exit("a", 0, ""), exit("b", 0, "")],
            "succeeded in Done after 2",
            "S0-Seed->S1 S1-ToolDone->S2 S2-ToolDone->Done",
        ),
        (
            vec![exit("a", 0, ""), exit("b", 1, "")],
            "failed in Refused after 2",
            "S0-Seed->S1 S1-ToolDone->S2 S2-ToolFailed->Refused",
        ),
        (
            vec![raised("a", "CommandError", "no")],
            "failed in Failed after 1",
            "S0-Seed->S1 S1-CommandError->Failed",
        ),
    ] {
        let played = play(small(BUDGET, TWO), None, &script);
        assert_eq!(played.end(), end);
        assert_eq!(played.path().join(" "), path);
        assert_eq!(played.report(), "", "nothing is marked as the summary");
    }
}

#[test]
fn a_signal_without_a_transition_ends_the_run_as_failed_where_it_is() {
    let played = play(small(BUDGET, TWO), None, &[raised("a", "Skip", "what")]);
    assert_eq!(played.end(), "failed in S1 after 1");
    assert_eq!(played.path(), ["S0-Seed->S1"]);
    let last = played.finished.last.expect("a step ran");
    assert_eq!(
        (&*last.tool, &*last.state, &*last.signal, &*last.next),
        ("a", "S0", "Skip", "S1")
    );
    assert_eq!(last.output, b"what");
}

#[test]
fn an_effect_is_the_same_until_its_outcome_comes() {
    let mut engine = Engine::new(small(BUDGET, TWO), None).expect("an engine");
    let Step::Effect(first) = engine.next_step() else {
        panic!("the run waits for a step");
    };
    assert_eq!(first.tool, "a");
    assert_eq!(first.limit, Duration::from_secs(90));
    assert!(matches!(&first.request, Request::Exec(request) if request.program == "a"));
    assert_eq!(engine.next_step(), Step::Effect(first.clone()));

    let done = || {
        Outcome::Exec(ExecEnd::Exited {
            status: 0,
            output: Vec::new(),
        })
    };
    assert_eq!(engine.resume(first.id, done(), Duration::ZERO), Ok(()));
    let Step::Effect(second) = engine.next_step() else {
        panic!("the run waits for another step");
    };
    assert_eq!(second.tool, "b");
    assert_eq!(
        engine.resume(first.id, done(), Duration::ZERO),
        Err(ResumeError::NotWaiting(first.id)),
        "an outcome is taken once"
    );
    assert_eq!(engine.next_step(), Step::Effect(second.clone()));

    assert_eq!(engine.resume(second.id, done(), Duration::ZERO), Ok(()));
    let end = engine.next_step();
    assert!(matches!(end, Step::Finished(_)));
    assert_eq!(engine.next_step(), end);
    assert_eq!(
        engine.resume(second.id, done(), Duration::ZERO),
        Err(ResumeError::NotWaiting(second.id))
    );
}

#[test]
fn the_record_is_whole_at_every_pause() {
    let agent = small(BUDGET, TWO);
    let whole = play(agent.clone(), None, &[exit("a", 0, ""), exit("b", 0, "")]).record;
    let mut engine = Engine::new(agent, None).expect("an engine");
    let mut pauses = Vec::new();
    while let Step::Effect(effect) = engine.next_step() {
        let record = engine.record().to_string();
        assert!(whole.starts_with(&record), "{record}");
        pauses.push(record.lines().count());
        let outcome = Outcome::Raised {
            signal: "ToolDone".to_owned(),
            output: Vec::new(),
        };
        let given = engine.resume(effect.id, outcome, Duration::ZERO);
        given.expect("an outcome");
    }
    assert_eq!(pauses, [1, 3]);
    assert_eq!(engine.record().to_string(), whole);
}

#[test]
fn a_spent_budget_raises_budget_exhausted_in_place_of_the_signal() {
    let spent = "  - {state: S1, signal: BudgetExhausted, next: Spent}\n";
    let says = "  - {state: S1, signal: BudgetExhausted, next: Spent, action: b, label: late}\n";
    for (more, most, steps, end) in [
        // The last step's own signal is lost, as the machine says nothing more.
        ("", 3, vec!["a", "a", "a"], "failed in S1 after 3"),
        (
            spent,
            3,
            vec!["a", "a", "a"],
            "budget_exceeded in Spent after 3",
        ),
        // The action of that transition runs, past the most iterations.
        (
            says,
            2,
            vec!["a", "a", "b"],
            "budget_exceeded in Spent after 3",
        ),
    ] {
        let budget = format!("budget: {{command_timeout: 1m, max_iterations: {most}}}");
        let script: Vec<_> = steps.iter().map(|tool| exit(tool, 0, "")).collect();
        let played = play(small(&budget, &format!("{LOOP}{more}")), None, &script);
        assert_eq!(played.end(), end);
    }
    // A run that ends with its last iteration has the status of its state.
    let ends = "  - {state: S0, signal: Seed, next: Done, action: a}\n";
    let budget = "budget: {command_timeout: 1m, max_iterations: 1}";
    let played = play(small(budget, ends), None, &[exit("a", 1, "")]);
    assert_eq!(played.end(), "succeeded in Done after 1");
}

#[test]
fn a_message_that_does_not_fit_its_type_is_a_command_error() {
    for (output, reason) in [
        (r#"{"s": "t"}"#, "l is required and missing"),
        (r#"{"l": [{"op": "z"}]}"#, "l.0.op is z, not one of [x y]"),
        (
            r#"{"l": [], "n": 1.5}"#,
            "n is number where integer is expected",
        ),
        (r"[]", "the value is array where object is expected"),
    ] {
        let played = play(small(BUDGET, LIST), None, &[exit("list", 0, output)]);
        assert_eq!(played.end(), "failed in Failed after 1", "{output}");
        let said = format!(
            "list failed: tool list sent a ToolDone message that does not conform to its type: {reason}"
        );
        assert_eq!(played.notes(), [said]);
    }
}

#[test]
fn a_tool_without_a_field_it_requires_does_not_run() {
    let transitions = LIST.replace("action: list, label: l", "action: a");
    let played = play(
        small(BUDGET, &transitions),
        None,
        &[exit("a", 0, r#"{"l": []}"#)],
    );
    assert_eq!(played.end(), "failed in Failed after 2");
    assert_eq!(
        played.report(),
        "tool needs receives a ToolDone message that does not fit its input: s is required and missing (R-TOOL-003)\n"
    );
    let played = play(
        small(BUDGET, LIST),
        None,
        &[
            exit("list", 0, r#"{"s": "t", "l": []}"#),
            exit("needs", 0, ""),
        ],
    );
    let Request::Exec(request) = &played.effects[1].request else {
        panic!("needs runs a program");
    };
    assert_eq!(request.arguments, [b"t"]);
}

#[test]
fn the_summary_is_the_output_of_the_marked_step_that_ended_last() {
    let marked = TWO.replace("label: one", "label: one, summary: true");
    let both = marked.replace("action: b", "action: b, summary: true");
    let signal = format!("{BUDGET}\nsummary_signal: ToolDone");
    for (fields, transitions, status, report) in [
        (BUDGET, TWO, 0, ""),
        (BUDGET, &*marked, 0, "A\n"),
        (BUDGET, &*both, 0, "B\n"),
        (BUDGET, &*both, 1, "B\n"),
        (&*signal, TWO, 0, "B\n"),
        (&*signal, TWO, 1, "A\n"),
    ] {
        let script = [exit("a", 0, "A\n"), exit("b", status, "B\n")];
        let played = play(small(fields, transitions), None, &script);
        assert_eq!(played.report(), report, "{fields}\n{transitions}");
    }
}

#[test]
fn a_transition_reports_a_text_a_number_or_a_truth_of_its_step() {
    for (path, line) in [
        ("$.s", Some("l $.s: t")),
        ("$.n", Some("l $.n: 12")),
        ("$.ok", Some("l $.ok: false")),
        ("$.l", None),
        ("$.l.0.op", Some("l $.l.0.op: x")),
        ("$.none", None),
    ] {
        let report = format!("label: l, report_output: {path}");
        let transitions = LIST.replace("label: l", &report);
        let output = r#"{"l": [{"op": "x"}], "s": "t", "n": 12, "ok": false}"#;
        let script = [exit("list", 0, output), exit("needs", 0, "")];
        let played = play(small(BUDGET, &transitions), None, &script);
        let line = line.map(|line| line.replace("$.", ""));
        assert_eq!(played.notes(), Vec::from_iter(line), "{path}");
    }
}

#[test]
fn a_cancelled_run_ends_where_it_is_with_its_step_failed() {
    let marked = TWO.replace("action: b", "action: b, summary: true");
    let mut engine = Engine::new(small(BUDGET, &marked), None).expect("an engine");
    let Step::Effect(effect) = engine.next_step() else {
        panic!("the run waits for a step");
    };
    let outcome = Outcome::Raised {
        signal: "ToolDone".to_owned(),
        output: Vec::new(),
    };
    let given = engine.resume(effect.id, outcome, Duration::ZERO);
    given.expect("an outcome");
    let Step::Effect(effect) = engine.next_step() else {
        panic!("the run waits for another step");
    };
    let finished = engine.cancel();
    assert_eq!(finished.status.to_string(), "cancelled");
    assert_eq!((&*finished.state, finished.iterations), ("S2", 2));
    assert_eq!(finished.report(), b"cancelled: b\n");
    assert_eq!(finished.notes[0].to_string(), "b failed: cancelled: b");
    insta::assert_snapshot!(engine.record());
    assert_eq!(engine.next_step(), Step::Finished(finished.clone()));
    assert_eq!(engine.cancel(), finished, "a run ends once");
    let late = Outcome::Raised {
        signal: "ToolDone".to_owned(),
        output: Vec::new(),
    };
    assert_eq!(
        engine.resume(effect.id, late, Duration::ZERO),
        Err(ResumeError::NotWaiting(effect.id))
    );
}

#[test]
fn a_run_cancelled_before_its_first_step_has_none() {
    let mut engine = Engine::new(small(BUDGET, TWO), None).expect("an engine");
    let finished = engine.cancel();
    assert_eq!((&*finished.state, finished.iterations), ("S0", 0));
    assert_eq!(finished.last, None);
}

#[test]
fn the_request_is_the_step_seed() {
    let transitions = "  - {state: S0, signal: Seed, next: S1, action: needs}
  - {state: S0, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolDone, next: Done}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
";
    let agent = small(BUDGET, transitions);
    let request = r#"{"s": "from the request"}"#;
    let played = play(agent.clone(), Some(request), &[exit("needs", 0, "")]);
    assert_eq!(played.end(), "succeeded in Done after 1");
    let played = play(agent, Some(r#"{"s": 4}"#), &[]);
    assert_eq!(
        played.notes(),
        [
            "needs failed: tool needs receives a Seed message that does not fit its input: s is integer where string is expected (R-TOOL-003)"
        ]
    );
}

#[test]
fn max_duration_refusals() {
    let budget = |most: &str| {
        format!("budget: {{command_timeout: 1m, max_iterations: 9, max_duration: {most}}}")
    };
    let refusal = "the machine's budget has no max_duration that bounds a run";
    for most in ["soon", "2", "0s", "-1s", "''", "1d"] {
        let refused = refused(small(&budget(most), TWO));
        assert_eq!(refused.to_string(), refusal, "{most}");
    }
    for (most, bound) in [
        ("1.5s", Duration::from_millis(1500)),
        ("1s500ms", Duration::from_millis(1500)),
        ("45m0s", Duration::from_mins(45)),
    ] {
        let engine = Engine::new(small(&budget(most), TWO), None).expect("the engine runs it");
        assert_eq!(engine.max_duration(), Some(bound), "{most}");
    }
    // A machine without it has no such bound.
    let engine = Engine::new(small(BUDGET, TWO), None).expect("the engine runs it");
    assert_eq!(engine.max_duration(), None);
}

#[test]
fn what_the_engine_does_not_run_is_refused_before_a_run() {
    let timeout =
        |timeout: &str| format!("budget: {{command_timeout: {timeout}, max_iterations: 9}}");
    let no_timeout = "the machine's budget has no command_timeout that bounds a run";
    let no_iterations = "the machine's budget has no max_iterations that bounds a run";
    for (fields, reason) in [
        ("", no_iterations),
        ("budget: {command_timeout: 1m}", no_iterations),
        (
            "budget: {command_timeout: 1m, max_iterations: 0}",
            no_iterations,
        ),
        ("budget: {max_iterations: 9}", no_timeout),
        (&timeout("90"), no_timeout),
        (&timeout("0s"), no_timeout),
        (&timeout("1d"), no_timeout),
        (
            "budget: {command_timeout: 1m, max_iterations: 9}\non_failure: {rollback: true}",
            "the engine does not run on_failure with rollback",
        ),
    ] {
        assert_eq!(refused(small(fields, TWO)).to_string(), reason, "{fields}");
    }
    let part = |part: &str| format!("the engine does not run {part}");
    let report = "the transition of S0 on Seed has a report_output that is no $.path selector";
    for (from, to, reason) in [
        ("label: one", "report_output: s", report.to_owned()),
        (
            "label: one",
            "report_output: $from(one).s",
            report.to_owned(),
        ),
        (
            "run_status: budget_exceeded",
            "run_status: suspended",
            part("a run_status that is none of succeeded, failed, budget_exceeded, and cancelled"),
        ),
        (
            "tools: [selection.yaml]",
            "tools: [selection.yaml]\naction_channels: [{action: a, transport: function}]",
            part("an action that action_channels moves to a channel"),
        ),
        (
            "action: b",
            "action: gone",
            "the machine's action gone is no tool of the profile".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: builtin, init: read_file, config: {root: .},",
            "tool b is a builtin \"read_file\", which the engine does not have".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: builtin, init: value_predicate, config: {left: x, op: eq},",
            "tool b: operator \"eq\" needs a right operand".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: builtin, init: compose, config: {inputs: {}},",
            "tool b: ".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: builtin, init: self_invoke, config: {seed: {}},",
            "tool b: config field \"profile\" is missing, empty, or of another type".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: builtin, init: self_invoke, config: {profile: child.yaml},",
            "tool b may take 10m0s, and the command_timeout of 1m30s has to be longer".to_owned(),
        ),
        (
            "type: exec, binary: b,",
            "type: exec, binary: b, argv: [{field: zz}],",
            "tool b: ".to_owned(),
        ),
    ] {
        let refused = refused(edited(BUDGET, TWO, (from, to))).to_string();
        assert!(refused.starts_with(&reason), "{to}: {refused}");
    }
    let expects = (
        "label: l}",
        "expect: {where: {s: {enum: [t]}}, otherwise: {signal: Skip}}}\n  \
         - {state: S1, signal: Skip, next: Refused}",
    );
    assert_eq!(
        refused(edited(BUDGET, LIST, expects)).to_string(),
        part("a transition with expect")
    );
}
