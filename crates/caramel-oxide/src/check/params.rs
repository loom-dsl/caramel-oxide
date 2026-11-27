// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! R-MACH-008: a `$param` reference reaches only the parameters of the
//! document it appears in, a template or a declaration fragment. A reference
//! left after substitution is composition's to find, and composition is not
//! built yet (loom-specification#47); a reference as a mapping name is the
//! model's refusal.

use std::collections::BTreeSet;

use crate::finding::{Finding, Statement};
use crate::model::{Body, DocumentSet};

/// Refuses each reference to a parameter its document does not declare.
pub(super) fn references(set: &DocumentSet) -> Vec<Finding> {
    let mut findings = Vec::new();
    for document in set.documents() {
        let (params, references) = match &document.body {
            Body::Machine(machine) => (&machine.params, &machine.references),
            Body::Declarations(unit) => (&unit.params, &unit.references),
            _ => continue,
        };
        let declared: BTreeSet<&str> = params
            .iter()
            .map(|param| param.value.name.value.as_str())
            .collect();
        for reference in references
            .iter()
            .filter(|reference| !declared.contains(reference.value.as_str()))
        {
            let message = format!(
                "`$param({})` references a parameter the document does not declare",
                reference.value
            );
            let node = reference.node.clone();
            findings.push(Finding::new(
                Statement::Mach008,
                &document.file,
                reference.span,
                node,
                message,
            ));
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
