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

//! The tool rules the model leaves to check: named types against the units a
//! unit reaches (R-TOOL-001, R-TOOL-002), an undo that consumes its receipt
//! (R-TOOL-008), an outcome table against its tool (R-TOOL-009), and an
//! approval's handoff (R-TOOL-011).
//!
//! A unit is judged expanded, and reaches the types of the units its imports
//! reach, its own among them; what a fragment brings to it reaches what the
//! fragment imports too. A fragment on its own is not held to the types it
//! reaches alone, since the unit that expands it may reach the rest. A
//! `builtin.<Name>` type stands as written: no statement lists the builtin
//! types (gap-builtin-vocabulary), so only `builtin.Message` and
//! `builtin.Approved`, whose arity the statements fix, are held, and the model
//! holds them.

use std::collections::{BTreeMap, BTreeSet};

use crate::finding::{Finding, Statement};
use crate::model::{
    Body, Classification, Document, DocumentSet, Exec, Located, Schema, Shape, Tool, ToolKind,
    TypeDecl, TypeRef, Union, is_open,
};

use super::closure::{Types, body, message, reached_units, scalars};
use super::index::Index;

/// The namespace of the engine's own types.
const BUILTIN: &str = "builtin.";

/// The one message type.
const MESSAGE: &str = "builtin.Message";

/// The generic an approval's message binds (R-TOOL-011).
const APPROVED: &str = "builtin.Approved";

/// The type of the text a command prints.
const TEXT: &str = "builtin.Text";

/// The signal a failed precondition answers with (R-TOOL-009).
const TOOL_FAILED: &str = "ToolFailed";

/// The effect kind the sweep reads as mutating state (gap-check-tool_contract).
const MUTATION: &str = "filesystem_write";

/// The undo strategy that consumes no receipt (gap-check-tool_contract).
const NO_RECEIPT: &str = "noop";

/// R-TOOL-001's naming and arity: every type a signature or a schema names
/// is declared by a unit the naming unit reaches, with as many arguments as
/// it has parameters. R-TOOL-002's relational rules ride the same walk: a
/// type references only parameters it declares, and a union's variants,
/// written as references, are object types tagged by distinct values.
pub(super) fn named_types(index: &Index<'_>) -> Vec<Finding> {
    citing(types(index.set()), Statement::Tool001)
}

/// R-TOOL-002's relational rules, from the same walk as [`named_types`].
pub(super) fn schema_relations(index: &Index<'_>) -> Vec<Finding> {
    citing(types(index.set()), Statement::Tool002)
}

fn citing(findings: Vec<Finding>, statement: Statement) -> Vec<Finding> {
    findings
        .into_iter()
        .filter(|finding| finding.statement() == statement)
        .collect()
}

fn types(set: &DocumentSet) -> Vec<Finding> {
    let mut findings = Vec::new();
    for document in set.documents() {
        let Body::Declarations(unit) = &set.assembled(document).body else {
            continue;
        };
        let (reached, whole) = reached_units(set, document);
        let arity = arities(&reached);
        let resolved = Types::of(&reached);
        let walk = Walk {
            whole: whole && unit.params.is_empty(),
            arity: &arity,
            types: &resolved,
        };
        for tool in &unit.tools {
            let signature = tool
                .value
                .signature
                .iter()
                .map(|signature| &signature.value);
            for signature in signature {
                let messages = signature.input.iter().chain(
                    signature
                        .emits
                        .iter()
                        .filter_map(|emit| emit.value.message.as_ref()),
                );
                for message in messages {
                    walk.named(&message.value, message, None, &mut findings);
                }
            }
        }
        for declared in &unit.types {
            if let Some(schema) = &declared.value.schema {
                walk.schema(schema, &declared.value, &mut findings);
            }
        }
    }
    findings
}

/// A unit's walk over the types it names.
struct Walk<'w> {
    /// Whether the types below are all the unit reaches, so that any other
    /// name is none it may use.
    whole: bool,
    arity: &'w BTreeMap<String, usize>,
    types: &'w Types<'w>,
}

