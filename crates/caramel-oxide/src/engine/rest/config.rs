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

//! The operation a `rest_client_invoke` tool names, read from the profile's
//! REST definitions (R-REST-001, srd024-the-tool-kinds R5.1).
//!
//! What the engine would have to leave out of a request, or would send as
//! something else, refuses the profile.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use crate::model::{self, Client, Located, RestDefinition, RestProfile, ScalarKind};

use super::super::config;
use super::super::go;
use super::super::json::{self, Value};
use super::super::selector::Selector;
use super::limits::Limits;
use super::template::Part;
use super::url::{Base, is_path};

const COMMAND_STATE: &str = "command_state";
const PREVIOUS_RESULT: &str = "previous_result";
const NONE: &str = "none";
const BEARER: &str = "bearer";
/// The field of an operation that names the one that would undo it.
const COMPENSATION: &str = "compensation";
/// The keywords of a property that hold a number to a bound.
const MINIMUM: &str = "minimum";
const MAXIMUM: &str = "maximum";
/// The fields `params` may have.
const PARAMS: [&str; 6] = [
    "body_source",
    "input_mapping",
    "path",
    "query",
    "body_schema",
    "carry_forward",
];
/// The one stage a row of `failures` may name (R-REST-001).
const NETWORK_POLICY: &str = "network_policy";
/// What an answer's output can say of a failure beside the signal.
const DOMAIN_ERROR_CODE: &str = "domain_error_code";
/// What begins a path into an answer.
const ANSWER: &str = "$.";

/// Why a `rest_client_invoke` tool is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RestConfigError {
    /// A field is missing or has another type.
    #[error("field {0:?} is missing or has another type")]
    Field(&'static str),
    /// A field stands where none of that name changes a request.
    #[error("{place} has an unknown field {field:?}")]
    Unknown {
        /// What holds the field.
        place: &'static str,
        /// Its name.
        field: String,
    },
    /// No REST definition of the profile declares the client.
    #[error("no REST definition declares the client {0:?}")]
    Client(String),
    /// The client has no such operation.
    #[error("the client {client:?} has no operation {operation:?}")]
    Operation {
        /// The client's name.
        client: String,
        /// The name it has no operation of.
        operation: String,
    },
    /// The `base_url` is not the URL of a host alone.
    #[error("base_url {0:?} must be http:// or https:// and a host, with no path")]
    BaseUrl(String),
    /// The path is none a URL can have, or none that is sent as it is written.
    #[error(
        "path {0:?} must begin with a slash and be written as in a URL, with no . or .. escaped"
    )]
    Path(String),
    /// An entry of `input_mapping` under `body_source: previous_result` is no
    /// `$.path`.
    #[error("input_mapping selector {0:?} must use the $. prefix")]
    Previous(String),
    /// An entry of `input_mapping` gives nothing a value it can have.
    #[error("input_mapping {name:?} {why}")]
    Mapped {
        /// The parameter it names.
        name: String,
        /// What is wrong with it.
        why: &'static str,
    },
    /// A query entry is neither mapped nor a text, a number, or a boolean.
    #[error("query {0:?} has no value")]
    Query(String),
    /// A name in the body or in `carry_forward` is no parameter's.
    #[error("{0:?} is no declared parameter")]
    Undeclared(String),
    /// Two entries of an operation, or one twice, map the same status or stage.
    #[error("{0} is mapped more than once")]
    Twice(String),
    /// An entry of `response.output` reads nothing.
    #[error("response output {0:?} must be a $.path selector")]
    Output(String),
    /// A property's `minimum` or `maximum` is no number.
    #[error("body_schema property {name:?} has a {keyword} that is no number")]
    Bound {
        /// The property's name.
        name: String,
        /// `minimum` or `maximum`.
        keyword: &'static str,
    },
    /// A compensation names an operation the client does not have.
    #[error("compensation target {0:?} is not defined in the same REST operation scope")]
    Compensation(String),
}

/// An operation, with all that the profiles and the client give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Operation {
    pub(super) client: String,
    pub(super) name: String,
    pub(super) method: String,
    pub(super) base: Base,
    pub(super) path: String,
    pub(super) limits: Limits,
    /// The environment variable that holds the credential.
    pub(super) credential: Option<String>,
    pub(super) params: Params,
    pub(super) body: Option<Part>,
    /// What each mapped status gives.
    pub(super) statuses: BTreeMap<u64, Given>,
    /// The signal of a URL the network policy does not permit.
    pub(super) denied: Option<String>,
    /// Each entry of `mapped`, with the path into the answer's body.
    pub(super) output: BTreeMap<String, String>,
}

