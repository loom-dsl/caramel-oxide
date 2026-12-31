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

//! Words of the vendored sprint-weaver release, run to each terminal state that
//! a result leads to (st022-the-engine-loop AC1). `backlog-template` is one step
//! that runs a program. `recur` compares values between its steps, sends REST
//! requests, and runs a child for each element of a list. `goals-push` has two
//! lists, whose elements name the tool that runs for them. `pop` and `merge` are
//! composed, `pop` of four templates and `merge` of two, and a terminal state
//! that several templates lead to has a run from each of them.

use super::helpers::{Played, Scripted, exit, play, raised, until, word};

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
    let refusal = "plan_file was refused after 0 writes that were made\n";
    let mut script = goals_push_until(WRITES);
    script.extend([
        raised("plan_file", "ToolFailed", "not admitted\n"),
        exit("writes_refused", 0, refusal),
    ]);
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Unfiled after 8");
    assert_eq!(played.report(), refusal);
}

#[test]
fn goals_push_ends_in_unposted_when_an_event_is_refused() {
    let refusal = "github_create_comment was refused after 0 writes that were made\n";
    let mut script = goals_push_until("");
    script.extend([
        exit("goals_events", 0, EVENT),
        raised("github_create_comment", "GitHubForbidden", ANSWER),
        exit("writes_refused", 0, refusal),
    ]);
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Unposted after 10");
    assert_eq!(played.report(), refusal);
}

#[test]
fn goals_push_ends_in_failed_on_a_command_error() {
    let mut script = goals_push_until("");
    script.push(exit("goals_events", 5, "jq: error\n"));
    let played = play(word("goals-push"), Some(PLAN), &script);
    assert_eq!(played.end(), "failed in Failed after 7");
}

/// The request of `pop` and of `merge`.
const TAKEN: &str = r#"{"issue": "4"}"#;

/// The caller, as GitHub names them.
const CALLER: &str = r#"{"operation": "get_user", "status": 200, "mapped": {"login": "ana"}}"#;

/// The issue, which is open and nobody's.
const OPEN: &str = r#"{"operation": "get_issue", "status": 200, "body": {"number": 4, "title": "Count"}, "mapped": {"state": "open"}}"#;

/// What GitHub answers while it fails.
const DOWN: &str = r#"{"operation": "get_issue", "status": 503, "mapped": {"state": null}}"#;

/// What the claim reads of an issue that `others` and not the caller are
/// assigned to.
fn claim_facts(others: &str, why: &str) -> Scripted {
    let facts = format!(
        r#"{{"me": "ana", "tracking": "false", "others": "{others}", "admitted": "true", "mine": "false", "why": "{why}"}}"#
    );
    exit("claim_facts", 0, &facts)
}

