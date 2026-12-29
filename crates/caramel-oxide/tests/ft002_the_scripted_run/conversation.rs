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

//! Conversations with a model: a machine of two parts that each have their own
//! tools, with a provider's answers from a script (srd023-the-run R9,
//! srd024-the-tool-kinds R7 to R9).
//!
//! `talk/` is a profile that agent-kernel runs too. `talk/asked.jsonl` is what
//! it sent as the last request of each part when its model gave the replies of
//! `talk/conversation.json`. `talk/replies.json` is what its `parse_response`
//! made of some 250 replies. A script outside the repository gave them, one by
//! one, as the answers of a stand-in for the provider, to a small profile with
//! the tools `echo_it`, `opt`, and `three` that showed the signal and the output
//! of each `parse_response` to the model. Neither file was typed (agent-kernel
//! v0.20261203.0).

use std::time::Duration;

use caramel_oxide::check::{Agent, Checked, check_texts};
use caramel_oxide::engine::chat::{ChatConfigError, ChatEnd, ChatRequest, Tokens};
use caramel_oxide::engine::{Effect, EffectId, Engine, EngineError, Outcome, Request, Step};
use serde_json::{Value, json};

use crate::helpers::{Played, Scripted, exit, play, raised, refused, texts};

/// The profile and every file it reaches.
pub const TALK: [(&str, &str); 7] = [
    ("profile.yaml", include_str!("talk/profile.yaml")),
    ("selection.yaml", include_str!("talk/selection.yaml")),
    ("words.yaml", include_str!("talk/words.yaml")),
    ("types.yaml", include_str!("talk/types.yaml")),
    ("model.yaml", include_str!("talk/model.yaml")),
    ("dialect.yaml", include_str!("talk/dialect.yaml")),
    ("machine.yaml", include_str!("talk/machine.yaml")),
];

/// A machine that asks its model once.
pub const ONE: &str = "kind: machine
schema_version: 1
name: one
purpose: One question.
external_labels: [seed]
initial_state: Idle
budget: {command_timeout: 1m, max_iterations: 10}
summary_signal: LLMResponded
states: [Idle, Work, {name: Done, run_status: succeeded}, {name: Failed, run_status: failed}]
terminal_states: [Done, Failed]
signals: [Seed, CommandError, LLMResponded]
transitions:
  - {state: Idle, signal: Seed, next: Work, action: ask}
  - {state: Work, signal: LLMResponded, next: Done}
  - {state: Work, signal: CommandError, next: Failed}
";

/// A machine that asks the model again with whatever a tool made of its reply.
pub const ECHO: &str = "kind: machine
schema_version: 1
name: echo
purpose: Shows the model what became of its reply.
external_labels: [seed]
initial_state: Idle
budget: {command_timeout: 1m, max_iterations: 100000}
states: [Idle, Work, Read, {name: Done, run_status: succeeded}, {name: Failed, run_status: failed}]
terminal_states: [Done, Failed]
signals: [Seed, CommandError, LLMResponded, ParseFailed, TaskCompleted, ToolDone]
transitions:
  - {state: Idle, signal: Seed, next: Work, action: ask}
  - {state: Work, signal: LLMResponded, next: Read, action: read_reply}
  - {state: Read, signal: ToolDone, next: Work, action: ask}
  - {state: Read, signal: TaskCompleted, next: Work, action: ask}
  - {state: Read, signal: ParseFailed, next: Work, action: ask}
  - {state: Work, signal: CommandError, next: Failed}
  - {state: Read, signal: CommandError, next: Failed}
";

/// Returns the agent of `talk/` with each first text of `edits` replaced by the
/// second, in whichever files have it.
pub fn talk(edits: &[(&str, &str)]) -> Checked<Agent> {
    let mut files = TALK.map(|(path, text)| (path, text.to_owned()));
    for (from, to) in edits {
        let found = files.iter().any(|(_, text)| text.contains(from));
        assert!(found, "no file has {from}");
        for (_, text) in &mut files {
            *text = text.replace(from, to);
        }
    }
    texts(&files.each_ref().map(|(path, text)| (*path, text.as_str())))
}

