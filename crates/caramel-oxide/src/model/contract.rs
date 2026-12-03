// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A tool's contract and an exec tool's outcome table: the shape of R-TOOL-007
//! and R-TOOL-009.
//!
//! Left to check: R-TOOL-008 (a reversible tool that mutates state undoes from
//! its receipt, refused when an agent starts), and the parts of R-TOOL-009 that
//! relate a row to the rest of the tool: a row signal the signature emits, an
//! exit code no two rows name, a parsed row's message type, and `ToolFailed`
//! beside a `precondition`.

use crate::finding::{NodePath, Statement};
use crate::syntax::{Content, Node};

use super::located::{Located, Value};
use super::read::{Fields, Reader, plain, plain_integer, prose_at};

/// The classifications a tool's reversibility takes (R-TOOL-007).
const CLASSIFICATIONS: [(&str, Classification); 3] = [
    ("reversible", Classification::Reversible),
    ("compensatable", Classification::Compensatable),
    ("irreversible", Classification::Irreversible),
];

/// The keyname of `reversibility` that says an effect waits for a
/// confirmation.
pub(super) const CONFIRMATION: &str = "requires_confirmation";

/// The undo strategies the engine runs for an irreversible tool.
const IRREVERSIBLE_STRATEGIES: [&str; 2] = ["irreversible", "noop"];

/// The undo strategies the engine runs for a reversible tool.
const REVERSIBLE_STRATEGIES: [&str; 21] = [
    "noop",
    "reversible",
    "snapshot_restore",
    "restore_snapshot",
    "file_snapshot_restore",
    "workspace_restore",
    "file_snapshot_restore_and_workspace_restore",
    "session_state_restore",
    "conversation_truncate",
    "conversation_restore",
    "parse_retry_counter_restore",
    "parse_retry_counter_restore_when_tracker_enabled",
    "pipeline_state_restore",
    "evaluator_session_restore",
    "point_context_restore",
    "owned_artifact_removal",
    "owned_artifact_removal_and_evaluator_session_restore",
    "owned_artifact_removal_and_point_context_restore",
    "queue_event_restore",
    "object_snapshot_restore",
    "validation_state_restore",
];

/// The undo strategies the engine runs for a compensatable tool.
const COMPENSATABLE_STRATEGIES: [&str; 14] = [
    "compensatable",
    "boundary_compensation",
    "compensating_action",
    "child_command_undo",
    "workspace_restore",
    "pipeline_state_restore_only",
    "child_agent_workspace_restore",
    "child_eval_artifact_compensation",
    "close_or_delete_created_issue",
    "nested_machine_rollback",
    "point_workspace_restore_and_child_process_compensation",
    "resume_or_checkpoint_rollback",
    "receiver_stop",
    "server_shutdown_or_user_action_compensation",
];

/// The strategies the shared exec interpreter runs.
const EXEC_STRATEGIES: [&str; 4] = [
    "noop",
    "workspace_restore",
    "compensating_action",
    "irreversible",
];

/// The decodings an outcome row may ask for (R-TOOL-009).
const PARSES: [(&str, Parse); 1] = [("json", Parse::Json)];

/// The largest exit code a process returns.
const MAX_EXIT: u64 = 255;

/// One entry of a tool's or a REST operation's `side_effects`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SideEffect {
    /// The kind of effect, such as `filesystem_write`.
    pub kind: Option<Located<String>>,
    /// What the effect reaches.
    pub target: Option<Located<String>>,
    /// The state the effect leaves its target in, as a REST operation writes it.
    pub state: Option<Located<String>>,
    /// Prose about the effect.
    pub description: Option<Located<String>>,
}

/// How a tool's effects can be reversed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    /// Restored by the tool's own undo.
    Reversible,
    /// Offset by a compensating action.
    Compensatable,
    /// Not reversed.
    Irreversible,
}

/// A tool's `undo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undo {
    /// The strategy the engine runs to reverse the tool.
    pub strategy: Option<Located<String>>,
    /// What the tool's run captures for its reversal, as written.
    pub captures: Option<Located<Value>>,
    /// What its reversal reads, as written.
    pub requires: Option<Located<Value>>,
    /// Prose about the reversal.
    pub description: Option<Located<String>>,
}

