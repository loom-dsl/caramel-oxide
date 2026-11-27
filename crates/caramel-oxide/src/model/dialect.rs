// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The llm-configuration kind: a model dialect, one POST request and its
//! reply (R-MODEL-007). Every part of the statement is shape, so nothing is
//! left to check.

use crate::finding::Statement;

use super::located::{Located, Value};
use super::read::{Fields, Reader, value};
use super::rest::{Answer, failures};

/// The keys a dialect carries, beside its header, and no other (R-MODEL-007).
///
/// The request is a POST by the statement's own words, so a dialect names no
/// method: `method` is another key, whatever its value.
const KEYS: [&str; 9] = [
    "kind",
    "schema_version",
    "unit",
    "provider_name",
    "path",
    "auth",
    "body",
    "response",
    "failures",
];

/// An llm-configuration document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialect {
    /// The dialect's lowercase-kebab unit name.
    pub unit: Option<Located<String>>,
    /// The provider it reaches.
    pub provider_name: Option<Located<String>>,
    /// The request's rooted path.
    pub path: Option<Located<String>>,
    /// The auth profile, as written.
    pub auth: Option<Located<Value>>,
    /// The body template filled from the call's parameters, as written.
    pub body: Option<Located<Value>>,
    /// Where the reply's text and token counts are read.
    pub response: Option<Located<Reply>>,
    /// The statuses mapped to signals.
    pub failures: Vec<Located<Answer>>,
}

/// Where a dialect reads its reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The path to the reply's text.
    pub text: Option<Located<String>>,
    /// Whether a reply without text is a failure.
    pub text_required: Option<Located<bool>>,
    /// The path to the input token count.
    pub input_tokens: Option<Located<String>>,
    /// The path to the output token count.
    pub output_tokens: Option<Located<String>>,
}

/// Reads an llm-configuration document's body from its root mapping.
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> Dialect {
    const STATEMENT: Statement = Statement::Model007;
    reader.only(fields, &KEYS, STATEMENT, "a model dialect");
    reader.require(fields, "unit", STATEMENT, "a model dialect");
    let path = reader.required_text(fields, "path", STATEMENT, "a model dialect");
    if let Some(path) = &path
        && !path.value.starts_with('/')
    {
        let message = format!("the request's path `{}` is not rooted at `/`", path.value);
        reader.refuse(STATEMENT, path.span, &path.node, message);
    }
    Dialect {
        unit: reader.kebab_at(fields, "unit", STATEMENT),
        provider_name: reader.required_text(fields, "provider_name", STATEMENT, "a model dialect"),
        auth: fields
            .get("auth")
            .map(|field| value(field.value, &field.path)),
        body: fields
            .get("body")
            .map(|field| value(field.value, &field.path)),
        response: reply(reader, fields),
        failures: failures(reader, fields, STATEMENT),
        path,
    }
}

fn reply(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<Reply>> {
    const STATEMENT: Statement = Statement::Model007;
    let field = fields.get("response")?;
    let entry = reader.fields(field.value, &field.path, STATEMENT, "`response`")?;
    let reply = Reply {
        text: reader.text_at(&entry, "text", STATEMENT),
        text_required: reader.boolean_at(&entry, "text_required", STATEMENT),
        input_tokens: reader.text_at(&entry, "input_tokens", STATEMENT),
        output_tokens: reader.text_at(&entry, "output_tokens", STATEMENT),
    };
    Some(Located::new(reply, field.value.span(), field.path))
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::findings;

    /// A dialect's keys but `method`; a case's line 8 adds one.
    const DIALECT: &str = "kind: llm-configuration\nschema_version: 1\nunit: chat\n\
                           provider_name: example\npath: /v1/chat\nauth: {type: bearer}\n\
                           body: {model: m}\n";

    #[test]
    fn a_method_is_another_key_whatever_its_value() {
        for method in ["POST", "GET"] {
            let text = format!("{DIALECT}method: {method}\n");
            assert_eq!(
                findings(&text),
                ["R-MODEL-007 8:1-8:7 /method"],
                "case: method {method}"
            );
        }
        assert!(
            findings(DIALECT).is_empty(),
            "a dialect without a method maps clean"
        );
    }
}