/// What a mapped status gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Given {
    pub(super) signal: String,
    /// The `domain_error_code` of its entry, which is empty without one.
    pub(super) code: String,
}

/// The parameters of an operation, and where each belongs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Params {
    /// Where each value is read.
    pub(super) reads: BTreeMap<String, Selector>,
    pub(super) path: BTreeSet<String>,
    /// Each query entry, with its text when no parameter gives it one.
    pub(super) query: BTreeMap<String, Option<String>>,
    /// The names `body_schema` requires, in its order.
    pub(super) required: Vec<String>,
    /// The type `body_schema` holds each name to, when it names one.
    pub(super) types: BTreeMap<String, Option<String>>,
    /// The bounds `body_schema` holds a number of each name to, when it has any.
    pub(super) bounds: BTreeMap<String, Bounds>,
    pub(super) carried: BTreeSet<String>,
    /// Whether the parameters are the fields of the previous output, by their
    /// names: the step's explicit input, of an operation without `body_source`.
    pub(super) explicit: bool,
}

/// A property's `minimum` and `maximum`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Bounds {
    pub(super) minimum: Option<serde_json::Number>,
    pub(super) maximum: Option<serde_json::Number>,
}

impl Operation {
    /// Reads the operation a tool's `config` names from the definitions `rest`.
    pub(super) fn read(config: &Value, rest: &[RestDefinition]) -> Result<Self, RestConfigError> {
        use RestConfigError::Field;
        known(config, "config", &["rest_ref", "operation"])?;
        let name = |field| config.get(field).and_then(Value::as_str);
        let client_name = name("rest_ref").ok_or(Field("rest_ref"))?;
        let operation_name = name("operation").ok_or(Field("operation"))?;
        let (definition, client) = client(client_name, rest)?;
        let mut operations = client.operations.iter().map(|operation| &operation.value);
        let operation = operations
            .find(|operation| operation.name.value == operation_name)
            .ok_or_else(|| RestConfigError::Operation {
                client: client_name.to_owned(),
                operation: operation_name.to_owned(),
            })?;
        let other = operation.other.iter();
        nothing_other(
            "an operation",
            other.filter(|(field, _)| field.value != COMPENSATION),
        )?;
        compensation(client, operation)?;
        let params = Params::read(operation.params.as_ref())?;
        let (statuses, denied) = signals(operation)?;
        Ok(Self {
            client: client_name.to_owned(),
            name: operation_name.to_owned(),
            method: text(operation.method.as_ref()).ok_or(Field("method"))?,
            base: base(client)?,
            path: path(operation, &params)?,
            limits: Limits::parse(&limits(definition, client)?)?,
            credential: credential(definition, client)?,
            body: body(operation.body.as_ref(), &params)?,
            params,
            statuses,
            denied,
            output: output(operation.response.as_ref())?,
        })
    }
}

impl Params {
    fn read(params: Option<&Located<model::Value>>) -> Result<Self, RestConfigError> {
        use RestConfigError::Field;
        let params = params.map_or(Value::Null, |params| json::declared(&params.value));
        known(&params, "params", &PARAMS)?;
        let (source, mapping) = mapping(&params)?;
        let path = names(params.get("path")).ok_or(Field("params.path"))?;
        let (required, types, bounds) = schema(params.get("body_schema"))?;
        let mut read = Self {
            path: path.into_keys().cloned().collect(),
            query: query(&params, &mapping)?,
            required,
            types,
            bounds,
            explicit: source.is_none(),
            ..Self::default()
        };
        let declared = read.declared();
        for (name, selector) in mapping {
            let mapped = |why| RestConfigError::Mapped {
                name: name.clone(),
                why,
            };
            if !declared.contains(name) {
                return Err(mapped("names no declared parameter"));
            }
            let text = selector.as_str();
            let selector = if source == Some(PREVIOUS_RESULT) {
                let previous = text
                    .and_then(Selector::previous)
                    .map(|(_, selector)| selector);
                let written = || text.map_or_else(|| json::json(selector), str::to_owned);
                previous.ok_or_else(|| RestConfigError::Previous(written()))?
            } else {
                let selector = text.and_then(Selector::labelled);
                selector.ok_or_else(|| mapped("must be a $from(label).path selector"))?
            };
            read.reads.insert(name.clone(), selector);
        }
        let name = |value: &Value| value.as_str().map(str::to_owned);
        let carried = list(params.get("carry_forward"), name);
        let carried = carried.ok_or(Field("params.carry_forward"))?;
        match carried.iter().find(|name| !declared.contains(*name)) {
            Some(name) => Err(RestConfigError::Undeclared(name.clone())),
            None => Ok(Self {
                carried: carried.into_iter().collect(),
                ..read
            }),
        }
    }

