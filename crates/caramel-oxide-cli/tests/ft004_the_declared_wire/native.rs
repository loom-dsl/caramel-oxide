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

//! Words with a model that makes native tool calls (srd024-the-tool-kinds R7.8 to
//! R7.11, and st037).
//!
//! The profile is that of [`super::talk`] with the dialect and the replies of the
//! core's tests. Where there is a Go engine that has native tool calls, it goes
//! through the same runs, and sends the same requests.

use std::fs;

use caramel_oxide::engine::json::{self, Value};

use super::operations::CARAMEL_OXIDE;
use super::talk::{Run, TALK, Talk, answer, answer_with, programs, replies};

/// Where the dialect and the replies are, beside the profile.
const NATIVE: &str = "../native";

/// A setting that both parts have, and what turns native calls on or off there.
const LIMIT: &str = "      max_time: 20\n";
const ON: &str = "      native_tools: true\n";
const OFF: &str = "      native_tools: false\n";

/// What ends a run after one reply.
const DONE: &str = r#"{"content": "{\"tool\": \"done\"}"}"#;

fn native(file: &str) -> String {
    fs::read_to_string(format!("{TALK}/{NATIVE}/{file}")).expect("a file of the core's tests")
}

/// The profile with the dialect that has native calls, and `setting` in both
/// bindings.
fn talk(setting: &str) -> Talk {
    let talk = Talk::new();
    talk.write("dialect.yaml", &native("dialect.yaml"));
    talk.edit("model.yaml", LIMIT, &format!("{LIMIT}{setting}"));
    talk
}

/// Runs each program over the profile that `talk` makes, with a model that gives
/// these answers, and returns the bodies that each one sent, which are the same. A
/// Go engine from before native calls is left out, and is named.
fn run(talk: impl Fn() -> Talk, answers: &[Vec<u8>]) -> (Vec<String>, Run) {
    let mut first: Option<(Vec<String>, Run)> = None;
    for program in programs() {
        let (sent, done) = talk().run(program, answers);
        let is_older = program != CARAMEL_OXIDE && done.stderr.contains("native_tools");
        if is_older && done.code == Some(1) {
            eprintln!(
                "skipped: {program} has no native tool calls: {}",
                done.stderr
            );
            continue;
        }
        assert_eq!(sent.len(), answers.len(), "{program}: {}", done.stderr);
        let body = |sent: &Value| sent["body"].as_str().expect("a body").to_owned();
        let sent: Vec<String> = sent.iter().map(body).collect();
        let Some((before, ended)) = &first else {
            first = Some((sent, done));
            continue;
        };
        assert_eq!(&sent, before, "{program}");
        assert_eq!(done.code, ended.code, "{program}: {}", done.stderr);
        assert_eq!(done.stdout, ended.stdout, "{program}");
    }
    first.expect("caramel-oxide is one of them")
}

