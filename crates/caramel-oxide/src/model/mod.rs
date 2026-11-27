// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The typed Loom kinds, mapped by hand from the spanned tree (ARCHITECTURE
//! component model, decision 2).
//!
//! No serde derive: the mapping is explicit, so every field keeps the span and
//! node path it was written at, and a document the kinds cannot represent is
//! refused with a [`Finding`](crate::finding::Finding) citing the statement
//! that refuses it, never with a panic or an error type (srd018-the-verdict
//! R2.2). A form no statement refuses maps without a finding.
//!
//! This release maps the header of every document and the bodies of the
//! machine and tool-declaration kinds. The model refuses shape: what a node's
//! own form decides. Rules that relate one name to another, within a document
//! or across a set, are the check component's; each module names the
//! statements it leaves there.

mod contract;
mod document;
mod located;
mod machine;
mod parameter;
mod read;
mod signature;
mod tool;
mod transition;

#[cfg(test)]
mod tests_support;

pub use contract::{Classification, Outcome, Outcomes, Parse, SideEffect, Undo};
pub use document::{Body, Document, Header, Kind, Mapped, map};
pub use located::{Located, Value};
pub use machine::{Budget, Compose, Enter, Exit, FailurePolicy, Form, Machine, Signal, State};
pub use parameter::{Argument, Param};
pub use signature::{Emit, Signature, TypeRef};
pub use tool::{Builtin, Declarations, Exec, Expansion, Import, Tool, ToolKind, Visibility};
pub use transition::{
    Action, Condition, Dispatch, DispatchRow, Expect, Failure, ForEach, Join, Mode, Order,
    Otherwise, Precedence, Selector, Transition,
};