/// An exec tool's outcome table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcomes {
    /// The rows that map exit codes to signals.
    pub rows: Vec<Located<Outcome>>,
    /// The one `{default: S}` row, which answers every other exit code.
    pub default: Option<DefaultOutcome>,
}

/// The default row of an outcome table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultOutcome {
    /// The signal it raises.
    pub signal: Located<String>,
    /// How the output is decoded as the signal's message.
    pub parse: Option<Located<Parse>>,
}

/// One row of an outcome table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The exit codes the row answers.
    pub exit: Located<Vec<u8>>,
    /// The signal it raises.
    pub signal: Located<String>,
    /// How the output is decoded as the signal's message.
    pub parse: Option<Located<Parse>>,
}

/// How an outcome row decodes the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parse {
    /// As JSON.
    Json,
}

/// Reads a tool's or a REST operation's `side_effects`, under the statement
/// that gives the entry its effects.
pub(super) fn side_effects(
    reader: &mut Reader,
    tool: &Fields<'_>,
    statement: Statement,
) -> Vec<Located<SideEffect>> {
    let Some(field) = tool.get("side_effects") else {
        return Vec::new();
    };
    let what = "`side_effects`";
    let Some(items) = reader.items(field.value, &field.path, statement, what) else {
        return Vec::new();
    };
    let mut effects = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let path = field.path.index(index);
        let Some(entry) = reader.fields(item, &path, statement, "a side effect") else {
            continue;
        };
        let effect = SideEffect {
            kind: reader.text_at(&entry, "kind", statement),
            target: reader.text_at(&entry, "target", statement),
            state: reader.text_at(&entry, "state", statement),
            description: prose_at(&entry, "description"),
        };
        effects.push(reader.located(item, &path, effect));
    }
    effects
}

/// Reads a tool's `reversibility`, by its classification.
pub(super) fn reversibility(
    reader: &mut Reader,
    tool: &Fields<'_>,
) -> Option<Located<Classification>> {
    const STATEMENT: Statement = Statement::Tool007;
    let field = tool.get("reversibility")?;
    let reversibility = reader.fields(field.value, &field.path, STATEMENT, "`reversibility`")?;
    reader.require(
        &reversibility,
        "classification",
        STATEMENT,
        "`reversibility`",
    )?;
    reader.pick_at(
        &reversibility,
        "classification",
        STATEMENT,
        &CLASSIFICATIONS,
    )
}

/// Reads a tool's `undo`, whose strategy is one the engine runs for the
/// tool's classification, and for an exec tool one its interpreter runs.
pub(super) fn undo(
    reader: &mut Reader,
    tool: &Fields<'_>,
    classification: Option<Classification>,
    exec: bool,
) -> Option<Located<Undo>> {
    const STATEMENT: Statement = Statement::Tool007;
    let field = tool.get("undo")?;
    let entry = reader.fields(field.value, &field.path, STATEMENT, "`undo`")?;
    let strategy = reader.required_text(&entry, "strategy", STATEMENT, "`undo`");
    if let Some(strategy) = &strategy
        && let Some(problem) = strategy_problem(&strategy.value, classification, exec)
    {
        let message = format!("the undo strategy `{}` {problem}", strategy.value);
        reader.refuse(STATEMENT, strategy.span, &strategy.node, message);
    }
    let undo = Undo {
        strategy,
        captures: entry.written_at("captures"),
        requires: entry.written_at("requires"),
        description: prose_at(&entry, "description"),
    };
    Some(field.located(undo))
}

