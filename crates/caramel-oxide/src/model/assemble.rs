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

//! A loaded set's documents as they are used: each machine with its templates
//! composed ([`super::compose`]) and each unit with its fragments expanded
//! ([`super::expand`]), every parameter bound where its template or fragment
//! is used.
//!
//! The result is a document of the same kind, in whose body each field names
//! the file it was written in, so the same checks read it and their findings
//! point at the source (srd018-the-verdict R2.4). What has no template and no
//! fragment is used as it was loaded.
//!
//! A template or a fragment is judged twice. On its own its references stand
//! open, and only what is wrong whatever they are bound to is refused. Where
//! it is used they are bound, and a reference still left is R-MACH-008's
//! refusal. Between the two lies a template that itself composes: on its own
//! it is composed with its parameters open.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::finding::{Finding, Statement};
use crate::syntax::Node;

use super::bind::Values;
use super::document::{Body, Document, Kind, map_bound};
use super::located::Located;
use super::path::Written;
use super::set::{DocumentSet, Reference, Target, reference};
use super::tool::Import;

/// The documents of a set that are used otherwise than they were loaded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Assembled {
    /// Each document that composes or expands, assembled, with any parameter
    /// of its own open.
    pub(super) documents: BTreeMap<String, Document>,
    /// Each machine a profile runs whose parameters take their defaults.
    pub(super) runs: BTreeMap<String, Document>,
    /// The files whose assembly lacks a template or a fragment.
    pub(super) partial: BTreeSet<String>,
}

/// The walk over a set that assembles its documents.
pub(super) struct Assembler<'s> {
    set: &'s DocumentSet,
    /// The trees of the documents that declare parameters.
    sources: &'s BTreeMap<String, Node>,
    /// Resolves a path a file writes.
    resolve: &'s dyn Fn(&str, &Written) -> Target,
    pub(super) findings: Vec<Finding>,
    /// The references whose paths only a bound parameter wrote out.
    pub(super) references: Vec<Reference>,
}

impl<'s> Assembler<'s> {
    pub(super) fn new(
        set: &'s DocumentSet,
        sources: &'s BTreeMap<String, Node>,
        resolve: &'s dyn Fn(&str, &Written) -> Target,
    ) -> Self {
        Self {
            set,
            sources,
            resolve,
            findings: Vec::new(),
            references: Vec::new(),
        }
    }

    /// Assembles every document of the set that composes or expands, and
    /// every machine with parameters that a profile runs.
    pub(super) fn assemble(&mut self) -> Assembled {
        let mut assembled = Assembled::default();
        for document in self.set.documents() {
            if let Body::Declarations(unit) = &document.body {
                self.refuse_imported_fragments(&unit.imports);
            }
            let open = !document.body.params().is_empty();
            let Some((body, whole)) = self.body(document.body.clone(), open) else {
                continue;
            };
            if !whole {
                assembled.partial.insert(document.file.clone());
            }
            let document = Document {
                body,
                ..document.clone()
            };
            assembled.documents.insert(document.file.clone(), document);
        }
        for document in self.set.documents() {
            let Body::Profile(profile) = &document.body else {
                continue;
            };
            let machine = profile.machine.as_ref();
            let Some((at, machine)) = machine.and_then(|at| Some((at, self.set.target(at)?)))
            else {
                continue;
            };
            let parametric = matches!(machine.body, Body::Machine(_));
            if !parametric || machine.body.params().is_empty() {
                continue;
            }
            let values = Values::new(machine.body.params(), &[]);
            if let Some(open) = values.unbound.first() {
                let message = format!(
                    "the machine {} leaves its parameter `{}` open, and a machine binds every one",
                    machine.file, open.value
                );
                self.findings.push(at.finding(Statement::Model005, message));
                continue;
            }
            let body = self.bound(machine, &values, false);
            let (body, whole) = match self.body(body.clone(), false) {
                Some((composed, whole)) => (composed, whole),
                None => (body, true),
            };
            if !whole {
                assembled.partial.insert(machine.file.clone());
            }
            let run = Document {
                body,
                ..machine.clone()
            };
            assembled.runs.insert(machine.file.clone(), run);
        }
        assembled
    }

    /// Returns a body composed or expanded, and whether every template or
    /// fragment went into it, or `None` when it has neither; `open` says
    /// whether it has parameters of its own that nothing has bound.
    fn body(&mut self, body: Body, open: bool) -> Option<(Body, bool)> {
        match body {
            Body::Machine(machine) if !machine.compose.is_empty() => {
                let (machine, whole) = self.compose(Arc::unwrap_or_clone(machine), open, 0);
                Some((Body::Machine(Arc::new(machine)), whole))
            }
            Body::Declarations(unit) if !unit.expand.is_empty() => {
                let (unit, whole) = self.expand_unit(*unit, open);
                Some((Body::Declarations(Box::new(unit)), whole))
            }
            Body::Rest(rest) if !rest.expand.is_empty() => {
                let (rest, whole) = self.expand_rest(*rest, open);
                Some((Body::Rest(Box::new(rest)), whole))
            }
            _ => None,
        }
    }