/// Returns the agent of a machine that has only `tools`.
pub fn alone(machine: &str, tools: &str) -> Checked<Agent> {
    let selection = format!("kind: tool-selection\nschema_version: 1\ntools: [{tools}]\n");
    texts(&TALK.map(|(path, text)| match path {
        "machine.yaml" => (path, machine),
        "selection.yaml" => (path, selection.as_str()),
        _ => (path, text),
    }))
}

/// A provider's answer.
pub fn answered(tool: &str, status: u16, body: impl Into<Vec<u8>>) -> Scripted {
    let body = body.into();
    Scripted::new(tool, Outcome::Chat(ChatEnd::Answered { status, body }))
}

/// A provider's answer with a reply, for 7 tokens and 3.
pub fn replied(tool: &str, reply: &str) -> Scripted {
    let message = json!({"role": "assistant", "content": reply});
    let body = json!({"message": message, "prompt_eval_count": 7, "eval_count": 3});
    answered(tool, 200, body.to_string())
}

/// The start of the first part.
pub fn begun() -> Scripted {
    exit("start", 0, "Echo a text.")
}

/// A reply that calls `echo_it`, and its program's end.
fn echoed(text: &str) -> [Scripted; 2] {
    let call = json!({"tool": "echo_it", "parameters": {"text": text}});
    [replied("ask", &call.to_string()), exit("echo_it", 0, text)]
}

/// The requests that were sent.
pub fn requests(played: &Played) -> Vec<&ChatRequest> {
    let requests = played.effects.iter();
    let requests = requests.filter_map(|effect| match &effect.request {
        Request::Chat(request) => Some(request),
        _ => None,
    });
    requests.collect()
}

/// The messages of a request after the system's, each as `<role>: <content>`.
fn told(request: &ChatRequest) -> Vec<String> {
    let body: Value = serde_json::from_slice(&request.body).expect("a body is JSON");
    let messages = body["messages"].as_array().expect("messages");
    let text = |message: &Value, field: &str| message[field].as_str().expect("a text").to_owned();
    let messages = messages.iter().skip(1);
    messages
        .map(|message| format!("{}: {}", text(message, "role"), text(message, "content")))
        .collect()
}

/// What the model was told last.
fn last(played: &Played) -> String {
    let requests = requests(played);
    let told = told(requests.last().expect("a request"));
    told.last().expect("a message").clone()
}

/// The answers of `talk/conversation.json`, which agent-kernel was given.
pub fn conversation() -> Vec<Scripted> {
    let replies: Vec<Value> =
        serde_json::from_str(include_str!("talk/conversation.json")).expect("the replies");
    let mut asks = "ask";
    let mut script = vec![begun()];
    for reply in &replies {
        let text = |field: &str| reply[field].as_str();
        script.push(replied(asks, text("reply").expect("a reply")));
        if let (Some(tool), Some(prints)) = (text("tool"), text("prints")) {
            script.push(exit(tool, 0, prints));
            if tool == "hand_over" {
                asks = "ask_last";
            }
        }
    }
    script
}

#[test]
fn a_conversation_goes_through_both_parts_of_a_machine() {
    let played = play(talk(&[]), None, &conversation());
    insta::assert_snapshot!(played.record);
    assert_eq!(played.end(), "succeeded in Done after 36");
    let tokens = Tokens {
        input: 77,
        output: 33,
    };
    assert_eq!(played.finished.tokens, tokens);

    let sent = requests(&played);
    let mut asked = include_str!("talk/asked.jsonl").lines();
    for number in [8, 10] {
        let body = String::from_utf8_lossy(&sent[number].body);
        assert_eq!(Some(&*body), asked.next(), "request {number}");
    }
    for request in &sent {
        assert_eq!(request.url, "http://localhost:11434/api/chat");
        assert_eq!(request.timeout.as_secs(), 20);
        assert_eq!(request.max_response_bytes, 1_048_576);
    }
    // Each request has all that was said before it, until the conversation
    // begins again.
    for pair in sent[..9].windows(2) {
        let (before, after) = (told(pair[0]), told(pair[1]));
        assert_eq!(after[..before.len()], before);
        assert_eq!(after.len(), before.len() + 2);
    }
    assert_eq!(told(sent[9]), ["user: Begin."]);
}

