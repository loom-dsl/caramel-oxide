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

//! What an agent runs with: the machine its profile names, with its templates
//! composed, the tools its closure declares, with its units' fragments
//! expanded, and the names it selects, and the types the set's declaration
//! units declare, with the lookups the machine checks make of them.
//!
//! A fragment a profile's directory holds declares nothing of its own: its
//! tools are those of the units that expand it, with its parameters bound, as
//! agent-kernel reads such a directory when it runs.
//!
//! A type is decided here when it names a declared type with no parameter,
//! followed through references; a generic, a union, or a builtin other than
//! the message envelope is undecided, and a check that needs it says nothing.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Action, Body, Declarations, Document, DocumentSet, Located, Machine, NamedSchema, Schema,
    Shape, Tool, TypeDecl, TypeRef, Union, Value,
};

/// The one message type, whose `body` carries its type argument.
const MESSAGE: &str = "builtin.Message";

/// The envelope field that holds a message's data.
const BODY: &str = "body";

/// How many references a lookup follows before calling the type undecided.
const MAX_REFERENCES: usize = 8;

/// The signals whose result an expectation does not hold (R-MACH-023).
const UNHELD: [&str; 4] = ["Seed", "CommandError", "BudgetExhausted", "ToolFailed"];

/// One agent-profile's closure.
pub(super) struct Closure<'s> {
    /// The agent-profile the closure is of.
    pub(super) profile: &'s Document,
    /// The declaration units the closure reaches, each once, every unit
    /// after the units it imports: a depth-first walk that a cycle of
    /// imports ends rather than loops on.
    pub(super) units: Vec<&'s Document>,
    /// The tool selections the profile lists.
    pub(super) selections: Vec<&'s Document>,
    /// The machine the profile names, when the set holds it and it binds its
    /// every parameter.
    pub(super) machine: Option<(&'s Document, &'s Machine)>,
    /// The tools the closure's declaration units declare, by name.
    pub(super) tools: BTreeMap<&'s str, &'s Located<Tool>>,
    /// The rest-definitions the profile lists.
    pub(super) rest: Vec<&'s Document>,
    /// The tool names the profile's selections list.
    pub(super) selected: BTreeSet<&'s str>,
    /// The actions the profile moves to a network transport.
    pub(super) networked: BTreeSet<&'s str>,
    /// Whether a document the closure names could not be read, so that what
    /// it lacks may stand there (srd018-the-verdict R1.5).
    pub(super) partial: bool,
}

/// The types declaration units declare, by qualified name.
pub(crate) struct Types<'s> {
    declared: BTreeMap<String, &'s Schema>,
    /// The types with parameters, which are decided where they have arguments.
    generic: BTreeMap<String, &'s TypeDecl>,
}

/// What a field path finds in a decided type.
#[derive(Clone, Copy)]
pub(super) enum Lookup<'s> {
    /// The field's shape.
    Found(&'s Shape),
    /// The type is decided and lacks the field.
    Absent,
    /// The type, or a step of the path, is not decided.
    Undecided,
}

/// Returns the closure of every agent-profile in the set.
pub(super) fn closures(set: &DocumentSet) -> Vec<Closure<'_>> {
    let mut closures = Vec::new();
    for document in set.documents() {
        let Body::Profile(profile) = &document.body else {
            continue;
        };
        let machine = profile
            .machine
            .as_ref()
            .and_then(|path| set.target(path))
            .map(|machine| set.run(machine))
            .and_then(|machine| match &machine.body {
                Body::Machine(body) if body.params.is_empty() => Some((machine, body.as_ref())),
                _ => None,
            });
        let mut closure = Closure {
            profile: document,
            units: Vec::new(),
            selections: Vec::new(),
            machine,
            tools: BTreeMap::new(),
            selected: BTreeSet::new(),
            rest: Vec::new(),
            networked: BTreeSet::new(),
            partial: false,
        };
        for path in &profile.tools {
            for selection in closure.reached(set, path) {
                closure.selections.push(selection);
                if let Body::Selection(selection) = &selection.body {
                    closure
                        .selected
                        .extend(selection.tools.iter().map(|t| t.value.as_str()));
                }
            }
        }
        let units = profile
            .tool_declarations
            .iter()
            .chain(&profile.tool_config_dirs);
        let mut seen = BTreeSet::new();
        for path in units {
            for unit in closure.reached(set, path) {
                closure.declare(set, unit, &mut seen);
            }
        }
        let definitions = profile
            .rest_definitions
            .iter()
            .chain(&profile.rest_config_dirs);
        for path in definitions {
            let listed = closure.reached(set, path);
            closure
                .rest
                .extend(listed.into_iter().map(|rest| set.assembled(rest)));
        }
        for entry in &profile.action_channels {
            if entry
                .value
                .transport
                .as_ref()
                .is_some_and(|t| t.value.is_network())
            {
                closure.networked.insert(&entry.value.action.value);
            }
        }
        closures.push(closure);
    }
    closures
}

