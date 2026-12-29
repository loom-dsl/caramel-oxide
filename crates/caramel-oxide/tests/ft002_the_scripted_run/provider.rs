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

//! `provider: ollama` in place of a dialect, and the response profile granite,
//! in the conversations of `talk/` (srd024-the-tool-kinds R7.1, R7.4).
//!
//! air-apparent v0.20261203.0, which is agent-kernel v0.20261203.0 under the
//! name the applications give it, sent a stub of Ollama the same request with
//! `provider: ollama` as with the dialect that it names, and it read the twelve
//! replies of `REPLIES` the same under granite as under qwen. Its system
//! messages under the two differed in one sentence. The runs were made offline
//! on 2026-12-06 for st045-the-applications-spec and
//! st049-the-ollama-provider-granite-and-max-duration, and nobody read its
//! source. Each reply named a tool of that run, `look`, where `opt` stands here.

use std::time::Duration;

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::engine::chat::{ChatConfigError, ChatRequest};
use caramel_oxide::engine::{Effect, Engine, EngineError, Request, Step};
use serde_json::Value;

use super::conversation::{ECHO, TALK, conversation, replied, requests, talk};
use super::helpers::{play, refused, with_core};

/// The dialect that `provider: ollama` takes the place of.
const DIALECT: &str = "dialect: dialect.yaml";
/// The sentence that the response profile qwen has and granite has not.
const STRICT: &str = " Do not include any other text.";

/// The replies that air-apparent read the same under both response profiles: an
/// envelope, a fenced envelope, a fenced call, text around an envelope, a bare
/// call, text around a bare call, a fenced call with text around it, a think
/// block, two calls, an unclosed envelope, prose, and text around braces with
/// more braces after.
const REPLIES: [&str; 12] = [
    "[tool_call]\n{\"tool\": \"opt\", \"parameters\": {}}\n[/tool_call]",
    "```json\n[tool_call]\n{\"tool\": \"opt\", \"parameters\": {}}\n[/tool_call]\n```",
    "```json\n{\"tool\": \"opt\", \"parameters\": {}}\n```",
    "Sure. [tool_call]\n{\"tool\": \"opt\", \"parameters\": {}}\n[/tool_call] Bye.",
    "{\"tool\": \"opt\", \"parameters\": {}}",
    "x {\"tool\": \"opt\", \"parameters\": {}} y",
    "Sure! ```json\n{\"tool\": \"opt\", \"parameters\": {}}\n``` bye",
    "<think>{\"tool\": \"nope\"}</think>[tool_call]{\"tool\": \"opt\", \"parameters\": {}}[/tool_call]",
    "[tool_call]{\"tool\": \"opt\", \"parameters\": {}}[/tool_call][tool_call]{\"tool\": \"done\", \"parameters\": {}}[/tool_call]",
    "[tool_call]{\"tool\": \"opt\", \"parameters\": {}}",
    "no call here",
    "Sure! {\"tool\": \"opt\", \"parameters\": {\"text\": \"}\"}} hope that helps {x}",
];

/// Returns the agent of `talk/` with each first text of `edits` replaced by the
/// second, and the vendored release's agent-core as the core root.
fn from_core(edits: &[(&str, &str)]) -> Checked<Agent> {
    let mut files = TALK.map(|(path, text)| (path, text.to_owned()));
    for (from, to) in edits {
        for (_, text) in &mut files {
            *text = text.replace(from, to);
        }
    }
    with_core(&files.each_ref().map(|(path, text)| (*path, text.as_str())))
}

