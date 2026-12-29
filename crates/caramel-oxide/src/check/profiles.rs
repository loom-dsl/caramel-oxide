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

//! The profile rules the model leaves to check, each over the closure a
//! profile loads: an action in one `action_channels` entry (R-PROF-005), a
//! selected name some unit declares (R-PROF-007), library roots declared
//! and read-only (R-PROF-008), and tool names unique with each override
//! replacing an imported tool (R-TOOL-005).
//!
//! The closure is a depth-first walk over the units the profile lists and
//! the units their imports reach, each once, so a cycle of imports ends the
//! walk. No statement refuses such a cycle, so none is refused here.

use std::collections::{BTreeMap, BTreeSet};

use crate::finding::{Finding, Statement};
use crate::model::{Body, Document, DocumentSet, Import, Located, STANDARD_LIBRARY, Tool};

use super::closure::reached_units;
use super::index::Index;

/// R-PROF-005's last rule: an action appears in at most one entry.
pub(super) fn action_channels(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for document in set.documents() {
        let Body::Profile(profile) = &document.body else {
            continue;
        };
        let mut seen = BTreeSet::new();
        for entry in &profile.action_channels {
            let action = &entry.value.action;
            if !seen.insert(action.value.as_str()) {
                let message = format!(
                    "`{}` appears in a second entry; an action moves once",
                    action.value
                );
                findings.push(action.finding(Statement::Prof005, message));
            }
        }
    }
    findings
}

/// R-PROF-007: each name a selection lists is a tool the profile's
/// declaration units declare. A closure that lacks a document is not held to
/// it, since the document may declare the name.
pub(super) fn selections(index: &Index<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for closure in index.closures().iter().filter(|closure| !closure.partial) {
        for selection in &closure.selections {
            let Body::Selection(listed) = &selection.body else {
                continue;
            };
            for name in listed
                .tools
                .iter()
                .filter(|name| !closure.tools.contains_key(name.value.as_str()))
            {
                let message = format!(
                    "`{}` is selected, and no declaration of the closure provides it",
                    name.value
                );
                findings.push(name.finding(Statement::Prof007, message));
            }
        }
    }
    findings
}

/// R-PROF-008: an import under `/opt/<name>/` names a root the profile
/// declares, the standard library's implicit root apart, and a library is
/// read-only to its importers: no tool in a file under a root carries
/// `override: true`, and no relative import there leaves the root.
pub(super) fn libraries(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for closure in index.closures() {
        let Body::Profile(profile) = &closure.profile.body else {
            continue;
        };
        let declared: BTreeSet<&str> = profile
            .libraries
            .iter()
            .map(|library| library.name.value.as_str())
            .chain([STANDARD_LIBRARY])
            .collect();
        let roots = roots(set, &declared);
        for unit in &closure.units {
            let Body::Declarations(declarations) = &unit.body else {
                continue;
            };
            for import in &declarations.imports {
                let under = root_of(&roots, &import.file);
                findings.extend(import_rule(set, import, &declared, under));
            }
            for tool in &declarations.tools {
                if replaces(&tool.value) && root_of(&roots, &tool.file).is_some() {
                    let name = &tool.value.name;
                    let message = format!(
                        "`{}` carries `override: true` in a library, which is read-only",
                        name.value
                    );
                    findings.push(name.finding(Statement::Prof008, message));
                }
            }
        }
    }
    findings
}

/// Refuses an import under a root the profile does not declare, and a
/// relative import that leaves the library root its unit lies under.
fn import_rule(
    set: &DocumentSet,
    import: &Located<Import>,
    declared: &BTreeSet<&str>,
    under: Option<&str>,
) -> Option<Finding> {
    let message = match &import.value {
        Import::Library { root, .. } if !declared.contains(root.as_str()) => {
            format!(
                "the import names the library root `{root}`, which the profile does not declare"
            )
        }
        Import::Relative(path) => {
            let root = under?;
            let target = set.target(import)?;
            if target.file.starts_with(&format!("{root}/")) {
                return None;
            }
            format!("the import `{path}` leaves the library root it lies under")
        }
        Import::Library { .. } | Import::Package { .. } => return None,
    };
    Some(import.finding(Statement::Prof008, message))
}

/// Returns the directories of the named library roots, as the set resolved
/// them.
fn roots<'s>(set: &'s DocumentSet, names: &BTreeSet<&str>) -> Vec<&'s str> {
    let resolved = set.library_roots();
    names
        .iter()
        .filter_map(|name| resolved.get(*name).map(String::as_str))
        .collect()
}

/// Returns the library root a file lies under.
fn root_of<'r>(roots: &[&'r str], file: &str) -> Option<&'r str> {
    roots.iter().copied().find(|root| {
        file.strip_prefix(root)
            .is_some_and(|below| below.starts_with('/'))
    })
}