impl<'s> Closure<'s> {
    /// Returns every document a path of the profile reaches, noting one that
    /// reaches none.
    fn reached(&mut self, set: &'s DocumentSet, path: &Located<String>) -> Vec<&'s Document> {
        self.partial |= set.is_missing(path);
        set.targets(path).collect()
    }

    /// Declares a unit's tools, after those of the units it imports; a tool
    /// carrying `override: true` replaces an imported one.
    fn declare(&mut self, set: &'s DocumentSet, unit: &'s Document, seen: &mut BTreeSet<&'s str>) {
        let unit = set.assembled(unit);
        let Body::Declarations(declarations) = &unit.body else {
            return;
        };
        if !declarations.params.is_empty() || !seen.insert(&unit.file) {
            return;
        }
        self.partial |= !set.is_whole(unit);
        for import in &declarations.imports {
            self.partial |= set.is_missing(import);
            if let Some(imported) = set.target(import) {
                self.declare(set, imported, seen);
            }
        }
        self.units.push(unit);
        for tool in &declarations.tools {
            let replaces = tool.value.replaces.as_ref().is_some_and(|flag| flag.value);
            let name = tool.value.name.value.as_str();
            if replaces || !self.tools.contains_key(name) {
                self.tools.insert(name, tool);
            }
        }
    }

    /// Returns the tool an action runs, when the closure declares it and its
    /// signals are its own: not `$tool`, not a template's parameter, and not
    /// moved to a network transport, where the exchange answers instead.
    pub(super) fn tool(&self, action: Option<&Located<Action>>) -> Option<&'s Tool> {
        let Some(Action::Tool(name)) = action.map(|action| &action.value) else {
            return None;
        };
        if self.networked.contains(name.as_str()) {
            return None;
        }
        self.tools.get(name.as_str()).map(|tool| &tool.value)
    }
}

impl<'s> Types<'s> {
    /// Collects the types of every declaration unit of the set.
    pub(super) fn new(set: &'s DocumentSet) -> Self {
        let units: Vec<&Document> = set.documents().map(|unit| set.assembled(unit)).collect();
        Self::of(&units)
    }

    /// Collects the types of the given declaration units alone.
    pub(super) fn of(units: &[&'s Document]) -> Self {
        let mut declared = BTreeMap::new();
        for document in units {
            if let Body::Declarations(unit) = &document.body {
                declare(&mut declared, unit);
            }
        }
        Self {
            declared,
            generic: BTreeMap::new(),
        }
    }

    /// Collects the types an agent holds by qualified name.
    pub(crate) fn of_agent(types: &'s BTreeMap<String, Located<TypeDecl>>) -> Self {
        let decided = types.iter().filter_map(|(name, declared)| {
            let declared = &declared.value;
            let schema = declared.schema.as_ref()?;
            let decided = declared.params.is_empty();
            decided.then(|| (name.clone(), &schema.value))
        });
        let generic = types.iter().map(|(name, declared)| (name, &declared.value));
        let generic = generic.filter(|(_, declared)| !declared.params.is_empty());
        Self {
            declared: decided.collect(),
            generic: generic
                .map(|(name, declared)| (name.clone(), declared))
                .collect(),
        }
    }

    /// Returns the schema of the type an agent declares that `reference` names,
    /// with the arguments it gives in place of the type's parameters.
    pub(crate) fn instance(&self, reference: &TypeRef) -> Option<Schema> {
        let TypeRef::Named { name, args } = reference else {
            return None;
        };
        if let Some(declared) = self.declared.get(name) {
            return Some((*declared).clone());
        }
        let declared = self.generic.get(name)?;
        let names = declared.params.iter().map(|name| name.value.as_str());
        let bound: BTreeMap<&str, &TypeRef> = names.zip(args).collect();
        Some(bind(&declared.schema.as_ref()?.value, &bound))
    }

    /// Returns the schema a declared type without parameters has.
    pub(super) fn schema(&self, name: &str) -> Option<&'s Schema> {
        self.declared.get(name).copied()
    }