impl Walk<'_> {
    /// Refuses an undeclared name, a wrong arity, or, inside a type, a
    /// parameter it does not declare; `within` is that type.
    fn named<T>(
        &self,
        reference: &TypeRef,
        at: &Located<T>,
        within: Option<&TypeDecl>,
        findings: &mut Vec<Finding>,
    ) {
        match reference {
            TypeRef::Parameter(name) => {
                let declared = within
                    .is_none_or(|type_| type_.params.iter().any(|param| param.value == *name));
                if !declared {
                    let type_ = within.map_or("", |type_| type_.name.value.as_str());
                    let message = format!(
                        "`{type_}` references the parameter `${name}`, which it does not declare"
                    );
                    findings.push(at.finding(Statement::Tool002, message));
                }
            }
            TypeRef::Named { name, args } => {
                if !name.starts_with(BUILTIN) {
                    match self.arity.get(name) {
                        None if !self.whole => {}
                        None => findings.push(at.finding(
                            Statement::Tool001,
                            format!("`{name}` is a type no unit this one reaches declares"),
                        )),
                        Some(&params) if params != args.len() => findings.push(at.finding(
                            Statement::Tool001,
                            format!(
                                "`{name}` takes {params} type arguments and is given {}",
                                args.len()
                            ),
                        )),
                        Some(_) => {}
                    }
                }
                for arg in args {
                    self.named(arg, at, within, findings);
                }
            }
        }
    }

    /// Walks a declared type's schema for references and unions.
    fn schema(&self, schema: &Located<Schema>, within: &TypeDecl, findings: &mut Vec<Finding>) {
        match &schema.value {
            Schema::Reference(reference) => {
                self.named(reference, schema, Some(within), findings);
            }
            Schema::Union(union) => {
                findings.extend(self.variants(union));
                for variant in &union.variants {
                    self.schema(variant, within, findings);
                }
            }
            Schema::Shape(shape) => {
                for property in &shape.properties {
                    self.schema(&property.schema, within, findings);
                }
                if let Some(items) = &shape.items {
                    self.schema(items, within, findings);
                }
            }
        }
    }

    /// Refuses a variant written as a reference that is not an object type
    /// tagged by its discriminator, and a discriminator value two variants
    /// share.
    fn variants(&self, union: &Union) -> Vec<Finding> {
        const STATEMENT: Statement = Statement::Tool002;
        let Some(discriminator) = &union.discriminator else {
            return Vec::new();
        };
        let mut findings = Vec::new();
        let mut seen = BTreeSet::new();
        for variant in &union.variants {
            let Some(shape) = self.types.shape(&variant.value) else {
                continue;
            };
            let Some(tag) = tag(self.types, shape, &discriminator.value) else {
                if matches!(variant.value, Schema::Reference(_)) {
                    let message = format!(
                        "the variant is not an object type that requires `{}` as a string with exactly one `enum` value",
                        discriminator.value
                    );
                    findings.push(variant.finding(STATEMENT, message));
                }
                continue;
            };
            if !seen.insert(tag) {
                let message = format!("a second variant takes the discriminator value `{tag}`");
                findings.push(variant.finding(STATEMENT, message));
            }
        }
        findings
    }
}

/// Returns the one value a variant's discriminator takes, when the variant
/// is an object type that requires it as a string of one `enum` value.
fn tag<'s>(types: &Types<'s>, shape: &'s Shape, discriminator: &str) -> Option<&'s str> {
    let object = shape
        .json_type
        .as_ref()
        .is_some_and(|t| t.value == crate::model::JsonType::Object);
    let required = shape
        .required
        .iter()
        .any(|name| name.value == discriminator);
    let property = types.shape(&shape.property(discriminator)?.value)?;
    let string = property
        .json_type
        .as_ref()
        .is_some_and(|t| t.value == crate::model::JsonType::String);
    let values = scalars(&property.values);
    match values.as_slice() {
        [value] if object && required && string => Some(value),
        _ => None,
    }
}

