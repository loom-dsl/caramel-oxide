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

//! R-MACH-008: a `$param` reference reaches only the parameters of the
//! document it appears in, a template or a declaration fragment. A reference
//! left after substitution is refused where the set's documents are
//! assembled, and a reference as a mapping name where it is read.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};

use super::index::Index;

/// Refuses each reference to a parameter its document does not declare.
pub(super) fn references(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for document in set.documents() {
        let declared: BTreeSet<&str> = document
            .body
            .params()
            .iter()
            .map(|param| param.value.name.value.as_str())
            .collect();
        for reference in document
            .body
            .references()
            .iter()
            .filter(|reference| !declared.contains(reference.value.as_str()))
        {
            let message = format!(
                "`$param({})` references a parameter the document does not declare",
                reference.value
            );
            findings.push(reference.finding(Statement::Mach008, message));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    #[test]
    fn a_fragment_references_only_the_parameters_it_declares() {
        let text = "kind: tool-declaration\nschema_version: 1\nunit: u\nparams: [{name: root}]\n\
                    tools: []\nexpand: [{fragment: $param(root).yaml, as: $param(prefix)}]\n";
        let files = [("u.yaml", text)];
        assert_eq!(
            found(Statement::Mach008, "u.yaml", &files),
            ["u.yaml 6:44 /expand/0/as"]
        );
    }
}
