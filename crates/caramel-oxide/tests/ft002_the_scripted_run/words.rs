// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Words of the vendored sdlc-manager release, run to each terminal state that
//! a result leads to (st022-the-engine-loop AC1). `backlog-template` is one step
//! that runs a program. `recur` compares values between its steps, sends REST
//! requests, and runs a child for each element of a list. `goals-push` has two
//! lists, whose elements name the tool that runs for them.

use super::helpers::{Played, Scripted, exit, play, raised, word};

/// The requests of `recur` and `goals-push`.
const ISSUE: &str = r#"{"project": "o/r", "issue": "4"}"#;
const PLAN: &str = r#"{"release": "r1", "plan": "plan.json"}"#;

/// An answer of GitHub, as a REST tool publishes it.
const ANSWER: &str = r#"{"operation": "x", "status": 200, "mapped": {"state": "open"}}"#;

fn backlog_template(result: Scripted) -> Played {
    play(
        word("backlog-template"),
        Some(r#"{"kind": "story"}"#),
        &[result],
    )
}

#[test]
fn backlog_template_ends_in_done_with_the_template() {
    let template = r#"{"kind": "story", "form": "md", "document": "---\n"}"#;
    let played = backlog_template(exit("backlog_template", 0, template));
    assert_eq!(played.end(), "succeeded in Done after 1");
    assert_eq!(played.report(), format!("{template}\n"));
    insta::assert_snapshot!(played.record);
}

#[test]
fn backlog_template_ends_in_refused_with_the_reason() {
    let played = backlog_template(exit("backlog_template", 1, "no template for novel\n"));
    assert_eq!(played.end(), "failed in Refused after 1");
    assert_eq!(played.report(), "no template for novel\n");
}

#[test]
fn backlog_template_ends_in_failed_on_an_output_of_another_type() {
    let played = backlog_template(exit("backlog_template", 0, r#"{"kind": "story"}"#));
    assert_eq!(played.end(), "failed in Failed after 1");
    assert_eq!(
        played.notes(),
        [
            "backlog_template failed: tool backlog_template sent a ToolDone message that does not conform to its type: document is required and missing"
        ]
    );
}

/// The steps of `recur` up to the one that looks for the next instance, whose
/// output is `found`.
fn recur_until_found(found: &str) -> Vec<Scripted> {
    vec![
        exit(
            "read_request",
            0,
            r#"{"project": "o/r", "owner": "o", "name": "r", "issue": "4", "branch_project": "o/r"}"#,
        ),
        exit("recur_ask", 0, r#"{"due": "", "summary": ""}"#),
        raised("github_get_issue", "GitHubRead", ANSWER),
        exit(
            "recur_plan",
            0,
            r#"{"due": "2026-12-10", "marker": "m", "title": "t", "next_body": "b", "labels": [], "milestone_number": null, "note": "n", "search": "s", "search_filter": "f"}"#,
        ),
        exit("find_next", 0, found),
    ]
}

#[test]
fn recur_ends_in_done_with_the_next_instance_linted() {
    let mut script = recur_until_found("");
    script.extend([
        raised("github_create_comment", "GitHubCreated", ANSWER),
        raised("github_close_issue", "GitHubWritten", ANSWER),
        raised("github_create_issue", "GitHubCreated", ANSWER),
        exit(
            "recur_lint_targets",
            0,
            r#"{"report": {}, "filed": [{"project": "o/r", "issue": "5", "control": "", "ref": "", "system": "", "path": []}]}"#,
        ),
        raised("lint_filed", "ToolDone", "admitted\n"),
        exit("lint_report", 0, r#"{"mapped": {"number": 5}}"#),
    ]);
    let played = play(word("recur"), Some(ISSUE), &script);
    assert_eq!(played.end(), "succeeded in Done after 14");
    assert_eq!(played.report(), "{\"mapped\": {\"number\": 5}}\n");
    insta::assert_snapshot!(played.record);
}

#[test]
fn recur_ends_in_done_with_the_instance_it_finds() {
    let played = play(word("recur"), Some(ISSUE), &recur_until_found("5\n"));
    assert_eq!(played.end(), "succeeded in Done after 6");
}

#[test]
fn recur_ends_in_refused_without_a_due_date() {
    let mut script = recur_until_found("");
    script.truncate(3);
    script.push(exit("recur_plan", 1, "no due date\n"));
    let played = play(word("recur"), Some(ISSUE), &script);
    assert_eq!(played.end(), "failed in Refused after 4");
}

#[test]
fn recur_ends_in_failed_when_github_does() {
    let mut script = recur_until_found("");
    script.truncate(2);
    script.push(raised("github_get_issue", "GitHubUnavailable", ANSWER));
    let played = play(word("recur"), Some(ISSUE), &script);
    assert_eq!(played.end(), "failed in Failed after 3");
}

/// The control files of a program that has none.
const CONTROL: &str = r#"{"control": "", "ref": "", "system": "", "group": "", "planes": [], "types": [], "kinds": [], "require_ac": [], "rules": null, "require_milestone": false, "management_filers": [], "triage_label": "", "components_read": false, "components": [], "subsystems": []}"#;

/// The steps of `goals-push` up to its writes, which are `ops`.
fn goals_push_until(ops: &str) -> Vec<Scripted> {
    vec![
        exit(
            "plan_request",
            0,
            r#"{"artifact": "", "system": "", "control": "", "ref": "", "rollup": "", "aggregate": "", "velocity": "", "today": ""}"#,
        ),
        exit("read_control", 0, CONTROL),
        exit("goals_sources", 0, "{}"),
        exit("goals_forge", 0, "{}"),
        exit("goals_push", 0, &format!(r#"{{"ops": [{ops}]}}"#)),
    ]
}

/// A Sprint Goal to file, with each field its child's request takes, and one to
/// update.
const WRITES: &str = r#"{"op": "file", "owner": "o", "repo": "r", "project": "o/r", "title": "t", "text": "b", "labels": [], "milestone": "", "due": "", "control": "", "ref": "", "system": ""}, {"op": "update", "owner": "o", "repo": "r", "issue": "7", "issue_body": "b"}"#;

/// The comment of a planned event.
const EVENT: &str =
    r#"{"ops": [{"op": "comment", "owner": "o", "repo": "r", "issue": "7", "comment_body": "c"}]}"#;

#[test]
fn goals_push_ends_in_done_with_its_report() {
    let mut script = goals_push_until(WRITES);
    script.extend([
        raised("plan_file", "ToolDone", r#"{"number": 8}"#),
        raised("github_update_issue_body", "GitHubWritten", ANSWER),
        exit("goals_events", 0, EVENT),
        raised("github_create_comment", "GitHubCreated", ANSWER),
        exit("goals_report", 0, r#"{"status": "pushed"}"#),
    ]);
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "succeeded in Done after 12");
    assert_eq!(played.report(), "{\"status\": \"pushed\"}\n");
    insta::assert_snapshot!(played.record);
}

#[test]
fn goals_push_ends_in_refused_when_the_plan_is_of_another_release() {
    let mut script = goals_push_until("");
    script.truncate(4);
    script.push(exit("goals_push", 1, "the plan is for r0\n"));
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Refused after 5");
}

#[test]
fn goals_push_ends_in_unfiled_at_the_first_write_that_is_refused() {
    let mut script = goals_push_until(WRITES);
    script.push(raised("plan_file", "ToolFailed", "not admitted\n"));
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Unfiled after 7");
}

#[test]
fn goals_push_ends_in_unposted_when_an_event_is_refused() {
    let mut script = goals_push_until("");
    script.extend([
        exit("goals_events", 0, EVENT),
        raised("github_create_comment", "GitHubForbidden", ANSWER),
    ]);
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Unposted after 9");
}

#[test]
fn goals_push_ends_in_failed_on_a_command_error() {
    let mut script = goals_push_until("");
    script.push(exit("goals_events", 5, "jq: error\n"));
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Failed after 7");
}
