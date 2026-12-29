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

//! Expansion: a declaration unit or a rest-definition with its fragments in
//! it (R-MODEL-002).
//!
//! The expanded unit is of the same type with no `expand` entry. It holds its
//! own declarations and then each fragment's, with the parameters bound, and
//! it reaches what the fragment imports beside its own imports, so a tool the
//! fragment declares names its types as it does where it was written.
//!
//! Loom 2.0 gives an expand entry its keynames and says nothing of what it
//! makes (loom-specification#84). Each rule here is agent-kernel's, read from
//! what it accepts and refuses when it runs over caramel-oxide#194's probes:
//!
//! - An `as` prefix is joined to a name by an underscore. In a
//!   rest-definition it covers the fragment's profiles, clients, and servers,
//!   and the fragment's own references to them.
//! - An argument that names no parameter binds nothing and is refused, under
//!   R-MODEL-002, whose `args` are argument bindings.
//! - A fragment expands no other fragment, refused under R-MODEL-002.
//! - A rest-definition's `version` may stand in it or in a fragment; it is
//!   required of the result, one version and one entry of each name, under
//!   R-REST-001.
//!
//! A parameter nothing binds leaves its references after substitution, which
//! R-MACH-008 refuses, and so does an import of a fragment, which binds
//! nothing.

use std::collections::BTreeSet;

use crate::finding::Statement;

use super::assemble::Assembler;
use super::bind::Values;
use super::document::{Body, Kind};
use super::located::Located;
use super::rest::{RestDefinition, RestProfile};
use super::tool::{Declarations, Expansion, Import};

/// The kinds a fragment's position, and an import's, accepts in a declaration
/// unit and in a rest-definition. R-INTRO-004 names `tool-declaration` for
/// both, and no tool-declaration holds a REST grammar to expand.
pub(super) const UNIT: &[Kind] = &[Kind::ToolDeclaration];
pub(super) const REST_UNIT: &[Kind] = &[Kind::RestDefinition];

/// What joins an `as` prefix to a name.
const PREFIX_JOIN: &str = "_";

