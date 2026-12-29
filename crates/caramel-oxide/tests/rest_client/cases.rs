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

//! The steps both programs take: the operation one calls, what it reads, and how
//! its server answers.

use std::collections::BTreeMap;
use std::fs;

use caramel_oxide::engine::json::{self, Value};

use super::documents::{Operation, RECORD, operations, vendored};

/// Where the server of the record stood in GitHub's place. An answer's output
/// names it, so the record, the cases, and the definitions have this port, which
/// is nowhere in them for another reason.
pub const ADDRESS: (&str, u16) = ("127.0.0.1", 18204);

/// The value that stands for a credential.
pub const CREDENTIAL: &str = "not-a-token";

/// The fields of a request that stand in the path of some operation, each with
/// the parameter it is read into.
pub const PATH_VALUES: [(&str, &str); 6] = [
    ("owner", "owner"),
    ("name", "repo"),
    ("issue", "issue"),
    ("label", "label"),
    ("milestone", "milestone"),
    ("person", "assignee"),
];

/// The request of a run as the words make it.
const USUAL: &str = r#"{
    "owner": "mesh-intelligence", "name": "caramel-oxide", "issue": "204",
    "title": "A title", "body": "A text.", "labels": ["bug", "in progress"],
    "milestone_number": 5, "person": "someone", "label": "in progress",
    "color": "ffaa00", "description": "Work under way", "milestone": "5",
    "milestone_title": "2026-12-08", "milestone_description": "A sprint",
    "due_on": "2026-12-08T00:00:00Z", "reaction": "+1"
}"#;

/// One with the values that a path, a query, or a body could get wrong.
const AWKWARD: &str = r#"{
    "owner": "o w/é?#%2F", "name": "..a;b,!*'()[]{}|\\^`\"", "issue": 204,
    "title": "T <&> \"q\" \\ / é漢😀\u2028\u2029", "body": " \n\r\t\b\f\u0001\u007f<b>&amp;",
    "labels": [], "milestone_number": null, "person": "a.b-c_d~$&+:=@",
    "label": "a/b c&<>+=@:~$", "color": "", "description": "é", "milestone": 1234567,
    "milestone_title": "\"", "milestone_description": "{{ params.title }}",
    "due_on": "2026-12-08T00:00:00+01:00", "reaction": "-1"
}"#;

/// What GitHub could answer any of the operations with.
const ANSWER: &str = r#"{"number":7,"id":12345678901234567890,"title":"T","body":"<b>&é",
    "state":"open","state_reason":null,"html_url":"https://github.com/o/r/issues/7",
    "created_at":"2026-01-01T00:00:00Z","user":{"login":"me"},"login":"me","name":"n",
    "assignees":[{"login":"me","z":1.50,"a":1e2}],"labels":[],"milestone":{"title":"M","number":5},
    "color":"c","due_on":null,"content":"+1"}"#;

const JSON: &[(&str, &str)] = &[("Content-Type", "application/json; charset=utf-8")];

/// Texts of a definition, each with the one in its place.
type Edits = &'static [(&'static str, &'static str)];

