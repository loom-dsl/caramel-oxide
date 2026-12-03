// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The operation a `rest_client_invoke` tool names, read from the profile's
//! REST definitions (R-REST-001, srd024-the-tool-kinds R5.1).
//!
//! What the engine would have to leave out of a request, or would send as
//! something else, refuses the profile.

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use crate::model::{self, Client, Located, RestDefinition, RestProfile, ScalarKind};

use super::super::json::{self, Value};
use super::super::selector::Selector;
use super::limits::Limits;
use super::template::{Part, float};
use super::url::{Base, is_path};

const COMMAND_STATE: &str = "command_state";
const NONE: &str = "none";
const BEARER: &str = "bearer";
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
    pub(super) carried: BTreeSet<String>,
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
        nothing_other("an operation", &operation.other)?;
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
        let mapping = mapping(&params)?;
        let path = names(params.get("path")).ok_or(Field("params.path"))?;
        let (required, types) = schema(params.get("body_schema"))?;
        let mut read = Self {
            path: path.into_keys().cloned().collect(),
            query: query(&params, &mapping)?,
            required,
            types,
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
            let selector = selector.as_str().and_then(Selector::labelled);
            let selector =
                selector.ok_or_else(|| mapped("must be a $from(label).path selector"))?;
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
    let names = names(Some(value)).ok_or(RestConfigError::Field(place))?;
    match names
        .into_keys()
        .find(|name| !fields.contains(&name.as_str()))
    {
        None => Ok(()),
        Some(field) => Err(unknown(place, field)),
    }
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

/// Returns where `input_mapping` reads each parameter. An operation that reads
/// none says so with `body_source: none`.
fn mapping(params: &Value) -> Result<BTreeMap<&String, &Value>, RestConfigError> {
    let mapping = names(params.get("input_mapping"));
    let mapping = mapping.ok_or(RestConfigError::Field("params.input_mapping"))?;
    // Without a source agent-kernel takes the parameters from the last step's
    // output, which srd024-the-tool-kinds R5.2 knows nothing of.
    let source = params.get("body_source").and_then(Value::as_str);
    match (source, mapping.first_key_value()) {
        (Some(COMMAND_STATE), _) | (Some(NONE), None) => Ok(mapping),
        (Some(NONE), Some((name, _))) => Err(RestConfigError::Mapped {
            name: (*name).clone(),
            why: "stands beside body_source none",
        }),
        _ => Err(RestConfigError::Field("params.body_source")),
    }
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

fn nothing_other(
    place: &'static str,
    other: &[(Located<String>, Located<model::Value>)],
) -> Result<(), RestConfigError> {
    match other.first() {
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

fn credential(
    definition: &RestDefinition,
    client: &Client,
) -> Result<Option<String>, RestConfigError> {
    let Some(name) = &client.auth_ref else {
        return Ok(None);
    };
    let auth = profile(&definition.auth, name, "auth_ref")?;
    known(&auth, "auth", &["type", "token_ref"])?;
    let field = |name| auth.get(name).and_then(Value::as_str);
    if field("type") != Some(BEARER) {
        return Err(RestConfigError::Field("auth.type"));
    }
    let variable = field("token_ref").filter(|variable| !variable.is_empty());
    let variable = variable.ok_or(RestConfigError::Field("auth.token_ref"))?;
    Ok(Some(variable.to_owned()))
}

/// Returns what a query entry is in itself, which is not a list or a mapping.
/// A whole number keeps its digits, as no value that was read does.
fn literal(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(held) => Some(held.to_string()),
        Value::Number(number) if number.is_f64() => Some(float(json::float(number))),
        Value::Number(number) => Some(number.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// What a `body_schema` requires, in its order, and the type it holds each of
/// its names to.
type Schema = (Vec<String>, BTreeMap<String, Option<String>>);

fn schema(schema: Option<&Value>) -> Result<Schema, RestConfigError> {
    names(schema).ok_or(RestConfigError::Field("params.body_schema"))?;
    let field = |name| schema.and_then(|schema| schema.get(name));
    let required = list(field("required"), |name| name.as_str().map(str::to_owned));
    let required = required.ok_or(RestConfigError::Field("params.body_schema.required"))?;
    let properties = names(field("properties"));
    let properties = properties.ok_or(RestConfigError::Field("params.body_schema.properties"))?;
    let types = properties.into_iter().map(|(name, property)| {
        let held = property.get("type").and_then(Value::as_str);
        (name.clone(), held.map(str::to_owned))
    });
    Ok((required, types.collect()))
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
