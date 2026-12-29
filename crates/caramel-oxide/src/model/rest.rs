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

//! The rest-definition kind: REST clients whose operations are words, and
//! servers whose endpoints raise signals or run machines (the shape of
//! R-REST-001 and R-REST-002).
//!
//! Left to check, because each relates one name to another: a client's
//! profiles declared (R-REST-001), every path parameter declared under
//! `params` (R-REST-001), two endpoints of one server answering one method and
//! path (R-REST-002), and a client route beside a channel (R-APP-012).

use crate::finding::{NodePath, Statement};
use crate::syntax::Node;

use super::contract::{CONFIRMATION, SideEffect, side_effects};
use super::located::{Located, Value};
use super::parameter::{Param, is_open, params, references};
use super::read::{Fields, Reader, prose_at};
use super::tool::{Expansion, Import, expansions, imports};

/// The keynames each entry is read for; every other is kept as written.
const CLIENT_KEYS: [&str; 6] = [
    "base_url",
    "auth_ref",
    "limits_ref",
    "retry_ref",
    "resources",
    "operations",
];
const OPERATION_KEYS: [&str; 9] = [
    "method",
    "path",
    "params",
    "body",
    "response",
    "success",
    "failures",
    "side_effects",
    "reversibility",
];
const ANSWER_KEYS: [&str; 3] = ["status", "stage", "signal"];
const SERVER_KEYS: [&str; 3] = ["address", "allow_public_listener", "endpoints"];
const ENDPOINT_KEYS: [&str; 6] = ["method", "path", "binding", "signal", "request", "response"];

/// The operations a resource groups (R-REST-001).
const RESOURCE_VERBS: [&str; 4] = ["get", "set", "create", "delete"];

/// The HTTP methods that change no state (RFC 9110, section 9.2.1).
const SAFE_METHODS: [&str; 4] = ["GET", "HEAD", "OPTIONS", "TRACE"];

/// The classification an operation that cannot be recalled declares.
const IRREVERSIBLE: &str = "irreversible";

/// The binding whose endpoint raises a named signal (R-REST-002).
const EMIT_SIGNAL: &str = "emit_signal";

/// A rest-definition document's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestDefinition {
    /// The unit the definition names itself with.
    pub unit: Option<Located<String>>,
    /// The parameters a fragment declares.
    pub params: Vec<Located<Param>>,
    /// Where the `rest` mapping stands.
    pub rest: Option<Located<()>>,
    /// The REST grammar's version, `rest.version`.
    pub version: Option<Located<String>>,
    /// The auth profiles clients name.
    pub auth: Vec<RestProfile>,
    /// The limits profiles clients name.
    pub limits: Vec<RestProfile>,
    /// The retry profiles clients name.
    pub retry: Vec<RestProfile>,
    /// The clients, whose operations are words.
    pub clients: Vec<Located<Client>>,
    /// The servers, whose endpoints answer requests.
    pub servers: Vec<Located<Server>>,
    /// The units this one reaches (R-TOOL-005).
    pub imports: Vec<Located<Import>>,
    /// The fragments it expands (R-MODEL-002).
    pub expand: Vec<Located<Expansion>>,
    /// Every `$param(name)` written inside a scalar, by the parameter's name.
    pub references: Vec<Located<String>>,
}

/// A named auth, limits, or retry profile, as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestProfile {
    /// The profile's name.
    pub name: Located<String>,
    /// The profile, as written.
    pub value: Located<Value>,
}

/// One REST client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    /// The client's name.
    pub name: Located<String>,
    /// The URL its paths are relative to.
    pub base_url: Option<Located<String>>,
    /// The auth profile it uses.
    pub auth_ref: Option<Located<String>>,
    /// The limits profile it uses.
    pub limits_ref: Option<Located<String>>,
    /// The retry profile it uses.
    pub retry_ref: Option<Located<String>>,
    /// Its resources, each grouping operations on one path.
    pub resources: Vec<Located<Resource>>,
    /// Its operations listed directly.
    pub operations: Vec<Located<Operation>>,
    /// Every other keyname it carries, as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// A client's resource: a path and the operations on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// The resource's name.
    pub name: Located<String>,
    /// The path its operations share.
    pub path: Option<Located<String>>,
    /// Its operations, each named `get`, `set`, `create`, or `delete`.
    pub operations: Vec<Located<Operation>>,
}