    /// Returns the name of every parameter, wherever it belongs.
    fn declared(&self) -> BTreeSet<String> {
        let names = self.path.iter().chain(self.query.keys());
        names.chain(self.types.keys()).cloned().collect()
    }
}

/// Refuses a value that is no mapping, and a mapping with a field that is none of
/// `fields`.
pub(super) fn known(
    value: &Value,
    place: &'static str,
    fields: &[&str],
) -> Result<(), RestConfigError> {
    names(Some(value)).ok_or(RestConfigError::Field(place))?;
    config::known(value, fields).map_err(|field| unknown(place, &field))
}

fn unknown(place: &'static str, field: &str) -> RestConfigError {
    RestConfigError::Unknown {
        place,
        field: field.to_owned(),
    }
}

/// Reads each item of a list, of none when there is no list, or returns `None`
/// when one cannot be read.
pub(super) fn list<T>(value: Option<&Value>, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    match value {
        None => Some(Vec::new()),
        Some(value) => value.as_array()?.iter().map(read).collect(),
    }
}

/// Returns the fields of a mapping, none when there is nothing or a null, or
/// `None` for any other value.
fn names(value: Option<&Value>) -> Option<BTreeMap<&String, &Value>> {
    match value {
        None | Some(Value::Null) => Some(BTreeMap::new()),
        Some(value) => Some(value.as_object()?.iter().collect()),
    }
}

/// The `body_source` of an operation, or `None` without one.
type Source<'a> = Option<&'a str>;

/// Returns the `body_source` and where `input_mapping` reads each parameter
/// (srd024-the-tool-kinds R5.2). An operation that reads none says so with
/// `body_source: none`, and one without `body_source` takes the fields of the
/// previous output, so neither has a mapping.
fn mapping(params: &Value) -> Result<(Source<'_>, BTreeMap<&String, &Value>), RestConfigError> {
    let mapping = names(params.get("input_mapping"));
    let mapping = mapping.ok_or(RestConfigError::Field("params.input_mapping"))?;
    let source = match params.get("body_source") {
        None => None,
        Some(source) => Some(
            source
                .as_str()
                .ok_or(RestConfigError::Field("params.body_source"))?,
        ),
    };
    let beside = |why| {
        let name = mapping.first_key_value().map(|(name, _)| (*name).clone());
        name.map_or(Ok(()), |name| Err(RestConfigError::Mapped { name, why }))
    };
    match source {
        Some(COMMAND_STATE | PREVIOUS_RESULT) => {}
        Some(NONE) => beside("stands beside body_source none")?,
        None => beside("stands without a body_source")?,
        Some(_) => return Err(RestConfigError::Field("params.body_source")),
    }
    Ok((source, mapping))
}

/// Returns each query entry, with its text unless the `mapping` reads it.
fn query(
    params: &Value,
    mapping: &BTreeMap<&String, &Value>,
) -> Result<BTreeMap<String, Option<String>>, RestConfigError> {
    let entries = names(params.get("query")).ok_or(RestConfigError::Field("params.query"))?;
    let entries = entries.into_iter().map(|(name, value)| {
        if mapping.contains_key(name) {
            return Ok((name.clone(), None));
        }
        let text = literal(value).ok_or_else(|| RestConfigError::Query(name.clone()))?;
        Ok((name.clone(), Some(text)))
    });
    entries.collect()
}

fn nothing_other<'a>(
    place: &'static str,
    other: impl IntoIterator<Item = &'a (Located<String>, Located<model::Value>)>,
) -> Result<(), RestConfigError> {
    match other.into_iter().next() {
        None => Ok(()),
        Some((field, _)) => Err(unknown(place, &field.value)),
    }
}

fn text(value: Option<&Located<String>>) -> Option<String> {
    value.map(|value| value.value.clone())
}

