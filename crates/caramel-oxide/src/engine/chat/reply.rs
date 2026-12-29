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

//! A model's reply, read as one call of a tool (srd024-the-tool-kinds R8).

use std::collections::BTreeMap;
use std::fmt;

use super::super::{go, json};
use super::scan::{self, Kind};

/// What a model thinks before it answers, by the tags around it. The order
/// counts: the second pair is taken out of what the first has left.
const THOUGHTS: [(&str, &str); 2] = [("<think>", "</think>"), ("<thinking>", "</thinking>")];
/// The tags the model is told to put around a call.
const CALL: (&str, &str) = ("[tool_call]", "[/tool_call]");

const TOOL: &str = "tool";
const PARAMETERS: &str = "parameters";
const SUMMARY: &str = "summary";
/// The name of a reply's object in a fault.
const ENVELOPE: &str = "responseEnvelope";
/// The call that ends the conversation.
const DONE: &str = "done";

/// A tool that a model can name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Known {
    /// Whether the model may choose it in the state of this reply.
    pub(super) available: bool,
    /// The fields its input requires, in the order they are declared.
    pub(super) required: Vec<String>,
}

/// What a reply says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Reply {
    /// It calls a tool, and this is the message for `$tool`.
    Call(String),
    /// It calls `done`, with this summary.
    Done(String),
    /// It is no call, for this reason.
    Refused(String),
}

/// Reads `reply`, which may name the `tools` in the state `state`. With `whole` it
/// may be one call as a whole, in which nothing is looked for (R8.2).
pub(super) fn read(
    reply: &str,
    whole: bool,
    state: &str,
    tools: &BTreeMap<String, Known>,
) -> Reply {
    let text = reply.trim_matches(scan::WHITE);
    let call = if whole && is_call(text) {
        call(text, state, tools)
    } else {
        let mut rest = reply.to_owned();
        for (open, close) in THOUGHTS {
            rest = without(&rest, open, close);
        }
        call(found(&rest), state, tools)
    };
    call.unwrap_or_else(Reply::Refused)
}

/// Says whether `text` is an object that names a tool and has nothing but its
/// parameters beside the name.
fn is_call(text: &str) -> bool {
    let envelope = Envelope::read(text, ENVELOPE);
    let mut members = scan::members(text).into_iter();
    envelope.is_ok_and(|envelope| !envelope.tool.is_empty())
        && members.all(|(name, _)| is(&name, TOOL) || is(&name, PARAMETERS))
}

/// Reads the JSON text of a reply.
fn call(text: &str, state: &str, tools: &BTreeMap<String, Known>) -> Result<Reply, String> {
    let written = Envelope::read(text, ENVELOPE);
    // A model leaves out the escape of a line break in a long text. The fault
    // it is told is that of its own text, also when another one follows.
    let repaired = written.is_err().then(|| escaped(text));
    let envelope = match &repaired {
        Some(text) => Envelope::read(text, ENVELOPE).or(written),
        None => written,
    };
    let Envelope { tool, parameters } =
        envelope.map_err(|fault| format!("malformed JSON: {fault}"))?;
    if tool.is_empty() {
        return Err(format!("missing required field {TOOL:?}"));
    }
    if tool == DONE {
        let arguments = parameters.map_or_else(|| others(text), str::to_owned);
        return Ok(Reply::Done(summary(arguments)));
    }
    let arguments = parameters.map_or_else(|| others(text), json::compact);
    let name = go::quoted(&tool);
    let Some(known) = tools.get(&tool) else {
        // These are the tools of every state.
        let names = Names(tools.keys().map(String::as_str).collect());
        return Err(format!("unknown tool {name}; available tools: {names}"));
    };
    if !known.available {
        let names = tools.iter().filter(|(_, known)| known.available);
        let names = Names(names.map(|(name, _)| name.as_str()).collect());
        let state = go::quoted(state);
        return Err(format!(
            "tool {name} is not available in state {state}; available tools: {names}"
        ));
    }
    let missing = missing(&known.required, &arguments);
    if !missing.0.is_empty() {
        return Err(format!(
            "tool {name} missing required parameters: {missing}"
        ));
    }
    let name = json::quoted(&tool);
    Ok(Reply::Call(format!(
        "{{{TOOL:?}:{name},{PARAMETERS:?}:{arguments}}}"
    )))
}