impl Assembler<'_> {
    /// Expands `unit`'s fragments into it, and says whether every one went
    /// in; `open` says whether it has parameters of its own.
    pub(super) fn expand_unit(
        &mut self,
        mut unit: Declarations,
        open: bool,
    ) -> (Declarations, bool) {
        let mut whole = true;
        for entry in std::mem::take(&mut unit.expand) {
            let Some(Body::Declarations(fragment)) = self.fragment(&entry, UNIT, open) else {
                whole = false;
                continue;
            };
            let mut fragment = *fragment;
            self.refuse_nested(&fragment.expand);
            self.follow_imports(&fragment.imports, UNIT);
            for tool in &mut fragment.tools {
                prefix(&entry, &mut tool.value.name);
            }
            for declared in &mut fragment.types {
                prefix(&entry, &mut declared.value.name);
            }
            unit.tools.extend(fragment.tools);
            unit.types.extend(fragment.types);
            unit.imports.extend(fragment.imports);
        }
        (unit, whole)
    }

    /// Expands `rest`'s fragments into it, and says whether every one went
    /// in; `open` says whether it has parameters of its own.
    pub(super) fn expand_rest(
        &mut self,
        mut rest: RestDefinition,
        open: bool,
    ) -> (RestDefinition, bool) {
        const STATEMENT: Statement = Statement::Rest001;
        let mut whole = true;
        for entry in std::mem::take(&mut rest.expand) {
            let Some(Body::Rest(fragment)) = self.fragment(&entry, REST_UNIT, open) else {
                whole = false;
                continue;
            };
            let mut fragment = *fragment;
            self.refuse_nested(&fragment.expand);
            self.follow_imports(&fragment.imports, REST_UNIT);
            prefix_definition(&entry, &mut fragment);
            match (&rest.version, fragment.version) {
                (Some(own), Some(other)) if own.value != other.value => {
                    let message = format!(
                        "`rest.version` is `{}` here and `{}` in the fragment {}",
                        own.value, other.value, entry.value.fragment.value
                    );
                    self.findings.push(own.finding(STATEMENT, message));
                }
                (None, other) => rest.version = other,
                _ => {}
            }
            rest.auth.extend(fragment.auth);
            rest.limits.extend(fragment.limits);
            rest.retry.extend(fragment.retry);
            rest.clients.extend(fragment.clients);
            rest.servers.extend(fragment.servers);
            rest.imports.extend(fragment.imports);
        }
        self.refuse_repeated(&rest);
        if let (None, true, false, Some(grammar)) = (&rest.version, whole, open, &rest.rest) {
            let message = "`rest` lacks `version`, and no fragment it expands carries one";
            self.findings
                .push(grammar.finding(STATEMENT, message.to_owned()));
        }
        (rest, whole)
    }

    /// Refuses an import of a fragment, which a unit expands: an import binds
    /// no parameter, so every reference in the fragment is left.
    pub(super) fn refuse_imported_fragments(&mut self, imports: &[Located<Import>]) {
        for import in imports {
            let Some(target) = self.set().target(import) else {
                continue;
            };
            if let Some(param) = target.body.params().first() {
                let message = format!(
                    "{} is a fragment, and an import binds no parameter, so `$param({})` is left \
                     in it; a fragment is expanded",
                    target.file, param.value.name.value
                );
                self.findings
                    .push(import.finding(Statement::Mach008, message));
            }
        }
    }

    /// Returns the body of the fragment an entry names, with its parameters
    /// bound, or `None` when it is not there to expand.
    fn fragment(
        &mut self,
        entry: &Located<Expansion>,
        accepts: &'static [Kind],
        open: bool,
    ) -> Option<Body> {
        let document = self.reached(&entry.value.fragment, accepts)?;
        let values = Values::new(document.body.params(), &entry.value.args);
        for argument in &values.unknown {
            let message = format!(
                "`{}` names no parameter of the fragment {}, so it binds nothing",
                argument.value, document.file
            );
            self.findings
                .push(argument.finding(Statement::Model002, message));
        }
        Some(self.bound(document, &values, open))
    }

    fn refuse_nested(&mut self, nested: &[Located<Expansion>]) {
        for entry in nested {
            let message = "the fragment expands another fragment, and expansion goes one deep";
            self.findings
                .push(entry.finding(Statement::Model002, message.to_owned()));
        }
    }

    /// Refuses the second entry of each name, which the definition's own
    /// references could not tell from the first.
    fn refuse_repeated(&mut self, rest: &RestDefinition) {
        let profiles = |profiles: &[RestProfile]| -> Vec<Located<String>> {
            profiles
                .iter()
                .map(|profile| profile.name.clone())
                .collect()
        };
        let clients = rest.clients.iter().map(|c| c.value.name.clone()).collect();
        let servers = rest.servers.iter().map(|s| s.value.name.clone()).collect();
        let names = [
            ("auth profile", profiles(&rest.auth)),
            ("limits profile", profiles(&rest.limits)),
            ("retry profile", profiles(&rest.retry)),
            ("client", clients),
            ("server", servers),
        ];
        for (what, names) in names {
            let mut seen = BTreeSet::new();
            for name in names {
                if !seen.insert(name.value.clone()) {
                    let message =
                        format!("the expanded definition has two {what}s `{}`", name.value);
                    self.findings
                        .push(name.finding(Statement::Rest001, message));
                }
            }
        }
    }
}

/// Writes an entry's prefix before a name.
fn prefix(entry: &Located<Expansion>, name: &mut Located<String>) {
    if let Some(prefix) = &entry.value.prefix {
        name.value = format!("{}{PREFIX_JOIN}{}", prefix.value, name.value);
    }
}

