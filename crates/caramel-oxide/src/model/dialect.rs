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

//! The llm-configuration kind: a model dialect, one POST request and its
//! reply (R-MODEL-007). Every part of the statement is shape, so nothing is
//! left to check.
//!
//! `native_tools` is beyond the statement, which gives a dialect no such key. The
//! dialects that words are run with have it (srd024-the-tool-kinds R7.8).

use crate::finding::Statement;

use super::located::{Located, Value};
use super::read::{Fields, Reader};
use super::rest::{Answer, failures};

/// The keys a dialect carries, beside its header, and no other (R-MODEL-007,
/// srd024-the-tool-kinds R7.8).
///
/// The request is a POST by the statement's own words, so a dialect names no
/// method: `method` is another key, whatever its value.
const KEYS: [&str; 10] = [
    "kind",
    "schema_version",
    "unit",
    "provider_name",
    "path",
    "auth",
    "body",
    "response",
    "native_tools",
    "failures",
];
/// The keys of `native_tools`, and no other.
const NATIVE_KEYS: [&str; 7] = [
    "declaration",
    "calls",
    "name",
    "arguments",
    "id",
    "call_message",
    "result_message",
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
    /// How the provider takes tools and gives calls of them.
    pub native_tools: Option<Located<NativeTools>>,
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

/// How a provider takes tools, and gives calls of them apart from the reply's
/// text (srd024-the-tool-kinds R7.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeTools {
    /// The template that tells the provider of one tool, as written.
    pub declaration: Option<Located<Value>>,
    /// The path to the reply's calls.
    pub calls: Option<Located<String>>,
    /// The path from a call to the name of its tool.
    pub name: Option<Located<String>>,
    /// The path from a call to its arguments.
    pub arguments: Option<Located<String>>,
    /// The path from a call to what the provider knows it by.
    pub id: Option<Located<String>>,
    /// The template of the message that a call is in the history, as written.
    pub call_message: Option<Located<Value>>,
    /// The template of the message that its result is, as written.
    pub result_message: Option<Located<Value>>,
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
        auth: fields.written_at("auth"),
        body: fields.written_at("body"),
        response: reply(reader, fields),
        native_tools: native_tools(reader, fields),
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
    Some(field.located(reply))
}

fn native_tools(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<NativeTools>> {
    const STATEMENT: Statement = Statement::Model007;
    const WHAT: &str = "`native_tools`";
    let field = fields.get("native_tools")?;
    let entry = reader.fields(field.value, &field.path, STATEMENT, WHAT)?;
    reader.only(&entry, &NATIVE_KEYS, STATEMENT, WHAT);
    let native = NativeTools {
        declaration: entry.written_at("declaration"),
        calls: reader.text_at(&entry, "calls", STATEMENT),
        name: reader.text_at(&entry, "name", STATEMENT),
        arguments: reader.text_at(&entry, "arguments", STATEMENT),
        id: reader.text_at(&entry, "id", STATEMENT),
        call_message: entry.written_at("call_message"),
        result_message: entry.written_at("result_message"),
    };
    Some(field.located(native))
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

    #[test]
    fn native_tools_is_a_mapping_of_its_own_keys() {
        for (native, want) in [
            ("{calls: $.calls, declaration: {}, id: ''}", &[][..]),
            ("[]", &["R-MODEL-007 8:15-8:17 /native_tools"]),
            ("on", &["R-MODEL-007 8:15-8:17 /native_tools"]),
            (
                "{calls: [], stream: on}",
                &[
                    "R-MODEL-007 8:23-8:25 /native_tools/calls",
                    "R-MODEL-007 8:27-8:33 /native_tools/stream",
                ],
            ),
        ] {
            let text = format!("{DIALECT}native_tools: {native}\n");
            assert_eq!(findings(&text), want, "case: {native}");
        }
    }
}
