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

//! `${}` expansion, as air-apparent v0.20261203.0 runs it (srd023-the-run
//! R11, a proposal to loom-specification).
//!
//! The core reads no environment (docs/ARCHITECTURE.md decision 1): the
//! program that drives the loading hands it the variables as data, and a
//! build with no environment hands it none (R11.7). Only `${NAME}` and
//! `${NAME:-default}` are replaced, and everything else stays as it is
//! written (R11.2, R11.3). The text of a tool declaration and of a REST
//! definition is expanded before it is parsed, and that of no other kind
//! (R11.4, R11.5); a compose entry's `template` and an `expand` entry's
//! `fragment` path take `${NAME:-default}` alone (R11.6).

use std::collections::BTreeMap;

use crate::syntax::Replaced;

/// The variables the program hands the core, by name (R11.7).
pub type Variables = BTreeMap<String, String>;

/// The kinds whose text is expanded (R11.5).
const EXPANDED_KINDS: [&str; 2] = ["tool-declaration", "rest-definition"];

/// A text with its references replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Expanded {
    /// The text the parser reads.
    pub(crate) text: String,
    /// Each reference, where it stands in both texts, in order.
    pub(crate) replaced: Vec<Replaced>,
    /// The value of each set variable that went in, if not empty, with the
    /// reference as it is written, so that a finding can quote the one in
    /// place of the other (R11.4).
    pub(crate) values: Vec<(String, String)>,
}

/// One reference at the start of a text.
struct Reference<'t> {
    /// Its length in bytes, `${` to `}`.
    len: usize,
    name: &'t str,
    default: Option<&'t str>,
}

/// Reports whether `text` declares, on its top-level `kind:` line, a kind
/// whose text is expanded (R11.5).
#[must_use]
pub(crate) fn expands(text: &str) -> bool {
    let kind = text.lines().find_map(|line| line.strip_prefix("kind:"));
    kind.is_some_and(|kind| {
        let kind = kind.split(" #").next().unwrap_or_default().trim();
        let kind = kind.trim_matches(|c| c == '"' || c == '\'');
        EXPANDED_KINDS.contains(&kind)
    })
}

/// Replaces each reference of `text` with its value in `variables`, once,
/// from the start, or returns `None` when the text holds none (R11.2, R11.3).
#[must_use]
pub(crate) fn expand(text: &str, variables: &Variables) -> Option<Expanded> {
    let mut expanded = Expanded {
        text: String::with_capacity(text.len()),
        replaced: Vec::new(),
        values: Vec::new(),
    };
    let (mut written, mut parsed) = (0, 0);
    let mut rest = text;
    while let Some(at) = rest.find("${") {
        let (before, from) = rest.split_at(at);
        expanded.text.push_str(before);
        let count = before.chars().count();
        written += count;
        parsed += count;
        let Some(reference) = reference(from) else {
            expanded.text.push('$');
            written += 1;
            parsed += 1;
            rest = &from[1..];
            continue;
        };
        let as_written = &from[..reference.len];
        let value = match (variables.get(reference.name), reference.default) {
            (Some(value), _) => {
                if !value.is_empty() {
                    expanded.values.push((value.clone(), as_written.to_owned()));
                }
                value.as_str()
            }
            (None, Some(default)) => default,
            (None, None) => "",
        };
        expanded.text.push_str(value);
        let (w, p) = (as_written.chars().count(), value.chars().count());
        expanded.replaced.push(Replaced {
            parsed_start: parsed,
            parsed_end: parsed + p,
            written_start: written,
            written_end: written + w,
        });
        written += w;
        parsed += p;
        rest = &from[reference.len..];
    }
    expanded.text.push_str(rest);
    (!expanded.replaced.is_empty()).then_some(expanded)
}

