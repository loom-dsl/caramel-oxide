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

//! Where a tool holds a `$from` selector, and which of them it can do without
//! (R-MACH-009).
//!
//! - An exec tool reads the `source` of an `argv` entry and its
//!   `stdin_source`. Its `args`, its `dir`, and an entry's `flag` and `default`
//!   are texts, whatever they look like.
//! - `compose` reads its `inputs` alone. Its template and its fallbacks are the
//!   texts it renders.
//! - `rest_client_invoke` reads the `input_mapping` of the operation it calls,
//!   which a rest-definition holds. The texts of the operation's `query` and
//!   `body` are sent as they are.
//! - Every other builtin reads whatever value of its `config` is a selector as
//!   a whole, at any depth: the operands of a `value_predicate`, and the
//!   parameters of a child's `seed` and its `request_from`.
//! - `invoke_llm` reads its `user_prompt_from` also when it is a
//!   `$from(label)` without a path, as `$from(label).$`
//!   (srd024-the-tool-kinds R7.13).
//!
//! A text that opens as a selector and is none is refused where it is read, and
//! a `$.path` addresses no label.

use crate::model::{
    Body, Builtin, Client, Exec, INVOKE_LLM, Located, Operation, Selector, Tool, ToolKind, Value,
};

use super::closure::Closure;

/// The builtin that renders a template from its inputs.
const COMPOSE: &str = "compose";

/// The field of `invoke_llm` that names the step of the user's turn.
const USER_PROMPT_FROM: &str = "user_prompt_from";

/// The builtin that calls an operation of a REST client.
const REST_CLIENT_INVOKE: &str = "rest_client_invoke";

/// One selector a tool holds.
#[derive(Clone)]
pub(super) struct ToolRead {
    /// The selector, where it is written.
    pub(super) selector: Located<Selector>,
    /// Whether the tool runs without the value.
    pub(super) optional: bool,
}

impl ToolRead {
    fn of(value: &Located<Value>, optional: bool) -> Option<Self> {
        let selector = value.with(Selector::parse(value.value.text()?)?);
        Some(Self { selector, optional })
    }
}

/// Returns every selector `tool` holds, in the order they are written.
pub(super) fn reads(closure: &Closure<'_>, tool: &Tool) -> Vec<ToolRead> {
    let mut reads = Vec::new();
    match &tool.kind {
        Some(ToolKind::Exec(exec)) => exec_reads(exec, &mut reads),
        Some(ToolKind::Builtin(builtin)) if init(builtin) == Some(COMPOSE) => {
            compose_reads(builtin, &mut reads);
        }
        Some(ToolKind::Builtin(builtin)) => {
            let params = operation(closure, tool).and_then(|at| at.params.as_ref());
            let mapping = params.and_then(|params| params.value.get("input_mapping"));
            for value in builtin.config.iter().chain(mapping) {
                config_reads(value, &mut reads);
            }
            if init(builtin) == Some(INVOKE_LLM) {
                let config = builtin.config.as_ref();
                let from = config.and_then(|config| config.value.get(USER_PROMPT_FROM));
                reads.extend(from.and_then(whole_output));
            }
        }
        None => {}
    }
    reads
}

/// Returns the REST operation `tool` calls, when it calls one the closure's
/// rest-definitions hold.
pub(super) fn operation<'s>(closure: &Closure<'s>, tool: &Tool) -> Option<&'s Operation> {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return None;
    };
    let config = builtin.config.as_ref()?;
    let named = |key| config.value.get(key).and_then(|at| at.value.text());
    if init(builtin) != Some(REST_CLIENT_INVOKE) {
        return None;
    }
    let (client, name) = (named("rest_ref")?, named("operation")?);
    let clients = closure.rest.iter().flat_map(|unit| match &unit.body {
        Body::Rest(definition) => definition.clients.as_slice(),
        _ => &[],
    });
    clients
        .filter(|declared| declared.value.name.value == client)
        .flat_map(|declared| operations(&declared.value, named("resource")))
        .find(|operation| operation.value.name.value == name)
        .map(|operation| &operation.value)
}

/// Returns a client's operations: those of the resource `resource`, or every
/// one when none is named.
fn operations<'s>(
    client: &'s Client,
    resource: Option<&str>,
) -> impl Iterator<Item = &'s Located<Operation>> {
    let listed = client.operations.iter().filter(move |_| resource.is_none());
    let grouped = client
        .resources
        .iter()
        .filter(move |group| resource.is_none_or(|resource| group.value.name.value == resource));
    listed.chain(grouped.flat_map(|group| &group.value.operations))
}

fn init(builtin: &Builtin) -> Option<&str> {
    builtin.init.as_ref().map(|init| init.value.as_str())
}

fn exec_reads(exec: &Exec, reads: &mut Vec<ToolRead>) {
    let entries = exec
        .argv
        .as_ref()
        .map_or(&[][..], |argv| argv.value.items());
    for entry in entries {
        let optional = entry.value.get("optional");
        let optional = optional.and_then(|flag| flag.value.boolean());
        let source = entry.value.get("source");
        reads.extend(source.and_then(|at| ToolRead::of(at, optional.unwrap_or(false))));
    }
    let stdin = exec.stdin_source.as_ref();
    reads.extend(stdin.and_then(|at| ToolRead::of(at, false)));
}

fn compose_reads(builtin: &Builtin, reads: &mut Vec<ToolRead>) {
    let Some(config) = &builtin.config else {
        return;
    };
    let fallbacks = config.value.get("fallbacks");
    let inputs = config.value.get("inputs");
    for (name, input) in inputs.map_or(&[][..], |inputs| inputs.value.entries()) {
        let fallback = fallbacks.and_then(|named| named.value.get(&name.value));
        reads.extend(ToolRead::of(input, fallback.is_some()));
    }
}

/// Returns the read of a `$from(label)` without a path, which reads the step's
/// whole output.
fn whole_output(value: &Located<Value>) -> Option<ToolRead> {
    let text = value.value.text()?;
    if Selector::parse(text).is_some() {
        return None;
    }
    let selector = value.with(Selector::parse(&format!("{text}.$"))?);
    Some(ToolRead {
        selector,
        optional: false,
    })
}

/// Collects the selectors at `value` and below it.
fn config_reads(value: &Located<Value>, reads: &mut Vec<ToolRead>) {
    reads.extend(ToolRead::of(value, false));
    for item in value.value.items() {
        config_reads(item, reads);
    }
    for (_, entry) in value.value.entries() {
        config_reads(entry, reads);
    }
}