/// One REST operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    /// The operation's name, or a resource operation's verb.
    pub name: Located<String>,
    /// The HTTP method.
    pub method: Option<Located<String>>,
    /// The path; a resource operation may take its resource's.
    pub path: Option<Located<String>>,
    /// The parameters it declares, as written.
    pub params: Option<Located<Value>>,
    /// The request's body, as written.
    pub body: Option<Located<Value>>,
    /// How the response maps to the message, as written.
    pub response: Option<Located<Value>>,
    /// The statuses and signal of a success.
    pub success: Option<Located<Answer>>,
    /// Each failure's statuses or stage, and its signal.
    pub failures: Vec<Located<Answer>>,
    /// The effects the operation has.
    pub side_effects: Vec<Located<SideEffect>>,
    /// How its effects can be reversed.
    pub reversibility: Option<Located<RestReversibility>>,
    /// Every other keyname it carries, such as `base_url_selector`, as
    /// written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// A response mapped to a signal: by statuses, or by the stage that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The HTTP statuses the answer maps.
    pub status: Vec<Located<u64>>,
    /// The stage that failed, such as `network_policy`.
    pub stage: Option<Located<String>>,
    /// The signal raised.
    pub signal: Option<Located<String>>,
    /// Every other keyname it carries, such as `domain_error_code`, as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// An operation's reversibility.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestReversibility {
    /// How the effects can be reversed.
    pub classification: Option<Located<String>>,
    /// How they are undone.
    pub undo: Option<Located<String>>,
    /// Whether the operation runs only once confirmed.
    pub requires_confirmation: Option<Located<bool>>,
}

/// One REST server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    /// The server's name.
    pub name: Located<String>,
    /// The address it listens on.
    pub address: Option<Located<String>>,
    /// Whether it may listen on an address other than loopback.
    pub allow_public_listener: Option<Located<bool>>,
    /// Its endpoints.
    pub endpoints: Vec<Located<Endpoint>>,
    /// Every other keyname it carries, such as `queue`, as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// One endpoint of a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// The endpoint's name.
    pub name: Located<String>,
    /// The HTTP method it answers.
    pub method: Option<Located<String>>,
    /// The path it answers.
    pub path: Option<Located<String>>,
    /// What answers it, such as `emit_signal` or `machine_request`.
    pub binding: Option<Located<String>>,
    /// The signal an `emit_signal` endpoint raises.
    pub signal: Option<Located<String>>,
    /// How the request maps, as written.
    pub request: Option<Located<Value>>,
    /// How the response maps, as written.
    pub response: Option<Located<Value>>,
    /// Every other keyname it carries, as written.
    pub other: Vec<(Located<String>, Located<Value>)>,
}

/// Reads a rest-definition document's body from its root mapping; it carries
/// `rest.version` (R-REST-001). A definition that expands a fragment, and a
/// fragment itself, is whole only once expanded, so its version is required
/// of the result (see [`super::expand`]).
pub(super) fn read(reader: &mut Reader, fields: &Fields<'_>) -> RestDefinition {
    const STATEMENT: Statement = Statement::Rest001;
    let references = references(reader, fields.node, &fields.path);
    let rest = reader
        .require(fields, "rest", STATEMENT, "a rest-definition")
        .and_then(|field| reader.fields(field.value, &field.path, STATEMENT, "`rest`"));
    let mut definition = RestDefinition {
        unit: prose_at(fields, "unit"),
        params: params(reader, fields),
        rest: None,
        version: None,
        auth: Vec::new(),
        limits: Vec::new(),
        retry: Vec::new(),
        clients: Vec::new(),
        servers: Vec::new(),
        imports: imports(reader, fields),
        expand: expansions(reader, fields),
        references,
    };
    if let Some(rest) = rest {
        let fragment = !definition.params.is_empty() || reader.is_bound();
        let whole = definition.expand.is_empty() && !fragment;
        definition.rest = Some(reader.located(rest.node, &rest.path, ()));
        definition.version = if whole {
            reader.required_text(&rest, "version", STATEMENT, "`rest`")
        } else {
            reader.text_at(&rest, "version", STATEMENT)
        };
        definition.auth = profiles(reader, &rest, "auth");
        definition.limits = profiles(reader, &rest, "limits");
        definition.retry = profiles(reader, &rest, "retry");
        definition.clients = named(reader, &rest, "clients", STATEMENT, client);
        definition.servers = named(reader, &rest, "servers", Statement::Rest002, server);
    }
    definition
}

