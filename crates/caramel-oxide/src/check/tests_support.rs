// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Support for the checks' unit tests: one statement's findings over a set
//! gathered from texts in memory, each as its file, start, and node path.

use crate::finding::Statement;
use crate::model::gather;

use super::{Implementation, Index, implementation};

/// The head of a machine whose one state, `A`, is not final and whose `B`
/// is; a case's text starts on line 7.
pub(super) const MACHINE: &str = "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\n\
                                  terminal_states: [B]\nstates: [A, {name: B, run_status: succeeded}]\n";

/// Returns the findings `statement`'s check makes of the set `entry`
/// reaches in `files`, each as `file line:column path`.
pub(super) fn found(statement: Statement, entry: &str, files: &[(&str, &str)]) -> Vec<String> {
    let set = gather(entry, files);
    let Some(Implementation::Check(check)) = implementation(statement) else {
        panic!("{statement} has a check");
    };
    let mut findings = check(&Index::new(&set));
    findings.sort();
    findings
        .iter()
        .map(|finding| {
            let start = finding.span().start();
            format!(
                "{} {}:{} {}",
                finding.file(),
                start.line(),
                start.column(),
                finding.node()
            )
        })
        .collect()
}