#[test]
fn provider_ollama() {
    let script = conversation();
    let by_dialect = play(talk(&[]), None, &script);
    let by_provider = play(from_core(&[(DIALECT, "provider: ollama")]), None, &script);
    assert_eq!(by_provider.end(), "succeeded in Done after 36");
    assert_eq!(by_provider.record, by_dialect.record);
    let sent = requests(&by_provider);
    assert_eq!(sent, requests(&by_dialect));
    // What agent-kernel sent with the dialect, and so air-apparent with the
    // provider.
    let mut asked = include_str!("talk/asked.jsonl").lines();
    for number in [8, 10] {
        let body = String::from_utf8_lossy(&sent[number].body);
        assert_eq!(Some(&*body), asked.next(), "request {number}");
    }

    let both = ChatConfigError::Both {
        provider: "ollama".to_owned(),
        dialect: "dialect.yaml".to_owned(),
    };
    let other = |name: &str| ChatConfigError::Provider(name.to_owned());
    let both_text = "invoke_llm config names both provider \"ollama\" and dialect \
                     \"dialect.yaml\"; a dialect replaces the provider";
    let other_text = "unsupported invoke_llm provider \"nosuch\"; name a dialect instead";
    let neither_text = "config field \"dialect\" is missing, empty, or of another type";
    for (to, error, text) in [
        (
            "dialect: dialect.yaml\n      provider: ollama",
            both,
            both_text,
        ),
        ("provider: nosuch", other("nosuch"), other_text),
        ("provider: ''", ChatConfigError::Field("provider"), ""),
        ("provider: [ollama]", ChatConfigError::Field("provider"), ""),
        ("", ChatConfigError::Field("dialect"), neither_text),
    ] {
        if !text.is_empty() {
            assert_eq!(error.to_string(), text);
        }
        let want = EngineError::Config {
            tool: "ask".to_owned(),
            error: error.into(),
        };
        assert_eq!(refused(from_core(&[(DIALECT, to)])), want, "{to}");
    }
    // cohere waits for st052-the-request-words-and-cohere.
    let cohere = refused(from_core(&[(DIALECT, "provider: cohere")]));
    assert!(cohere.to_string().contains(&other("cohere").to_string()));
}

/// The system message of a request, and the messages after it as JSON.
fn told(request: &ChatRequest) -> (String, String) {
    let body: Value = serde_json::from_slice(&request.body).expect("a body is JSON");
    let messages = body["messages"].as_array().expect("messages");
    let system = messages[0]["content"].as_str().expect("a system message");
    let after = serde_json::to_string(&messages[1..]).expect("JSON");
    (system.to_owned(), after)
}

/// Gives the model's step every reply of [`REPLIES`] under `profile`, and returns
/// what each request told the model, with the one that came after the last.
fn read_under(profile: &str) -> Vec<(String, String)> {
    let tools = "kind: tool-selection\nschema_version: 1\n\
                 tools: [ask, read_reply, echo_it, opt, three]\n";
    let named = format!("response_profile: {profile}");
    let agent = talk(&[
        (include_str!("talk/machine.yaml"), ECHO),
        (include_str!("talk/selection.yaml"), tools),
        ("response_profile: qwen", &named),
    ]);
    let mut engine = Engine::new(agent, None).expect("the engine runs the agent");
    let mut said = Vec::new();
    for reply in REPLIES.iter().copied().map(Some).chain([None]) {
        let Step::Effect(Effect { id, request, .. }) = engine.next_step() else {
            panic!("the run ended:\n{}", engine.record());
        };
        let Request::Chat(request) = request else {
            panic!("{request:?} asks no model");
        };
        said.push(told(&request));
        let Some(reply) = reply else { break };
        let answer = replied("ask", reply);
        let given = engine.resume(id, answer.outcome, Duration::ZERO);
        given.expect("the engine waits for an answer");
    }
    said
}

#[test]
fn granite_profile() {
    let qwen = read_under("qwen");
    let granite = read_under("granite");
    assert_eq!(qwen.len(), REPLIES.len() + 1);
    assert!(qwen[0].0.contains(STRICT), "{}", qwen[0].0);
    for (number, (qwen, granite)) in qwen.iter().zip(&granite).enumerate() {
        assert_eq!(
            granite.0,
            qwen.0.replacen(STRICT, "", 1),
            "request {number}"
        );
        assert_ne!(granite.0, qwen.0);
        // What became of each reply is told the model the same under both.
        assert_eq!(granite.1, qwen.1, "request {number}");
    }

    let refusal = refused(talk(&[(
        "response_profile: qwen",
        "response_profile: nosuch",
    )]));
    let want = EngineError::Config {
        tool: "ask".to_owned(),
        error: ChatConfigError::ResponseProfile("nosuch".to_owned()).into(),
    };
    assert_eq!(refusal, want);
}