/// Writes an entry's prefix before every name a fragment declares and before
/// its own references to them; a reference to a name it does not declare is
/// to the expanding definition's, and stands.
fn prefix_definition(entry: &Located<Expansion>, fragment: &mut RestDefinition) {
    for client in &mut fragment.clients {
        let client = &mut client.value;
        let references = [
            (&mut client.auth_ref, &fragment.auth),
            (&mut client.limits_ref, &fragment.limits),
            (&mut client.retry_ref, &fragment.retry),
        ];
        for (reference, declared) in references {
            if let Some(reference) = reference
                && declared.iter().any(|p| p.name.value == reference.value)
            {
                prefix(entry, reference);
            }
        }
        prefix(entry, &mut client.name);
    }
    for server in &mut fragment.servers {
        prefix(entry, &mut server.value.name);
    }
    let profiles = [
        &mut fragment.auth,
        &mut fragment.limits,
        &mut fragment.retry,
    ];
    for profile in profiles.into_iter().flatten() {
        prefix(entry, &mut profile.name);
    }
}

#[cfg(test)]
mod tests {
    use super::super::set::{DocumentSet, gather};
    use super::super::tests_support::{SIGNATURE, assembled, refused};
    use super::super::tool::ToolKind;
    use super::*;

    /// The unit that expands `f.yaml`, its entry on line 6.
    fn unit(entry: &str) -> String {
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: u\ntools: []\nexpand:\n  - {entry}\n"
        )
    }

    /// A fragment whose one tool runs the program `p` names; `fields` stand
    /// beside its tools.
    fn fragment(fields: &str) -> String {
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: f\nparams: [{{name: p}}]\n{fields}\ntools:\n  \
             - {{name: t, binary: $param(p), {SIGNATURE}}}\n"
        )
    }

    fn expanded<'s>(set: &'s DocumentSet, path: &str) -> &'s Declarations {
        match assembled(set, path) {
            Body::Declarations(unit) => unit,
            other => panic!("expected a declaration unit, found {other:?}"),
        }
    }

    #[test]
    fn a_fragment_joins_its_unit_with_its_parameters_bound() {
        let unit = unit("{fragment: f.yaml, as: git, args: {p: run}}");
        let fragment = fragment("imports: [x.yaml]");
        let reached = "kind: tool-declaration\nschema_version: 1\nunit: x\ntools: []\n";
        let files = [
            ("u.yaml", unit.as_str()),
            ("f.yaml", fragment.as_str()),
            ("x.yaml", reached),
        ];
        let set = gather("u.yaml", &files);
        assert_eq!(refused(&set), [""; 0]);
        let unit = expanded(&set, "u.yaml");
        assert!(unit.expand.is_empty());
        let tool = &unit.tools[0];
        assert_eq!(tool.value.name.value, "git_t");
        assert_eq!(tool.file.as_ref(), "f.yaml", "it names its source");
        let Some(ToolKind::Exec(exec)) = &tool.value.kind else {
            panic!("expected an exec tool, found {:?}", tool.value.kind);
        };
        let binary = exec.binary.as_ref().map(|binary| binary.value.as_str());
        assert_eq!(binary, Some("run"));
        let imports: Vec<Option<&str>> = unit
            .imports
            .iter()
            .map(|import| set.target(import).map(|target| target.file.as_str()))
            .collect();
        assert_eq!(
            imports,
            [Some("x.yaml")],
            "it reaches what the fragment does"
        );
    }

    #[test]
    fn what_expansion_cannot_bind_is_refused() {
        let cases = [
            (
                "an argument that names no parameter",
                unit("{fragment: f.yaml, args: {p: run, z: v}}"),
                fragment(""),
                vec!["R-MODEL-002 u.yaml 6:39 /expand/0/args/z"],
            ),
            (
                "a parameter nothing binds",
                unit("{fragment: f.yaml}"),
                fragment(""),
                vec!["R-MACH-008 f.yaml 7:23 /tools/0/binary"],
            ),
            (
                "a fragment that expands another",
                unit("{fragment: f.yaml, args: {p: run}}"),
                fragment("expand: [{fragment: g.yaml}]"),
                vec!["R-MODEL-002 f.yaml 5:10 /expand/0"],
            ),
            (
                "an import of a fragment",
                unit("{fragment: f.yaml, args: {p: run}}")
                    .replace("tools", "imports: [f.yaml]\ntools"),
                fragment(""),
                vec!["R-MACH-008 u.yaml 4:11 /imports/0"],
            ),
        ];
        for (name, unit, fragment, want) in cases {
            let files = [("u.yaml", unit.as_str()), ("f.yaml", fragment.as_str())];
            let set = gather("u.yaml", &files);
            assert_eq!(refused(&set), want, "case: {name}");
        }
    }

    /// A rest-definition of `body`, the first line of which is line 4.
    fn rest(body: &str) -> String {
        format!("kind: rest-definition\nschema_version: 1\nunit: r\n{body}\n")
    }

    /// A REST fragment of one client, whose base URL `url` names.
    const CLIENT: &str = "params: [{name: url}]\nrest:\n  version: v1\n  \
                          auth: {token: {type: none}}\n  clients:\n    \
                          api: {base_url: $param(url), auth_ref: token, limits_ref: shared, operations: {}}\n";

    #[test]
    fn a_rest_fragment_gives_its_definition_its_version_and_its_clients() {
        let definition = rest(
            "rest: {limits: {shared: {}}}\n\
             expand: [{fragment: f.yaml, as: forge, args: {url: \"https://example.com\"}}]",
        );
        let fragment = rest(CLIENT);
        let files = [
            ("r.yaml", definition.as_str()),
            ("f.yaml", fragment.as_str()),
        ];
        let set = gather("r.yaml", &files);
        assert_eq!(refused(&set), [""; 0]);
        let Body::Rest(rest) = assembled(&set, "r.yaml") else {
            panic!("expected a rest-definition");
        };
        let text = |text: &Option<Located<String>>| text.as_ref().map(|text| text.value.clone());
        assert_eq!(text(&rest.version).as_deref(), Some("v1"));
        let client = &rest.clients[0].value;
        assert_eq!(client.name.value, "forge_api");
        assert_eq!(
            text(&client.base_url).as_deref(),
            Some("https://example.com")
        );
        assert_eq!(text(&client.auth_ref).as_deref(), Some("forge_token"));
        assert_eq!(
            text(&client.limits_ref).as_deref(),
            Some("shared"),
            "a profile the fragment lacks is the definition's"
        );
        assert_eq!(rest.auth[0].name.value, "forge_token");
    }

    #[test]
    fn an_expanded_definition_has_one_version_and_one_entry_of_each_name() {
        let url = "args: {url: \"https://example.com\"}";
        let twice = format!("[{{fragment: f.yaml, {url}}}, {{fragment: f.yaml, {url}}}]");
        let once = format!("[{{fragment: f.yaml, {url}}}]");
        let bare = CLIENT.replace("  version: v1\n", "");
        let cases = [
            (
                "a version that differs",
                format!("rest: {{version: v2}}\nexpand: {once}"),
                CLIENT.to_owned(),
                vec!["R-REST-001 r.yaml 4:17 /rest/version"],
            ),
            (
                "a version of its own alone",
                format!("rest: {{version: v1}}\nexpand: {once}"),
                bare.clone(),
                vec![],
            ),
            (
                "no version at all",
                format!("rest: {{}}\nexpand: {once}"),
                bare,
                vec!["R-REST-001 r.yaml 4:7 /rest"],
            ),
            (
                "one fragment twice",
                format!("rest: {{}}\nexpand: {twice}"),
                CLIENT.to_owned(),
                vec![
                    "R-REST-001 f.yaml 7:10 /rest/auth/token",
                    "R-REST-001 f.yaml 9:5 /rest/clients/api",
                ],
            ),
        ];
        for (name, definition, fragment, want) in cases {
            let (definition, fragment) = (rest(&definition), rest(&fragment));
            let files = [
                ("r.yaml", definition.as_str()),
                ("f.yaml", fragment.as_str()),
            ];
            let set = gather("r.yaml", &files);
            assert_eq!(refused(&set), want, "case: {name}");
        }
    }
}
