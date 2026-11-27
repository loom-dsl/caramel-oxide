// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The fan-out rules the model leaves to check: join signals declared and
//! routed (R-MACH-016), a dispatch table against its element type and its
//! profile (R-MACH-018), a fan-out over a `parse_calls` step's calls
//! (R-MACH-019), and an order's kinds and refusal (R-MACH-020).
//!
//! Left to the handoff check: whether each dispatched tool's input accepts the
//! element (R-MACH-018, R-TOOL-003), including a union's variant by its key.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::{
    Action, Builtin, Dispatch, DocumentSet, ForEach, Located, Selector, ToolKind, Transition, Value,
};

use super::closure::{
    Closure, Lookup, Types, closures, emits, read_message, scalars, through_message,
};
use super::facts::{Facts, machines};
use super::names::undeclared;

/// What a row writes to let the model choose, which the model refuses.
const CHOSEN_TOOL: &str = "$tool";

/// The init of the word that lists a model reply's calls (R-MACH-019).
const PARSE_CALLS: &str = "parse_calls";

/// The element field a fan-out over a reply's calls dispatches on.
const CALL_FIELD: &str = "tool";

/// The config key a `parse_calls` word lists its tools under.
const CALL_TOOLS: &str = "tools";

/// R-MACH-016: each join signal is declared and routed from `join.next`
/// unless that state is final; `join.next` is a declared state.
pub(super) fn joins(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach016;
    let mut findings = Vec::new();
    for facts in machines(set) {
        for (_, each) in fan_outs(&facts) {
            let Some(join) = &each.value.join else {
                continue;
            };
            let join = &join.value;
            let Some(next) = &join.next else { continue };
            findings.extend(undeclared(&facts, next, "state", STATEMENT));
            let signals = [&join.all_success, &join.failed, &join.empty, &join.partial];
            for signal in signals.into_iter().flatten() {
                findings.extend(undeclared(&facts, signal, "signal", STATEMENT));
                findings.extend(unrouted(&facts, &next.value, signal, STATEMENT));
            }
        }
    }
    findings
}

/// R-MACH-020: each precedence names two distinct `dispatch.actions` keys,
/// and `refused` is declared and routed from the join's state unless it is
/// terminal.
pub(super) fn orders(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach020;
    let mut findings = Vec::new();
    for facts in machines(set) {
        for (_, each) in fan_outs(&facts) {
            let each = &each.value;
            let Some(order) = &each.order else { continue };
            // An order without a dispatch is the model's refusal; its pairs
            // have no kinds to name.
            let Some(table) = &each.dispatch else {
                continue;
            };
            let kinds: BTreeSet<&str> = table
                .value
                .actions
                .iter()
                .map(|row| row.kind.value.as_str())
                .collect();
            for pair in &order.value.precedes {
                let (before, after) = (&pair.value.before, &pair.value.after);
                for kind in [before, after]
                    .into_iter()
                    .filter(|kind| !kinds.contains(kind.value.as_str()))
                {
                    let message =
                        format!("`{}` names no kind `dispatch.actions` routes", kind.value);
                    findings.push(facts.finding(STATEMENT, kind.span, &kind.node, message));
                }
                if before.value == after.value {
                    let message = format!(
                        "the pair names `{}` twice; it names two kinds",
                        before.value
                    );
                    findings.push(facts.finding(STATEMENT, pair.span, &pair.node, message));
                }
            }
            let Some(refused) = &order.value.refused else {
                continue;
            };
            findings.extend(undeclared(&facts, refused, "signal", STATEMENT));
            let next = each.join.as_ref().and_then(|join| join.value.next.as_ref());
            if let Some(next) = next {
                findings.extend(unrouted(&facts, &next.value, refused, STATEMENT));
            }
        }
    }
    findings
}

/// R-MACH-018's static rules over each profile's machine: the element's
/// field an enum equal to the table's keys both ways, each row a tool the
/// profile selects, and each dispatched tool's every signal in the fan-out's
/// failure policy.
pub(super) fn dispatches(set: &DocumentSet) -> Vec<Finding> {
    let types = Types::new(set);
    let mut findings = Vec::new();
    for closure in closures(set) {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        let facts = Facts::new(set, document, machine);
        for (transition, each) in fan_outs(&facts) {
            let Some(table) = &each.value.dispatch else {
                continue;
            };
            findings.extend(selected_rows(&facts, &closure, table));
            findings.extend(policy_covers(&facts, &closure, &each.value, table));
            let element = element(&closure, &types, &facts, transition, &each.value);
            if let Some(field) = &table.value.field {
                findings.extend(enum_matches_keys(&facts, &types, element, field, table));
            }
        }
    }
    findings
}

