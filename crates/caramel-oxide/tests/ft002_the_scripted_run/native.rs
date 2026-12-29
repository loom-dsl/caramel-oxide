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

//! Native tool calls in the conversations of `talk/`, with a provider's answers
//! from a script (srd024-the-tool-kinds R7.8 to R7.11, R8.2).
//!
//! `native/dialect.yaml` takes the place of the dialect there. `native/asked.jsonl`
//! is what agent-kernel sent first and as the last request of each part when its
//! model gave the replies of `native/conversation.json`. `native/calls.json` has
//! some 160 messages of a model, and the two messages that agent-kernel had in its
//! next request for each: the reply, and what its `parse_response` made of it. A
//! script outside the repository gave them, one by one, as the answers of a
//! stand-in for the provider. Neither file was typed (agent-kernel with
//! mesh-intelligence/air-apparent#1080, built on 2026-12-04).

use std::time::Duration;

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::chat::{ChatConfigError, ChatRequest, Tokens};
use caramel_oxide::engine::{Effect, Engine, EngineError, Request, Step};
use serde_json::{Value, json};

use super::conversation::{ECHO, ONE, alone, answered, begun, requests, talk};
use super::helpers::{Scripted, exit, play, refused};

/// Takes the dialect without native calls out, and the one with them in.
const DIALECT: (&str, &str) = (
    include_str!("talk/dialect.yaml"),
    include_str!("native/dialect.yaml"),
);
/// Turns native calls on in both parts.
const ON: (&str, &str) = ("max_time: 20", "max_time: 20\n      native_tools: true");

/// Returns the agent of `talk/` with native calls on.
fn native(edits: &[(&str, &str)]) -> Checked<Agent> {
    talk(&[&[DIALECT, ON], edits].concat())
}

/// A provider's answer with a message, for 7 tokens and 3.
fn said(tool: &str, message: &Value) -> Scripted {
    let body = json!({"message": message, "prompt_eval_count": 7, "eval_count": 3});
    answered(tool, 200, body.to_string())
}

/// A message with calls and nothing else.
fn calls(calls: &Value) -> Value {
    json!({"content": "", "tool_calls": calls})
}

fn body(request: &ChatRequest) -> &str {
    str::from_utf8(&request.body).expect("a body is text")
}