/// The steps of a `pop` of an issue that nobody has taken, into a branch and a
/// worktree that are not there yet.
fn pop_steps() -> Vec<Scripted> {
    vec![
        exit("claim_origin", 0, "git@github.com:o/r.git\n"),
        exit(
            "claim_request",
            0,
            r#"{"project": "o/r", "owner": "o", "name": "r", "issue": "4", "branch_project": "o/r", "issue_project": "", "branch": "", "named": "true"}"#,
        ),
        raised("github_get_user", "GitHubRead", CALLER),
        raised("github_get_issue", "GitHubRead", OPEN),
        claim_facts("", ""),
        raised("github_set_assignee", "GitHubWritten", ANSWER),
        exit(
            "pop_branch",
            0,
            r#"{"branch": "4-count", "refs": "repos/o/r/git/matching-refs/heads/4-count", "ref_filter": "{exists: (map(select(.ref == \"refs/heads/4-count\")) | length > 0 | tostring)}"}"#,
        ),
        exit("branch_base", 0, r#"{"base": "main"}"#),
        exit(
            "branch_plan",
            0,
            r#"{"base": "main", "branch": "4-count", "repo": "o/r", "pulls": "repos/o/r/pulls?state=open&head=o:4-count", "title": "Count", "text": "Delivers o/r#4.\n\nCloses o/r#4", "reviewer": ""}"#,
        ),
        exit("branch_exists", 0, r#"{"exists": "false"}"#),
        exit("branch_open", 0, "c1\n"),
        exit("branch_pull", 0, r#"{"url": ""}"#),
        exit("branch_draft", 0, "https://github.com/o/r/pull/5\n"),
        exit(
            "worktree_place",
            0,
            r#"{"checkout": "/r", "worktree": "/r-4-count", "there": "false", "local": "false"}"#,
        ),
        exit("worktree_fetch", 0, ""),
        exit("worktree_add_tracking", 0, "Preparing worktree\n"),
        exit("worktree_key", 0, ""),
        exit("worktree_release", 0, ""),
        exit("worktree_checkout", 0, "Your branch is up to date\n"),
        exit(
            "skills_copy",
            0,
            r#"{"worktree": "/r-4-count", "copied": ["/.claude/skills/pop/SKILL.md"], "installed": ["claude"]}"#,
        ),
    ]
}

/// Returns a run of `pop` whose last step ends as `last`.
fn pop_until(last: Scripted) -> Played {
    play(word("pop"), Some(TAKEN), &until(pop_steps(), last))
}

#[test]
fn pop_ends_in_done_with_the_worktree_and_its_skills() {
    let played = play(word("pop"), Some(TAKEN), &pop_steps());
    assert_eq!(played.end(), "succeeded in Done after 31");
    assert!(played.report().contains(r#""worktree": "/r-4-count""#));
    insta::assert_snapshot!(played.record);
}

#[test]
fn pop_ends_in_refused_before_it_assigns_someone_elses_issue() {
    let played = pop_until(claim_facts("bo", "o/r#4 is assigned to bo"));
    assert_eq!(played.end(), "failed in Refused after 9");
    assert!(played.report().contains("o/r#4 is assigned to bo"));
}

#[test]
fn pop_ends_in_claimed_only_when_origin_refuses_the_branch() {
    let played = pop_until(exit("branch_open", 1, "remote: no permission\n"));
    assert_eq!(played.end(), "failed in ClaimedOnly after 18");
    assert_eq!(played.report(), "remote: no permission\n");
}

#[test]
fn pop_ends_in_no_worktree_when_git_refuses_it() {
    let played = pop_until(exit("worktree_add_tracking", 128, "fatal: it exists\n"));
    assert_eq!(played.end(), "failed in NoWorktree after 27");
}

#[test]
fn pop_stands_when_the_skills_are_not_copied() {
    let played = pop_until(exit("skills_copy", 1, "cp: no space left\n"));
    assert_eq!(played.end(), "succeeded in SkillsNotInstalled after 31");
    assert_eq!(played.report(), "cp: no space left\n");
}

#[test]
fn pop_ends_in_failed_from_each_of_its_templates() {
    for (last, end) in [
        (
            raised("github_get_issue", "GitHubUnavailable", DOWN),
            "failed in Failed after 5",
        ),
        (
            exit("branch_base", 127, "jq: not found\n"),
            "failed in Failed after 14",
        ),
        (
            exit("worktree_place", 127, "jq: not found\n"),
            "failed in Failed after 23",
        ),
        (
            exit("skills_copy", 127, "jq: not found\n"),
            "failed in Failed after 31",
        ),
    ] {
        assert_eq!(pop_until(last).end(), end);
    }
}

/// The steps of a `merge` that takes a release and the changes it needs: the
/// branch changes `docs/`, code, and `.sdlc-workflows`, so each gate and each
/// child runs.
fn merge_steps() -> Vec<Scripted> {
    let policy = r#"{"require_approval": "false", "default_reviewer": "", "scrum": "", "scrum_reviewer": "", "merge_checks": [{"name": "ci", "command": "make ci"}]}"#;
    vec![
        exit("merge_origin", 0, "git@github.com:o/r.git\n"),
        exit("merge_head", 0, "4-count\n"),
        exit(
            "merge_request",
            0,
            r#"{"project": "o/r", "owner": "o", "name": "r", "issue": "4", "cite": "o/r#4", "branch_project": "o/r", "issue_project": "", "branch": "", "closes": [], "closes_text": "", "issues": "o/r#4", "schemas": "", "control": "", "ref": "", "system": "", "dry_run": "false", "clean_up": "true"}"#,
        ),
        raised("github_get_user", "GitHubRead", CALLER),
        raised("github_get_issue", "GitHubRead", OPEN),
        exit("merge_closes", 0, r#"{"open": [], "closed": []}"#),
        exit(
            "merge_branch_facts",
            0,
            r#"{"main": "/r", "base": "main", "upstream": "refs/remotes/origin/main", "branch": "4-count", "ref": "refs/heads/4-count", "tip": "c2", "is_base": "false", "merged": "false", "commit": "", "has_work": "true", "docs": "true", "code": "true", "corpora": "docs", "audit_reason": "", "sprint_weaver_changed": "true", "why": ""}"#,
        ),
        exit("read_control", 0, CONTROL),
        exit("merge_policy", 0, policy),
        exit(
            "read_code",
            0,
            r#"{"repository": "o/r", "directories": []}"#,
        ),
        exit("merge_changed_checks", 0, policy),
        exit("merge_reviews", 0, r#"{"pull": "5", "reviews": []}"#),
        exit("merge_document_reviewers", 0, r#"{"documents": []}"#),
        exit(
            "merge_facts",
            0,
            r#"{"is_base": "false", "issue_open": "true", "has_work": "true", "merged": "false", "docs": "true", "run_checks": "true", "approved": "true", "approved_by": [], "required": [], "why": ""}"#,
        ),
        raised("merge_check", "ToolDone", "{\"findings\": []}\n"),
        raised("merge_corpus_audit", "ToolDone", "{\"findings\": []}\n"),
        exit(
            "merge_code_checks",
            0,
            r#"{"passed": ["ci"], "trial": "c3"}"#,
        ),
        exit(
            "merge_gate_report",
            0,
            r#"{"project": "o/r", "issue_project": "o/r", "issue": "4", "cite": "o/r#4", "branch": "4-count", "base": "main", "upstream": "refs/remotes/origin/main", "main": "/r", "ref": "refs/heads/4-count", "tip": "c2", "merged": "false", "commit": "", "audit_run": true, "corpus_gate": "backlog check, corpus audit", "audit_reason": "", "checks": ["ci"], "approved_by": [], "closes": [], "already_closed": [], "message": "Merge 4-count (o/r#4)\n\nMerged-by: ana", "require_approval": "false", "dry_run": false}"#,
        ),
        exit("deliver_base", 0, "/r is on main at c0\n"),
        exit("deliver_merge", 0, "c4\n"),
        exit("deliver_push", 0, "c4\n"),
        exit(
            "deliver_report",
            0,
            r#"{"project": "o/r", "issue_project": "o/r", "issue": "4", "branch": "4-count", "base": "main", "commit": "c4", "merged": true, "closes": [], "already_closed": [], "approved_by": []}"#,
        ),
        raised("close_delivered", "ToolDone", "{\"closed\": [\"o/r#4\"]}\n"),
        exit(
            "merge_skills_in",
            0,
            r#"{"worktree": "/r-4-count", "given": []}"#,
        ),
        raised(
            "refresh_skills",
            "ToolDone",
            "{\"installed\": [\"claude\"]}\n",
        ),
        exit(
            "merge_skills_back",
            0,
            r#"{"checkout": "/r", "sprint_weaver_changed": true, "refreshed": [], "removed": [], "kept": []}"#,
        ),
        raised("backlog_record", "ToolDone", "{\"pushed\": true}\n"),
        raised(
            "thread_update",
            "ToolDone",
            "{\"saved\": [], \"not_saved\": []}\n",
        ),
        raised(
            "clean_up",
            "ToolDone",
            "{\"worktree_action\": \"removed\"}\n",
        ),
        exit(
            "merge_report",
            0,
            r#"{"project": "o/r", "issue_project": "o/r", "issue": "4", "branch": "4-count", "commit": "c4", "merged": true, "approved_by": [], "closed": ["o/r#4"], "already_closed": [], "record": {"pushed": true}, "cleanup": {"worktree_action": "removed"}}"#,
        ),
    ]
}

/// Returns a run of `merge` whose last step ends as `last`.
fn merge_until(last: Scripted) -> Played {
    play(word("merge"), Some(TAKEN), &until(merge_steps(), last))
}

#[test]
fn merge_ends_in_done_with_the_delivery() {
    let played = play(word("merge"), Some(TAKEN), &merge_steps());
    assert_eq!(played.end(), "succeeded in Done after 43");
    assert!(played.report().contains(r#""closed": ["o/r#4"]"#));
    insta::assert_snapshot!(played.record);
}

#[test]
fn merge_ends_in_refused_by_a_gate_and_by_origin() {
    let played = merge_until(exit("merge_code_checks", 1, "the merge check ci failed\n"));
    assert_eq!(played.end(), "failed in Refused after 25");
    assert_eq!(played.report(), "the merge check ci failed\n");
    let played = merge_until(exit("deliver_push", 1, "could not push main\n"));
    assert_eq!(played.end(), "failed in Refused after 32");
    assert_eq!(played.report(), "could not push main\n");
}

#[test]
fn merge_ends_in_partially_delivered_when_the_issue_is_not_closed() {
    let refused = raised("close_delivered", "ToolFailed", "o/r#4 is not closed\n");
    let mut script = until(merge_steps(), refused);
    script.push(exit("merge_partial", 0, "merged on c4, not closed\n"));
    let played = play(word("merge"), Some(TAKEN), &script);
    assert_eq!(played.end(), "failed in PartiallyDelivered after 35");
    assert_eq!(played.report(), "merged on c4, not closed\n");
}

#[test]
fn merge_ends_in_failed_from_both_templates_and_from_its_own_states() {
    for (last, end) in [
        (
            exit("merge_reviews", 1, "gh: HTTP 503\n"),
            "failed in Failed after 12",
        ),
        (
            exit("deliver_merge", 127, "git: not found\n"),
            "failed in Failed after 31",
        ),
        (
            exit("merge_report", 5, "jq: error\n"),
            "failed in Failed after 43",
        ),
    ] {
        assert_eq!(merge_until(last).end(), end);
    }
}