/// Returns how many parameters each type the units declare takes.
fn arities(units: &[&Document]) -> BTreeMap<String, usize> {
    let mut arity = BTreeMap::new();
    for document in units {
        let Body::Declarations(unit) = &document.body else {
            continue;
        };
        let Some(name) = &unit.unit else { continue };
        for declared in &unit.types {
            arity.insert(
                format!("{}.{}", name.value, declared.value.name.value),
                declared.value.params.len(),
            );
        }
    }
    arity
}

/// R-TOOL-008's first clause, read as the sweep reads loom-specification#44:
/// a reversible tool with a `filesystem_write` effect declares an undo, and
/// `noop` consumes no receipt.
pub(super) fn receipts(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for tool in tools(set) {
        let reversible = tool
            .value
            .reversibility
            .as_ref()
            .is_some_and(|class| class.value == Classification::Reversible);
        let mutates = tool.value.side_effects.iter().any(|effect| {
            effect
                .value
                .kind
                .as_ref()
                .is_some_and(|kind| kind.value == MUTATION)
        });
        if !reversible || !mutates {
            continue;
        }
        let strategy = tool
            .value
            .undo
            .as_ref()
            .and_then(|undo| undo.value.strategy.as_ref());
        let at = match (&tool.value.undo, strategy) {
            (_, Some(strategy)) if strategy.value != NO_RECEIPT => continue,
            (_, Some(strategy)) => strategy.with(()),
            (Some(undo), None) => undo.with(()),
            (None, None) => tool.with(()),
        };
        let message = format!(
            "`{}` is reversible and writes the file system, and its undo consumes no receipt",
            tool.value.name.value
        );
        findings.push(at.finding(Statement::Tool008, message));
    }
    findings
}

/// R-TOOL-009's relational refusals: a row signal the signature does not
/// emit, an exit code two rows name, a row whose signal's message the output
/// cannot meet, and a `precondition` on a tool that does not emit
/// `ToolFailed`. Text meets a message whose body is `builtin.Text`, and a
/// bare `builtin.Message`, which carries nothing, takes any output.
pub(super) fn outcomes(index: &Index<'_>) -> Vec<Finding> {
    let set = index.set();
    let mut findings = Vec::new();
    for tool in tools(set) {
        let Some(ToolKind::Exec(exec)) = &tool.value.kind else {
            continue;
        };
        findings.extend(exec_rules(&tool.value, exec));
    }
    findings
}

fn exec_rules(tool: &Tool, exec: &Exec) -> Vec<Finding> {
    const STATEMENT: Statement = Statement::Tool009;
    let mut findings = Vec::new();
    let emitted = super::closure::emits(tool);
    // A signal a parameter names may be any.
    let may_emit = |signal: &str| {
        emitted.contains(&signal) || is_open(signal) || emitted.iter().copied().any(is_open)
    };
    if let Some(precondition) = exec
        .precondition
        .as_ref()
        .filter(|_| !may_emit(TOOL_FAILED))
    {
        let message =
            "the tool declares a `precondition`, and its signature does not emit `ToolFailed`"
                .to_owned();
        findings.push(precondition.finding(STATEMENT, message));
    }
    let Some(table) = &exec.outcomes else {
        return findings;
    };
    let rows = table
        .value
        .rows
        .iter()
        .map(|row| (&row.value.signal, row.value.parse.is_some()));
    let default = table.value.default.iter();
    let default = default.map(|row| (&row.signal, row.parse.is_some()));
    for (signal, parsed) in rows.chain(default) {
        if !may_emit(&signal.value) {
            let message = format!(
                "the row's signal `{}` is not one the signature emits",
                signal.value
            );
            findings.push(signal.finding(STATEMENT, message));
            continue;
        }
        let Some(message) = message(tool, &signal.value) else {
            continue;
        };
        let text = body(message)
            .is_some_and(|body| matches!(body, TypeRef::Named { name, .. } if name == TEXT));
        let bare =
            matches!(message, TypeRef::Named { name, args } if name == MESSAGE && args.is_empty());
        let complaint = match (parsed, text) {
            (true, true) => "parses the output as JSON, and its signal's message is text",
            (false, false) if !bare => {
                "passes the output on as text, and its signal's message is not text"
            }
            _ => continue,
        };
        let message = format!("the row for `{}` {complaint}", signal.value);
        findings.push(signal.finding(STATEMENT, message));
    }
    let mut claimed = BTreeMap::new();
    for row in &table.value.rows {
        for code in &row.value.exit.value {
            if let Some(first) = claimed.insert(*code, &row.value.signal.value) {
                let message = format!(
                    "exit {code} is named by two rows, for `{first}` and for `{}`",
                    row.value.signal.value
                );
                findings.push(row.value.exit.finding(STATEMENT, message));
            }
        }
    }
    findings
}