/// R-MACH-019's first sentence: a fan-out over the calls a `parse_calls`
/// step lists dispatches on `tool`, its keys equal the word's `tools`, and
/// each row runs the tool its key names.
pub(super) fn call_dispatches(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach019;
    let mut findings = Vec::new();
    for closure in closures(set) {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        let facts = Facts::new(set, document, machine);
        for (_, each) in fan_outs(&facts) {
            let each = &each.value;
            let Some(items) = &each.items else { continue };
            let Some(word) = parse_calls_tools(&closure, &facts, &items.value) else {
                continue;
            };
            let Some(table) = &each.dispatch else {
                let message = "a fan-out over a reply's calls dispatches on `tool`".to_owned();
                findings.push(facts.finding(STATEMENT, items.span, &items.node, message));
                continue;
            };
            if let Some(field) = table
                .value
                .field
                .as_ref()
                .filter(|field| field.value != CALL_FIELD)
            {
                let message = format!(
                    "a fan-out over a reply's calls dispatches on `tool`, not `{}`",
                    field.value
                );
                findings.push(facts.finding(STATEMENT, field.span, &field.node, message));
            }
            let keys: BTreeSet<&str> = table
                .value
                .actions
                .iter()
                .map(|row| row.kind.value.as_str())
                .collect();
            for tool in word.iter().filter(|tool| !keys.contains(*tool)) {
                let message =
                    format!("the word lists `{tool}` among its tools, and no row runs it");
                findings.push(facts.finding(STATEMENT, table.span, &table.node, message));
            }
            for row in &table.value.actions {
                let (key, tool) = (&row.kind.value, &row.tool.value);
                let message = if !word.contains(&key.as_str()) {
                    format!("`{key}` is no tool the word lists")
                } else if key != tool {
                    format!("the row `{key}` runs `{tool}`, not the tool its key names")
                } else {
                    continue;
                };
                findings.push(facts.finding(STATEMENT, row.tool.span, &row.tool.node, message));
            }
        }
    }
    findings
}

/// Returns each transition of the machine that fans out.
pub(super) fn fan_outs<'s>(
    facts: &Facts<'s>,
) -> Vec<(&'s Located<Transition>, &'s Located<ForEach>)> {
    facts
        .machine
        .transitions
        .iter()
        .filter_map(|transition| {
            transition
                .value
                .for_each
                .as_ref()
                .map(|each| (transition, each))
        })
        .collect()
}

/// Refuses a signal that `state` does not route, unless it is final.
pub(super) fn unrouted(
    facts: &Facts<'_>,
    state: &str,
    signal: &Located<String>,
    statement: Statement,
) -> Option<Finding> {
    (!facts.is_final(state) && !facts.routes(state, &signal.value)).then(|| {
        let message = format!(
            "`{state}` does not route `{}`, and it is not final",
            signal.value
        );
        facts.finding(statement, signal.span, &signal.node, message)
    })
}

/// Refuses each row whose tool the profile does not select.
fn selected_rows(
    facts: &Facts<'_>,
    closure: &Closure<'_>,
    table: &Located<Dispatch>,
) -> Vec<Finding> {
    table
        .value
        .actions
        .iter()
        // `$tool` in a row is the model's refusal already.
        .filter(|row| {
            row.tool.value != CHOSEN_TOOL && !closure.selected.contains(row.tool.value.as_str())
        })
        .map(|row| {
            let message = format!(
                "the row `{}` runs `{}`, which the profile does not select",
                row.kind.value, row.tool.value
            );
            facts.finding(Statement::Mach018, row.tool.span, &row.tool.node, message)
        })
        .collect()
}