    /// Returns the set being assembled.
    pub(super) fn set(&self) -> &'s DocumentSet {
        self.set
    }

    /// Records each import whose path a parameter wrote out.
    pub(super) fn follow_imports(&mut self, imports: &[Located<Import>], accepts: &'static [Kind]) {
        for import in imports {
            let written = import.value.written();
            if !written.is_open() && !self.set.is_reference(import) {
                let target = (self.resolve)(&import.file, &written);
                self.references.push(reference(import, target, accepts));
            }
        }
    }

    /// Returns the document the path at `at` reaches, recording a reference
    /// whose path a parameter wrote out.
    pub(super) fn reached(
        &mut self,
        at: &Located<String>,
        accepts: &'static [Kind],
    ) -> Option<&'s Document> {
        let written = Written::read(&at.value);
        if written.is_open() {
            return None;
        }
        if self.set.is_reference(at) {
            return self.set.target(at);
        }
        let target = (self.resolve)(&at.file, &written);
        let document = match &target {
            Target::Path(path) => self.set.document(path),
            _ => None,
        };
        self.references.push(reference(at, target, accepts));
        document
    }

    /// Returns the body of a template or a fragment with its parameters at
    /// `values`, refusing each reference left in it unless the document that
    /// uses it is itself `open` (R-MACH-008).
    pub(super) fn bound(&mut self, document: &Document, values: &Values, open: bool) -> Body {
        self.findings.extend(values.findings.iter().cloned());
        let mapped = self.sources.get(&document.file).and_then(|source| {
            map_bound(
                &document.file,
                document.header.kind.value,
                &values.bind(source),
            )
        });
        // A document with no parameter keeps no tree, and binding changes
        // nothing in it.
        let Some((body, findings)) = mapped else {
            return document.body.clone();
        };
        self.findings.extend(findings);
        if !open {
            let left = body.references().iter().filter_map(|left| {
                let why = values.why_left(&left.value)?;
                let message = format!("`$param({})` is left after substitution: {why}", left.value);
                Some(left.finding(Statement::Mach008, message))
            });
            self.findings.extend(left);
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::super::set::gather;
    use super::super::tests_support::refused;
    use super::*;

    const PROFILE: &str =
        "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\ntools: [s.yaml]\n";

    /// A machine that declares `params` and enters its final state on `S`.
    fn machine(params: &str) -> String {
        format!(
            "kind: machine\nschema_version: 1\nname: m\nparams: {params}\ninitial_state: A\n\
             terminal_states: [B]\nstates: [A, {{name: B, run_status: succeeded}}]\nsignals: [S]\n\
             transitions: [{{state: A, signal: S, next: B, action: $param(p)}}]\n"
        )
    }

    #[test]
    fn a_profile_runs_a_machine_with_each_parameter_at_its_default() {
        let machine = machine("[{name: p, default: run}]");
        let set = gather("p.yaml", &[("p.yaml", PROFILE), ("m.yaml", &machine)]);
        assert_eq!(refused(&set), [""; 0]);
        let Some(document) = set.document("m.yaml") else {
            panic!("the set holds the machine");
        };
        let action = |document: &Document| match &document.body {
            Body::Machine(machine) => format!("{:?}", machine.transitions[0].value.action),
            _ => String::new(),
        };
        assert!(action(set.run(document)).contains("run"));
        assert!(set.run(document).body.params().is_empty());
        assert!(
            action(set.assembled(document)).contains("$param(p)"),
            "on its own it is open"
        );
    }

    #[test]
    fn a_profile_runs_no_machine_that_leaves_a_parameter_open() {
        let machine = machine("[{name: p}]");
        let set = gather("p.yaml", &[("p.yaml", PROFILE), ("m.yaml", &machine)]);
        assert_eq!(refused(&set), ["R-MODEL-005 p.yaml 4:10 /machine"]);
    }

    #[test]
    fn a_path_a_parameter_writes_out_is_followed_once_it_is_bound() {
        let unit = |name: &str, body: &str| {
            format!("kind: tool-declaration\nschema_version: 1\nunit: {name}\n{body}\n")
        };
        let user = unit(
            "u",
            "tools: []\nexpand: [{fragment: f.yaml, args: {dir: gone}}]",
        );
        let fragment = unit(
            "f",
            "params: [{name: dir}]\nimports: [$param(dir)/x.yaml]\ntools: []",
        );
        let set = gather("u.yaml", &[("u.yaml", &user), ("f.yaml", &fragment)]);
        assert_eq!(refused(&set), [""; 0]);
        let unresolved = set.unresolved();
        assert_eq!(unresolved.len(), 1);
        assert_eq!(unresolved[0].target, Target::Path("gone/x.yaml".into()));
        assert_eq!(unresolved[0].from, "f.yaml");
    }
}