/// Says why the engine does not run `strategy` for the tool, if it does not.
fn strategy_problem(
    strategy: &str,
    classification: Option<Classification>,
    exec: bool,
) -> Option<&'static str> {
    let lists = [
        (Classification::Reversible, &REVERSIBLE_STRATEGIES[..]),
        (Classification::Compensatable, &COMPENSATABLE_STRATEGIES[..]),
        (Classification::Irreversible, &IRREVERSIBLE_STRATEGIES[..]),
    ];
    if !lists.iter().any(|(_, list)| list.contains(&strategy)) {
        return Some("is no strategy the engine runs");
    }
    let allowed = lists
        .iter()
        .find(|(class, _)| Some(*class) == classification)
        .is_none_or(|(_, list)| list.contains(&strategy));
    if !allowed {
        return Some("is not one the engine runs for the tool's classification");
    }
    if exec && !EXEC_STRATEGIES.contains(&strategy) {
        return Some("is not one the shared exec interpreter runs");
    }
    None
}

/// Reads an exec tool's `outcomes`: rows of exit codes and signals, and
/// exactly one default row (R-TOOL-009).
pub(super) fn outcomes(reader: &mut Reader, tool: &Fields<'_>) -> Option<Located<Outcomes>> {
    const STATEMENT: Statement = Statement::Tool009;
    let field = tool.get("outcomes")?;
    let items = reader.items(field.value, &field.path, STATEMENT, "`outcomes`")?;
    let mut table = Outcomes {
        rows: Vec::new(),
        default: None,
    };
    for (index, item) in items.iter().enumerate() {
        outcome_row(reader, item, &field.path.index(index), &mut table);
    }
    if table.default.is_none() {
        let message = "the outcome table has no `{default: S}` row for the codes no row names";
        reader.refuse(
            STATEMENT,
            field.value.span(),
            &field.path,
            message.to_owned(),
        );
    }
    Some(field.located(table))
}

fn outcome_row(reader: &mut Reader, node: &Node, path: &NodePath, table: &mut Outcomes) {
    const STATEMENT: Statement = Statement::Tool009;
    let Some(row) = reader.fields(node, path, STATEMENT, "an outcome row") else {
        return;
    };
    if row.has("default") {
        if row.has("exit") {
            let message = "an outcome row names `exit` or `default`, not both".to_owned();
            reader.refuse(STATEMENT, node.span(), path, message);
        }
        let signal = reader.text_at(&row, "default", STATEMENT);
        let parse = reader.pick_at(&row, "parse", STATEMENT, &PARSES);
        let Some(signal) = signal else {
            return;
        };
        if table.default.is_some() {
            let message = "the outcome table has a second default row; it has exactly one";
            reader.refuse(STATEMENT, node.span(), path, message.to_owned());
        } else {
            table.default = Some(DefaultOutcome { signal, parse });
        }
        return;
    }
    let exit = reader
        .require(&row, "exit", STATEMENT, "an outcome row")
        .and_then(|field| exit_codes(reader, field.value, &field.path));
    let signal = reader.required_text(&row, "signal", STATEMENT, "an outcome row");
    let parse = reader.pick_at(&row, "parse", STATEMENT, &PARSES);
    if let (Some(exit), Some(signal)) = (exit, signal) {
        let outcome = Outcome {
            exit,
            signal,
            parse,
        };
        table.rows.push(reader.located(node, path, outcome));
    }
}

/// Reads `exit`: one code, or a non-empty sequence of codes, from 0 to 255.
fn exit_codes(reader: &mut Reader, node: &Node, path: &NodePath) -> Option<Located<Vec<u8>>> {
    let codes: Option<Vec<u8>> = match node.content() {
        Content::Sequence(items) if !items.is_empty() => items.iter().map(exit_code).collect(),
        Content::Sequence(_) => None,
        _ => exit_code(node).map(|code| vec![code]),
    };
    if codes.is_none() && !reader.is_open(node) {
        let message = "`exit` is an exit code from 0 to 255, or a sequence of them".to_owned();
        reader.refuse(Statement::Tool009, node.span(), path, message);
    }
    codes.map(|codes| reader.located(node, path, codes))
}

fn exit_code(node: &Node) -> Option<u8> {
    plain(node)
        .and_then(plain_integer)
        .filter(|code| *code <= MAX_EXIT)
        .and_then(|code| u8::try_from(code).ok())
}