/// Refuses each signal a dispatched tool emits that the failure policy does
/// not name, checked per tool.
fn policy_covers(
    facts: &Facts<'_>,
    closure: &Closure<'_>,
    each: &ForEach,
    table: &Located<Dispatch>,
) -> Vec<Finding> {
    let policy: BTreeSet<&str> = each
        .continue_on
        .iter()
        .chain(&each.abort_on)
        .chain(&each.fail_on)
        .map(|signal| signal.value.as_str())
        .collect();
    let mut findings = Vec::new();
    for row in &table.value.actions {
        let Some(tool) = closure.tools.get(row.tool.value.as_str()) else {
            continue;
        };
        for signal in emits(tool)
            .into_iter()
            .filter(|signal| !policy.contains(signal))
        {
            let message = format!(
                "`{}` emits `{signal}`, which neither `continue_on`, `abort_on`, nor `fail_on` names",
                row.tool.value
            );
            findings.push(facts.finding(
                Statement::Mach018,
                row.tool.span,
                &row.tool.node,
                message,
            ));
        }
    }
    findings
}

/// Refuses a dispatch field that is not an enum of the element type equal to
/// the table's keys in both directions, when the element type is decided.
fn enum_matches_keys(
    facts: &Facts<'_>,
    types: &Types<'_>,
    element: Lookup<'_>,
    field: &Located<String>,
    table: &Located<Dispatch>,
) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach018;
    let Lookup::Found(element) = element else {
        return Vec::new();
    };
    let values = match types.field(element, &[field.value.as_str()]) {
        Lookup::Found(shape) => scalars(&shape.values),
        Lookup::Absent => Vec::new(),
        Lookup::Undecided => return Vec::new(),
    };
    if values.is_empty() {
        let message = format!(
            "the element's `{}` is not an enum, so data could name a tool",
            field.value
        );
        return vec![facts.finding(STATEMENT, field.span, &field.node, message)];
    }
    let keys: BTreeSet<&str> = table
        .value
        .actions
        .iter()
        .map(|row| row.kind.value.as_str())
        .collect();
    let mut findings: Vec<Finding> = values
        .iter()
        .filter(|value| !keys.contains(*value))
        .map(|value| {
            let message = format!(
                "the element's `{}` may be `{value}`, and no row routes it",
                field.value
            );
            facts.finding(STATEMENT, table.span, &table.node, message)
        })
        .collect();
    for row in table
        .value
        .actions
        .iter()
        .filter(|row| !values.contains(&row.kind.value.as_str()))
    {
        let message = format!(
            "no element's `{}` is `{}`, so its row is dead",
            field.value, row.kind.value
        );
        findings.push(facts.finding(STATEMENT, row.kind.span, &row.kind.node, message));
    }
    findings
}

/// Returns the element type a fan-out runs over: the items of the array its
/// selector reads from the step it addresses.
fn element<'s>(
    closure: &Closure<'s>,
    types: &Types<'s>,
    facts: &Facts<'s>,
    transition: &Located<Transition>,
    each: &ForEach,
) -> Lookup<'s> {
    let Some(items) = &each.items else {
        return Lookup::Undecided;
    };
    let selector = &items.value;
    let signal = selector
        .signal
        .as_deref()
        .unwrap_or(&transition.value.signal.value);
    let Some(message) = read_message(closure, facts.machine, &selector.label, signal) else {
        return Lookup::Undecided;
    };
    match through_message(types, message, &selector.path) {
        Lookup::Found(array) => match array
            .items
            .as_deref()
            .and_then(|items| types.shape(&items.value))
        {
            Some(element) => Lookup::Found(element),
            None => Lookup::Undecided,
        },
        other => other,
    }
}

/// Returns the tools a `parse_calls` word lists, when the selector reads the
/// output of a step that runs one.
fn parse_calls_tools<'s>(
    closure: &Closure<'s>,
    facts: &Facts<'s>,
    selector: &Selector,
) -> Option<Vec<&'s str>> {
    let step = facts.machine.transitions.iter().find(|transition| {
        match (&transition.value.label, &transition.value.action) {
            (Some(label), _) => label.value == selector.label,
            (None, Some(action)) => {
                matches!(&action.value, Action::Tool(name) if *name == selector.label)
            }
            (None, None) => false,
        }
    })?;
    let tool = closure.tool(step.value.action.as_ref())?;
    let Some(ToolKind::Builtin(Builtin {
        init: Some(init),
        config,
    })) = &tool.kind
    else {
        return None;
    };
    if init.value != PARSE_CALLS {
        return None;
    }
    let Value::Mapping(entries) = &config.as_ref()?.value else {
        return None;
    };
    let (_, listed) = entries.iter().find(|(key, _)| key.value == CALL_TOOLS)?;
    let Value::Sequence(tools) = &listed.value else {
        return None;
    };
    Some(scalars(tools))
}