/// Reads a mapping of named profiles, each kept as written.
fn profiles(reader: &mut Reader, rest: &Fields<'_>, key: &str) -> Vec<RestProfile> {
    let Some(field) = rest.get(key) else {
        return Vec::new();
    };
    let what = format!("`{key}`");
    let Some(profiles) = reader.fields(field.value, &field.path, Statement::Rest001, &what) else {
        return Vec::new();
    };
    profiles
        .each()
        .filter_map(|(name, field)| {
            let name = field.keyed(name?.to_owned());
            let value = field.written();
            Some(RestProfile { name, value })
        })
        .collect()
}

/// Reads a mapping of named entries with `read`, each keeping the span of
/// its value and a name located at its key.
fn named<T>(
    reader: &mut Reader,
    fields: &Fields<'_>,
    key: &str,
    statement: Statement,
    mut read: impl FnMut(&mut Reader, Located<String>, &Fields<'_>) -> T,
) -> Vec<Located<T>> {
    let Some(field) = fields.get(key) else {
        return Vec::new();
    };
    let what = format!("`{key}`");
    let Some(entries) = reader.fields(field.value, &field.path, statement, &what) else {
        return Vec::new();
    };
    let mut named = Vec::new();
    for (name, entry) in entries.each() {
        let Some(name) = name else { continue };
        let Some(body) = reader.fields(entry.value, &entry.path, statement, &format!("`{name}`"))
        else {
            continue;
        };
        let located = entry.keyed(name.to_owned());
        let value = read(reader, located, &body);
        named.push(entry.located(value));
    }
    named
}

fn client(reader: &mut Reader, name: Located<String>, fields: &Fields<'_>) -> Client {
    const STATEMENT: Statement = Statement::Rest001;
    Client {
        base_url: reader.required_text(fields, "base_url", STATEMENT, "a client"),
        auth_ref: reader.text_at(fields, "auth_ref", STATEMENT),
        limits_ref: reader.text_at(fields, "limits_ref", STATEMENT),
        retry_ref: reader.text_at(fields, "retry_ref", STATEMENT),
        resources: named(reader, fields, "resources", STATEMENT, resource),
        operations: named(
            reader,
            fields,
            "operations",
            STATEMENT,
            |reader, name, fields| operation(reader, name, fields, false),
        ),
        other: fields.others(&CLIENT_KEYS),
        name,
    }
}

/// Reads a resource, whose operations are among `get`, `set`, `create`, and
/// `delete` (R-REST-001).
fn resource(reader: &mut Reader, name: Located<String>, fields: &Fields<'_>) -> Resource {
    const STATEMENT: Statement = Statement::Rest001;
    if let Some(field) = fields.get("operations")
        && let Some(verbs) = reader.fields(field.value, &field.path, STATEMENT, "`operations`")
    {
        reader.only(
            &verbs,
            &RESOURCE_VERBS,
            STATEMENT,
            "a resource's `operations`",
        );
    }
    let operations = named(
        reader,
        fields,
        "operations",
        STATEMENT,
        |reader, name, fields| operation(reader, name, fields, true),
    );
    Resource {
        path: reader.text_at(fields, "path", STATEMENT),
        operations,
        name,
    }
}

/// Reads an operation: its method and path, its answers, and, when it
/// changes state, its side effects and reversibility (R-REST-001).
fn operation(
    reader: &mut Reader,
    name: Located<String>,
    fields: &Fields<'_>,
    on_resource: bool,
) -> Operation {
    const STATEMENT: Statement = Statement::Rest001;
    let what = "an operation";
    let method = reader.required_text(fields, "method", STATEMENT, what);
    let path = if on_resource {
        reader.text_at(fields, "path", STATEMENT)
    } else {
        reader.required_text(fields, "path", STATEMENT, what)
    };
    let changes_state = method
        .as_ref()
        .filter(|method| !is_open(&method.value))
        .is_some_and(|method| !SAFE_METHODS.contains(&method.value.to_ascii_uppercase().as_str()));
    if changes_state {
        for key in ["side_effects", "reversibility"] {
            reader.require(fields, key, STATEMENT, "an operation that changes state");
        }
    }
    Operation {
        params: fields.written_at("params"),
        body: fields.written_at("body"),
        response: fields.written_at("response"),
        success: fields
            .get("success")
            .and_then(|field| answer(reader, field.value, &field.path, STATEMENT)),
        failures: failures(reader, fields, STATEMENT),
        side_effects: side_effects(reader, fields, STATEMENT),
        reversibility: reversibility(reader, fields),
        other: fields.others(&OPERATION_KEYS),
        method,
        path,
        name,
    }
}

/// Reads `failures`, the answers that map a failed response to a signal, in
/// a REST operation or a model dialect.
pub(super) fn failures(
    reader: &mut Reader,
    fields: &Fields<'_>,
    statement: Statement,
) -> Vec<Located<Answer>> {
    reader.each_at(fields, "failures", statement, |reader, item, path| {
        answer(reader, item, path, statement)
    })
}

/// Reads an answer: the statuses, or the stage, that map to a signal.
fn answer(
    reader: &mut Reader,
    node: &Node,
    path: &NodePath,
    statement: Statement,
) -> Option<Located<Answer>> {
    let entry = reader.fields(node, path, statement, "an answer")?;
    if !entry.has("status") && !entry.has("stage") {
        let message = "an answer names the statuses, or the stage, it maps".to_owned();
        reader.refuse(statement, node.span(), path, message);
    }
    let answer = Answer {
        status: reader.integers_at(&entry, "status", statement),
        stage: reader.text_at(&entry, "stage", statement),
        signal: reader.required_text(&entry, "signal", statement, "an answer"),
        other: entry.others(&ANSWER_KEYS),
    };
    Some(reader.located(node, path, answer))
}

/// Reads `reversibility`; an operation declared `irreversible` requires
/// confirmation (R-REST-001).
fn reversibility(reader: &mut Reader, fields: &Fields<'_>) -> Option<Located<RestReversibility>> {
    const STATEMENT: Statement = Statement::Rest001;
    let field = fields.get("reversibility")?;
    let entry = reader.fields(field.value, &field.path, STATEMENT, "`reversibility`")?;
    let reversibility = RestReversibility {
        classification: reader.text_at(&entry, "classification", STATEMENT),
        undo: reader.text_at(&entry, "undo", STATEMENT),
        requires_confirmation: reader.boolean_at(&entry, CONFIRMATION, STATEMENT),
    };
    let irreversible = reversibility
        .classification
        .as_ref()
        .is_some_and(|class| class.value == IRREVERSIBLE);
    let confirmed = reader.is_open_at(&entry, CONFIRMATION)
        || reversibility
            .requires_confirmation
            .as_ref()
            .is_some_and(|flag| flag.value);
    if irreversible && !confirmed {
        let message = "an operation declared `irreversible` requires confirmation".to_owned();
        reader.refuse(STATEMENT, field.value.span(), &field.path, message);
    }
    Some(field.located(reversibility))
}

/// Reads a server: a loopback `address` unless it allows a public listener,
/// and its endpoints (R-REST-002).
fn server(reader: &mut Reader, name: Located<String>, fields: &Fields<'_>) -> Server {
    const STATEMENT: Statement = Statement::Rest002;
    let address = reader.required_text(fields, "address", STATEMENT, "a server");
    let allow_public_listener = reader.boolean_at(fields, "allow_public_listener", STATEMENT);
    let public = reader.is_open_at(fields, "allow_public_listener")
        || allow_public_listener
            .as_ref()
            .is_some_and(|flag| flag.value);
    if let Some(address) = &address
        && !public
        && !is_loopback(&address.value)
    {
        let message = format!(
            "the address `{}` is not loopback, and the server does not carry `allow_public_listener`",
            address.value
        );
        reader.refuse(STATEMENT, address.span, &address.node, message);
    }
    Server {
        endpoints: named(reader, fields, "endpoints", STATEMENT, endpoint),
        other: fields.others(&SERVER_KEYS),
        address,
        allow_public_listener,
        name,
    }
}

/// Reads an endpoint, which names its method, path, and binding; an
/// `emit_signal` binding names its signal (R-REST-002).
fn endpoint(reader: &mut Reader, name: Located<String>, fields: &Fields<'_>) -> Endpoint {
    const STATEMENT: Statement = Statement::Rest002;
    let what = "an endpoint";
    let binding = reader.required_text(fields, "binding", STATEMENT, what);
    let emits = binding
        .as_ref()
        .is_some_and(|binding| binding.value == EMIT_SIGNAL);
    let signal = if emits {
        reader.required_text(fields, "signal", STATEMENT, "an `emit_signal` endpoint")
    } else {
        reader.text_at(fields, "signal", STATEMENT)
    };
    Endpoint {
        method: reader.required_text(fields, "method", STATEMENT, what),
        path: reader.required_text(fields, "path", STATEMENT, what),
        request: fields.written_at("request"),
        response: fields.written_at("response"),
        other: fields.others(&ENDPOINT_KEYS),
        binding,
        signal,
        name,
    }
}

/// Reports whether an address's host is loopback: `localhost`, an IPv4
/// address in 127.0.0.0/8, or `::1`.
fn is_loopback(address: &str) -> bool {
    let host = match address.strip_prefix('[') {
        Some(bracketed) => bracketed
            .split_once(']')
            .map_or(bracketed, |(host, _)| host),
        None if address.matches(':').count() > 1 => address,
        None => address.split_once(':').map_or(address, |(host, _)| host),
    };
    if host == "localhost" || host == "::1" {
        return true;
    }
    let octets: Vec<&str> = host.split('.').collect();
    octets.len() == 4
        && octets[0] == "127"
        && octets.iter().all(|octet| octet.parse::<u8>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::findings;
    use super::*;

    /// A rest-definition's first four lines; a case starts on line 5.
    const HEAD: &str = "kind: rest-definition\nschema_version: 1\nrest:\n  version: v1\n";

    #[test]
    fn rest_shapes_are_refused_where_they_are_written() {
        let client = |operation: &str| {
            format!(
                "{HEAD}  clients:\n    c:\n      base_url: https://x\n      operations:\n        o: {operation}\n"
            )
        };
        let server = |address: &str, endpoint: &str| {
            format!(
                "{HEAD}  servers:\n    s:\n      {address}\n      endpoints:\n        e: {endpoint}\n"
            )
        };
        let cases: [(&str, String, &[&str]); 4] = [
            (
                "an emit_signal endpoint without its signal",
                server(
                    "address: 127.0.0.1:0",
                    "{method: POST, path: /e, binding: emit_signal}",
                ),
                &["R-REST-002 9:12-9:58 /rest/servers/s/endpoints/e"],
            ),
            (
                "a public listener the server allows",
                server(
                    "address: 0.0.0.0:80\n      allow_public_listener: true",
                    "{method: GET, path: /h, binding: health}",
                ),
                &[],
            ),
            (
                "an operation without its path",
                client("{method: GET}"),
                &["R-REST-001 9:12-9:25 /rest/clients/c/operations/o"],
            ),
            (
                "a failure mapping neither statuses nor a stage",
                client("{method: GET, path: /o, failures: [{signal: F}]}"),
                &["R-REST-001 9:47-9:58 /rest/clients/c/operations/o/failures/0"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }

    #[test]
    fn loopback_addresses_are_told_apart() {
        for address in [
            "127.0.0.1:0",
            "127.1.2.3:80",
            "localhost:8080",
            "[::1]:9000",
            "::1",
        ] {
            assert!(is_loopback(address), "loopback: {address}");
        }
        for address in [
            "0.0.0.0:8080",
            "10.0.0.1:80",
            "example.com:80",
            "128.0.0.1:1",
        ] {
            assert!(!is_loopback(address), "public: {address}");
        }
    }
}