/// Reads the reference that `text`, which begins with `${`, begins with: a
/// name of `[A-Za-z_][A-Za-z0-9_]*`, then `}`, or `:-`, a default up to the
/// first `}`, and that `}`.
fn reference(text: &str) -> Option<Reference<'_>> {
    let body = text.get(2..)?;
    let end = body
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(body.len());
    let name = &body[..end];
    if !name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return None;
    }
    let after = &body[end..];
    if after.starts_with('}') {
        return Some(Reference {
            len: 2 + end + 1,
            name,
            default: None,
        });
    }
    let default = after.strip_prefix(":-")?;
    let close = default.find('}')?;
    Some(Reference {
        len: 2 + end + 2 + close + 1,
        name,
        default: Some(&default[..close]),
    })
}

/// A template's or a fragment's path with references in it (R11.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Variant {
    /// The path the variables choose.
    pub(crate) chosen: String,
    /// The path the defaults choose, which has to exist.
    pub(crate) default: String,
}

/// Reads a template's or a fragment's `path`: `Ok(None)` when it holds no
/// `${`, the variant the variables choose, or the refusal of a reference
/// that is not `${NAME:-default}` (R11.6).
pub(crate) fn variant(path: &str, variables: &Variables) -> Result<Option<Variant>, String> {
    if !path.contains("${") {
        return Ok(None);
    }
    let mut chosen = String::new();
    let mut default = String::new();
    let mut rest = path;
    while let Some(at) = rest.find("${") {
        let (before, from) = rest.split_at(at);
        chosen.push_str(before);
        default.push_str(before);
        let Some(reference) = reference(from) else {
            return Err(format!("`{path}` is not ${{NAME:-default}}"));
        };
        let Some(fallback) = reference.default else {
            let written = &from[..reference.len];
            return Err(format!(
                "reference {written} needs the form ${{NAME:-default}}"
            ));
        };
        chosen.push_str(
            variables
                .get(reference.name)
                .map_or(fallback, String::as_str),
        );
        default.push_str(fallback);
        rest = &from[reference.len..];
    }
    chosen.push_str(rest);
    default.push_str(rest);
    Ok(Some(Variant { chosen, default }))
}

/// A value this long is put back wherever it stands in a quote, and a shorter
/// one only where it stands as a word, so that `a` in `example` stays.
const LONG_VALUE: usize = 8;

/// Returns `message` with each value of `values` between backticks put back
/// as the reference it came from, longest first, so that no variable's value
/// is quoted in a finding (R11.4).
#[must_use]
pub(crate) fn quoted_as_written(message: &str, values: &[(String, String)]) -> String {
    if values.is_empty() || !message.contains('`') {
        return message.to_owned();
    }
    let mut values: Vec<&(String, String)> = values.iter().collect();
    values.sort_by_key(|(value, _)| std::cmp::Reverse(value.len()));
    let mut out = String::with_capacity(message.len());
    for (index, part) in message.split('`').enumerate() {
        if index > 0 {
            out.push('`');
        }
        if index % 2 == 0 {
            out.push_str(part);
            continue;
        }
        let mut quoted = part.to_owned();
        for (value, written) in &values {
            quoted = put_back(&quoted, value, written);
        }
        out.push_str(&quoted);
    }
    out
}

