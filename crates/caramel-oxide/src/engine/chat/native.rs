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

//! Native tool calls: the tools that a request declares, the call that a reply
//! makes, and the messages that both have in the history, in the form of the
//! provider's dialect (srd024-the-tool-kinds R7.8 to R7.11).

use crate::model::{self, Located};

use super::super::json;
use super::config::ChatConfigError;
use super::manifest::{DONE, Shown};
use super::provider::path;
use super::template::Part;
use super::written::Written;

const NAME: &str = "name";
const DESCRIPTION: &str = "description";
const PARAMETERS: &str = "parameters";
const CALL: &str = "call";
const CONTENT: &str = "content";
const ID: &str = "id";

/// The arguments of a call without any.
const NO_ARGUMENTS: &str = "{}";

/// How a provider takes tools and gives calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NativeTools {
    declaration: Part,
    /// The path to the calls of an answer, and from a call on to its parts.
    calls: String,
    name: String,
    arguments: String,
    id: Option<String>,
    call_message: Part,
    result_message: Part,
}

/// The call of a reply that made one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Call {
    name: String,
    /// What the provider knows it by, as a text.
    id: Option<String>,
    /// The call as the provider gave it, as JSON for a request.
    given: String,
    /// The call as a model writes one in a text.
    pub(super) text: String,
    /// How many calls the reply made, of which this is the first.
    made: usize,
}

impl NativeTools {
    /// Reads what a dialect declares.
    pub(super) fn new(declared: &model::NativeTools) -> Result<Self, ChatConfigError> {
        let tool = [NAME, DESCRIPTION, PARAMETERS];
        let (call, result) = ([CALL, CONTENT], [CONTENT, NAME, ID]);
        Ok(Self {
            declaration: template(
                declared.declaration.as_ref(),
                "native_tools.declaration",
                &tool,
                &tool,
            )?,
            calls: needed(declared.calls.as_ref(), "native_tools.calls")?,
            name: needed(declared.name.as_ref(), "native_tools.name")?,
            arguments: needed(declared.arguments.as_ref(), "native_tools.arguments")?,
            id: path(declared.id.as_ref(), "native_tools.id")?,
            call_message: template(
                declared.call_message.as_ref(),
                "native_tools.call_message",
                &call,
                &call[..1],
            )?,
            result_message: template(
                declared.result_message.as_ref(),
                "native_tools.result_message",
                &result,
                &result[..1],
            )?,
        })
    }

    /// Returns the list of the tools that a model may choose, and `done` after
    /// them. A model without a tool to choose has no list.
    pub(super) fn tools(&self, offered: &[&Shown]) -> Option<String> {
        if offered.is_empty() {
            return None;
        }
        let offered = offered.iter().map(|tool| {
            let parameters = json::compact(&tool.schema);
            self.declared(&tool.name, &tool.description, &parameters)
        });
        let (name, description, parameters) = DONE;
        let done = self.declared(name, description, parameters);
        let tools: Vec<String> = offered.chain([done]).collect();
        Some(format!("[{}]", tools.join(",")))
    }

    fn declared(&self, name: &str, description: &str, parameters: &str) -> String {
        let (name, description) = (json::quoted(name), json::quoted(description));
        self.declaration.filled(&[
            (NAME, Some(&name)),
            (DESCRIPTION, Some(&description)),
            (PARAMETERS, Some(parameters)),
        ])
    }

    /// Returns the first call in the body of an answer, which is JSON.
    pub(super) fn call(&self, body: &str) -> Option<Call> {
        let body = Written::read(body);
        let Written::List(calls) = body.at(&self.calls)? else {
            return None;
        };
        let call = calls.first()?;
        let name = call.at(&self.name).map(Written::bare).unwrap_or_default();
        // Some providers give the arguments as a text that has them as JSON.
        let arguments = match call.at(&self.arguments) {
            None => NO_ARGUMENTS.to_owned(),
            Some(Written::Text(text)) if text.trim().is_empty() => NO_ARGUMENTS.to_owned(),
            Some(Written::Text(text)) => text.trim().to_owned(),
            Some(arguments) => arguments.json(),
        };
        let id = self.id.as_ref().and_then(|id| call.at(id));
        Some(Call {
            id: id.map(Written::bare).filter(|id| !id.is_empty()),
            given: json::compact(&call.json()),
            text: format!(
                r#"{{"tool":{},"parameters":{arguments}}}"#,
                json::quoted(&name)
            ),
            made: calls.len(),
            name,
        })
    }

    /// Returns the message of the assistant who said `said` and made `call`.
    pub(super) fn call_message(&self, said: &str, call: &Call) -> String {
        let said = json::quoted(said);
        let values = [(CALL, Some(&*call.given)), (CONTENT, Some(&*said))];
        self.call_message.filled(&values)
    }

    /// Returns the message with what the model is told after `call`, also that
    /// its other calls did not run.
    pub(super) fn result_message(&self, told: &str, call: &Call) -> String {
        let Call { name, made, .. } = call;
        let told = if *made > 1 {
            let more = format!(
                "{told}\n\nYour last reply made {made} tool calls. Only the first, {name}, was \
                 taken, and the others did not run. Make one tool call in a reply."
            );
            json::quoted(more.trim())
        } else {
            json::quoted(told)
        };
        let (name, id) = (json::quoted(name), call.id.as_deref().map(json::quoted));
        self.result_message.filled(&[
            (CONTENT, Some(&told)),
            (NAME, Some(&name)),
            (ID, id.as_deref()),
        ])
    }
}

impl Call {
    /// Returns what a model that takes no native calls is shown of the reply:
    /// what it said, and the call as a text.
    pub(super) fn told(&self, said: &str) -> String {
        format!("{said}\n{}", self.text).trim().to_owned()
    }
}

/// Reads a path that a dialect has to have.
fn needed(
    declared: Option<&Located<String>>,
    field: &'static str,
) -> Result<String, ChatConfigError> {
    path(declared, field)?.ok_or(ChatConfigError::Dialect(field))
}

/// Reads an object that may have `slots`, and has to have those of `needed`.
fn template(
    declared: Option<&Located<model::Value>>,
    field: &'static str,
    slots: &[&'static str],
    needed: &[&'static str],
) -> Result<Part, ChatConfigError> {
    let declared = declared.map(|declared| &declared.value);
    let Some(declared @ model::Value::Mapping(_)) = declared else {
        return Err(ChatConfigError::Dialect(field));
    };
    let part = Part::parse(&json::declared(declared), slots)?;
    if needed.iter().any(|slot| part.places(slot) == 0) {
        return Err(ChatConfigError::Dialect(field));
    }
    Ok(part)
}
