// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! R-MODEL-005: what a compose entry binds, and how deep inclusion goes.
//!
//! Checked here: a template's parameter is bound only by the entry's `args`,
//! a value or a `$param` of the including document's own parameter, or by
//! the parameter's default, so a parameter nothing binds leaves the result
//! open; an argument naming no parameter of the template is refused; and an
//! inclusion chain is at most four deep. The rest of the statement needs the
//! composed result, whose state names a template's `as` prefix forms, and
//! the statement does not say how a prefix joins a name: an `exit` or
//! `enter.from` naming a state the result lacks, and a state name two sources
//! declare, wait for that.

use std::collections::BTreeMap;

use crate::finding::{Finding, Statement};
use crate::model::{Body, Compose, Document, DocumentSet, Located, Machine};

/// The deepest an inclusion chain may go.
const MAX_DEPTH: usize = 4;

/// Checks every compose entry of every machine in the set.
pub(super) fn binding(set: &DocumentSet) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut depths = BTreeMap::new();
    for document in set.documents() {
        let Body::Machine(machine) = &document.body else {
            continue;
        };
        for entry in &machine.compose {
            let Some(template) = template(set, document, entry) else {
                continue;
            };
            findings.extend(entry_binding(document, entry, template));
            let below = depth(set, template, &mut depths, &mut Vec::new());
            if below.is_none_or(|below| below + 1 > MAX_DEPTH) {
                findings.push(too_deep(document, entry));
            }
        }
    }
    findings
}

/// Returns the machine document a compose entry includes, when the set
/// holds it.
fn template<'s>(
    set: &'s DocumentSet,
    document: &Document,
    entry: &Located<Compose>,
) -> Option<&'s Document> {
    let template = set.target(&document.file, &entry.value.template.node)?;
    matches!(template.body, Body::Machine(_)).then_some(template)
}

/// Refuses each argument naming no parameter of the template, and each
/// parameter of the template the entry leaves unbound.
fn entry_binding(
    document: &Document,
    entry: &Located<Compose>,
    template: &Document,
) -> Vec<Finding> {
    let Body::Machine(included) = &template.body else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    for argument in &entry.value.args {
        let name = &argument.name;
        if !included
            .params
            .iter()
            .any(|param| param.value.name.value == name.value)
        {
            let message = format!(
                "`{}` names no parameter of the template {}",
                name.value, template.file
            );
            findings.push(finding(document, name.span, &name.node, message));
        }
    }
    for param in &included.params {
        let name = &param.value.name.value;
        let bound = entry
            .value
            .args
            .iter()
            .any(|argument| argument.name.value == *name);
        if !bound && param.value.default.is_none() {
            let message = format!(
                "the template {} leaves its parameter `{name}` open: this entry binds it under no \
                 `args`, it has no default, and a value bound higher up never reaches it by name",
                template.file
            );
            findings.push(finding(document, entry.span, &entry.node, message));
        }
    }
    findings
}

/// Returns how many inclusion levels lie below `document`, or `None` when
/// its chain is deeper than the bound or cycles back on itself.
fn depth<'s>(
    set: &'s DocumentSet,
    document: &'s Document,
    known: &mut BTreeMap<&'s str, Option<usize>>,
    path: &mut Vec<&'s str>,
) -> Option<usize> {
    if let Some(known) = known.get(document.file.as_str()) {
        return *known;
    }
    // A document already on the path closes a cycle, which no bound holds.
    if path.contains(&document.file.as_str()) {
        return None;
    }
    path.push(&document.file);
    let mut deepest = Some(0);
    if let Body::Machine(machine) = &document.body {
        deepest = levels(set, document, machine, known, path);
    }
    path.pop();
    known.insert(&document.file, deepest);
    deepest
}

fn levels<'s>(
    set: &'s DocumentSet,
    document: &'s Document,
    machine: &'s Machine,
    known: &mut BTreeMap<&'s str, Option<usize>>,
    path: &mut Vec<&'s str>,
) -> Option<usize> {
    let mut deepest = 0;
    for entry in &machine.compose {
        if let Some(template) = template(set, document, entry) {
            let below = depth(set, template, known, path)?;
            deepest = deepest.max(below + 1);
        }
    }
    (deepest <= MAX_DEPTH).then_some(deepest)
}