/// The messages of a request after the system's, as they were sent.
fn messages(body: &str) -> &str {
    let (_, sent) = body
        .split_once(r#""role":"system"},"#)
        .expect("it has the system's message and more");
    sent.split_once(r#"],"model":"#).expect("a model").0
}

#[test]
fn a_word_goes_through_native_calls_in_both_of_its_parts() {
    let replies = json::parse(native("conversation.json")).expect("the replies are JSON");
    let replies = replies.as_array().expect("a list").iter();
    let answers = replies.map(|reply| answer_with(&json::json(&reply["message"])));
    let (sent, done) = run(|| talk(ON), &answers.collect::<Vec<_>>());
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    assert_eq!(done.stdout, "All is said.\n");
    let counted = " tokens_in=77 tokens_out=33 ";
    assert!(done.stderr.contains(counted), "{}", done.stderr);
    // The first request, and the last one of each part, as they were once
    // recorded.
    for (number, asked) in [0, 8, 10].into_iter().zip(native("asked.jsonl").lines()) {
        assert_eq!(sent[number], asked, "request {number}");
    }
}

/// How a reply is made, and what stands in the next request of it and of what it
/// led to.
const REPLIES: [(&str, &str, &str); 5] = [
    (
        "a native call",
        r#"{"content": "", "tool_calls": [{"id": "c1", "function": {"name": "echo_it", "arguments": {"text": "a"}}}]}"#,
        r#"{"content":"","role":"assistant","tool_calls":[{"function":{"arguments":{"text":"a"},"name":"echo_it"},"id":"c1"}]},{"content":"a","role":"tool","tool_call_id":"c1","tool_name":"echo_it"}"#,
    ),
    (
        "a call in a text",
        r#"{"content": "{\"tool\": \"echo_it\", \"parameters\": {\"text\": \"a\"}}"}"#,
        r#"{"content":"{\"tool\": \"echo_it\", \"parameters\": {\"text\": \"a\"}}","role":"assistant"},{"content":"a","role":"user"}"#,
    ),
    (
        "both",
        r#"{"content": "{\"tool\": \"opt\"}", "tool_calls": [{"function": {"name": "echo_it", "arguments": {"text": "a"}}}]}"#,
        r#"{"content":"{\"tool\": \"opt\"}","role":"assistant","tool_calls":[{"function":{"arguments":{"text":"a"},"name":"echo_it"}}]},{"content":"a","role":"tool","tool_name":"echo_it"}"#,
    ),
    (
        "two calls",
        r#"{"content": "", "tool_calls": [{"id": "c1", "function": {"name": "echo_it", "arguments": {"text": "a"}}}, {"id": "c2", "function": {"name": "opt", "arguments": {"text": "b"}}}]}"#,
        r#"{"content":"","role":"assistant","tool_calls":[{"function":{"arguments":{"text":"a"},"name":"echo_it"},"id":"c1"}]},{"content":"a\n\nYour last reply made 2 tool calls. Only the first, echo_it, was taken, and the others did not run. Make one tool call in a reply.","role":"tool","tool_call_id":"c1","tool_name":"echo_it"}"#,
    ),
    (
        "neither",
        r#"{"content": "", "tool_calls": []}"#,
        r#"{"content":"","role":"assistant"},{"content":"No call: malformed JSON: unexpected end of JSON input (malformed JSON: unexpected end of JSON input, {{ error }})\n","role":"user"}"#,
    ),
];

#[test]
fn each_reply_is_read_and_kept_by_how_it_is_made() {
    for (name, reply, then) in REPLIES {
        let (sent, done) = run(|| talk(ON), &[answer_with(reply), answer_with(DONE)]);
        assert_eq!(done.code, Some(0), "{name}: {}", done.stderr);
        let want = format!(r#"{{"content":"Echo a text.","role":"user"}},{then}"#);
        assert_eq!(messages(&sent[1]), want, "{name}");
    }
}

#[test]
fn a_word_with_native_calls_off_sends_what_it_sent_before() {
    let answers: Vec<_> = replies().iter().map(|reply| answer(reply)).collect();
    let (before, _) = run(Talk::new, &answers);
    for setting in ["", OFF] {
        let (sent, done) = run(|| talk(setting), &answers);
        assert_eq!(sent, before, "{setting}");
        assert_eq!(done.stdout, "All is said.\n");
    }
    // A native call in a reply is none.
    let (_, reply, _) = REPLIES[2];
    let (sent, _) = run(|| talk(OFF), &[answer_with(reply), answer_with(DONE)]);
    let told = r#"{"content":"","role":"user"}"#;
    assert!(messages(&sent[1]).ends_with(told), "{}", sent[1]);
}

/// The profile whose last part goes on with what the first one said, with `from`
/// replaced by `to` in its binding.
fn going_on(from: &str, to: &str) -> Talk {
    const LAST: &str = "name: ask_last";
    let talk = talk(ON);
    talk.edit(
        "machine.yaml",
        "action: reset_history}",
        "action: nudge_reread}",
    );
    let model = talk.read("model.yaml");
    let (first, last) = model.split_once(LAST).expect("there are two parts");
    assert!(last.contains(from), "the last part has no {from}");
    let last = last.replace(from, to);
    talk.write("model.yaml", &format!("{first}{LAST}{last}"));
    let other = native("dialect.yaml")
        .replace("  tools: ", "  can: ")
        .replace("role: tool", "role: result")
        .replace(
            "tool_calls: [\"{{ params.call }}\"]",
            "made: {it: \"{{ params.call }}\"}",
        );
    talk.write("other.yaml", &other);
    talk
}

#[test]
fn each_part_sends_the_conversation_in_its_own_form() {
    let first = r#"{"content": "A", "tool_calls": [{"id": "c1", "function": {"name": "echo_it", "arguments": {"text": "a"}}}, {}]}"#;
    let over = r#"{"content": "", "tool_calls": [{"function": {"name": "hand_over"}}]}"#;
    let answers = [first, over, DONE].map(answer_with);

    let (sent, _) = run(|| going_on("dialect.yaml", "other.yaml"), &answers);
    let want = r#"{"content":"Echo a text.","role":"user"},{"content":"A","made":{"it":{"function":{"arguments":{"text":"a"},"name":"echo_it"},"id":"c1"}},"role":"assistant"},{"content":"a\n\nYour last reply made 2 tool calls. Only the first, echo_it, was taken, and the others did not run. Make one tool call in a reply.","role":"result","tool_call_id":"c1","tool_name":"echo_it"},{"content":"","made":{"it":{"function":{"name":"hand_over"}}},"role":"assistant"},{"content":"over\n\nLook at it again.","role":"result","tool_name":"hand_over"}"#;
    assert_eq!(messages(&sent[2]), want);
    assert!(sent[2].contains(r#""can":[{"function""#), "{}", sent[2]);

    let (sent, _) = run(|| going_on(ON, OFF), &answers);
    let want = r#"{"content":"Echo a text.","role":"user"},{"content":"A\n{\"tool\":\"echo_it\",\"parameters\":{\"text\":\"a\"}}","role":"assistant"},{"content":"a","role":"user"},{"content":"{\"tool\":\"hand_over\",\"parameters\":{}}","role":"assistant"},{"content":"over\n\nLook at it again.","role":"user"}"#;
    assert_eq!(messages(&sent[2]), want);
    assert!(!sent[2].contains("\"tools\""), "{}", sent[2]);
}
