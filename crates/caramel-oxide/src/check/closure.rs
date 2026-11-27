// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What an agent runs with: the machine its profile names, the tools its
//! closure declares and the names it selects, and the types the set's
//! declaration units declare, with the lookups the machine checks make of
//! them.
//!
//! A type is decided here when it names a declared type with no parameter,
//! followed through references; a generic, a union, or a builtin other than
//! the message envelope is undecided, and a check that needs it says nothing.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Action, Body, Declarations, Document, DocumentSet, Located, Machine, Schema, Shape, Tool,
    TypeRef, Value,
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
    /// The machine the profile names, when the set holds it.
    pub(super) machine: Option<(&'s Document, &'s Machine)>,
    /// The tools the closure's declaration units declare, by name.
    pub(super) tools: BTreeMap<&'s str, &'s Tool>,
    /// The tool names the profile's selections list.
    pub(super) selected: BTreeSet<&'s str>,
    /// The actions the profile moves to a network transport.
    pub(super) networked: BTreeSet<&'s str>,
}

/// The types every declaration unit of the set declares, by qualified name.
pub(super) struct Types<'s> {
    declared: BTreeMap<String, &'s Schema>,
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
            .and_then(|path| set.target(&document.file, &path.node))
            .and_then(|machine| match &machine.body {
                Body::Machine(body) => Some((machine, body.as_ref())),
                _ => None,
            });
        let mut closure = Closure {
            profile: document,
            units: Vec::new(),
            selections: Vec::new(),
            machine,
            tools: BTreeMap::new(),
            selected: BTreeSet::new(),
            networked: BTreeSet::new(),
        };
        for path in &profile.tools {
            for selection in set.targets(&document.file, &path.node) {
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
            for unit in set.targets(&document.file, &path.node) {
                closure.declare(set, unit, &mut seen);
            }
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
    /// Declares a unit's tools, after those of the units it imports; a tool
    /// carrying `override: true` replaces an imported one.
    fn declare(&mut self, set: &'s DocumentSet, unit: &'s Document, seen: &mut BTreeSet<&'s str>) {
        let Body::Declarations(declarations) = &unit.body else {
            return;
        };
        if !seen.insert(&unit.file) {
            return;
        }
        for import in &declarations.imports {
            if let Some(imported) = set.target(&unit.file, &import.node) {
                self.declare(set, imported, seen);
            }
        }
        self.units.push(unit);
        for tool in &declarations.tools {
            let replaces = tool.value.replaces.as_ref().is_some_and(|flag| flag.value);
            let name = tool.value.name.value.as_str();
            if replaces || !self.tools.contains_key(name) {
                self.tools.insert(name, &tool.value);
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
        self.tools.get(name.as_str()).copied()
    }
}

impl<'s> Types<'s> {
    /// Collects the types of every declaration unit of the set.
    pub(super) fn new(set: &'s DocumentSet) -> Self {
        let mut declared = BTreeMap::new();
        for document in set.documents() {
            let Body::Declarations(unit) = &document.body else {
                continue;
            };
            declare(&mut declared, unit);
        }
        Self { declared }
    }

    /// Collects the types of the given declaration units alone.
    pub(super) fn of(units: &[&'s Document]) -> Self {
        let mut declared = BTreeMap::new();
        for document in units {
            if let Body::Declarations(unit) = &document.body {
                declare(&mut declared, unit);
            }
        }
        Self { declared }
    }

    /// Returns the shape a decided type names.
    pub(super) fn named(&self, reference: &TypeRef) -> Option<&'s Shape> {
        self.follow(reference, 0)
    }

    /// Returns the shape a schema is, following references.
    pub(super) fn shape(&self, schema: &'s Schema) -> Option<&'s Shape> {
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
pub(super) fn body(message: &TypeRef) -> Option<&TypeRef> {
    match message {
        TypeRef::Named { name, args } if name == MESSAGE => args.first(),
        _ => None,
    }
}

/// Returns the message a tool's signal carries, when it declares the signal.
pub(super) fn message<'t>(tool: &'t Tool, signal: &str) -> Option<&'t TypeRef> {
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
        .filter_map(|value| match &value.value {
            Value::Scalar(text) => Some(text.as_str()),
            _ => None,
        })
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
        let named = match (&step.label, &step.action) {
            (Some(own), _) => own.value == label,
            (None, Some(action)) => matches!(&action.value, Action::Tool(name) if name == label),
            (None, None) => false,
        };
        if !named {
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
/// each once, in a depth-first walk that a cycle of imports ends.
pub(super) fn reached_units<'s>(set: &'s DocumentSet, unit: &'s Document) -> Vec<&'s Document> {
    let mut reached = Vec::new();
    let mut stack = vec![unit];
    while let Some(next) = stack.pop() {
        if reached
            .iter()
            .any(|seen: &&Document| seen.file == next.file)
        {
            continue;
        }
        reached.push(next);
        if let Body::Declarations(declarations) = &next.body {
            for import in declarations.imports.iter().rev() {
                stack.extend(set.target(&next.file, &import.node));
            }
        }
    }
    reached
}
