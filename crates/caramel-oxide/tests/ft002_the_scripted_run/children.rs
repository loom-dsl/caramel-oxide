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

//! A machine that runs children: each way a child ends is a transition of the
//! parent's, and the profiles of the children are checked before a run
//! (srd024-the-tool-kinds R4).

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::child::{ChildEnd, ChildError, ChildInput, check_children};
use caramel_oxide::engine::exec::StartError;
use caramel_oxide::engine::{Engine, Outcome, Request};

use crate::helpers::{BUDGET, Played, Scripted, edited, play};

/// One child, and a terminal state for each way its step ends.
const ONE: &str = "  - {state: S0, signal: Seed, next: S1, action: a, label: child}
  - {state: S1, signal: ToolDone, next: Done}
  - {state: S1, signal: ToolFailed, next: Refused}
  - {state: S1, signal: CommandError, next: Failed}
";

/// A budget a child's limit fits in.
const LONG: &str = "budget: {command_timeout: 11m, max_iterations: 20}";

/// Returns the agent whose tool `a` is a child with the `config` given.
fn parent(config: &str) -> Checked<Agent> {
    let child = format!("type: builtin, init: self_invoke, config: {{{config}}},");
    edited(LONG, ONE, ("type: exec, binary: a,", &child))
}

/// Runs the parent of a child whose request is the text `n` of its own, with
/// `end` as the child's.
fn ended(end: ChildEnd) -> Played {
    let config = "profile: ../b/child.yaml, seed: {parameters: {n: $from(seed).n}}";
    let script = [Scripted::new("a", Outcome::Child(end))];
    let played = play(parent(config), Some(r#"{"n": 4}"#), &script);
    let Request::Child(request) = &played.effects[0].request else {
        panic!("{:?} is no child", played.effects);
    };
    assert_eq!(request.profile, "../b/child.yaml");
    let bytes = b"{\"n\":4}".to_vec();
    assert_eq!(request.request, Some(ChildInput::Bytes(bytes)));
    played
}

#[test]
fn each_way_a_child_ends_reaches_the_parents_machine() {
    let output = || b"said\n".to_vec();
    let exited = |status| ChildEnd::Exited {
        status,
        output: output(),
    };
    let missing = ChildEnd::NotStarted(StartError::NotFound {
        program: "gone".to_owned(),
    });
    let unwritten = ChildEnd::NoRequest {
        path: "/t/r.json".to_owned(),
        reason: "permission denied".to_owned(),
    };
    for (end, state, said) in [
        (exited(0), "succeeded in Done after 1", "said\n"),
        (exited(1), "failed in Refused after 1", "said\n"),
        (
            ChildEnd::Broken { output: output() },
            "failed in Refused after 1",
            "said\n",
        ),
        (
            ChildEnd::TimedOut { output: output() },
            "failed in Refused after 1",
            "said\n",
        ),
        (
            ChildEnd::TimedOut { output: Vec::new() },
            "failed in Refused after 1",
            "a: the child ran longer than 10m0s",
        ),
        (
            missing,
            "failed in Refused after 1",
            r#"a: exec: "gone": executable file not found in $PATH"#,
        ),
        (
            unwritten,
            "failed in Failed after 1",
            "a: write seed request: open /t/r.json: permission denied",
        ),
    ] {
        let what = format!("{end:?}");
        let played = ended(end);
        assert_eq!(played.end(), state, "{what}");
        let last = played.finished.last.expect("a last step");
        assert_eq!(String::from_utf8_lossy(&last.output), said, "{what}");
    }
}

#[test]
fn a_request_that_cannot_be_built_starts_no_child() {
    let config = "profile: child.yaml, seed: {parameters: {n: $from(seed).n}}";
    let played = play(parent(config), Some("{}"), &[]);
    assert_eq!(played.end(), "failed in Failed after 1");
    assert!(played.effects.is_empty());
}

/// Checks the children of the parent of `a.yaml`, where each text of `loaded`
/// is the path of a profile and that of its own child, and any other profile is
/// refused.
fn checked(loaded: &[(&str, &str)]) -> (Result<(), ChildError<String>>, Vec<String>) {
    let mut asked = Vec::new();
    let engine = Engine::new(parent("profile: a.yaml"), None).expect("an engine");
    assert_eq!(
        engine.children().into_iter().collect::<Vec<_>>(),
        ["a.yaml"]
    );
    let result = check_children("top.yaml", &engine, |path| {
        asked.push(path.to_owned());
        let found = loaded.iter().find(|(profile, _)| *profile == path);
        let (_, child) = found.ok_or_else(|| format!("{path} is not there"))?;
        Ok(match *child {
            "" => edited(LONG, ONE, ("", "")),
            child => parent(&format!("profile: {child}")),
        })
    });
    (result, asked)
}

#[test]
fn every_child_below_a_run_is_checked_once_before_it() {
    let (result, asked) = checked(&[("a.yaml", "b.yaml"), ("b.yaml", "")]);
    assert_eq!(
        (result, asked.concat()),
        (Ok(()), "a.yamlb.yaml".to_owned())
    );
    let refused = |loaded: &[(&str, &str)]| {
        let (result, _) = checked(loaded);
        result.expect_err("a child is refused")
    };
    assert_eq!(
        refused(&[("a.yaml", "b.yaml")]),
        ChildError::Profile {
            profile: "b.yaml".to_owned(),
            error: "b.yaml is not there".to_owned(),
        }
    );
    for (loaded, line) in [
        (
            [("a.yaml", "top.yaml")].as_slice(),
            "top.yaml starts a.yaml starts top.yaml",
        ),
        (
            &[("a.yaml", "a.yaml")],
            "top.yaml starts a.yaml starts a.yaml",
        ),
        (
            &[("a.yaml", "b.yaml"), ("b.yaml", "a.yaml")],
            "top.yaml starts a.yaml starts b.yaml starts a.yaml",
        ),
    ] {
        let want = format!("a child starts the profile it is a child of: {line}");
        assert_eq!(refused(loaded).to_string(), want);
    }
}

#[test]
fn a_child_the_engine_does_not_run_refuses_its_parent() {
    let engine = Engine::new(parent("profile: a.yaml"), None).expect("an engine");
    let short = "budget: {command_timeout: 10m, max_iterations: 20}";
    let child = "type: builtin, init: self_invoke, config: {profile: b.yaml},";
    let refused = check_children("top.yaml", &engine, |_| {
        Ok::<_, String>(edited(short, ONE, ("type: exec, binary: a,", child)))
    });
    assert_eq!(
        refused.expect_err("the child is refused").to_string(),
        "the profile a.yaml of a child is refused: \
         tool a may take 10m0s, and the command_timeout of 10m0s has to be longer"
    );
}

#[test]
fn a_child_that_no_transition_starts_asks_for_nothing() {
    // The comment has the helper select `b`, which no transition runs, and the
    // budget is too short for a child.
    let transitions = format!("{ONE}  # b\n");
    let child = "type: builtin, init: self_invoke, config: {profile: b.yaml},";
    let agent = edited(BUDGET, &transitions, ("type: exec, binary: b,", child));
    assert_eq!(agent.get().children.len(), 1);
    let engine = Engine::new(agent, None).expect("the engine runs the agent");
    assert!(engine.children().is_empty());
}