#[test]
fn each_reply_is_read_as_agent_kernel_reads_it() {
    let replies: Vec<Value> =
        serde_json::from_str(include_str!("talk/replies.json")).expect("the replies");
    assert!(replies.len() > 200);
    let agent = alone(ECHO, "ask, read_reply, echo_it, opt, three");
    let mut engine = Engine::new(agent, None).expect("the engine runs the agent");
    let mut asked = |outcome: Option<(EffectId, Outcome)>| {
        if let Some((id, outcome)) = outcome {
            let given = engine.resume(id, outcome, Duration::ZERO);
            given.expect("the engine waits for an answer");
        }
        let Step::Effect(Effect { id, request, .. }) = engine.next_step() else {
            panic!("the run ended:\n{}", engine.record());
        };
        let Request::Chat(request) = request else {
            panic!("{request:?} asks no model");
        };
        (id, request, engine.record().to_string())
    };
    let (mut id, ..) = asked(None);
    for reply in &replies {
        let body = json!({"message": {"content": reply["reply"]}}).to_string();
        let Scripted { outcome, .. } = answered("ask", 200, body);
        let (next, request, record) = asked(Some((id, outcome)));
        id = next;
        let signal = reply["signal"].as_str().expect("a signal");
        let step =
            format!(r#"{{"type":"step","tool":"read_reply","label":null,"signal":"{signal}"}}"#);
        let mut steps = record
            .lines()
            .rev()
            .filter(|entry| entry.contains("\"step\""));
        assert_eq!(steps.next(), Some(&*step), "{reply}");
        let output = reply["output"].as_str().expect("an output");
        assert_eq!(
            told(&request).last(),
            Some(&format!("user: {output}")),
            "{reply}"
        );
    }
}

#[test]
fn the_first_question_is_what_the_run_was_given() {
    let first = [
        (
            "next: Begun, action: start, label: start",
            "next: Work, action: ask",
        ),
        ("  - Begun\n", ""),
        (
            "  - {state: Begun, signal: ToolDone, next: Work, action: ask}\n",
            "",
        ),
        ("  - {state: Begun, signal: ToolFailed, next: Failed}\n", ""),
        (
            "  - {state: Begun, signal: CommandError, next: Failed}\n",
            "",
        ),
        (
            "  - {state: Begun, signal: BudgetExhausted, next: Spent}\n",
            "",
        ),
        ("[start, ", "["),
    ];
    for (request, want) in [
        (None, "user: Begin."),
        (Some("{\"a\": 1}\n"), "user: {\"a\": 1}\n"),
        (Some(""), "user: Resume."),
    ] {
        let done = [replied("ask", r#"{"tool": "done"}"#)];
        let played = play(talk(&first), request, &done);
        assert_eq!(told(requests(&played)[0]), [want]);
        assert_eq!(played.report(), "{}\n");
    }
}

#[test]
fn a_model_without_a_tool_is_told_only_the_prompt() {
    let played = play(alone(ONE, "ask"), None, &[replied("ask", "Hello.")]);
    assert_eq!(played.report(), "Hello.\n");
    let body: Value = serde_json::from_slice(&requests(&played)[0].body).expect("JSON");
    let system = "You are the first part. Say \"<é>\" & go on.";
    assert_eq!(body["messages"][0]["content"], system);
}

#[test]
fn replies_that_are_no_call_are_reported_until_there_are_too_many() {
    let no = |reply| replied("ask", reply);
    let script = [begun(), no("x"), no("y"), no("z")];
    let played = play(talk(&[]), None, &script);
    assert_eq!(played.end(), "budget_exceeded in Spent after 10");
    let said = "x' looking for beginning of value, {{ error }})\n";
    let told = told(requests(&played)[1]);
    assert!(told[2].starts_with("user: No call: malformed JSON: invalid"));
    assert!(told[2].ends_with(said), "{told:?}");
    let last = played.finished.last.as_ref().expect("a last step");
    let output = String::from_utf8_lossy(&last.output);
    let spent = "parse error retry limit reached: malformed JSON: invalid character 'z'";
    assert!(output.starts_with(spent), "{output}");
    assert_eq!(last.tool, "report_parse_error");

    // A call begins the count again, also one whose arguments do not fit.
    let rejected = replied("ask", r#"{"tool": "echo_it", "text": 5}"#);
    let [call, echo] = echoed("a");
    let script = [
        begun(),
        no("x"),
        no("y"),
        rejected,
        no("x"),
        no("y"),
        call,
        echo,
        no("x"),
        no("y"),
        no("z"),
    ];
    let played = play(talk(&[]), None, &script);
    assert_eq!(played.end(), "budget_exceeded in Spent after 28");
}

#[test]
fn a_conversation_ends_when_its_steps_or_its_tokens_are_used_up() {
    let budget = |budget| {
        let whole = "max_iterations: 100, max_consecutive_parse_errors: 3";
        let budget = format!("{budget}, max_consecutive_parse_errors: 3");
        let [call, echo] = echoed("a");
        let [again, more] = echoed("b");
        let script = [begun(), call, echo, again, more];
        (talk(&[(whole, &budget)]), script)
    };
    let (agent, script) = budget("max_iterations: 6");
    let played = play(agent, None, &script[..4]);
    assert_eq!(played.end(), "budget_exceeded in Spent after 6");
    // The first reply took 10 tokens.
    let (agent, script) = budget("max_iterations: 100, max_tokens: 10");
    let played = play(agent, None, &script[..2]);
    assert_eq!(played.end(), "budget_exceeded in Spent after 2");
    let (agent, script) = budget("max_iterations: 100, max_tokens: 11");
    let played = play(agent, None, &script[..4]);
    assert_eq!(played.end(), "budget_exceeded in Spent after 5");
    // None is no limit.
    let (agent, script) = budget("max_iterations: 100, max_tokens: 0");
    let script = [&script[..], &[replied("ask", r#"{"tool": "done"}"#)]].concat();
    let played = play(agent, None, &script);
    assert_eq!(played.end(), "succeeded in Done after 9");
}

#[test]
fn a_call_that_fails_ends_the_run_with_the_reason() {
    let chat = |end| Scripted::new("ask", Outcome::Chat(end));
    let long = |length| "é".repeat(length);
    let none = ChatEnd::NoAnswer {
        url: "http://u:***@h/\"x\"".to_owned(),
        reason: "connection refused".to_owned(),
    };
    for (end, want) in [
        (
            answered("ask", 500, " down \n"),
            "ollama /api/chat returned status 500 (ProviderUnavailable): down".to_owned(),
        ),
        (
            answered("ask", 401, ""),
            "ollama /api/chat returned status 401 (ProviderUnauthorized): ".to_owned(),
        ),
        (
            answered("ask", 201, replies("x")),
            format!(
                "ollama /api/chat returned status 201 (unmapped): {}",
                replies("x")
            ),
        ),
        (
            answered("ask", 404, long(3000)),
            format!(
                "ollama /api/chat returned status 404 (unmapped): {}",
                long(2048)
            ),
        ),
        (
            answered("ask", 200, "<html>"),
            "decode ollama response: invalid character '<' looking for beginning of value"
                .to_owned(),
        ),
        (
            answered(
                "ask",
                200,
                r#"{"message": {"content": "x"}, "eval_count": "3"}"#,
            ),
            "ollama usage at $.eval_count is string, not a number".to_owned(),
        ),
        (
            chat(none),
            r#"ollama chat request failed: Post "http://u:***@h/\"x\"": connection refused"#
                .to_owned(),
        ),
        (
            chat(ChatEnd::Unread),
            "read ollama chat response: exceeds 1048576 bytes or failed".to_owned(),
        ),
    ] {
        let played = play(talk(&[]), None, &[begun(), end]);
        assert_eq!(played.end(), "failed in Failed after 2", "{want}");
        let last = played.finished.last.as_ref().expect("a last step");
        assert_eq!(String::from_utf8_lossy(&last.output), want);
        assert_eq!(played.finished.tokens, Tokens::default());
    }
}

/// A provider's answer with nothing but a reply.
fn replies(reply: &str) -> String {
    json!({"message": {"content": reply}}).to_string()
}

#[test]
fn an_answer_without_a_text_or_a_count_has_an_empty_one() {
    for body in ["{}", r#"{"message": {"content": 5}, "done": true}"#] {
        let script = [
            begun(),
            answered("ask", 200, body),
            replied("ask", r#"{"tool": "done"}"#),
        ];
        let played = play(talk(&[]), None, &script);
        let told = told(requests(&played)[1]);
        assert_eq!(told[1], "assistant: ");
        assert!(told[2].contains("unexpected end of JSON input"), "{told:?}");
        let tokens = Tokens {
            input: 7,
            output: 3,
        };
        assert_eq!(played.finished.tokens, tokens);
    }
}

/// The end of a tool of the first part, and what the model is told then.
fn after(edits: &[(&str, &str)], call: &str, ran: Option<Scripted>) -> String {
    let asks = [replied("ask", call)].into_iter().chain(ran);
    let script: Vec<_> = [begun()]
        .into_iter()
        .chain(asks)
        .chain([replied("ask", r#"{"tool": "done"}"#)])
        .collect();
    last(&play(talk(edits), None, &script))
}

#[test]
fn a_model_is_told_as_many_lines_of_an_output_as_the_tool_allows() {
    let opt = |cap: &str, output: &str| {
        let cap = format!("output_cap: {cap}");
        let ran = exit("opt", 0, output);
        after(&[("output_cap: 2", &cap)], r#"{"tool": "opt"}"#, Some(ran))
    };
    for (cap, output, want) in [
        ("2", "1\n2\n3\n4", "1\n2\n\n... 2 lines omitted"),
        ("2", "1\n2", "1\n2"),
        ("1", "1\n\n3", "1\n\n... 2 lines omitted"),
        ("0", "1\n2\n3", "1\n2\n3"),
        ("null", "1\n2\n3", "1\n2\n3"),
        ("9223372036854775807", "1\n2\n3", "1\n2\n3"),
    ] {
        assert_eq!(
            opt(cap, output),
            format!("user: {want}"),
            "{cap} {output:?}"
        );
    }
}

#[test]
fn only_the_output_of_a_program_is_cut_for_a_model() {
    let nudge = "config: {nudge_text: Look at it again.}";
    let capped = format!("{nudge}\n    output_cap: 1");
    let call = r#"{"tool": "change", "text": "b"}"#;
    let ran = exit("change", 0, "b");
    let told = after(&[(nudge, &capped)], call, Some(ran));
    assert_eq!(told, "user: b\n\nLook at it again.");
}

#[test]
fn a_tool_that_fails_is_the_models_to_handle() {
    let call = r#"{"tool": "echo_it", "text": "a"}"#;
    let ran = exit("echo_it", 3, "no");
    assert_eq!(after(&[], call, Some(ran)), "user: no");
}

#[test]
fn arguments_that_do_not_fit_run_no_tool() {
    for (call, want) in [
        (
            r#"{"tool": "opt", "parameters": null}"#,
            "the value is null where object is expected",
        ),
        (
            r#"{"tool": "opt", "parameters": [1]}"#,
            "the value is array where object is expected",
        ),
        (
            r#"{"tool": "opt", "in": {}}"#,
            "in.d is required and missing",
        ),
        (
            r#"{"tool": "opt", "all": {"items": [{"d": "a"}, {"d": 5}]}}"#,
            "all.items.1.d is integer where string is expected",
        ),
        (
            r#"{"tool": "opt", "none": []}"#,
            "none is array where object is expected",
        ),
        (
            r#"{"tool": "opt", "said": 1.5}"#,
            "said is number where string is expected",
        ),
        (
            r#"{"tool": "echo_it", "text": "a", "kind": "c"}"#,
            r"kind is c, not one of [b a]",
        ),
        (
            r#"{"tool": "hand_over", "parameters": [1]}"#,
            "the value is array where object is expected",
        ),
    ] {
        let tool = call.split('"').nth(3).expect("a tool");
        let want = json!({"reason": want, "tool": tool});
        let told = after(&[], call, None);
        let told = told.strip_prefix("user: ").expect("the user's");
        let told: Value = serde_json::from_str(told).expect("JSON");
        assert_eq!(told, want, "{call}");
    }
}

/// `echo_it` as a tool that shows the message it gets, whatever its input is.
fn shows(input: &str) -> [(String, String); 2] {
    let echo = "  - name: echo_it\n    type: exec\n    binary: printf\n    args: ['%s']\n";
    let shown = "  - name: echo_it\n    type: builtin\n    init: nudge_reread\n    \
                 config: {nudge_text: .}\n";
    [
        (echo.to_owned(), shown.to_owned()),
        (
            "      input: builtin.Message<types.Echo>\n      emits:\n        \
             - {signal: ToolDone, message: builtin.Message<builtin.Text>}\n        \
             - {signal: ToolFailed, message: builtin.Message<builtin.Text>}\n    argv:\n      \
             - {field: text, positional: true}\n"
                .to_owned(),
            format!(
                "      input: {input}\n      emits:\n        \
                 - {{signal: ToolDone, message: builtin.Message<builtin.Text>}}\n"
            ),
        ),
    ]
}

#[test]
fn the_arguments_are_the_message_of_the_tool() {
    for (input, arguments, want) in [
        ("builtin.Text", r#""x""#, r#""x""#),
        ("builtin.Text", "5", "5"),
        ("builtin.Text", "null", "{}"),
        ("builtin.Object", "[ 1 ]", "[1]"),
        ("builtin.Object", "null", "{}"),
        (
            "types.Echo",
            r#"{"text" : "<", "n": 3}"#,
            r#"{"text":"\u003c","n":3}"#,
        ),
    ] {
        let edits = shows(&format!("builtin.Message<{input}>"));
        let edits = edits
            .each_ref()
            .map(|(from, to)| (from.as_str(), to.as_str()));
        let call = format!(r#"{{"tool": "echo_it", "parameters": {arguments}}}"#);
        assert_eq!(after(&edits, &call, None), format!("user: {want}\n\n."));
    }
}

#[test]
fn a_run_without_a_limit_of_refused_replies_never_ends_for_them() {
    let limit = (", max_consecutive_parse_errors: 3", "");
    let mut script = vec![begun()];
    script.extend((0..5).map(|_| replied("ask", "x")));
    script.push(replied("ask", r#"{"tool": "done", "summary": "S"}"#));
    let played = play(talk(&[limit]), None, &script);
    assert_eq!(played.end(), "succeeded in Done after 18");
    assert_eq!(played.report(), "S\n");

    // The count is what a reversible tool leaves for its undo (R-TOOL-008).
    for (init, reply, want) in [
        (
            "init: parse_response",
            r#"{"tool": "done"}"#,
            "failed in Failed after 3",
        ),
        ("init: report_parse_error", "x", "failed in Failed after 4"),
    ] {
        let category = format!("{init}\n    category: word");
        let script = [begun(), replied("ask", reply)];
        let played = play(talk(&[limit, (init, &category)]), None, &script);
        assert_eq!(played.end(), want);
    }
}

#[test]
fn a_script_may_give_the_reply_itself() {
    let script = [
        begun(),
        raised("ask", "LLMResponded", "hm"),
        raised("ask", "LLMResponded", r#"{"tool": "done"}"#),
    ];
    let played = play(talk(&[]), None, &script);
    assert_eq!(told(requests(&played)[1])[1], "assistant: hm");
}

#[test]
fn a_run_is_cancelled_while_the_model_is_asked() {
    let mut engine = Engine::new(talk(&[]), None).expect("the engine runs the agent");
    for outcome in [begun(), replied("ask", "x")] {
        let Step::Effect(effect) = engine.next_step() else {
            panic!("the run ended");
        };
        let given = engine.resume(effect.id, outcome.outcome, Duration::ZERO);
        given.expect("the outcome is of the effect's kind");
    }
    assert!(matches!(engine.next_step(), Step::Effect(_)));
    let finished = engine.cancel();
    assert_eq!(finished.status.to_string(), "cancelled");
    assert_eq!(finished.state, "Work");
    let tokens = Tokens {
        input: 7,
        output: 3,
    };
    assert_eq!(finished.tokens, tokens);
}

#[test]
fn a_model_dialect_that_is_not_there_refuses_the_profile() {
    let files = TALK.iter().filter(|(path, _)| *path != "dialect.yaml");
    let files: Vec<_> = files.copied().collect();
    let refusal = check_texts(&files).expect_err("a file is not there");
    let unresolved = refusal.unresolved().iter();
    let unresolved: Vec<_> = unresolved.map(|reference| &reference.target).collect();
    assert_eq!(unresolved.len(), 2, "{unresolved:?}");
    // Another document in its place is none.
    let files = TALK.map(|(path, text)| match path {
        "dialect.yaml" => (path, TALK[1].1),
        _ => (path, text),
    });
    let error = EngineError::Config {
        tool: "ask".to_owned(),
        error: ChatConfigError::NoDialect.into(),
    };
    assert_eq!(refused(texts(&files)), error);
}

#[test]
fn a_profile_that_no_conversation_fits_is_refused() {
    let state = |tool: &str, state: &str| EngineError::ManifestState {
        tool: tool.to_owned(),
        state: state.to_owned(),
        target: "Work".to_owned(),
    };
    let asks = "manifest_state: Work\n      response_profile";
    for (from, to, want) in [
        (
            "config: {manifest_state: Work}",
            "config: {manifest_state: Last}",
            state("read_reply", "Last"),
        ),
        (
            asks,
            "manifest_state: Last\n      response_profile",
            state("ask", "Last"),
        ),
        (
            asks,
            "manifest_state: Nowhere\n      response_profile",
            EngineError::NoState {
                tool: "ask".to_owned(),
                state: "Nowhere".to_owned(),
            },
        ),
        (
            "phases: [Last]",
            "phases: [Done]",
            EngineError::NoPhase("close".to_owned()),
        ),
        (
            "output_cap: 2",
            "output_cap: two",
            EngineError::OutputCap("opt".to_owned()),
        ),
        (
            "output_cap: 2",
            "output_cap: 9223372036854775808",
            EngineError::OutputCap("opt".to_owned()),
        ),
        (
            "nudge_text: Look at it again.",
            "nudge_text: ''",
            EngineError::Config {
                tool: "nudge_reread".to_owned(),
                error: ChatConfigError::Field("nudge_text").into(),
            },
        ),
        (
            "auth: {type: none}",
            "auth: {type: bearer, credential_env: KEY}",
            EngineError::Config {
                tool: "ask".to_owned(),
                error: ChatConfigError::Auth("bearer".to_owned()).into(),
            },
        ),
    ] {
        assert_eq!(refused(talk(&[(from, to)])), want, "{to}");
    }
    // The limit of the machine ends no step before its own does.
    let refused = refused(talk(&[("max_time: 20", "max_time: 60")]));
    assert!(matches!(refused, EngineError::Limit { .. }), "{refused}");
}