/// The messages of a request after the system's, as they were sent.
fn messages(request: &ChatRequest) -> &str {
    let (_, sent) = body(request)
        .split_once(r#""role":"system"},"#)
        .expect("it has the system's message and more");
    sent.split_once(r#"],"model":"#).expect("a model").0
}

#[test]
fn native_calls_go_through_both_parts_of_a_machine() {
    let replies: Vec<Value> =
        serde_json::from_str(include_str!("native/conversation.json")).expect("the replies");
    let mut asks = "ask";
    let mut script = vec![begun()];
    for reply in &replies {
        script.push(said(asks, &reply["message"]));
        if let (Some(tool), Some(prints)) = (reply["tool"].as_str(), reply["prints"].as_str()) {
            script.push(exit(tool, 0, prints));
            if tool == "hand_over" {
                asks = "ask_last";
            }
        }
    }
    let played = play(native(&[]), None, &script);
    assert_eq!(played.report(), "All is said.\n");
    let tokens = Tokens {
        input: 77,
        output: 33,
    };
    assert_eq!(played.finished.tokens, tokens);
    let sent = requests(&played);
    let mut asked = include_str!("native/asked.jsonl").lines();
    for number in [0, 8, 10] {
        assert_eq!(Some(body(sent[number])), asked.next(), "request {number}");
    }
}

#[test]
fn each_native_reply_is_kept_and_read_as_agent_kernel_does() {
    let replies: Vec<Value> =
        serde_json::from_str(include_str!("native/calls.json")).expect("the replies");
    assert!(replies.len() > 150);
    let tools = "kind: tool-selection\nschema_version: 1\n\
                 tools: [ask, read_reply, echo_it, opt, three]\n";
    let agent = native(&[
        (include_str!("talk/machine.yaml"), ECHO),
        (include_str!("talk/selection.yaml"), tools),
    ]);
    let mut engine = Engine::new(agent, None).expect("the engine runs the agent");
    let mut before = "{\"content\":\"Begin.\",\"role\":\"user\"}".to_owned();
    for reply in &replies {
        let Step::Effect(Effect { id, request, .. }) = engine.next_step() else {
            panic!("the run ended:\n{}", engine.record());
        };
        let Request::Chat(request) = request else {
            panic!("{request:?} asks no model");
        };
        assert_eq!(messages(&request), before);
        let message = reply["message"].as_str().expect("a message");
        let answer = answered("ask", 200, format!(r#"{{"message":{message}}}"#));
        let given = engine.resume(id, answer.outcome, Duration::ZERO);
        given.expect("the engine waits for an answer");
        before = format!("{before},{}", reply["then"].as_str().expect("messages"));
    }
}

#[test]
fn nothing_of_native_calls_is_sent_or_read_where_they_are_off() {
    let reply = json!({
        "content": r#"{"tool": "echo_it", "text": "a"}"#,
        "tool_calls": [{"function": {"name": "opt", "arguments": {}}}],
    });
    let done = json!({"content": r#"{"tool": "done"}"#});
    let script = [
        begun(),
        said("ask", &reply),
        exit("echo_it", 0, "a"),
        said("ask", &done),
    ];
    let off = |value| format!("max_time: 20\n      native_tools: {value}");
    let (off, null) = (off("false"), off("null"));
    let before = play(talk(&[]), None, &script);
    for edits in [
        &[DIALECT][..],
        &[DIALECT, (ON.0, &off)],
        &[DIALECT, (ON.0, &null)],
        &[(ON.0, &off)],
    ] {
        let now = play(talk(edits), None, &script);
        assert_eq!(requests(&now), requests(&before));
        assert_eq!(now.record, before.record);
    }
}

#[test]
fn a_conversation_is_sent_in_the_form_of_who_asks() {
    // The last part goes on with what the first one said.
    let kept = ("action: reset_history}", "action: nudge_reread}");
    let off = (
        "manifest_state: Last\n      response_profile: qwen\n      max_time: 20\n      \
         native_tools: true",
        "manifest_state: Last\n      response_profile: qwen\n      max_time: 20",
    );
    let first = json!({"content": "A", "tool_calls": [{"id": 7, "function": {
        "name": "echo_it", "arguments": {"text": "<"}}}, {}]});
    let over = calls(&json!([{"function": {"name": "hand_over"}}]));
    let done = json!({"content": r#"{"tool": "done"}"#});
    let script = [
        begun(),
        said("ask", &first),
        exit("echo_it", 0, "b"),
        said("ask", &over),
        exit("hand_over", 0, ""),
        said("ask_last", &done),
    ];
    let native_form = r#"{"content":"Echo a text.","role":"user"},{"content":"A","role":"assistant","tool_calls":[{"function":{"arguments":{"text":"\u003c"},"name":"echo_it"},"id":7}]},{"content":"b\n\nYour last reply made 2 tool calls. Only the first, echo_it, was taken, and the others did not run. Make one tool call in a reply.","role":"tool","tool_call_id":"7","tool_name":"echo_it"}"#;
    let text_form = r#"{"content":"Echo a text.","role":"user"},{"content":"A\n{\"tool\":\"echo_it\",\"parameters\":{\"text\":\"\u003c\"}}","role":"assistant"},{"content":"b","role":"user"},{"content":"{\"tool\":\"hand_over\",\"parameters\":{}}","role":"assistant"},{"content":"\n\nLook at it again.","role":"user"}"#;
    let played = play(native(&[kept, off]), None, &script);
    let sent = requests(&played);
    assert_eq!(messages(sent[1]), native_form);
    assert_eq!(messages(sent[2]), text_form);
    assert!(!body(sent[2]).contains("\"tools\""));
}

#[test]
fn a_call_that_prints_nothing_is_told_of_the_others_alone() {
    let two = calls(&json!([{"function": {"name": "opt"}}, null]));
    let done = json!({"content": r#"{"tool": "done"}"#});
    let script = [
        begun(),
        said("ask", &two),
        exit("opt", 0, ""),
        said("ask", &done),
    ];
    let played = play(native(&[]), None, &script);
    let told = r#"{"content":"Your last reply made 2 tool calls. Only the first, opt, was taken, and the others did not run. Make one tool call in a reply.","role":"tool","tool_name":"opt"}"#;
    assert!(messages(requests(&played)[1]).ends_with(told));
}

#[test]
fn a_model_without_a_tool_has_no_list_of_them() {
    let edits = [
        (include_str!("talk/machine.yaml"), ONE),
        (
            include_str!("talk/selection.yaml"),
            "kind: tool-selection\nschema_version: 1\ntools: [ask]\n",
        ),
    ];
    let call = calls(&json!([{"function": {"name": "a", "arguments": {"b": 1.5}}}]));
    let with = play(native(&edits), None, &[said("ask", &call)]);
    assert_eq!(
        with.report(),
        "{\"tool\":\"a\",\"parameters\":{\"b\":1.5}}\n"
    );
    let without = play(alone(ONE, "ask"), None, &[said("ask", &call)]);
    assert_eq!(requests(&with), requests(&without));
    assert_eq!(without.report(), "");
}

#[test]
fn a_dialect_that_has_to_give_a_text_may_give_a_call() {
    let required = (
        "text: $.message.content",
        "text: $.message.content\n  text_required: true",
    );
    let call = calls(&json!([{"function": {"name": "done"}}]));
    let played = play(native(&[required]), None, &[begun(), said("ask", &call)]);
    assert_eq!(played.report(), "{}\n");
    let played = play(
        native(&[required]),
        None,
        &[begun(), said("ask", &calls(&json!([])))],
    );
    assert_eq!(played.end(), "failed in Failed after 2");
}

#[test]
fn a_dialect_that_no_native_call_can_be_made_with_is_refused() {
    let field = ChatConfigError::Dialect;
    let slot = |text: &str| ChatConfigError::Slot(text.to_owned());
    for (from, to, want) in [
        (
            "  tools: \"{{ params.tools }}\"\n",
            "",
            ChatConfigError::Tools,
        ),
        (
            "stream: false",
            "stream: \"{{ params.tools }}\"",
            ChatConfigError::Tools,
        ),
        (
            "\"{{ params.tools }}\"",
            "\"a {{ params.tools }}\"",
            slot("a {{ params.tools }}"),
        ),
        (
            "description: \"{{ params.description }}\"",
            "description: ''",
            field("native_tools.declaration"),
        ),
        (
            "type: function",
            "type: \"{{ params.call }}\"",
            slot("{{ params.call }}"),
        ),
        (
            "  calls: $.message.tool_calls\n",
            "",
            field("native_tools.calls"),
        ),
        (
            "calls: $.message",
            "calls: message",
            field("native_tools.calls"),
        ),
        ("  name: $.function.name\n", "", field("native_tools.name")),
        (
            "  arguments: $.function.arguments\n",
            "",
            field("native_tools.arguments"),
        ),
        ("id: $.id", "id: id", field("native_tools.id")),
        (
            "[\"{{ params.call }}\"]",
            "[]",
            field("native_tools.call_message"),
        ),
        (
            "role: tool\n",
            "role: \"{{ params.call }}\"\n",
            slot("{{ params.call }}"),
        ),
        (
            "\"{{ params.id }}\"\n    content: \"{{ params.content }}\"",
            "\"{{ params.id }}\"",
            field("native_tools.result_message"),
        ),
    ] {
        let error = EngineError::Config {
            tool: "ask".to_owned(),
            error: want.into(),
        };
        // It is refused whether the binding has native calls on or not.
        assert_eq!(refused(native(&[(from, to)])), error, "{to}");
        assert_eq!(refused(talk(&[DIALECT, (from, to)])), error, "{to}");
    }
    let error = EngineError::Config {
        tool: "ask".to_owned(),
        error: ChatConfigError::NativeTools.into(),
    };
    assert_eq!(refused(talk(&[ON])), error);
}