/// Values that are refused, or that an awkward request has no place for: the
/// case's name, the operation, the field, and its value.
const VALUES: &[(&str, &str, &str, Option<&str>)] = &[
    (
        "labels of all types",
        "create_issue",
        "labels",
        Some(r#"["é", 1, 2.50, 1e21, 1e-7, true, null, {"b": [], "a": "<"}]"#),
    ),
    (
        "a number of 20 digits",
        "set_milestone",
        "milestone_number",
        Some("12345678901234567890"),
    ),
    (
        "an object",
        "set_milestone",
        "milestone_number",
        Some(r#"{"z": 1, "a": 2}"#),
    ),
    (
        "every mark of ASCII",
        "get_label",
        "label",
        Some(r##"" !\"#$%&'()*+,-./09:;<=>?@AZ[\\]^_`az{|}~""##),
    ),
    ("a number below 1e-4", "get_label", "label", Some("0.00001")),
    ("a truth", "get_label", "label", Some("true")),
    (
        "a list in a path",
        "get_label",
        "label",
        Some(r#"["a", null, 1]"#),
    ),
    ("an empty list in a path", "get_label", "label", Some("[]")),
    (
        "an object in a path",
        "get_label",
        "label",
        Some(r#"{"b": 1, "a": "x y"}"#),
    ),
    ("a null in a path", "get_issue", "owner", Some("null")),
    (
        "an empty text in a path",
        "get_issue",
        "owner",
        Some(r#""""#),
    ),
    ("a blank in a path", "get_issue", "owner", Some(r#"" \t""#)),
    ("a missing field", "get_issue", "owner", None),
    (
        "a title that is a number",
        "create_issue",
        "title",
        Some("5"),
    ),
    (
        "a title that is null",
        "create_issue",
        "title",
        Some("null"),
    ),
    (
        "labels that are a text",
        "add_labels",
        "labels",
        Some(r#""bug""#),
    ),
    (
        "a path fault before one of the body",
        "set_assignee",
        "issue",
        Some("null"),
    ),
];

/// Statuses that the usual requests are not answered with.
const STATUSES: &[(&str, u16)] = &[
    ("get_issue", 401),
    ("get_issue", 403),
    ("get_issue", 404),
    ("get_issue", 410),
    ("get_issue", 500),
    ("get_issue", 502),
    ("get_issue", 503),
    ("get_issue", 504),
    ("create_issue", 422),
    ("create_reaction", 200),
    ("check_assignee", 404),
    ("get_issue", 418),
    ("get_issue", 301),
    ("create_issue", 200),
];

/// Answers with the status 200 and a body of each kind.
const BODIES: &[(&str, &str, &[u8])] = &[
    ("an empty answer", "get_issue", b""),
    ("a blank answer", "get_issue", b" \n"),
    ("a list", "list_comments", b"[{\"b\": 1, \"a\": \"<\"}]\n"),
    ("an empty list", "list_milestones", b"[]"),
    ("an object for a list", "list_comments", b"{\"raw\": 5}"),
    ("a list for an object", "get_issue", b"[1]"),
    ("a text", "get_issue", b"<h1>no JSON</h1>\n"),
    ("null", "get_issue", b"null"),
    ("a number", "get_issue", b"5"),
    ("a JSON text", "get_issue", b"\"x\""),
    ("two objects", "get_issue", b"{\"title\": 1} {\"title\": 2}"),
    (
        "a name that comes twice",
        "get_issue",
        b"{\"title\": 1, \"title\": 2}\n\n",
    ),
    ("a text that is no UTF-8", "get_issue", b"x\xff\xfey\0"),
    (
        "JSON that is no UTF-8",
        "get_issue",
        b"{\"title\": \"\xff\xfe\"}",
    ),
];

const HEADERS: &[(&str, &str)] = &[
    ("X-Twice", "1"),
    ("x-twice", "2, 3"),
    ("X-Latin", "\u{e9}<"),
    ("X-Empty", ""),
    ("Set-Cookie", "a=1"),
    ("Set-Cookie", "b=2"),
    ("X_Under", "u"),
];

const REQUEST_LIMIT: &str = "max_request_bytes: 1048576";
const RESPONSE_LIMIT: &str = "max_response_bytes: 8388608";
const HOSTS: &str = "hosts: [127.0.0.1]";

/// Definitions with other limits. The body of the issue has 81 bytes, and the
/// answer 14.
const EDITED: &[(&str, &str, Edits)] = &[
    (
        "a long body",
        "create_issue",
        &[(REQUEST_LIMIT, "max_request_bytes: 80")],
    ),
    (
        "a body at its limit",
        "create_issue",
        &[(REQUEST_LIMIT, "max_request_bytes: 81")],
    ),
    (
        "a long answer",
        "get_issue",
        &[(RESPONSE_LIMIT, "max_response_bytes: 13")],
    ),
    (
        "an answer at its limit",
        "get_issue",
        &[(RESPONSE_LIMIT, "max_response_bytes: 14")],
    ),
    (
        "another host in the policy",
        "get_issue",
        &[(HOSTS, "hosts: [elsewhere]")],
    ),
    (
        "another scheme in the policy",
        "get_issue",
        &[("schemes: [http]", "schemes: [https]")],
    ),
    (
        "another port in the policy",
        "get_issue",
        &[("ports: [18204]", "ports: [443, 80]")],
    ),
    (
        "a denied host before a long body",
        "create_issue",
        &[
            (HOSTS, "hosts: [elsewhere]"),
            (REQUEST_LIMIT, "max_request_bytes: 80"),
        ],
    ),
];

/// Places outside the network policy: the scheme, the host, and the port.
const REDIRECTS: &[(&str, &str, &str, &str, Option<u16>)] = &[
    (
        "a redirect to another host",
        "create_issue",
        "http",
        "elsewhere",
        Some(ADDRESS.1),
    ),
    (
        "a redirect to another scheme",
        "get_issue",
        "https",
        ADDRESS.0,
        Some(ADDRESS.1),
    ),
    (
        "a redirect to the scheme's port",
        "delete_label",
        "http",
        ADDRESS.0,
        None,
    ),
];

/// One step.
pub struct Case {
    pub name: String,
    pub operation: String,
    /// The run's request, whose fields the operation reads.
    pub request: String,
    pub edits: Edits,
    /// The value of the credential's variable.
    pub credential: &'static str,
    pub reply: Reply,
}

/// What the server does with a request.
pub enum Reply {
    Answer {
        status: u16,
        headers: &'static [(&'static str, &'static str)],
        body: Vec<u8>,
    },
    /// Sends the client on to a place outside the network policy.
    Redirect {
        scheme: &'static str,
        host: &'static str,
        port: Option<u16>,
    },
    /// Ends the connection in the middle of an answer.
    Half,
    /// Ends the connection without an answer.
    Nothing,
}

impl Case {
    fn new(name: &str, operation: &str, request: &str, reply: Reply) -> Self {
        Self {
            name: format!("{operation}: {name}"),
            operation: operation.to_owned(),
            request: request.to_owned(),
            edits: &[],
            credential: CREDENTIAL,
            reply,
        }
    }

    /// Returns the vendored unit with the server in GitHub's place, and with
    /// the case's edits.
    pub fn definition(&self) -> String {
        let (host, port) = ADDRESS;
        let local = [
            ("https://api.github.com\n", format!("{}\n", origin())),
            ("schemes: [https]", "schemes: [http]".to_owned()),
            ("hosts: [api.github.com]", format!("hosts: [{host}]")),
            ("ports: [443]", format!("ports: [{port}]")),
        ];
        let edits = self.edits.iter();
        let edits = edits.map(|(from, to)| (*from, (*to).to_owned()));
        let mut definition = vendored();
        for (from, to) in local.into_iter().chain(edits) {
            assert_eq!(definition.matches(from).count(), 1, "one {from:?}");
            definition = definition.replace(from, &to);
        }
        definition
    }
}

/// Returns the scheme, the host, and the port of the server.
pub fn origin() -> String {
    let (host, port) = ADDRESS;
    format!("http://{host}:{port}")
}

/// Returns what agent-kernel did in each case, by the case's name.
pub fn recorded() -> BTreeMap<String, Value> {
    let text = fs::read(RECORD).expect("there is a record");
    let record = json::parse(text).expect("the record is JSON");
    let Value::Object(entries) = record else {
        panic!("the record is an object");
    };
    let entries: BTreeMap<String, Value> = entries.into_iter().collect();
    let names: Vec<String> = cases().into_iter().map(|case| case.name).collect();
    for name in &names {
        assert!(entries.contains_key(name), "{name} is not recorded");
    }
    assert_eq!(entries.len(), names.len(), "each entry has its case");
    entries
}

/// Returns a text of the record or of a case with another port in its place.
pub fn at(port: u16, text: &str) -> String {
    text.replace(&ADDRESS.1.to_string(), &port.to_string())
}

pub fn location(scheme: &str, host: &str, port: Option<u16>) -> String {
    let port = port.map(|port| format!(":{port}")).unwrap_or_default();
    format!("{scheme}://{host}{port}/elsewhere?a=1")
}

/// Returns the headers of an answer as the server sends them.
pub fn headers(status: u16, headers: &[(&str, &str)], body: &[u8]) -> Vec<(String, Vec<u8>)> {
    let length =
        (status != 204).then(|| ("Content-Length".to_owned(), body.len().to_string().into()));
    let headers = headers
        .iter()
        .map(|(name, value)| ((*name).to_owned(), latin1(value)));
    headers.chain(length).collect()
}

/// Returns a header's value with one byte for each character.
fn latin1(value: &str) -> Vec<u8> {
    let bytes = value.chars().map(|c| u8::try_from(u32::from(c)));
    bytes.collect::<Result<_, _>>().expect("a byte for each")
}

/// Returns every case, the usual ones first.
pub fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (name, request) in [("a usual request", USUAL), ("an awkward request", AWKWARD)] {
        for (operation, Operation { status, .. }) in operations() {
            let body = if status == 204 { "" } else { ANSWER };
            let reply = answer(status, body.as_bytes());
            cases.push(Case::new(name, &operation, request, reply));
        }
    }
    cases.extend(VALUES.iter().map(|(name, operation, field, value)| {
        Case::new(name, operation, &with(field, *value), answer(200, b"{}"))
    }));
    cases.extend(answers());
    cases.extend(failures());
    cases
}

fn answers() -> impl Iterator<Item = Case> {
    let statuses = STATUSES.iter().map(|(operation, status)| {
        let body = format!(r#"{{"message":"<{status}>","title":"T"}}"#);
        let name = format!("status {status}");
        Case::new(&name, operation, USUAL, answer(*status, body.as_bytes()))
    });
    let bodies = BODIES
        .iter()
        .map(|(name, operation, body)| Case::new(name, operation, USUAL, answer(200, body)));
    let headers = Reply::Answer {
        status: 200,
        headers: HEADERS,
        body: b"{}".to_vec(),
    };
    let headers = Case::new("headers of each kind", "get_user", USUAL, headers);
    statuses.chain(bodies).chain([headers])
}

/// Returns the steps that end without a mapped status, beside those of
/// [`VALUES`].
fn failures() -> impl Iterator<Item = Case> {
    let case = |name: &str, operation, reply| Case::new(name, operation, USUAL, reply);
    let edited = EDITED.iter().map(move |(name, operation, edits)| Case {
        edits,
        ..case(name, operation, answer(200, br#"{"title": "T"}"#))
    });
    let redirects = REDIRECTS
        .iter()
        .map(move |(name, operation, scheme, host, port)| {
            let (scheme, host, port) = (*scheme, *host, *port);
            case(name, operation, Reply::Redirect { scheme, host, port })
        });
    let no_credential = [
        ("no credential", "get_user", &[][..]),
        (
            "a long body and no credential",
            "create_issue",
            &[(REQUEST_LIMIT, "max_request_bytes: 80")][..],
        ),
    ];
    let no_credential = no_credential.map(|(name, operation, edits)| Case {
        credential: "",
        edits,
        ..case(name, operation, answer(200, b"{}"))
    });
    edited.chain(redirects).chain(no_credential).chain([
        case("half an answer", "get_issue", Reply::Half),
        case("no answer", "get_issue", Reply::Nothing),
    ])
}

fn answer(status: u16, body: &[u8]) -> Reply {
    Reply::Answer {
        status,
        headers: JSON,
        body: body.to_owned(),
    }
}

/// Returns the usual request with one field changed, or left out.
fn with(field: &str, value: Option<&str>) -> String {
    let Some(Value::Object(mut fields)) = json::parse(USUAL) else {
        panic!("an object");
    };
    fields.remove(field);
    if let Some(value) = value {
        fields.insert(field.to_owned(), json::parse(value).expect("JSON"));
    }
    json::json(&Value::Object(fields))
}