fn too_deep(document: &Document, entry: &Located<Compose>) -> Finding {
    let message = format!(
        "the inclusion chain from this entry is deeper than {MAX_DEPTH}, or cycles back through it"
    );
    finding(document, entry.span, &entry.node, message)
}

fn finding(
    document: &Document,
    span: crate::syntax::Span,
    node: &crate::finding::NodePath,
    message: String,
) -> Finding {
    Finding::new(
        Statement::Model005,
        &document.file,
        span,
        node.clone(),
        message,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::gather;

    /// A template with one parameter `p` that nothing defaults and one `q`
    /// that defaults; a case may append its own `compose`.
    const TEMPLATE: &str = "kind: machine\nschema_version: 1\nname: t\nparams:\n  \
                            - {name: p, type: string}\n  - {name: q, type: string, default: x}\n";

    /// A host machine whose one compose entry, on line 5, is `entry`.
    fn host(entry: &str) -> String {
        format!("kind: machine\nschema_version: 1\nname: h\ncompose:\n  - {entry}\n")
    }

    fn written(set: &DocumentSet) -> Vec<String> {
        let mut findings = binding(set);
        findings.sort();
        findings
            .iter()
            .map(|finding| {
                let (start, end) = (finding.span().start(), finding.span().end());
                format!(
                    "{} {} {}:{}-{}:{} {}",
                    finding.statement(),
                    finding.file(),
                    start.line(),
                    start.column(),
                    end.line(),
                    end.column(),
                    finding.node()
                )
            })
            .collect()
    }

    #[test]
    fn a_parameter_is_bound_by_an_argument_a_passed_parameter_or_its_default() {
        let passing =
            "kind: machine\nschema_version: 1\nname: h\nparams: [{name: p}]\ncompose:\n  \
                       - {template: t.yaml, args: {p: $param(p)}}\n"
                .to_owned();
        let cases: [(&str, String, &[&str]); 4] = [
            (
                "an argument binds it",
                host("{template: t.yaml, args: {p: v}}"),
                &[],
            ),
            ("a passed parameter binds it", passing, &[]),
            (
                "nothing binds it",
                host("{template: t.yaml}"),
                &["R-MODEL-005 h.yaml 5:5-5:23 /compose/0"],
            ),
            (
                "an argument names no parameter",
                host("{template: t.yaml, args: {p: v, z: w}}"),
                &["R-MODEL-005 h.yaml 5:37-5:38 /compose/0/args/z"],
            ),
        ];
        for (name, text, want) in cases {
            let set = gather("h.yaml", &[("h.yaml", &text), ("t.yaml", TEMPLATE)]);
            assert_eq!(written(&set), want, "case: {name}");
        }
    }

    #[test]
    fn an_inclusion_chain_is_at_most_four_deep() {
        let link = |name: &str, next: &str| {
            format!(
                "kind: machine\nschema_version: 1\nname: {name}\ncompose:\n  - {{template: {next}.yaml}}\n"
            )
        };
        let leaf = "kind: machine\nschema_version: 1\nname: f\n".to_owned();
        let chain = [
            ("a.yaml", link("a", "b")),
            ("b.yaml", link("b", "c")),
            ("c.yaml", link("c", "d")),
            ("d.yaml", link("d", "e")),
            ("e.yaml", link("e", "f")),
            ("f.yaml", leaf),
        ];
        let files: Vec<(&str, &str)> = chain
            .iter()
            .map(|(path, text)| (*path, text.as_str()))
            .collect();
        let set = gather("a.yaml", &files);
        assert_eq!(
            written(&set),
            ["R-MODEL-005 a.yaml 5:5-5:23 /compose/0"],
            "five inclusions from a; four from b"
        );

        let cycle = link("a", "a");
        let set = gather("a.yaml", &[("a.yaml", &cycle)]);
        assert_eq!(
            written(&set),
            ["R-MODEL-005 a.yaml 5:5-5:23 /compose/0"],
            "a cycle"
        );
    }
}
