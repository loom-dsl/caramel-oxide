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

//! `answer_only` and `user_prompt_from` of `invoke_llm` in runs of
//! `caramel-oxide`, whose provider is a server on this host
//! (srd024-the-tool-kinds R7.12, R7.13).
//!
//! The profile of `users_turn/` runs `ctx`, which prints a JSON object, then
//! `other`, which prints a text, then asks the model. `asked.jsonl` holds the
//! requests that air-apparent v0.20261203.0, which is agent-kernel
//! v0.20261203.0 under the name the applications give it, sent a stub of
//! Ollama for the first five cases, offline on 2026-12-06 for
//! st045-the-applications-spec. Nobody read its source. Where there is a Go
//! engine, it goes through the same runs.

use std::fs;

use super::operations::CARAMEL_OXIDE;
use super::program::serve;
use super::talk::{Run, Talk, answer, ended, programs};

/// Where the profile is.
const USERS_TURN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/ft004_the_declared_wire/users_turn"
);

/// The last field of the model's `config`, after which a case writes its own.
const LAST: &str = "      system_prompt: \"SYS\"\n";

/// Runs `program` over the profile with the fields `more` beside the model's
/// others, and returns the bodies of the requests it sent, which a model
/// answers with "the answer", and how the run ended.
fn run(program: &str, more: &str) -> (Vec<String>, Run) {
    let talk = Talk::of(USERS_TURN);
    talk.edit("declarations.yaml", LAST, &format!("{LAST}{more}"));
    let mut running = talk.command(program).spawn().expect("it starts");
    let mut sent = Vec::new();
    while let Ok(stream) = talk.asked(&mut running) {
        let request = serve(&stream, &answer("the answer"));
        sent.push(request["body"].as_str().expect("a body").to_owned());
    }
    (sent, ended(running))
}

#[test]
fn the_users_turn_and_the_answer() {
    let asked = fs::read_to_string(format!("{USERS_TURN}/asked.jsonl")).expect("the requests");
    let cases = [
        "",
        "      user_prompt_from: $from(ctx)\n      answer_only: true\n",
        "      user_prompt_from: $from(ctx)\n",
        "      answer_only: true\n",
        "      user_prompt_from: $from(ctx).q\n",
    ];
    for program in programs() {
        for (more, asked) in cases.into_iter().zip(asked.lines()) {
            let (sent, done) = run(program, more);
            assert_eq!(done.code, Some(0), "{program}: {more}: {}", done.stderr);
            assert_eq!(done.stdout, "the answer\n", "{program}: {more}");
            assert_eq!(sent, [asked], "{program}: {more}");
        }
    }

    // A read that fails ends the step, and the model is not asked. air-apparent
    // asks it with the output of the step that ended last.
    for (more, reason) in [
        (
            "$from(ctx).nope",
            r#"selector "$from(ctx).nope": path "nope" not found in step "ctx" output"#,
        ),
        (
            "$from(other).x",
            r#"selector "$from(other).x": step "other" output is not a JSON object"#,
        ),
    ] {
        let (sent, done) = run(CARAMEL_OXIDE, &format!("      user_prompt_from: {more}\n"));
        assert_eq!(sent, Vec::<String>::new(), "{more}");
        assert_eq!(done.code, Some(2), "{more}: {}", done.stderr);
        assert_eq!(done.stdout, format!("{reason}\n"), "{more}");
        let last = format!(" run failed at ask: Other -> Asked on CommandError: {reason}\n");
        assert!(done.stderr.contains(&last), "{more}: {}", done.stderr);
    }

    // A label that no step before it has is judged before the run, and a form
    // that is no $from(...) refuses the profile.
    let (sent, done) = run(CARAMEL_OXIDE, "      user_prompt_from: $from(nobody)\n");
    assert_eq!((sent.len(), done.code), (0, Some(1)), "{}", done.stderr);
    let finding = "publishes `nobody`, which `ask` reads with `$from(nobody).$`";
    assert!(done.stderr.contains(finding), "{}", done.stderr);
    for more in ["\"literal text\"", "$.q"] {
        let (sent, done) = run(CARAMEL_OXIDE, &format!("      user_prompt_from: {more}\n"));
        assert_eq!(
            (sent.len(), done.code),
            (0, Some(1)),
            "{more}: {}",
            done.stderr
        );
        let form = more.trim_matches('"');
        let refused = format!(
            "Error: profile.yaml is refused: tool ask: config field \"user_prompt_from\" is \
             {form:?}, which is no $from(label) selector\n"
        );
        assert!(done.stderr.contains(&refused), "{more}: {}", done.stderr);
    }
}
