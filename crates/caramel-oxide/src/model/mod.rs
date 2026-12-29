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

//! The typed Loom kinds, mapped by hand from the spanned tree (ARCHITECTURE
//! component model, decision 2).
//!
//! No serde derive: the mapping is explicit, so every field keeps the span and
//! node path it was written at, and a document the kinds cannot represent is
//! refused with a [`Finding`](crate::finding::Finding) citing the statement
//! that refuses it, never with a panic or an error type (srd018-the-verdict
//! R2.2). A form no statement refuses maps without a finding.
//!
//! Every document's header is mapped, and the body of every kind of the
//! language: application-profile, agent-profile, machine, tool-selection,
//! tool-declaration, rest-definition, llm-configuration, and channel-schema.
//! The deprecated machine kinds keep only their header. The model refuses
//! shape: what a node's own form decides.
//!
//! Once a set is loaded the model also gives its documents as they are used:
//! a machine with its templates composed, a unit and a rest-definition with
//! their fragments expanded, each parameter bound (`assemble`, `compose`,
//! `expand`, `bind`), and it refuses what cannot be joined. Every other rule
//! that relates one name to another, within a document or across a set, is the
//! check component's; each module names the statements it leaves there.

mod application;
mod assemble;
mod bind;
mod compose;
mod contract;
mod dialect;
mod document;
mod environment;
mod expand;
mod located;
mod machine;
mod packages;
mod parameter;
mod path;
mod profile;
mod read;
mod rest;
mod schema;
mod selector;
mod set;
mod signature;
mod texts;
mod tool;
mod transition;
mod transport;

#[cfg(test)]
mod tests_support;

pub use application::{Application, Channel, Instances, Pattern, Reliability, Service};
pub(crate) use bind::Values;
pub(crate) use compose::MAX_DEPTH;
pub use contract::{Classification, DefaultOutcome, Outcome, Outcomes, Parse, SideEffect, Undo};
pub use dialect::{Dialect, NativeTools, Reply};
pub use document::{Body, Document, Header, Kind, Mapped, map, map_in};
pub use environment::Variables;
pub(crate) use environment::quoted_as_written;
pub use located::{Located, Scalar, ScalarKind, Value};
pub use machine::{Budget, Compose, Enter, Exit, FailurePolicy, Form, Machine, Signal, State};
pub(crate) use parameter::is_open;
pub use parameter::{Argument, Param};
pub(crate) use path::{join, normalize, parent};
pub(crate) use profile::STANDARD_LIBRARY;
pub use profile::{ActionChannel, Assurance, Library, Profile, Selection};
pub use rest::{
    Answer, Client, Endpoint, Operation, Resource, RestDefinition, RestProfile, RestReversibility,
    Server,
};
pub use schema::{ChannelSchema, JsonType, NamedSchema, Schema, Shape, TypeDecl, Union};
pub use selector::Selector;
pub(crate) use selector::{Part, element};
#[cfg(test)]
pub(crate) use set::gather;
pub use set::{DocumentSet, Listed, Loading, Need, Reference, Target};
pub use signature::{Emit, Signature, TypeRef};
pub use texts::gather_texts;
pub use tool::{Builtin, Declarations, Exec, Expansion, Import, Tool, ToolKind, Visibility};
pub(crate) use tool::{INVOKE_LLM, SELF_INVOKE};
pub use transition::{
    Action, Condition, Dispatch, DispatchRow, Expect, Failure, ForEach, Join, Mode, Order,
    Otherwise, Precedence, Transition,
};
pub use transport::Transport;