/// R-TOOL-011's last sentence: before a run, an input that takes
/// `builtin.Approved<T>` conforms only to an approval whose type conforms to
/// `T`, read as naming the same type, checked over each profile's machine for
/// the actions whose transitions enter the state it leaves.
pub(super) fn approvals(index: &Index<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for closure in index.closures() {
        let Some((_, machine)) = closure.machine else {
            continue;
        };
        for transition in &machine.transitions {
            let step = &transition.value;
            let Some(tool) = closure.tool(step.action.as_ref()) else {
                continue;
            };
            let Some(wanted) = tool
                .signature
                .as_ref()
                .and_then(|s| s.value.input.as_ref())
                .and_then(|input| approval(&input.value))
            else {
                continue;
            };
            for producer in machine
                .transitions
                .iter()
                .filter(|t| t.value.next.value == step.state.value)
            {
                let Some(arriving) = closure
                    .tool(producer.value.action.as_ref())
                    .and_then(|p| message(p, &step.signal.value))
                else {
                    continue;
                };
                if approval(arriving) != Some(wanted) {
                    let action = step.action.as_ref();
                    let at = action.map_or_else(|| transition.with(()), |action| action.with(()));
                    let message = format!(
                        "the action takes `{wanted}` approved, and `{}` arrives on `{}`",
                        arriving, step.signal.value
                    );
                    findings.push(at.finding(Statement::Tool011, message));
                }
            }
        }
    }
    findings
}

/// Returns `T` of `builtin.Message<builtin.Approved<T>>`.
fn approval(message: &TypeRef) -> Option<&TypeRef> {
    match body(message)? {
        TypeRef::Named { name, args } if name == APPROVED => args.first(),
        _ => None,
    }
}