/// Finds the JSON text in a reply that has no thoughts any more (R8.2): what
/// stands between the tags, or what the braces hold after the tag that opens or
/// in the whole.
fn found(reply: &str) -> &str {
    let (open, close) = CALL;
    let after = reply.split_once(open).map(|(_, after)| after);
    let tagged = after.and_then(|after| after.split_once(close));
    let text = match tagged {
        Some((text, _)) => text,
        None => braced(after.unwrap_or(reply)),
    };
    text.trim()
}

/// Takes out each `open` with all up to the next `close`, or up to the end.
fn without(text: &str, open: &str, close: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(open) {
        out.push_str(before);
        rest = after.split_once(close).map_or("", |(_, after)| after);
    }
    out + rest
}

/// Returns what stands from the first brace that opens to the last one that
/// closes. Without the one it begins at the start, and without the other it
/// goes to the end.
fn braced(text: &str) -> &str {
    let text = &text[text.find('{').unwrap_or(0)..];
    text.rfind('}').map_or(text, |to| &text[..=to])
}

/// Writes each line break and tab inside a string as its escape.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut inside, mut after) = (false, false);
    for c in text.chars() {
        match c {
            '\n' if inside && !after => out.push_str("\\n"),
            '\r' if inside && !after => out.push_str("\\r"),
            '\t' if inside && !after => out.push_str("\\t"),
            c => out.push(c),
        }
        inside ^= c == '"' && !after;
        after = inside && c == '\\' && !after;
    }
    out
}

/// A tool and its arguments, as both a reply and the message for `$tool` have
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Envelope<'t> {
    /// The name, empty when there is none.
    tool: String,
    /// The arguments as they are written, when they are there.
    parameters: Option<&'t str>,
}

impl<'t> Envelope<'t> {
    /// Reads the JSON `text`. Both names count in any case, and the last one of
    /// two. `what` is the name agent-kernel's faults give the object.
    fn read(text: &'t str, what: &str) -> Result<Self, String> {
        if let Some(fault) = scan::fault(text) {
            return Err(fault);
        }
        if let Some(kind) = unfit(text, Kind::Object) {
            return Err(format!(
                "json: cannot unmarshal {kind} into Go value of type llm.{what}"
            ));
        }
        let (mut tool, mut parameters) = (String::new(), None);
        let mut fault = None;
        for (name, value) in scan::members(text) {
            if is(&name, PARAMETERS) {
                parameters = Some(value);
            } else if is(&name, TOOL) {
                match unfit(value, Kind::String) {
                    Some(kind) => {
                        fault.get_or_insert_with(|| {
                            format!(
                                "json: cannot unmarshal {kind} into Go struct field {what}.{name} \
                                 of type string"
                            )
                        });
                    }
                    None if scan::kind(value) == Kind::Null => {}
                    None => tool = scan::unquoted(value),
                }
            }
        }
        match fault {
            Some(fault) => Err(fault),
            None => Ok(Self { tool, parameters }),
        }
    }
}

/// Returns the word for the kind of a value that is neither `wanted` nor null,
/// which stands for a value that is not there.
fn unfit(value: &str, wanted: Kind) -> Option<&'static str> {
    let kind = scan::kind(value);
    match kind {
        kind if kind == wanted => None,
        Kind::Null => None,
        Kind::Bool => Some("bool"),
        Kind::Number => Some("number"),
        Kind::String => Some("string"),
        Kind::Array => Some("array"),
        Kind::Object => Some("object"),
    }
}

/// Says whether `name` is `field` in any case of its letters. One letter beyond
/// ASCII is an `s` in another case.
fn is(name: &str, field: &str) -> bool {
    name.replace('ſ', "s").eq_ignore_ascii_case(field)
}

