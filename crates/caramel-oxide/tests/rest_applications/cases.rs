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

//! The cases: what an exec step prints, the step that reads it, and what the
//! server answers (st047-the-rest-client-and-compose-widened R2.2).

use std::fs;

use caramel_oxide::engine::json::{self, Value};

use super::documents::RECORD;

/// The port the record's server listened on. A run on another port has its
/// port in place of this one.
pub const PORT: u16 = 18356;

/// The step that reads what the exec step printed.
pub enum Step {
    /// A `rest_client_invoke` of the operation.
    Rest(&'static str),
    /// A `compose` with the template and its inputs.
    Compose {
        template: &'static str,
        inputs: &'static [(&'static str, &'static str)],
    },
}

/// One case.
pub struct Case {
    pub name: &'static str,
    pub step: Step,
    /// What the exec step prints.
    pub seed: &'static str,
    /// The status, the type, and the body of the answer to a request.
    pub reply: Option<(u16, &'static str, &'static str)>,
}

const JSON: &str = "application/json";

/// What rag-server's request machine sends on: the request's embeddings and
/// their count.
const EMBEDDINGS: &str = r#"{"n_results": 3, "other": "x", "query_embeddings": [[0.5, 1, 2000]]}"#;

/// The output of a step that resolved the collection, as `rag_query` reads it.
const RESOLVED: &str = r#"{"carried": {"n_results": 2, "query_embeddings": [[0.5, 1]]}, "mapped": {"collection_id": "col one"}}"#;

/// The output of a step that embedded a document, as `add_records` reads it.
const EMBEDDED: &str = r#"{"carried": {"documents": "a <b> é", "embeddings": [0.5, 1], "ids": "i-1"}, "mapped": {"collection_id": "c"}}"#;

/// Returns the cases, in the order of the record.
pub fn cases() -> Vec<Case> {
    use Step::{Compose, Rest};
    let rest = |name, step, seed, reply| Case {
        name,
        step: Rest(step),
        seed,
        reply,
    };
    let compose = |name, template, inputs, seed| Case {
        name,
        step: Compose { template, inputs },
        seed,
        reply: None,
    };
    let answer = |status, body| Some((status, JSON, body));
    vec![
        rest(
            "rag_resolve_collection: the parameters from the previous result",
            "rag_resolve_collection",
            EMBEDDINGS,
            answer(200, r#"{"id":"c-1","name":"corpus"}"#),
        ),
        rest(
            "rag_resolve_collection: a field that is not there",
            "rag_resolve_collection",
            r#"{"query_embeddings": [[0.5]]}"#,
            None,
        ),
        rest(
            "rag_resolve_collection: a null",
            "rag_resolve_collection",
            r#"{"n_results": null, "query_embeddings": [[0.5]]}"#,
            None,
        ),
        rest(
            "rag_resolve_collection: an output that is no object",
            "rag_resolve_collection",
            "plain text",
            None,
        ),
        rest(
            "rag_query: the path and the body from the previous result",
            "rag_query",
            RESOLVED,
            answer(
                200,
                r#"{"distances":[[0.25]],"documents":[["d <b>"]],"ids":[["a"]],"metadatas":[[{"k":1}]]}"#,
            ),
        ),
        rest(
            "rag_query: a rejected query",
            "rag_query",
            RESOLVED,
            answer(422, r#"{"error":"bad"}"#),
        ),
        rest(
            "query: auth none and a query that is declared",
            "query",
            "{}",
            Some((
                200,
                "application/atom+xml",
                "<feed><entry>a &amp; b</entry></feed>",
            )),
        ),
        rest(
            "add_records: a compensation that is not run",
            "add_records",
            EMBEDDED,
            answer(201, "true"),
        ),
        rest(
            "delete_records: the explicit input",
            "delete_records",
            r#"{"collection": "c", "ids": "i-1"}"#,
            answer(200, "[]"),
        ),
        rest(
            "delete_records: a field that it does not declare",
            "delete_records",
            r#"{"collection": "c", "extra": 1, "ids": "i-1"}"#,
            None,
        ),
        compose(
            "compose: json slots",
            r#"{"q": {{ json q }}, "n": {{ json n }}, "none": {{ json none }}, "all": {{ json all }}}"#,
            &[
                ("q", "$.q"),
                ("n", "$.n"),
                ("none", "$.nope"),
                ("all", "$."),
            ],
            r#"{"n": 1.50, "q": "a \"<b>\" & é"}"#,
        ),
        compose(
            "compose: the whole previous output",
            "[{{ whole }}] [{{ json whole }}]",
            &[("whole", "$.")],
            "line one\nline \"two\"",
        ),
    ]
}

/// Returns the record, by the name of each case.
pub fn recorded() -> Value {
    let text = fs::read_to_string(RECORD).expect("the record is there");
    json::parse(text.as_bytes()).expect("the record is JSON")
}
