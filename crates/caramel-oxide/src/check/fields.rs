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

//! Which fields a step's message has, as far as its declaration says, for a
//! selector's path to be decided against (R-MACH-009, R-TOOL-002).
//!
//! A type that leaves its shape open decides nothing: one with no `type`, an
//! object without a field list, `builtin.Object` (R-TOOL-003), a generic, and
//! a builtin type this module does not know. Every variant of a union holds
//! the path, because a message may be any of them.

use std::ptr;

use crate::model::{JsonType, Located, Operation, Schema, Shape, TypeRef, Union, Value, element};

use super::closure::{Types, scalars};

/// The one message type, whose `body` carries its type argument.
const MESSAGE: &str = "builtin.Message";

/// The builtin type of a text.
const TEXT: &str = "builtin.Text";

/// The builtin type of a body that holds nothing.
const EMPTY: &str = "builtin.Empty";

/// How the engine's own types are named.
const BUILTIN: &str = "builtin.";

/// How many references a path follows before its type is undecided.
const MAX_REFERENCES: usize = 8;

/// The field an element that is no object is bound under (R-MACH-016).
const ELEMENT: &str = "value";

/// What is known of a value's fields.
#[derive(Clone)]
pub(super) enum Form<'s> {
    /// Nothing decides them.
    Open,
    /// It is a text, which has none.
    Plain,
    /// There is no value.
    Nothing,
    /// The ones its schema declares.
    Declared(&'s Schema),
    /// These and no others.
    Fields(Vec<(&'s str, Form<'s>)>),
    /// It is an array, and each element is of this form.
    Array(Box<Form<'s>>),
}

impl<'s> Form<'s> {
    /// Returns the form of a message's body.
    pub(super) fn message(types: &Types<'s>, message: &TypeRef) -> Self {
        match message {
            TypeRef::Named { name, args } if name == MESSAGE => match args.first() {
                Some(body) => Self::named(types, body),
                None => Self::Nothing,
            },
            _ => Self::Open,
        }
    }

    /// Returns the form of the output a REST operation leaves, whatever its
    /// end was (srd023-the-run R2.5, srd024-the-tool-kinds R5.9). Its signature
    /// does not decide it (R-TOOL-001).
    pub(super) fn answer(operation: &'s Operation) -> Self {
        let names = |at: Option<&'s Value>, key: &str| at.and_then(|at| at.get(key));
        let output = names(operation.response.as_ref().map(|at| &at.value), "output");
        let carried = names(
            operation.params.as_ref().map(|at| &at.value),
            "carry_forward",
        );
        let mapped = output.map_or(&[][..], |output| output.value.entries());
        let mapped = mapped
            .iter()
            .map(|(name, _)| (name.value.as_str(), Self::Open));
        let carried = carried.map_or(&[][..], |carried| carried.value.items());
        let carried = carried.iter().filter_map(|name| name.value.text());
        Self::Fields(vec![
            ("body", Self::Open),
            (
                "carried",
                Self::Fields(carried.map(|name| (name, Self::Open)).collect()),
            ),
            ("domain_error_code", Self::Plain),
            ("headers", Self::Open),
            ("mapped", Self::Fields(mapped.collect())),
            ("operation", Self::Plain),
            ("request_id", Self::Open),
            ("resource", Self::Plain),
            ("resource_id", Self::Open),
            ("rest_ref", Self::Plain),
            ("retry_count", Self::Plain),
            ("selected_authority", Self::Plain),
            ("status", Self::Plain),
        ])
    }

    /// Returns the form of a join's output over elements of the form `input`
    /// (srd023-the-run R6.5).
    pub(super) fn join(input: Self) -> Self {
        let result = Self::Fields(vec![
            ("cost", Self::Open),
            ("error", Self::Plain),
            ("output", Self::Plain),
            ("redacted_paths", Self::Open),
            ("redaction_status", Self::Plain),
            ("redaction_version", Self::Plain),
            ("signal", Self::Plain),
            ("structured_output", Self::Open),
        ]);
        let outcome = Self::Fields(vec![
            ("command_name", Self::Plain),
            ("index", Self::Plain),
            ("input", input),
            ("result", result),
        ]);
        Self::Fields(vec![
            ("failed", Self::Plain),
            ("items", Self::Array(Box::new(outcome))),
            ("policy", Self::Plain),
            ("succeeded", Self::Plain),
        ])
    }

    /// Returns the form of an element of this array. `kind` is the dispatch
    /// field and the value that selected a row, which select the variant of a
    /// union that the row runs for (R-MACH-018).
    pub(super) fn element(&self, types: &Types<'s>, kind: Option<(&str, &str)>) -> Self {
        let item = match self.resolved(types) {
            Self::Array(item) => item.resolved(types),
            Self::Declared(Schema::Shape(shape)) if is_array(shape) => match &shape.items {
                Some(items) => Self::Declared(&items.value).resolved(types),
                None => Self::Open,
            },
            // Data that is no array runs no element.
            _ => Self::Open,
        };
        match item {
            Self::Declared(Schema::Union(union)) => {
                Self::variant(types, union, kind).unwrap_or(item)
            }
            _ => item,
        }
    }

    /// Returns the form a fan-out binds an element of this form with: an
    /// object as it is, and any other value as the one field of an object
    /// (R-MACH-016).
    pub(super) fn bound(self) -> Self {
        match &self {
            Self::Declared(Schema::Shape(shape)) if !is_object(shape) => {
                Self::Fields(vec![(ELEMENT, self)])
            }
            Self::Plain | Self::Array(_) => Self::Fields(vec![(ELEMENT, self)]),
            Self::Open | Self::Nothing | Self::Declared(_) | Self::Fields(_) => self,
        }
    }

    /// Returns the form of a message whose signal a read does not name. A text
    /// may be that of an object then, as the answer of a model is.
    pub(super) fn unnamed(self, types: &Types<'s>) -> Self {
        match self.resolved(types) {
            Self::Plain => Self::Open,
            Self::Declared(Schema::Shape(shape)) if is_text(shape) => Self::Open,
            form => form,
        }
    }

    /// Returns every form a value at `path` may have, which are several where
    /// the path leads through a union, or `None` when some value of this form
    /// lacks the path.
    pub(super) fn at(&self, types: &Types<'s>, path: &[String]) -> Option<Vec<Self>> {
        let mut forms = vec![self.resolved(types)];
        for segment in path {
            let mut below: Vec<Self> = Vec::new();
            for form in &forms {
                for next in form.below(types, segment)? {
                    let next = next.resolved(types);
                    // Variants that lead to one schema are one from there on.
                    if !below.iter().any(|known| known.is_declared_as(&next)) {
                        below.push(next);
                    }
                }
            }
            forms = below;
        }
        Some(forms)
    }

    /// Returns every form of what one segment names in a value of this form, or
    /// `None` when some value lacks it.
    fn below(&self, types: &Types<'s>, segment: &str) -> Option<Vec<Self>> {
        let next = match self {
            // A reference still here was followed as far as one is.
            Self::Open | Self::Declared(Schema::Reference(_)) => Self::Open,
            Self::Plain | Self::Nothing => return None,
            Self::Fields(fields) => {
                let (_, field) = fields.iter().find(|(name, _)| *name == segment)?;
                field.clone()
            }
            Self::Array(item) => {
                element(segment)?;
                item.as_ref().clone()
            }
            Self::Declared(Schema::Shape(shape)) => Self::step(shape, segment)?,
            Self::Declared(Schema::Union(union)) => {
                let variants = union.variants.iter();
                let below = variants.map(|variant| match types.shape(&variant.value) {
                    Some(shape) => Self::step(shape, segment),
                    // A variant is an object (R-TOOL-002). What else stands here
                    // decides nothing, and may lead back to this union.
                    None => Some(Self::Open),
                });
                return below.collect();
            }
        };
        Some(vec![next])
    }

    /// Reports whether both forms are the one a single schema declares.
    fn is_declared_as(&self, other: &Self) -> bool {
        matches!((self, other), (Self::Declared(one), Self::Declared(other)) if ptr::eq(*one, *other))
    }

    /// Returns the form of what one segment names in a value of `shape`.
    fn step(shape: &'s Shape, segment: &str) -> Option<Self> {
        if is_array(shape) {
            element(segment)?;
            let items = shape.items.as_ref();
            return Some(items.map_or(Self::Open, |items| Self::Declared(&items.value)));
        }
        match shape.property(segment) {
            _ if !is_object(shape) => None,
            Some(property) => Some(Self::Declared(&property.value)),
            None if shape.properties.is_empty() => Some(Self::Open),
            None => None,
        }
    }

    /// Returns the form of a type by its name.
    fn named(types: &Types<'s>, reference: &TypeRef) -> Self {
        match reference {
            TypeRef::Named { name, args } if args.is_empty() => {
                if name == TEXT {
                    Self::Plain
                } else if name == EMPTY {
                    Self::Nothing
                } else if name.starts_with(BUILTIN) {
                    Self::Open
                } else {
                    types.schema(name).map_or(Self::Open, Self::Declared)
                }
            }
            TypeRef::Named { .. } | TypeRef::Parameter(_) => Self::Open,
        }
    }

    /// Returns the form with the references at its root followed.
    fn resolved(&self, types: &Types<'s>) -> Self {
        let mut form = self.clone();
        for _ in 0..MAX_REFERENCES {
            match form {
                Self::Declared(Schema::Reference(reference)) => {
                    form = Self::named(types, reference);
                }
                _ => return form,
            }
        }
        Self::Open
    }

    /// Returns the variant that `kind` selects, when the union's discriminator
    /// is the field the fan-out dispatches on.
    fn variant(types: &Types<'s>, union: &'s Union, kind: Option<(&str, &str)>) -> Option<Self> {
        let (field, kind) = kind?;
        let discriminator = union.discriminator.as_ref()?;
        let mut variants = union.variants.iter().map(|variant| &variant.value);
        let selected = variants.find(|variant| {
            let tag = types.shape(variant).and_then(|shape| shape.property(field));
            let tag = tag.and_then(|tag| types.shape(&tag.value));
            tag.is_some_and(|tag| scalars(&tag.values).contains(&kind))
        })?;
        (discriminator.value == field).then_some(Self::Declared(selected))
    }
}

/// Reports whether a schema's values are arrays.
fn is_array(shape: &Shape) -> bool {
    match &shape.json_type {
        Some(json_type) => json_type.value == JsonType::Array,
        None => shape.items.is_some(),
    }
}

/// Reports whether a schema's values are texts.
fn is_text(shape: &Shape) -> bool {
    let is = |at: &Located<JsonType>| at.value == JsonType::String;
    shape.json_type.as_ref().is_some_and(is)
}

/// Reports whether a schema's values may be objects.
fn is_object(shape: &Shape) -> bool {
    let is = |json_type| json_type == JsonType::Object;
    shape.json_type.as_ref().is_none_or(|at| is(at.value)) && !is_array(shape)
}