/// Returns every tool every declaration unit of the set declares.
fn tools(set: &DocumentSet) -> Vec<&Located<Tool>> {
    set.documents()
        .filter_map(|document| match &set.assembled(document).body {
            Body::Declarations(unit) => Some(unit.tools.iter()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::found;
    use crate::finding::Statement;

    /// A unit declaring `Box<T>` and `Item`; its line 5 opens `types`.
    const TYPES: &str = "kind: tool-declaration\nschema_version: 1\nunit: t\n\
                         types:\n  - {name: Item, schema: {type: object}}\n\
                         \x20 - {name: Box, params: [T], schema: {type: object, properties: {v: {$type: $T}}}}\n";

    /// A unit importing `t.yaml` whose one tool takes `input`; line 7.
    fn unit(input: &str) -> String {
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: u\nimports: [t.yaml]\ntools:\n  - name: w\n    \
             signature: {{input: {input}, emits: [{{signal: Done, message: builtin.Message}}]}}\n    \
             type: builtin\n    init: f\n"
        )
    }

    #[test]
    fn a_signature_names_declared_types_with_their_arity() {
        let cases = [
            ("a declared type", "builtin.Message<t.Item>", vec![]),
            ("a generic bound", "builtin.Message<t.Box<t.Item>>", vec![]),
            (
                "an arity short",
                "builtin.Message<t.Box>",
                vec!["u.yaml 7:24 /tools/0/signature/input"],
            ),
            (
                "an unknown type",
                "builtin.Message<t.Crate>",
                vec!["u.yaml 7:24 /tools/0/signature/input"],
            ),
            (
                "a type its imports do not reach",
                "builtin.Message<v.Item>",
                vec!["u.yaml 7:24 /tools/0/signature/input"],
            ),
        ];
        for (name, input, want) in cases {
            let text = unit(input);
            let files = [("u.yaml", text.as_str()), ("t.yaml", TYPES)];
            assert_eq!(
                found(Statement::Tool001, "u.yaml", &files),
                want,
                "case: {name}"
            );
        }
    }

    #[test]
    fn an_approval_meets_only_an_approval_of_its_type() {
        let profile = "kind: agent-profile\nschema_version: 1\nname: a\nmachine: m.yaml\n\
                       tools: [s.yaml]\ntool_declarations: [u.yaml]\n";
        let machine = "kind: machine\nschema_version: 1\nname: m\ninitial_state: A\nterminal_states: [C]\n\
                       states: [A, B, {name: C, run_status: succeeded}]\nsignals: [Seed, Ok]\n\
                       transitions:\n  - {state: A, signal: Seed, next: B, action: vet}\n  \
                       - {state: B, signal: Ok, next: C, action: apply}\n";
        let tools = |approved: &str| {
            format!(
                "kind: tool-declaration\nschema_version: 1\nunit: u\nimports: [t.yaml]\ntools:\n  \
                 - {{name: vet, type: builtin, init: f, signature: {{input: builtin.Message, \
                 emits: [{{signal: Ok, message: builtin.Message<builtin.Approved<{approved}>>}}]}}}}\n  \
                 - {{name: apply, type: builtin, init: f, signature: \
                 {{input: builtin.Message<builtin.Approved<t.Item>>, emits: []}}}}\n"
            )
        };
        let selection = "kind: tool-selection\nschema_version: 1\ntools: [vet, apply]\n";
        for (approved, want) in [
            ("t.Item", vec![]),
            ("t.Box<t.Item>", vec!["m.yaml 10:45 /transitions/1/action"]),
        ] {
            let unit = tools(approved);
            let files = [
                ("p.yaml", profile),
                ("m.yaml", machine),
                ("s.yaml", selection),
                ("u.yaml", unit.as_str()),
                ("t.yaml", TYPES),
            ];
            assert_eq!(
                found(Statement::Tool011, "p.yaml", &files),
                want,
                "case: approved {approved}"
            );
        }
    }

    #[test]
    fn a_default_row_is_held_to_its_message_as_any_row_is() {
        for (parse, message, refused) in [
            ("", "builtin.Message<builtin.Text>", false),
            (", parse: json", "builtin.Message<t.Item>", false),
            ("", "builtin.Message<t.Item>", true),
            (", parse: json", "builtin.Message<builtin.Text>", true),
        ] {
            let text = format!(
                "kind: tool-declaration\nschema_version: 1\nunit: u\nimports: [t.yaml]\ntools:\n  - name: w\n    \
                 signature: {{input: builtin.Message, emits: [{{signal: Done, message: {message}}}]}}\n    \
                 type: exec\n    binary: w\n    outcomes: [{{default: Done{parse}}}]\n"
            );
            let files = [("u.yaml", text.as_str()), ("t.yaml", TYPES)];
            let found = found(Statement::Tool009, "u.yaml", &files);
            let want = ["u.yaml 10:26 /tools/0/outcomes/0/default"];
            assert_eq!(found, &want[..usize::from(refused)], "{parse} {message}");
        }
    }
}