/// Returns the client `name` with the definition that declares it, whose
/// profiles it uses.
fn client<'a>(
    name: &str,
    rest: &'a [RestDefinition],
) -> Result<(&'a RestDefinition, &'a Client), RestConfigError> {
    let found = rest.iter().find_map(|definition| {
        let mut clients = definition.clients.iter().map(|client| &client.value);
        let client = clients.find(|client| client.name.value == name)?;
        Some((definition, client))
    });
    let (definition, client) = found.ok_or_else(|| RestConfigError::Client(name.to_owned()))?;
    nothing_other("a client", &client.other)?;
    // A request is sent once (srd024-the-tool-kinds R5.12).
    match &client.retry_ref {
        None => Ok((definition, client)),
        Some(_) => Err(unknown("a client", "retry_ref")),
    }
}

/// Returns the path, whose slots hold declared parameters alone.
fn path(operation: &model::Operation, params: &Params) -> Result<String, RestConfigError> {
    let path = text(operation.path.as_ref()).ok_or(RestConfigError::Field("path"))?;
    let mut filled = path.clone();
    for name in &params.path {
        filled = filled.replace(&format!("{{{name}}}"), "x");
    }
    if !is_path(&filled) {
        return Err(RestConfigError::Path(path));
    }
    Ok(path)
}

fn base(client: &Client) -> Result<Base, RestConfigError> {
    let url = text(client.base_url.as_ref()).ok_or(RestConfigError::Field("base_url"))?;
    Base::parse(&url).ok_or(RestConfigError::BaseUrl(url))
}

fn profile(
    profiles: &[RestProfile],
    name: &Located<String>,
    field: &'static str,
) -> Result<Value, RestConfigError> {
    let mut profiles = profiles.iter();
    let profile = profiles.find(|profile| profile.name.value == name.value);
    let profile = profile.ok_or(RestConfigError::Field(field))?;
    Ok(json::declared(&profile.value.value))
}

/// Returns the client's limits profile, which it needs, because a request
/// without a `timeout` may never end.
fn limits(definition: &RestDefinition, client: &Client) -> Result<Value, RestConfigError> {
    let name = client.limits_ref.as_ref();
    let name = name.ok_or(RestConfigError::Field("limits_ref"))?;
    profile(&definition.limits, name, "limits_ref")
}

/// Returns the variable that holds the credential, or `None` for a client that
/// sends none: one without `auth_ref`, or whose auth profile is of type `none`
/// (srd024-the-tool-kinds R5.5).
fn credential(
    definition: &RestDefinition,
    client: &Client,
) -> Result<Option<String>, RestConfigError> {
    let Some(name) = &client.auth_ref else {
        return Ok(None);
    };
    let auth = profile(&definition.auth, name, "auth_ref")?;
    known(&auth, "auth", &["type", "token_ref"])?;
    match auth.get("type").and_then(Value::as_str) {
        Some(NONE) => return known(&auth, "auth", &["type"]).map(|()| None),
        Some(BEARER) => {}
        _ => return Err(RestConfigError::Field("auth.type")),
    }
    let variable = config::text(&auth, "token_ref");
    let variable = variable.ok_or(RestConfigError::Field("auth.token_ref"))?;
    Ok(Some(variable.to_owned()))
}