/// Replaces each occurrence of `value` in `text` with `written`: any one
/// for a long value, and for a short one each that no letter or digit
/// touches.
fn put_back(text: &str, value: &str, written: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(value) {
        let before = rest[..at].chars().last().or_else(|| out.chars().last());
        let after = rest[at + value.len()..].chars().next();
        let joined =
            word(before) && word(value.chars().next()) || word(after) && word(value.chars().last());
        out.push_str(&rest[..at]);
        if value.chars().count() >= LONG_VALUE || !joined {
            out.push_str(written);
        } else {
            out.push_str(value);
        }
        rest = &rest[at + value.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::Finding;
    use crate::model::{Body, DocumentSet, Listed, Loading, Need, ToolKind};

    /// A tool declaration with one exec tool, whose arguments and
    /// `visibility` are given.
    fn unit(args: &str, visibility: &str) -> String {
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: u\ntools:\n  - name: show\n    \
             type: exec\n    binary: printf\n    args: {args}\n    description: Prints.\n    \
             category: boundary\n    visibility: {visibility}\n    signature:\n      \
             input: builtin.Message\n      emits:\n        \
             - {{signal: Ran, message: builtin.Message<builtin.Text>}}\n    \
             outcomes: [{{exit: 0, signal: Ran}}, {{default: Ran}}]\n    \
             side_effects: [{{kind: subprocess, target: printf, description: Prints.}}]\n    \
             reversibility: {{classification: irreversible, requires_confirmation: false}}\n    \
             undo: {{strategy: noop, description: None.}}\n"
        )
    }

    /// Loads the set `files[0]` reaches in `files`, with `variables` handed in.
    fn load(files: &[(&str, &str)], variables: &[(&str, &str)]) -> DocumentSet {
        let mut loading = Loading::new();
        let variables = variables
            .iter()
            .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()));
        loading.environment(variables.collect());
        loading.name_file(files[0].0);
        while let Some(need) = loading.next_need() {
            match need {
                Need::Read(path) => {
                    let text = files.iter().find(|(file, _)| *file == path).map(|f| f.1);
                    loading.read(&path, text);
                }
                Need::List(directory) => {
                    let names = files
                        .iter()
                        .filter_map(|(file, _)| match directory.as_str() {
                            "" => Some(*file),
                            _ => file.strip_prefix(&format!("{directory}/")),
                        });
                    let entries: Vec<Listed> = names
                        .filter(|name| !name.contains('/'))
                        .map(|name| Listed {
                            name: name.to_owned(),
                            directory: false,
                        })
                        .collect();
                    loading.list(&directory, Some(&entries));
                }
            }
        }
        loading.finish()
    }

    /// Returns the findings of a set, each as `statement line:column message`.
    fn found(set: &DocumentSet) -> Vec<String> {
        crate::check::findings(set).iter().map(described).collect()
    }

    fn described(finding: &Finding) -> String {
        let start = finding.span().start();
        let at = format!("{}:{}", start.line(), start.column());
        format!("{} {at} {}", finding.statement(), finding.message())
    }

    /// Returns the arguments of the unit's one exec tool.
    fn args(set: &DocumentSet) -> Vec<String> {
        let Some(Body::Declarations(unit)) = set.document("u.yaml").map(|d| &d.body) else {
            panic!("the unit is mapped");
        };
        let Some(ToolKind::Exec(exec)) = &unit.tools[0].value.kind else {
            panic!("the tool is an exec tool");
        };
        exec.args.iter().map(|arg| arg.value.clone()).collect()
    }

    #[test]
    fn expansion_spans() {
        // A value that changes the file's structure (srd023-the-run R11.4).
        let text = unit("[x, ${L}]", "internal");
        let set = load(&[("u.yaml", &text)], &[("L", "b, c")]);
        assert_eq!(args(&set), ["x", "b", "c"]);
        // One that makes it no YAML is refused as any such file is, where
        // the reference stands in the written text.
        let set = load(&[("u.yaml", &text)], &[("L", "b, [c")]);
        let refused = found(&set);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(refused[0].starts_with("R-INTRO-001 "), "{refused:?}");
        // A finding after a reference points into the written text, and one
        // within it has the reference's span and quotes it as written.
        let text = unit("[\"${LONG_ONE}\", y]", "${VIS}");
        let variables = [("LONG_ONE", "a much longer value"), ("VIS", "s3cr3t-value")];
        let set = load(&[("u.yaml", &text)], &variables);
        let findings = crate::check::findings(&set);
        let finding = findings
            .iter()
            .find(|f| f.message().contains("visibility"))
            .unwrap_or_else(|| panic!("the visibility is refused: {:?}", found(&set)));
        assert!(
            finding
                .message()
                .starts_with("`visibility` is `${VIS}`, not one of"),
            "{}",
            finding.message()
        );
        let span = finding.span();
        let line = text
            .lines()
            .nth(span.start().line() - 1)
            .unwrap_or_default();
        let at = span.start().column() - 1;
        assert_eq!(&line[at..at + 6], "${VIS}", "the span is the reference's");
        assert_eq!(span.end().column() - span.start().column(), 6);
    }

    #[test]
    fn expansion_kinds() {
        // A machine, a profile, a selection, and a template's own text are
        // read as written (srd023-the-run R11.5).
        let machine = "kind: machine\nschema_version: 1\nname: \"${PA:-m}\"\ninitial_state: A\n\
                       terminal_states: [B]\nstates: [A, {name: B, run_status: succeeded}]\n\
                       signals: [S]\ntransitions: [{state: A, signal: S, next: B, action: show}]\n";
        let set = load(&[("m.yaml", machine)], &[("PA", "val")]);
        let Some(Body::Machine(read)) = set.document("m.yaml").map(|d| &d.body) else {
            panic!("the machine is mapped");
        };
        assert_eq!(
            read.name.as_ref().map(|n| n.value.as_str()),
            Some("${PA:-m}")
        );
        // A template's path takes `${NAME:-default}` alone (R11.6).
        let host = |path: &str| {
            format!(
                "kind: machine\nschema_version: 1\nname: h\ninitial_state: A\nterminal_states: [B]\n\
                 states: [A, {{name: B, run_status: succeeded}}]\nsignals: [S, T]\ntransitions: []\n\
                 compose: [{{template: \"{path}\", enter: {{from: A, on: S, action: go}}, exit: {{Done: B}}}}]\n"
            )
        };
        let template = |name: &str| {
            format!(
                "kind: machine\nschema_version: 1\nname: {name}\ninitial_state: W\nterminal_states: [Done]\n\
                 states: [W, {{name: Done, run_status: succeeded}}]\nsignals: [T]\n\
                 transitions: [{{state: W, signal: T, next: Done}}]\n"
            )
        };
        let (a, b) = (template("a"), template("b"));
        let chosen = |path: &str, variables: &[(&str, &str)]| {
            let host = host(path);
            let files = [
                ("h.yaml", host.as_str()),
                ("tmpl-a.yaml", a.as_str()),
                ("tmpl-b.yaml", b.as_str()),
            ];
            let set = load(&files, variables);
            let reached: Vec<String> = set.documents().map(|d| d.file.clone()).collect();
            (reached, found(&set))
        };
        let (reached, refused) = chosen("tmpl-${PV:-a}.yaml", &[]);
        assert_eq!(reached, ["h.yaml", "tmpl-a.yaml"]);
        assert_eq!(refused, [""; 0]);
        let (reached, _) = chosen("tmpl-${PV:-a}.yaml", &[("PV", "b")]);
        assert_eq!(reached, ["h.yaml", "tmpl-b.yaml"]);
        let (_, refused) = chosen("tmpl-${PV}.yaml", &[("PV", "b")]);
        assert_eq!(
            refused,
            ["R-MODEL-005 9:22 reference ${PV} needs the form ${NAME:-default}"]
        );
        let (_, refused) = chosen("tmpl-${PV-a}.yaml", &[]);
        assert_eq!(
            refused,
            ["R-MODEL-005 9:22 `tmpl-${PV-a}.yaml` is not ${NAME:-default}"]
        );
        let (reached, refused) = chosen("tmpl-${PV:-c}.yaml", &[("PV", "b")]);
        assert_eq!(reached, ["h.yaml", "tmpl-b.yaml"]);
        assert_eq!(
            refused,
            ["R-MODEL-005 9:22 `tmpl-${PV:-c}.yaml`: default variant tmpl-c.yaml is missing"]
        );
    }

    fn variables() -> Variables {
        [("PA", "val"), ("PE", ""), ("PREC", "${PA}"), ("_u9", "u")]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }

    fn expanded(text: &str) -> String {
        expand(text, &variables()).map_or_else(|| text.to_owned(), |expanded| expanded.text)
    }

    #[test]
    fn expansion_forms() {
        // Each form as air-apparent v0.20261203.0 gave it, with `PA` set,
        // `PE` set to the empty text, and `U` unset (srd023-the-run R11.2,
        // R11.3).
        let cases = [
            ("${PA}", "val"),
            ("${U}", ""),
            ("${U:-dflt}", "dflt"),
            ("${PE:-dflt}", ""),
            ("${PA:-dflt}", "val"),
            ("${1:-x}", "${1:-x}"),
            ("${x#y}", "${x#y}"),
            ("$PA", "$PA"),
            ("${U-dash}", "${U-dash}"),
            ("${U:=assign}", "${U:=assign}"),
            ("${U:?err}", "${U:?err}"),
            ("${PA:+alt}", "${PA:+alt}"),
            ("${ PA }", "${ PA }"),
            ("${U:-}", ""),
            ("${U:-${PA}}", "${PA}"),
            ("$${PA}", "$val"),
            ("${PREC}", "${PA}"),
            ("${U:-a b:c}", "a b:c"),
            ("${_u9}", "u"),
            ("${9a}", "${9a}"),
            ("${PA", "${PA"),
            ("${}", "${}"),
            ("${PA}${PA}", "valval"),
            ("\\${PA}", "\\val"),
            ("${U:-x}y}", "xy}"),
            ("${PA:-}", "val"),
            ("${PE}", ""),
        ];
        for (written, want) in cases {
            assert_eq!(expanded(written), want, "case: {written}");
        }
    }

    #[test]
    fn only_tool_declarations_and_rest_definitions_are_expanded() {
        assert!(expands("# c\nkind: tool-declaration\n"));
        assert!(expands("kind: \"rest-definition\" # a comment\n"));
        for kind in [
            "machine",
            "agent-profile",
            "tool-selection",
            "llm-configuration",
        ] {
            assert!(!expands(&format!("kind: {kind}\n")), "kind: {kind}");
        }
    }

    #[test]
    fn a_path_takes_name_and_default_alone() {
        let chosen = |path: &str| variant(path, &variables());
        let variant_of = |chosen: &str, default: &str| {
            Ok(Some(Variant {
                chosen: chosen.to_owned(),
                default: default.to_owned(),
            }))
        };
        assert_eq!(chosen("t.yaml"), Ok(None));
        assert_eq!(chosen("t-${V:-a}.yaml"), variant_of("t-a.yaml", "t-a.yaml"));
        assert_eq!(
            chosen("t-${PA:-a}.yaml"),
            variant_of("t-val.yaml", "t-a.yaml")
        );
        assert_eq!(chosen("t-${PE:-a}.yaml"), variant_of("t-.yaml", "t-a.yaml"));
        assert_eq!(chosen("t-${V:-}.yaml"), variant_of("t-.yaml", "t-.yaml"));
        assert_eq!(chosen("$PA/t.yaml"), Ok(None));
        assert_eq!(
            chosen("t-${PA}.yaml"),
            Err("reference ${PA} needs the form ${NAME:-default}".to_owned())
        );
        assert_eq!(
            chosen("t-${PA-a}.yaml"),
            Err("`t-${PA-a}.yaml` is not ${NAME:-default}".to_owned())
        );
    }

    #[test]
    fn a_quoted_value_is_put_back_as_written() {
        let values = [
            ("secret".to_owned(), "${TOKEN}".to_owned()),
            ("a".to_owned(), "${A}".to_owned()),
            ("s3cr3t-and-long".to_owned(), "${KEY}".to_owned()),
        ];
        assert_eq!(
            quoted_as_written("`https://secret.example` lacks a value", &values),
            "`https://${TOKEN}.example` lacks a value"
        );
        assert_eq!(
            quoted_as_written("`Bearer xs3cr3t-and-longx` is refused", &values),
            "`Bearer x${KEY}x` is refused",
            "a long value is put back wherever it stands"
        );
        assert_eq!(
            quoted_as_written("a `b` and a `a`", &values),
            "a `b` and a `${A}`"
        );
    }
}
