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

//! The names of the signals the engine raises: those of the loop itself
//! (R-MACH-005), and those of its kinds of tool (srd024-the-tool-kinds).

/// The signal the run's request arrives with, and an element of a `for_each`.
pub(super) const SEED: &str = "Seed";
/// The signal of a step that could not run.
pub(super) const COMMAND_ERROR: &str = "CommandError";
/// The signal once the iterations, the tokens, or the replies that may be no
/// call are used up.
pub(super) const BUDGET_EXHAUSTED: &str = "BudgetExhausted";
/// The signal of a tool that did its work.
pub(super) const TOOL_DONE: &str = "ToolDone";
/// The signal of a tool that ran and failed.
pub(super) const TOOL_FAILED: &str = "ToolFailed";
/// The signal of a `file_edit` that changed its file.
pub(super) const EDIT_DONE: &str = "EditDone";
/// The signal of a composed text whose `config` names none.
pub(super) const COMPOSED: &str = "Composed";
/// The signal of a model's reply.
pub(super) const LLM_RESPONDED: &str = "LLMResponded";
/// The signal of a conversation that has come to its end.
pub(super) const TASK_COMPLETED: &str = "TaskCompleted";
/// The signal of a reply that is no call of a tool.
pub(super) const PARSE_FAILED: &str = "ParseFailed";
/// The signal of a call whose arguments do not fit the tool's input.
pub(super) const ARGUMENTS_REJECTED: &str = "ArgumentsRejected";
pub(super) const DOCUMENT_LIST_READY: &str = "DocumentListReady";
pub(super) const DOCUMENT_READY: &str = "DocumentReady";
pub(super) const DOCUMENT_MISSING: &str = "DocumentMissing";
pub(super) const DOCUMENT_RESOURCE_DENIED: &str = "DocumentResourceDenied";