/// R-TOOL-005's closure rules: a tool name is unique in the closure, except
/// that a tool carrying `override: true` replaces the tool of its name an
/// import brought in; an override with no imported tool of its name is
/// refused.
pub(super) fn tool_names(index: &Index<'_>) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Tool005;
    let set = index.set();
    let mut findings = Vec::new();
    for closure in index.closures() {
        let mut declared: BTreeMap<&str, &str> = BTreeMap::new();
        for unit in &closure.units {
            let Body::Declarations(declarations) = &unit.body else {
                continue;
            };
            let imported = imported_names(set, unit);
            for tool in &declarations.tools {
                let name = &tool.value.name;
                let finding = |message| name.finding(STATEMENT, message);
                if replaces(&tool.value) {
                    if !imported.contains(name.value.as_str()) {
                        findings.push(finding(format!(
                            "`{}` carries `override: true`, and no import brings in a tool of its name",
                            name.value
                        )));
                    }
                    declared.insert(&name.value, &unit.file);
                } else if let Some(first) = declared.insert(&name.value, &unit.file) {
                    findings.push(finding(format!(
                        "a second tool is named `{}` in the closure; the first is in {first}",
                        name.value
                    )));
                }
            }
        }
    }
    findings
}

/// Returns the tool names the units `unit` imports declare, transitively.
fn imported_names<'s>(set: &'s DocumentSet, unit: &'s Document) -> BTreeSet<&'s str> {
    let (reached, _) = reached_units(set, unit);
    reached
        .into_iter()
        .filter(|reached| reached.file != unit.file)
        .filter_map(|reached| match &reached.body {
            Body::Declarations(declarations) => Some(
                declarations
                    .tools
                    .iter()
                    .map(|tool| tool.value.name.value.as_str()),
            ),
            _ => None,
        })
        .flatten()
        .collect()
}

fn replaces(tool: &Tool) -> bool {
    tool.replaces.as_ref().is_some_and(|flag| flag.value)
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    /// A profile declaring the library root `lib` at `lib/`.
    const PROFILE: &str = "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\n\
                           tools: [s.yaml]\ntool_declarations: [u.yaml]\nlibraries: {lib: lib}\n";

    /// A unit whose one tool is `t`, carrying `override` when asked.
    fn unit(name: &str, imports: &str, replaces: bool) -> String {
        let flag = if replaces { ", override: true" } else { "" };
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: {name}\nimports: [{imports}]\ntools:\n  \
             - {{name: t, type: builtin, init: f{flag}, signature: {{input: builtin.Message, emits: []}}}}\n"
        )
    }

    #[test]
    fn a_library_is_read_only_and_a_relative_import_stays_inside_it() {
        let entry = unit("u", "/opt/lib/x.yaml", false)
            .replace("tools:\n  - {name: t", "tools:\n  - {name: own");
        let escaping = unit("x", "../outside.yaml", true);
        let outside = unit("o", "", false);
        let files = [
            ("p.yaml", PROFILE),
            ("u.yaml", entry.as_str()),
            ("lib/x.yaml", escaping.as_str()),
            ("outside.yaml", outside.as_str()),
        ];
        assert_eq!(
            found(Statement::Prof008, "p.yaml", &files),
            [
                "lib/x.yaml 4:11 /imports/0",
                "lib/x.yaml 6:12 /tools/0/name"
            ],
            "the import leaves the root, and the override writes into it"
        );
    }

    #[test]
    fn a_tool_name_is_unique_across_the_closure() {
        let profile = PROFILE.replace(
            "tool_declarations: [u.yaml]",
            "tool_declarations: [u.yaml, v.yaml]",
        );
        let first = unit("u", "", false);
        let second = unit("v", "", false);
        let files = [
            ("p.yaml", profile.as_str()),
            ("u.yaml", first.as_str()),
            ("v.yaml", second.as_str()),
        ];
        assert_eq!(
            found(Statement::Tool005, "p.yaml", &files),
            ["v.yaml 6:12 /tools/0/name"]
        );
    }

    #[test]
    fn the_standard_librarys_root_is_declared_by_no_profile() {
        let cases = [
            ("the standard library", "/opt/agent-core/x.yaml", vec![]),
            (
                "another root",
                "/opt/other/x.yaml",
                vec!["u.yaml 4:11 /imports/0"],
            ),
        ];
        for (name, import, want) in cases {
            let unit = unit("u", import, false);
            let files = [("p.yaml", PROFILE), ("u.yaml", unit.as_str())];
            assert_eq!(
                found(Statement::Prof008, "p.yaml", &files),
                want,
                "case: {name}"
            );
        }
    }
}
