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

//! `for_each` over small machines: its elements, its failure policies, and its
//! join (srd023-the-run R6).

use std::time::Duration;

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::{Engine, Outcome, Request, Step};

use super::helpers::{BUDGET, Scripted, exit, play, refused, small};

/// A step that publishes a list, the loop over it, and the end its join leads
/// to. `EACH` stands for what a test is of.
const MACHINE: &str = "  - {state: S0, signal: Seed, next: S1, action: list, label: l}
  - {state: S0, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
  - {state: S1, signal: ToolDone, next: J, label: each, EACH}
  - {state: J, signal: All, next: Done}
  - {state: J, signal: None, next: Done}
  - {state: J, signal: Part, next: Refused}
  - {state: J, signal: Bad, next: Refused}
  - {state: J, signal: CommandError, next: Failed}
";

/// The join of each loop here.
const JOIN: &str = "join: {next: J, label: joined, \
                    signals: {all_success: All, failed: Bad, empty: None, partial: Part}}";

/// The first steps of a script whose list has `count` elements.
fn list(count: usize) -> Scripted {
    let items: Vec<String> = (1..=count)
        .map(|n| {
            format!(
                r#"{{"op": "{}", "n": "{n}"}}"#,
                if n == 2 { "y" } else { "x" }
            )
        })
        .collect();
    exit("list", 0, &format!(r#"{{"l": [{}]}}"#, items.join(", ")))
}

/// Returns the agent of a machine whose loop has the `signals` lists given, and
/// runs `item`.
fn each(failure: &str, signals: &str) -> Checked<Agent> {
    let each = format!(
        "action: item, for_each: {{items: $from(l).l, as: it, mode: sequential, \
         failure: {failure}, {signals}, {JOIN}}}"
    );
    small(BUDGET, &MACHINE.replace("EACH", &each))
}

/// The policy most words have.
fn fail_fast() -> Checked<Agent> {
    each(
        "fail_fast",
        "continue_on: [ToolDone], abort_on: [ToolFailed, Skip, CommandError]",
    )
}

#[test]
fn no_element_runs_no_step_and_the_join_raises_empty() {
    let played = play(fail_fast(), None, &[list(0)]);
    assert_eq!(played.end(), "succeeded in Done after 2");
    assert_eq!(
        played.path(),
        ["S0-Seed->S1", "S1-ToolDone->J", "J-None->Done"]
    );
    let last = played.finished.last.expect("the join is a step");
    assert_eq!(last.tool, "for_each.join");
    assert_eq!(
        String::from_utf8_lossy(&last.output),
        r#"{"failed":0,"items":[],"policy":"fail_fast","succeeded":0}"#
    );
}

// agent-kernel v0.20261203.0 logged `S0-Seed->J` for an empty array, and
// `S0-Seed->S2` for one with elements and for what was no array, where `S2` is
// the transition's own next state and `J` the join's.
#[test]
fn a_loop_enters_its_own_next_state_unless_it_joins_at_once() {
    let none = ["S0-Seed->S1", "S1-ToolDone->J", "J-None->Done"];
    let one = ["S0-Seed->S1", "S1-ToolDone->S2", "J-All->Done"];
    let unread = ["S0-Seed->S1", "S1-ToolDone->S2", "S2-CommandError->Failed"];
    for (items, script, path) in [
        ("l", vec![list(0)], none),
        ("l", vec![list(1), exit("item", 0, "")], one),
        ("o", vec![list(1)], unread),
    ] {
        let each = format!(
            "next: S2, label: each, action: item, for_each: {{items: $from(l).{items}, as: it, \
             mode: sequential, failure: fail_fast, continue_on: [ToolDone], \
             abort_on: [ToolFailed, Skip, CommandError], {JOIN}}}"
        );
        let transitions = format!(
            "{}  - {{state: S2, signal: CommandError, next: Failed}}\n  \
             - {{state: S2, signal: BudgetExhausted, next: Spent}}\n",
            MACHINE.replace("next: J, label: each, EACH", &each)
        );
        let played = play(small(BUDGET, &transitions), None, &script);
        assert_eq!(played.path(), path);
    }
}

#[test]
fn one_element_runs_the_tool_once_with_the_element_as_its_input() {
    let played = play(fail_fast(), None, &[list(1), exit("item", 0, "one\n")]);
    assert_eq!(played.end(), "succeeded in Done after 3");
    let Request::Exec(request) = &played.effects[1].request else {
        panic!("item runs a program");
    };
    assert_eq!(request.arguments, [b"1"]);
    let last = played.finished.last.expect("the join is a step");
    assert_eq!(
        String::from_utf8_lossy(&last.output),
        concat!(
            r#"{"failed":0,"items":[{"index":0,"input":{"n":"1","op":"x"},"command_name":"item","#,
            r#""result":{"signal":"ToolDone","output":"one","#,
            r#""cost":{"duration":1500000,"tokens_in":0,"tokens_out":0,"dollars":0},"#,
            r#""redaction_version":1,"redaction_status":"applied"}}],"#,
            r#""policy":"fail_fast","succeeded":1}"#
        )
    );
}

#[test]
fn several_elements_run_in_their_order_and_are_one_transition() {
    let script = [
        list(3),
        exit("item", 0, ""),
        exit("item", 0, ""),
        exit("item", 0, ""),
    ];
    let played = play(fail_fast(), None, &script);
    assert_eq!(played.end(), "succeeded in Done after 5");
    insta::assert_snapshot!(played.record);
}

#[test]
fn the_lists_of_signals_and_the_policy_decide_the_join() {
    let lists = "continue_on: [ToolDone], fail_on: [ToolFailed, Skip], abort_on: [CommandError]";
    let skips =
        "continue_on: [ToolDone, Skip], fail_on: [ToolFailed], abort_on: [Skip, CommandError]";
    let fast = "continue_on: [ToolDone], abort_on: [ToolFailed, Skip, CommandError]";
    // The statuses 0, 1, and 2 give ToolDone, ToolFailed, and Skip, and another
    // one CommandError. A run stops at the last status that stands here.
    for (failure, signals, statuses, join, failed) in [
        ("fail_fast", fast, vec![0, 0, 0], "All", 0),
        ("fail_fast", fast, vec![0, 1], "Bad", 1),
        ("fail_fast", fast, vec![2], "Bad", 1),
        ("collect_all", lists, vec![0, 0, 0], "All", 0),
        ("collect_all", lists, vec![1, 0, 2], "Part", 2),
        ("collect_all", lists, vec![1, 1, 1], "Bad", 3),
        // A loop that is ended early fails, whatever succeeded before.
        ("collect_all", lists, vec![0, 3], "Bad", 1),
        // A signal that counts as done and ends the loop is no failure.
        ("collect_all", skips, vec![0, 2], "All", 0),
        ("collect_all", skips, vec![1, 2], "Bad", 1),
    ] {
        let mut script = vec![list(3)];
        script.extend(statuses.iter().map(|status| exit("item", *status, "")));
        let played = play(each(failure, signals), None, &script);
        let last = played.finished.last.expect("the join is a step");
        assert_eq!(last.signal, join, "{failure}, {signals}: {statuses:?}");
        let count = format!(r#"{{"failed":{failed},"#);
        let output = String::from_utf8_lossy(&last.output);
        assert!(output.starts_with(&count), "{output}");
        let succeeded = format!(r#""succeeded":{}}}"#, statuses.len() - failed);
        assert!(output.ends_with(&succeeded), "{output}");
    }
}

#[test]
fn an_element_names_the_tool_that_runs_for_it() {
    let dispatch = format!(
        "for_each: {{items: $from(l).l, as: it, mode: sequential, failure: fail_fast, \
         dispatch: {{field: op, actions: {{x: item, y: other}}}}, continue_on: [ToolDone], \
         abort_on: [ToolFailed, Skip, CommandError], {JOIN}}}"
    );
    let agent = small(BUDGET, &MACHINE.replace("EACH", &dispatch));
    let script = [
        list(3),
        exit("item", 0, ""),
        exit("other", 0, ""),
        exit("item", 1, ""),
    ];
    let played = play(agent, None, &script);
    assert_eq!(played.end(), "failed in Refused after 5");
    insta::assert_snapshot!(played.record);
}

#[test]
fn an_element_that_is_no_object_is_bound_as_the_field_value() {
    let scalar = format!(
        "action: scalar, for_each: {{items: $from(l).m, as: it, mode: sequential, \
         failure: fail_fast, continue_on: [ToolDone], abort_on: [ToolFailed, Skip, CommandError], {JOIN}}}"
    );
    let agent = small(BUDGET, &MACHINE.replace("EACH", &scalar));
    let script = [
        exit("list", 0, r#"{"l": [], "m": ["one"]}"#),
        exit("scalar", 0, ""),
    ];
    let played = play(agent.clone(), None, &script);
    let Request::Exec(request) = &played.effects[1].request else {
        panic!("scalar runs a program");
    };
    assert_eq!(request.arguments, [b"one"]);

    // Without the array there is no element and no join.
    let played = play(agent, None, &[exit("list", 0, r#"{"l": []}"#)]);
    assert_eq!(played.end(), "failed in Failed after 2");
    assert_eq!(
        played.notes(),
        [
            r#"for_each failed: for_each items: selector "$from(l).m": path "m" not found in step "l" output"#
        ]
    );
}

#[test]
fn a_spent_budget_ends_a_loop_without_its_join() {
    let signals = "continue_on: [ToolDone], abort_on: [ToolFailed, Skip, CommandError]";
    let each = format!(
        "action: item, for_each: {{items: $from(l).l, as: it, mode: sequential, \
         failure: fail_fast, {signals}, {JOIN}}}"
    );
    let transitions = format!(
        "{}  - {{state: J, signal: BudgetExhausted, next: Spent}}\n",
        MACHINE.replace("EACH", &each)
    );
    for (most, steps, tool) in [(3, 2, "item"), (4, 3, "item"), (5, 3, "for_each.join")] {
        let budget = format!("budget: {{command_timeout: 1m, max_iterations: {most}}}");
        let mut script = vec![list(3)];
        script.extend((0..steps).map(|_| exit("item", 0, "")));
        let played = play(small(&budget, &transitions), None, &script);
        assert_eq!(
            played.end(),
            format!("budget_exceeded in Spent after {most}")
        );
        assert_eq!(played.finished.last.expect("a step").tool, tool);
    }
}

#[test]
fn the_marks_of_a_loop_are_of_its_first_step() {
    let each = format!(
        "summary: true, report_output: $.s, action: item, for_each: {{items: $from(l).l, as: it, \
         mode: sequential, failure: fail_fast, continue_on: [ToolDone], \
         abort_on: [ToolFailed, Skip, CommandError], {JOIN}}}"
    );
    let agent = small(BUDGET, &MACHINE.replace("EACH", &each));
    let script = [
        list(2),
        exit("item", 0, r#"{"s": "first"}"#),
        exit("item", 0, r#"{"s": "second"}"#),
    ];
    let played = play(agent.clone(), None, &script);
    assert_eq!(played.report(), "{\"s\": \"first\"}\n");
    assert_eq!(played.notes(), ["each s: first"]);
    let played = play(agent, None, &[list(0)]);
    assert!(played.report().contains(r#""policy":"fail_fast""#));
}

#[test]
fn a_run_is_cancelled_in_a_loop() {
    let mut engine = Engine::new(fail_fast(), None).expect("an engine");
    let Step::Effect(effect) = engine.next_step() else {
        panic!("the run waits for the list");
    };
    let outcome = Outcome::Raised {
        signal: "ToolDone".to_owned(),
        output: br#"{"l": [{"op": "x", "n": "1"}, {"op": "x", "n": "2"}]}"#.to_vec(),
    };
    let given = engine.resume(effect.id, outcome, Duration::ZERO);
    given.expect("an outcome");
    assert!(matches!(engine.next_step(), Step::Effect(_)));
    let finished = engine.cancel();
    assert_eq!((&*finished.state, finished.iterations), ("J", 2));
    assert_eq!(
        finished.notes[0].to_string(),
        "item failed: cancelled: item"
    );
}

#[test]
fn a_loop_the_engine_does_not_run_is_refused() {
    let dispatch = "dispatch: {field: op, actions: {x: item, y: other}}";
    for (action, more, part) in [
        (
            "action: item, ",
            "mode: parallel, max_concurrency: 2",
            "for_each with mode parallel",
        ),
        (
            "action: item, ",
            "mode: sequential, body: $from(it).n",
            "for_each with body",
        ),
        (
            "",
            &format!(
                "mode: sequential, {dispatch}, \
                 order: {{precedes: [{{before: x, after: y}}], refused: Bad}}"
            ),
            "for_each with order",
        ),
    ] {
        let each = format!(
            "{action}for_each: {{items: $from(l).l, as: it, {more}, failure: fail_fast, \
             continue_on: [ToolDone], abort_on: [ToolFailed, Skip, CommandError], {JOIN}}}"
        );
        let agent = small(BUDGET, &MACHINE.replace("EACH", &each));
        let reason = format!("the engine does not run {part}");
        assert_eq!(refused(agent).to_string(), reason);
    }
}