    /// Returns the shape a decided type names.
    pub(crate) fn named(&self, reference: &TypeRef) -> Option<&'s Shape> {
        self.follow(reference, 0)
    }

    /// Returns the shape a schema is, following references.
    pub(crate) fn shape(&self, schema: &'s Schema) -> Option<&'s Shape> {
        self.resolve(schema, 0)
    }

    /// Follows a field path through a decided shape.
    pub(super) fn field(&self, shape: &'s Shape, path: &[&str]) -> Lookup<'s> {
        let mut current = shape;
        for step in path {
            let Some(property) = current.property(step) else {
                return Lookup::Absent;
            };
            match self.shape(&property.value) {
                Some(shape) => current = shape,
                None => return Lookup::Undecided,
            }
        }
        Lookup::Found(current)
    }

    fn follow(&self, reference: &TypeRef, depth: usize) -> Option<&'s Shape> {
        let TypeRef::Named { name, args } = reference else {
            return None;
        };
        if !args.is_empty() || depth > MAX_REFERENCES {
            return None;
        }
        let schema = self.declared.get(name)?;
        self.resolve(schema, depth + 1)
    }

    fn resolve(&self, schema: &'s Schema, depth: usize) -> Option<&'s Shape> {
        match schema {
            Schema::Shape(shape) => Some(shape),
            Schema::Reference(reference) => self.follow(reference, depth),
            Schema::Union(_) => None,
        }
    }
}

fn declare<'s>(declared: &mut BTreeMap<String, &'s Schema>, unit: &'s Declarations) {
    let Some(name) = &unit.unit else {
        return;
    };
    for declaration in &unit.types {
        if declaration.value.params.is_empty()
            && let Some(schema) = &declaration.value.schema
        {
            let qualified = format!("{}.{}", name.value, declaration.value.name.value);
            declared.insert(qualified, &schema.value);
        }
    }
}

/// Returns the body type of a message, `T` of `builtin.Message<T>`.
pub(crate) fn body(message: &TypeRef) -> Option<&TypeRef> {
    match message {
        TypeRef::Named { name, args } if name == MESSAGE => args.first(),
        _ => None,
    }
}

/// Returns `schema` with the types `bound` gives the parameters in their places.
fn bind(schema: &Schema, bound: &BTreeMap<&str, &TypeRef>) -> Schema {
    let part = |schema: &Located<Schema>| schema.with(bind(&schema.value, bound));
    match schema {
        Schema::Reference(reference) => Schema::Reference(bind_type(reference, bound)),
        Schema::Union(union) => Schema::Union(Union {
            variants: union.variants.iter().map(part).collect(),
            discriminator: union.discriminator.clone(),
        }),
        Schema::Shape(shape) => {
            let properties = shape.properties.iter().map(|property| NamedSchema {
                name: property.name.clone(),
                schema: part(&property.schema),
            });
            Schema::Shape(Shape {
                properties: properties.collect(),
                items: shape.items.as_deref().map(|items| Box::new(part(items))),
                ..shape.clone()
            })
        }
    }
}

fn bind_type(reference: &TypeRef, bound: &BTreeMap<&str, &TypeRef>) -> TypeRef {
    match reference {
        TypeRef::Parameter(name) => match bound.get(name.as_str()) {
            Some(argument) => (*argument).clone(),
            None => reference.clone(),
        },
        TypeRef::Named { name, args } => TypeRef::Named {
            name: name.clone(),
            args: args.iter().map(|arg| bind_type(arg, bound)).collect(),
        },
    }
}