/// Returns the fields beside `tool` as an object, sorted by name. A text that is
/// JSON only with its line breaks escaped has none here, as in agent-kernel.
fn others(text: &str) -> String {
    let members = scan::members(text).into_iter();
    let others: BTreeMap<String, &str> = members.filter(|(name, _)| name != TOOL).collect();
    let others: Vec<String> = others
        .iter()
        .map(|(name, value)| format!("{}:{}", json::quoted(name), json::compact(value)))
        .collect();
    format!("{{{}}}", others.join(","))
}

/// Returns the summary a call of `done` has, or its arguments when it has none
/// (R8.5).
fn summary(arguments: String) -> String {
    let members = scan::members(&arguments).into_iter();
    let mut summary = String::new();
    for (_, value) in members.filter(|(name, _)| is(name, SUMMARY)) {
        match scan::kind(value) {
            Kind::String => summary = scan::unquoted(value),
            Kind::Null => {}
            _ => return arguments,
        }
    }
    if summary.is_empty() {
        arguments
    } else {
        summary
    }
}

/// Returns the names of `required` that the arguments lack: sorted when these
/// have names of their own, and else all of them as they are declared.
fn missing<'n>(required: &'n [String], arguments: &str) -> Names<'n> {
    let names = required.iter().map(String::as_str);
    match scan::kind(arguments) {
        Kind::Object | Kind::Null => {
            let members = scan::members(arguments);
            let there = |name: &str| members.iter().any(|(member, _)| member == name);
            let mut names: Vec<&str> = names.filter(|name| !there(name)).collect();
            names.sort_unstable();
            Names(names)
        }
        _ => Names(names.collect()),
    }
}

/// Names for a reader, as `[a, b]`.
struct Names<'n>(Vec<&'n str>);

impl fmt::Display for Names<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

/// What the message for `$tool` says (srd023-the-run R9.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct Chosen {
    /// The tool that is to run.
    pub(in super::super) tool: String,
    /// Its arguments as JSON, an empty object when there are none.
    pub(in super::super) arguments: String,
}

impl Chosen {
    /// The arguments of a call without any.
    pub(in super::super) const NONE: &str = "{}";
    /// Arguments that an input of any shape takes, and its tool as [`Self::NONE`].
    pub(in super::super) const NULL: &str = "null";

    /// Reads the message that arrived, or returns why it names no tool.
    pub(in super::super) fn read(message: &[u8]) -> Result<Self, String> {
        let message = json::text(message);
        let Envelope { tool, parameters } = Envelope::read(&message, "ToolRequest")
            .map_err(|fault| format!("failed to unmarshal ToolRequest: {fault}"))?;
        let arguments = parameters.unwrap_or(Self::NONE).to_owned();
        Ok(Self { tool, arguments })
    }
}

// What a reply is read as stands in tests/ft002_the_scripted_run/talk/replies.json.
#[cfg(test)]
mod tests {
    use super::Chosen;

    #[test]
    fn a_message_says_which_tool_to_run() {
        for (message, tool, arguments) in [
            (r#"{"tool":"a","parameters":{"b": 1}}"#, "a", r#"{"b": 1}"#),
            (r#"{"tool":"a"}"#, "a", "{}"),
            (r#"{"TOOL":"a","Parameters":null}"#, "a", "null"),
            (r#"{"parameters":[1]}"#, "", "[1]"),
            ("null", "", "{}"),
        ] {
            let (tool, arguments) = (tool.to_owned(), arguments.to_owned());
            let want = Ok(Chosen { tool, arguments });
            assert_eq!(Chosen::read(message.as_bytes()), want, "{message}");
        }
    }

    #[test]
    fn a_message_that_is_no_call_says_why() {
        for (message, want) in [
            ("", "unexpected end of JSON input"),
            (
                "done",
                "invalid character 'd' looking for beginning of value",
            ),
            (
                "[]",
                "json: cannot unmarshal array into Go value of type llm.ToolRequest",
            ),
            (
                r#"{"tool":5}"#,
                "json: cannot unmarshal number into Go struct field ToolRequest.tool of type \
                 string",
            ),
        ] {
            let want = format!("failed to unmarshal ToolRequest: {want}");
            assert_eq!(Chosen::read(message.as_bytes()), Err(want), "{message}");
        }
    }
}