/// Returns what a query entry is in itself, which is not a list or a mapping.
/// A whole number keeps its digits, as no value that was read does.
fn literal(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(held) => Some(held.to_string()),
        Value::Number(number) if number.is_f64() => Some(go::float(json::float(number))),
        Value::Number(number) => Some(number.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// What a `body_schema` requires, in its order, the type it holds each of its
/// names to, and the bounds of a number.
type Schema = (
    Vec<String>,
    BTreeMap<String, Option<String>>,
    BTreeMap<String, Bounds>,
);

fn schema(schema: Option<&Value>) -> Result<Schema, RestConfigError> {
    names(schema).ok_or(RestConfigError::Field("params.body_schema"))?;
    let field = |name| schema.and_then(|schema| schema.get(name));
    let required = list(field("required"), |name| name.as_str().map(str::to_owned));
    let required = required.ok_or(RestConfigError::Field("params.body_schema.required"))?;
    let properties = names(field("properties"));
    let properties = properties.ok_or(RestConfigError::Field("params.body_schema.properties"))?;
    let types = properties.iter().map(|(name, property)| {
        let held = property.get("type").and_then(Value::as_str);
        ((*name).clone(), held.map(str::to_owned))
    });
    let mut bounds = BTreeMap::new();
    for (name, property) in &properties {
        let bound = |keyword| match property.get(keyword) {
            None => Ok(None),
            Some(Value::Number(number)) => Ok(Some(number.clone())),
            Some(_) => Err(RestConfigError::Bound {
                name: (*name).clone(),
                keyword,
            }),
        };
        let held = Bounds {
            minimum: bound(MINIMUM)?,
            maximum: bound(MAXIMUM)?,
        };
        if held != Bounds::default() {
            bounds.insert((*name).clone(), held);
        }
    }
    Ok((required, types.collect(), bounds))
}

/// Holds an operation's `compensation` to the fields it has, `operation` and
/// `reason`, and its `operation` to one of the same client. Nothing runs it
/// (srd024-the-tool-kinds R5.12).
fn compensation(client: &Client, operation: &model::Operation) -> Result<(), RestConfigError> {
    use RestConfigError::Field;
    let mut other = operation.other.iter();
    let Some((_, compensation)) = other.find(|(field, _)| field.value == COMPENSATION) else {
        return Ok(());
    };
    let compensation = json::declared(&compensation.value);
    known(&compensation, COMPENSATION, &["operation", "reason"])?;
    let target = config::text(&compensation, "operation");
    let target = target.ok_or(Field("compensation.operation"))?;
    if compensation
        .get("reason")
        .is_some_and(|reason| !reason.is_string())
    {
        return Err(Field("compensation.reason"));
    }
    let mut operations = client.operations.iter();
    if operations.any(|operation| operation.value.name.value == target) {
        Ok(())
    } else {
        Err(RestConfigError::Compensation(target.to_owned()))
    }
}

/// Returns the body, or `None` for an operation that has none or an empty one.
fn body(
    body: Option<&Located<model::Value>>,
    params: &Params,
) -> Result<Option<Part>, RestConfigError> {
    let body = body.map_or(Value::Null, |body| json::declared(&body.value));
    match &body {
        Value::Null => Ok(None),
        Value::Object(fields) if fields.is_empty() => Ok(None),
        Value::Object(_) => Part::parse(&body, &params.declared())
            .map(Some)
            .map_err(RestConfigError::Undeclared),
        _ => Err(RestConfigError::Field("body")),
    }
}

/// Returns what each status gives, and the signal of a denied URL.
fn signals(
    operation: &model::Operation,
) -> Result<(BTreeMap<u64, Given>, Option<String>), RestConfigError> {
    let mut statuses = BTreeMap::new();
    let mut denied = None;
    for answer in operation.success.iter().chain(&operation.failures) {
        let answer = &answer.value;
        let signal = text(answer.signal.as_ref()).ok_or(RestConfigError::Field("signal"))?;
        let given = Given {
            signal,
            code: code(answer)?,
        };
        match text(answer.stage.as_ref()).as_deref() {
            None => {}
            Some(NETWORK_POLICY) if denied.is_none() => denied = Some(given.signal.clone()),
            Some(NETWORK_POLICY) => {
                return Err(RestConfigError::Twice(format!("stage {NETWORK_POLICY:?}")));
            }
            Some(_) => return Err(RestConfigError::Field("failures.stage")),
        }
        for status in &answer.status {
            if statuses.insert(status.value, given.clone()).is_some() {
                let status = format!("status {}", status.value);
                return Err(RestConfigError::Twice(status));
            }
        }
    }
    Ok((statuses, denied))
}

/// Returns the `domain_error_code` of an answer, the one field Loom gives no
/// place in it.
fn code(answer: &model::Answer) -> Result<String, RestConfigError> {
    let mut code = "";
    for (field, value) in &answer.other {
        if field.value != DOMAIN_ERROR_CODE {
            return Err(unknown("an answer", &field.value));
        }
        code = match &value.value {
            model::Value::Scalar(scalar) if scalar.kind == ScalarKind::Null => "",
            value => value
                .text()
                .ok_or(RestConfigError::Field(DOMAIN_ERROR_CODE))?,
        };
    }
    Ok(code.to_owned())
}

/// Returns each entry of `response.output`, with its path and without the `$.`.
fn output(
    response: Option<&Located<model::Value>>,
) -> Result<BTreeMap<String, String>, RestConfigError> {
    let response = response.map_or(Value::Null, |response| json::declared(&response.value));
    known(&response, "response", &["output"])?;
    let output = names(response.get("output")).ok_or(RestConfigError::Field("response.output"))?;
    let paths = output.into_iter().map(|(name, selector)| {
        let path = selector.as_str().and_then(|text| text.strip_prefix(ANSWER));
        match path {
            Some(path) if path.split('.').all(|name| !name.is_empty()) => {
                Ok((name.clone(), path.to_owned()))
            }
            _ => Err(RestConfigError::Output(name.clone())),
        }
    });
    paths.collect()
}