/// Returns the message a tool's signal carries, when it declares the signal.
pub(crate) fn message<'t>(tool: &'t Tool, signal: &str) -> Option<&'t TypeRef> {
    let signature = tool.signature.as_ref()?;
    let emit = signature
        .value
        .emits
        .iter()
        .find(|emit| emit.value.signal.value == signal)?;
    emit.value.message.as_ref().map(|message| &message.value)
}

/// Returns the signals a tool declares it emits.
pub(super) fn emits(tool: &Tool) -> Vec<&str> {
    tool.signature
        .iter()
        .flat_map(|signature| &signature.value.emits)
        .map(|emit| emit.value.signal.value.as_str())
        .collect()
}

/// Returns a tool's decided output: the one body type every signal whose
/// result an expectation holds carries (R-MACH-021, R-MACH-023).
pub(super) fn output(tool: &Tool) -> Option<&TypeRef> {
    let signature = tool.signature.as_ref()?;
    let mut bodies = signature
        .value
        .emits
        .iter()
        .filter(|emit| !UNHELD.contains(&emit.value.signal.value.as_str()))
        .map(|emit| {
            emit.value
                .message
                .as_ref()
                .and_then(|message| body(&message.value))
        });
    let first = bodies.next()??;
    bodies.all(|other| other == Some(first)).then_some(first)
}

/// Returns the text of each scalar a value lists, as an `enum` writes them.
pub(super) fn scalars(values: &[Located<Value>]) -> Vec<&str> {
    values
        .iter()
        .filter_map(|value| value.value.text())
        .collect()
}

/// Follows a selector's path through a message: its first step names the
/// envelope's `body`, and the rest a field of the body's type.
pub(super) fn through_message<'s>(
    types: &Types<'s>,
    message: &TypeRef,
    path: &[String],
) -> Lookup<'s> {
    let Some((first, rest)) = path.split_first() else {
        return Lookup::Undecided;
    };
    let Some(shape) = body(message)
        .filter(|_| first == BODY)
        .and_then(|body| types.named(body))
    else {
        return Lookup::Undecided;
    };
    let steps: Vec<&str> = rest.iter().map(String::as_str).collect();
    types.field(shape, &steps)
}

/// Returns the message the steps a label addresses produce on `signal`: a
/// transition's `label`, or the name of the tool an unlabelled step runs
/// (R-MACH-009), when every such step agrees on one.
pub(super) fn read_message<'s>(
    closure: &Closure<'s>,
    machine: &'s Machine,
    label: &str,
    signal: &str,
) -> Option<&'s TypeRef> {
    let mut messages = machine.transitions.iter().filter_map(|transition| {
        let step = &transition.value;
        if !step.is_addressed_by(label) {
            return None;
        }
        Some(
            closure
                .tool(step.action.as_ref())
                .and_then(|tool| message(tool, signal)),
        )
    });
    let first = messages.next()??;
    messages.all(|other| other == Some(first)).then_some(first)
}

/// Returns the declaration unit `unit` and every unit its imports reach,
/// expanded, each once, in a depth-first walk that a cycle of imports ends,
/// and whether none of them is missing.
pub(super) fn reached_units<'s>(
    set: &'s DocumentSet,
    unit: &'s Document,
) -> (Vec<&'s Document>, bool) {
    let mut reached = Vec::new();
    let mut whole = true;
    let mut stack = vec![set.assembled(unit)];
    while let Some(next) = stack.pop() {
        if reached
            .iter()
            .any(|seen: &&Document| seen.file == next.file)
        {
            continue;
        }
        reached.push(next);
        if let Body::Declarations(declarations) = &next.body {
            whole &= set.is_whole(next);
            for import in declarations.imports.iter().rev() {
                whole &= !set.is_missing(import);
                stack.extend(set.target(import).map(|unit| set.assembled(unit)));
            }
        }
    }
    (reached, whole)
}
