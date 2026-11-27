// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The expectation rules the model leaves to check: field paths against a
//! decided output type (R-MACH-021), where `otherwise.signal` lands
//! (R-MACH-022), and an expectation on a fan-out (R-MACH-024).
//!
//! A tool's output type is decided when every signal whose result an
//! expectation holds, every one but the engine's and `ToolFailed`
//! (R-MACH-023), carries one body type that names a declared type with no
//! parameter. A field path is a `where` key, its steps joined by dots.

use crate::finding::{Finding, Statement};
use crate::model::{Condition, DocumentSet, Expect, Located, Value};

use super::closure::{Closure, Lookup, Types, closures, output, scalars};
use super::facts::{Facts, is_engine_signal, machines};
use super::fanout::unrouted;
use super::names::undeclared;

/// The refinement keyword that lists the values a field may take.
const ENUM: &str = "enum";

/// How a selector opens; one inside a refinement is the model's refusal.
const SELECTOR: &str = "$from(";

/// R-MACH-021's last rules over each profile's machine: when the action's
/// output type is decided, every field path `where` names exists in it and
/// every `enum` value is one the type allows.
pub(super) fn paths(set: &DocumentSet) -> Vec<Finding> {
    let types = Types::new(set);
    let mut findings = Vec::new();
    for closure in closures(set) {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        let facts = Facts::new(set, document, machine);
        for transition in &machine.transitions {
            let step = &transition.value;
            let (Some(expect), None) = (&step.expect, &step.for_each) else {
                continue;
            };
            let Some(output) = closure.tool(step.action.as_ref()).and_then(output) else {
                continue;
            };
            let Some(shape) = types.named(output) else {
                continue;
            };
            for condition in &expect.value.conditions {
                findings.extend(condition_fits(
                    &facts,
                    &types,
                    shape,
                    condition,
                    Statement::Mach021,
                    None,
                ));
            }
        }
    }
    findings
}

/// R-MACH-022's first sentence: `otherwise.signal` is declared, is no signal
/// the engine raises itself, and is routed from `next` unless that state is
/// terminal; on a fan-out, R-MACH-024 holds it instead.
pub(super) fn routing(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach022;
    let mut findings = Vec::new();
    for facts in machines(set) {
        for transition in &facts.machine.transitions {
            let step = &transition.value;
            if step.for_each.is_some() {
                continue;
            }
            let Some(signal) = otherwise(step.expect.as_ref()) else {
                continue;
            };
            findings.extend(undeclared(&facts, signal, "signal", STATEMENT));
            if is_engine_signal(&signal.value) {
                let message = format!("`{}` is a signal the engine raises itself", signal.value);
                findings.push(facts.finding(STATEMENT, signal.span, &signal.node, message));
            }
            findings.extend(unrouted(&facts, &step.next.value, signal, STATEMENT));
        }
    }
    findings
}

/// R-MACH-024's first two sentences: a fan-out's `otherwise.signal` is named
/// in its failure policy, and under `dispatch` every field path `where`
/// names exists in each row's decided output type.
pub(super) fn fan_out_expectations(set: &DocumentSet) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Mach024;
    let mut findings = Vec::new();
    for facts in machines(set) {
        for transition in &facts.machine.transitions {
            let step = &transition.value;
            let (Some(each), Some(signal)) = (&step.for_each, otherwise(step.expect.as_ref()))
            else {
                continue;
            };
            let each = &each.value;
            let named = each
                .continue_on
                .iter()
                .chain(&each.abort_on)
                .chain(&each.fail_on)
                .any(|policy| policy.value == signal.value);
            if !named {
                let message = format!(
                    "`{}` is named in neither `continue_on`, `abort_on`, nor `fail_on`",
                    signal.value
                );
                findings.push(facts.finding(STATEMENT, signal.span, &signal.node, message));
            }
        }
    }
    findings.extend(row_paths(set));
    findings
}

/// Refuses each `where` path some dispatched row's decided output lacks.
fn row_paths(set: &DocumentSet) -> Vec<Finding> {
    let types = Types::new(set);
    let mut findings = Vec::new();
    for closure in closures(set) {
        let Some((document, machine)) = closure.machine else {
            continue;
        };
        let facts = Facts::new(set, document, machine);
        for transition in &machine.transitions {
            let step = &transition.value;
            let (Some(each), Some(expect)) = (&step.for_each, &step.expect) else {
                continue;
            };
            let Some(table) = &each.value.dispatch else {
                continue;
            };
            for row in &table.value.actions {
                let Some(shape) = row_output(&closure, &types, &row.tool.value) else {
                    continue;
                };
                for condition in &expect.value.conditions {
                    let tool = Some(row.tool.value.as_str());
                    findings.extend(condition_fits(
                        &facts,
                        &types,
                        shape,
                        condition,
                        Statement::Mach024,
                        tool,
                    ));
                }
            }
        }
    }
    findings
}

fn row_output<'s>(
    closure: &Closure<'s>,
    types: &Types<'s>,
    tool: &str,
) -> Option<&'s crate::model::Shape> {
    let tool = closure.tools.get(tool)?;
    types.named(output(tool)?)
}

/// Refuses a condition whose field path the decided shape lacks, or whose
/// `enum` names a value the field does not allow.
fn condition_fits(
    facts: &Facts<'_>,
    types: &Types<'_>,
    shape: &crate::model::Shape,
    condition: &Condition,
    statement: Statement,
    tool: Option<&str>,
) -> Option<Finding> {
    let field = &condition.field;
    let path: Vec<&str> = field.value.split('.').collect();
    let whose = tool.map_or_else(
        || "the action's output".to_owned(),
        |tool| format!("`{tool}`'s output"),
    );
    let message = match types.field(shape, &path) {
        Lookup::Absent => format!("{whose} has no field `{}`", field.value),
        Lookup::Found(found) => {
            let allowed = scalars(&found.values);
            let wanted = refined_values(&condition.refinement);
            let outside: Vec<&str> = wanted
                .into_iter()
                .filter(|value| !allowed.is_empty() && !allowed.contains(value))
                .collect();
            if outside.is_empty() {
                return None;
            }
            format!(
                "{whose}'s `{}` allows none of {}",
                field.value,
                outside.join(", ")
            )
        }
        Lookup::Undecided => return None,
    };
    Some(facts.finding(statement, field.span, &field.node, message))
}

/// Returns the values a refinement's `enum` lists.
fn refined_values(refinement: &Located<Value>) -> Vec<&str> {
    let Value::Mapping(entries) = &refinement.value else {
        return Vec::new();
    };
    entries
        .iter()
        .find(|(key, _)| key.value == ENUM)
        .and_then(|(_, values)| match &values.value {
            Value::Sequence(values) => Some(
                scalars(values)
                    .into_iter()
                    .filter(|value| !value.contains(SELECTOR))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

fn otherwise(expect: Option<&Located<Expect>>) -> Option<&Located<String>> {
    expect?.value.otherwise.as_ref()?.value.signal.as_ref()
}
