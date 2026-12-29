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

//! The processor: each static Loom 2.0 statement checked over a loaded
//! declaration set (ARCHITECTURE component check).
//!
//! A check is a pure function from the [`Index`] of a [`DocumentSet`] to
//! findings that cite its statement (decision 6), registered by that
//! statement's id. The index is built once, before any check runs, and each
//! check reads it instead of searching the set's transitions again (decision
//! 5, srd018-the-verdict R7.1). The model's refusals are findings too, so a
//! statement whose whole text is shape is decided by the model, and the
//! registry says so; a statement the registry does not hold has no check yet.
//! The graph questions are searches over the model's own names and spans, with
//! no graph crate (decision 5).
//!
//! [`check`] consumes a set and returns it as a [`Checked`] value, or its
//! [`Refusal`], never both (decision 3, srd018-the-verdict R5.3).
//! [`check_texts`] does the same over texts a host already holds, and
//! [`json_lines`] writes findings as srd018-the-verdict R3.2's records, so
//! the wasm32 build's caller gets what `caramel check --format json` writes.

mod agent;
mod app;
mod closure;
mod compose;
mod exhaustive;
mod expect;
mod facts;
mod fanout;
mod fields;
mod gate;
mod graph;
mod index;
mod messages;
mod names;
mod params;
mod profiles;
mod reach;
mod reads;
mod record;
mod rest;
mod selectors;
mod tools;

#[cfg(test)]
mod tests_support;

use crate::finding::{Finding, Statement};
use crate::model::DocumentSet;

pub use agent::Agent;
pub(crate) use closure::{Types, body, message};
pub use gate::{Checked, Refusal, check, check_texts};
pub use index::Index;
pub(crate) use index::Routes;
pub(crate) use reach::admits;
pub use record::{json_line, json_lines};

/// A check: a pure function from the index of a loaded set to the findings
/// citing its statement.
pub type Check = fn(&Index<'_>) -> Vec<Finding>;

/// How the check component decides a statement.
#[derive(Debug, Clone, Copy)]
pub enum Implementation {
    /// The model's refusals decide the statement whole: its text is shape.
    Model,
    /// A check decides it over the set, beside whatever the model refuses.
    Check(Check),
}

/// Every statement the check component decides, by its id.
const REGISTRY: &[(Statement, Implementation)] = &[
    (Statement::Intro001, Implementation::Model),
    (Statement::Intro003, Implementation::Model),
    (Statement::Intro005, Implementation::Model),
    (Statement::Model001, Implementation::Model),
    (Statement::Model002, Implementation::Model),
    (Statement::Model004, Implementation::Model),
    (Statement::Model005, Implementation::Check(compose::binding)),
    (Statement::Model007, Implementation::Model),
    (Statement::Mach001, Implementation::Check(names::named)),
    (Statement::Mach004, Implementation::Model),
    (
        Statement::Mach008,
        Implementation::Check(params::references),
    ),
    (Statement::Mach009, Implementation::Check(selectors::reads)),
    (
        Statement::Mach011,
        Implementation::Check(names::transitions),
    ),
    (Statement::Mach012, Implementation::Check(names::states)),
    (
        Statement::Mach013,
        Implementation::Check(graph::exhaustion_cycles),
    ),
    (
        Statement::Mach014,
        Implementation::Check(names::run_signals),
    ),
    (
        Statement::Mach015,
        Implementation::Check(exhaustive::exhaustiveness),
    ),
    (Statement::Mach016, Implementation::Check(fanout::joins)),
    (
        Statement::Mach018,
        Implementation::Check(fanout::dispatches),
    ),
    (
        Statement::Mach019,
        Implementation::Check(fanout::call_dispatches),
    ),
    (Statement::Mach020, Implementation::Check(fanout::orders)),
    (Statement::Mach021, Implementation::Check(expect::paths)),
    (Statement::Mach022, Implementation::Check(expect::routing)),
    (
        Statement::Mach024,
        Implementation::Check(expect::fan_out_expectations),
    ),
    (
        Statement::Mach025,
        Implementation::Check(graph::failure_policy),
    ),
    (Statement::App001, Implementation::Model),
    (Statement::App002, Implementation::Check(app::channel_shape)),
    (Statement::App003, Implementation::Check(app::channel_names)),
    (
        Statement::App004,
        Implementation::Check(app::channel_closure),
    ),
    (Statement::App005, Implementation::Check(app::budgets)),
    (Statement::App007, Implementation::Model),
    (Statement::App008, Implementation::Check(app::topic_scaling)),
    (Statement::App010, Implementation::Model),
    (Statement::App011, Implementation::Check(app::schema_kinds)),
    (Statement::App015, Implementation::Model),
    (Statement::App016, Implementation::Check(app::listeners)),
    (
        Statement::App017,
        Implementation::Check(app::scaled_listeners),
    ),
    (Statement::Prof001, Implementation::Model),
    (
        Statement::Prof005,
        Implementation::Check(profiles::action_channels),
    ),
    (
        Statement::Prof007,
        Implementation::Check(profiles::selections),
    ),
    (
        Statement::Prof008,
        Implementation::Check(profiles::libraries),
    ),
    (Statement::Rest001, Implementation::Check(rest::clients)),
    (Statement::Rest002, Implementation::Check(rest::endpoints)),
    (
        Statement::Tool001,
        Implementation::Check(tools::named_types),
    ),
    (
        Statement::Tool002,
        Implementation::Check(tools::schema_relations),
    ),
    (Statement::Tool004, Implementation::Model),
    (
        Statement::Tool005,
        Implementation::Check(profiles::tool_names),
    ),
    (Statement::Tool006, Implementation::Model),
    (Statement::Tool007, Implementation::Model),
    (Statement::Tool008, Implementation::Check(tools::receipts)),
    (Statement::Tool009, Implementation::Check(tools::outcomes)),
    (Statement::Tool011, Implementation::Check(tools::approvals)),
];

/// Returns how `statement` is decided, or `None` when it has no check yet.
#[must_use]
pub fn implementation(statement: Statement) -> Option<Implementation> {
    REGISTRY
        .iter()
        .find(|(registered, _)| *registered == statement)
        .map(|(_, implementation)| *implementation)
}

/// Returns every statement the check component decides.
pub fn implemented() -> impl Iterator<Item = Statement> {
    REGISTRY.iter().map(|(statement, _)| *statement)
}

/// Returns every finding of the set: the model's refusals and each
/// registered check's, in srd018-the-verdict R3.3's order, each once (R2.6).
/// The set's [`Index`] is built once, and every check reads it.
#[must_use]
pub fn findings(set: &DocumentSet) -> Vec<Finding> {
    let index = Index::new(set);
    let mut findings = set.findings().to_vec();
    for (_, implementation) in REGISTRY {
        if let Implementation::Check(check) = implementation {
            findings.extend(check(&index));
        }
    }
    set.quote_as_written(&mut findings);
    findings.sort();
    findings.dedup();
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_holds_each_statement_once() {
        let mut statements: Vec<Statement> = implemented().collect();
        let registered = statements.len();
        statements.sort();
        statements.dedup();
        assert_eq!(
            statements.len(),
            registered,
            "no statement is registered twice"
        );
        assert!(implementation(Statement::Model005).is_some());
        assert!(implementation(Statement::App019).is_none(), "no check yet");
    }
}
