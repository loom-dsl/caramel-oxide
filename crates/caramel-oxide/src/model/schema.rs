// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Schemas: a declaration unit's named types (R-TOOL-002) and a channel
//! schema's body (R-TOOL-004), written in the closed subset so a selector path
//! can be decided against a shape.
//!
//! Refused here: a keyword outside the subset, a JSON type outside its six, a
//! reference beside another keyword, a union at a schema's root, in a channel
//! schema, without a discriminator, or with fewer than two variants, and a
//! variant written in place that is not an object requiring its discriminator
//! as a string of one `enum` value. Left to check, because each needs a name
//! resolved: a parameter a type references but does not declare, a variant
//! written as a reference, distinct discriminator values, a union in a
//! model-facing tool's types, and every reference's target and arity.

use crate::finding::{NodePath, Statement};
use crate::syntax::Node;

use super::located::{Located, Value};
use super::parameter::is_open;
use super::read::{Fields, Reader, prose_at};
use super::signature::TypeRef;

/// The keywords a schema may use, at any depth.
const KEYWORDS: [&str; 6] = [
    "type",
    "properties",
    "required",
    "items",
    "description",
    "enum",
];

/// The keyword that makes a schema a reference, and carries no other.
const REFERENCE: &str = "$type";

/// The keywords that make a schema a discriminated union.
const UNION: [&str; 2] = ["oneOf", "discriminator"];

/// The JSON types a schema's `type` names.
const JSON_TYPES: [(&str, JsonType); 6] = [
    ("object", JsonType::Object),
    ("array", JsonType::Array),
    ("string", JsonType::String),
    ("number", JsonType::Number),
    ("integer", JsonType::Integer),
    ("boolean", JsonType::Boolean),
];

/// A named type a declaration unit declares under `types`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDecl {
    /// The type's name, which `<unit>.<Name>` references.
    pub name: Located<String>,
    /// The parameters the type declares, referenced as `{$type: $T}`.
    pub params: Vec<Located<String>>,
    /// The type's schema.
    pub schema: Option<Located<Schema>>,
    /// The same as written, which is what a model is shown of it
    /// (R-MACH-010).
    pub written: Option<Located<Value>>,
    /// Prose about the type.
    pub description: Option<Located<String>>,
}

/// A schema in the closed subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Schema {
    /// `{$type: ...}`, a reference to a named type or a parameter.
    Reference(TypeRef),
    /// `{oneOf: [...], discriminator: ...}`, a discriminated union.
    Union(Union),
    /// A schema written out in the subset's keywords.
    Shape(Shape),
}

/// A discriminated union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Union {
    /// The variants, each an object schema.
    pub variants: Vec<Located<Schema>>,
    /// The field whose one `enum` value selects a variant.
    pub discriminator: Option<Located<String>>,
}

/// A schema written out in the subset's keywords.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    /// The JSON type, under `type`.
    pub json_type: Option<Located<JsonType>>,
    /// An object's properties, each a name and its schema.
    pub properties: Vec<NamedSchema>,
    /// The properties an object requires.
    pub required: Vec<Located<String>>,
    /// An array's items.
    pub items: Option<Box<Located<Schema>>>,
    /// The values the schema enumerates, as written.
    pub values: Vec<Located<Value>>,
    /// Prose about the schema.
    pub description: Option<Located<String>>,
}

/// One property of an object schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedSchema {
    /// The property's name.
    pub name: Located<String>,
    /// Its schema.
    pub schema: Located<Schema>,
}

/// The JSON types a schema names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonType {
    /// `object`.
    Object,
    /// `array`.
    Array,
    /// `string`.
    String,
    /// `number`.
    Number,
    /// `integer`.
    Integer,
    /// `boolean`.
    Boolean,
}

/// A channel-schema document's body: the type of the message bodies its
/// channel carries (R-TOOL-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSchema {
    /// The body's schema, an object schema.
    pub schema: Located<Schema>,
}

/// Where a schema is read, and so what it may hold and what it cites.
#[derive(Clone, Copy)]
struct Context {
    /// The statement whose subset the schema is written in.
    statement: Statement,
    /// Whether a union may stand in it.
    unions: bool,
}

impl Shape {
    /// Returns the schema of the property `name`, if the shape declares one.
    #[must_use]
    pub fn property(&self, name: &str) -> Option<&Located<Schema>> {
        self.properties
            .iter()
            .find(|property| property.name.value == name)
            .map(|property| &property.schema)
    }
}

/// Reads a declaration unit's `types` (R-TOOL-002).
pub(super) fn types(reader: &mut Reader, fields: &Fields<'_>) -> Vec<Located<TypeDecl>> {
    const STATEMENT: Statement = Statement::Tool002;
    let context = Context {
        statement: STATEMENT,
        unions: true,
    };
    let Some(field) = fields.get("types") else {
        return Vec::new();
    };
    let Some(items) = reader.items(field.value, &field.path, STATEMENT, "`types`") else {
        return Vec::new();
    };
    let mut types = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let path = field.path.index(index);
        let Some(entry) = reader.fields(item, &path, STATEMENT, "a type") else {
            continue;
        };
        let name = reader.required_text(&entry, "name", STATEMENT, "a type");
        let schema = reader
            .require(&entry, "schema", STATEMENT, "a type")
            .and_then(|field| schema(reader, field.value, &field.path, context, true));
        let declared = TypeDecl {
            params: reader.texts_at(&entry, "params", STATEMENT),
            written: entry.written_at("schema"),
            description: prose_at(&entry, "description"),
            schema,
            name: match name {
                Some(name) => name,
                None => continue,
            },
        };
        types.push(reader.located(item, &path, declared));
    }
    types
}

/// Reads a channel-schema document's body from its root mapping: an object
/// schema, `type` absent or `object`, with no union (R-TOOL-004, R-TOOL-002).
pub(super) fn channel_schema(reader: &mut Reader, fields: &Fields<'_>) -> ChannelSchema {
    const STATEMENT: Statement = Statement::Tool004;
    let context = Context {
        statement: STATEMENT,
        unions: false,
    };
    if is_union(fields) {
        let message = "a channel schema carries no union".to_owned();
        reader.refuse(Statement::Tool002, fields.span(), &fields.path, message);
    }
    // The header stands beside the body's keywords, and a union's keywords
    // are refused above rather than twice.
    let beside = ["kind", "schema_version", UNION[0], UNION[1]];
    let shape = shape(reader, fields, context, &beside);
    if let Some(json_type) = &shape.json_type
        && json_type.value != JsonType::Object
    {
        let message = "a channel schema's body is an object schema, `type` absent or `object`";
        reader.refuse(
            STATEMENT,
            json_type.span,
            &json_type.node,
            message.to_owned(),
        );
    }
    let schema = reader.located(fields.node, &fields.path, Schema::Shape(shape));
    ChannelSchema { schema }
}

/// Reads one schema at `node`; `root` says whether it is a schema's root.
fn schema(
    reader: &mut Reader,
    node: &Node,
    path: &NodePath,
    context: Context,
    root: bool,
) -> Option<Located<Schema>> {
    let fields = reader.fields(node, path, context.statement, "a schema")?;
    let schema = if fields.has(REFERENCE) {
        Schema::Reference(reference(reader, &fields, context)?)
    } else if is_union(&fields) {
        Schema::Union(union(reader, &fields, context, root))
    } else {
        Schema::Shape(shape(reader, &fields, context, &[]))
    };
    Some(reader.located(node, path, schema))
}

/// Reads `{$type: ...}`, which carries no other keyword.
fn reference(reader: &mut Reader, fields: &Fields<'_>, context: Context) -> Option<TypeRef> {
    reader.only(fields, &[REFERENCE], context.statement, "a reference");
    let text = reader.text_at(fields, REFERENCE, context.statement)?;
    let parsed = TypeRef::parse(&text.value);
    if parsed.is_none() {
        let message = format!(
            "`$type` is `{}`, not a type: `<unit>.<Name>`, `builtin.<Name>`, or a parameter `$T`",
            text.value
        );
        reader.refuse(context.statement, text.span, &text.node, message);
    }
    parsed
}

/// Reads a discriminated union, which stands only where a schema is not a
/// root, lists at least two variants, and names its discriminator.
fn union(reader: &mut Reader, fields: &Fields<'_>, context: Context, root: bool) -> Union {
    const STATEMENT: Statement = Statement::Tool002;
    let refusal = if !context.unions {
        Some("a channel schema carries no union")
    } else if root {
        Some("a union stands as an array's items or a property's value, never as a schema's root")
    } else {
        None
    };
    if let Some(message) = refusal {
        reader.refuse(STATEMENT, fields.span(), &fields.path, message.to_owned());
    }
    reader.only(fields, &UNION, STATEMENT, "a union");
    let discriminator = reader.required_text(fields, "discriminator", STATEMENT, "a union");
    let mut variants = Vec::new();
    let listed = reader.require(fields, "oneOf", STATEMENT, "a union");
    if let Some(listed) = listed
        && let Some(items) = reader.items(listed.value, &listed.path, STATEMENT, "`oneOf`")
    {
        if items.len() < 2 {
            let message = "a union lists at least two variants".to_owned();
            reader.refuse(STATEMENT, listed.value.span(), &listed.path, message);
        }
        for (index, item) in items.iter().enumerate() {
            let path = listed.path.index(index);
            let variant = schema(reader, item, &path, context, false);
            if let (Some(variant), Some(discriminator)) = (&variant, &discriminator)
                && !is_open(&discriminator.value)
                && !reader.is_open(item)
            {
                refuse_unfit_variant(reader, variant, &discriminator.value);
            }
            variants.extend(variant);
        }
    }
    Union {
        variants,
        discriminator,
    }
}

/// Refuses a variant written in place that is not an object requiring the
/// discriminator as a string with exactly one `enum` value; a variant written
/// as a reference is the check component's to resolve.
fn refuse_unfit_variant(reader: &mut Reader, variant: &Located<Schema>, discriminator: &str) {
    let Schema::Shape(shape) = &variant.value else {
        return;
    };
    let object = shape
        .json_type
        .as_ref()
        .is_some_and(|t| t.value == JsonType::Object);
    let requires = shape
        .required
        .iter()
        .any(|name| name.value == discriminator);
    let tagged = shape.property(discriminator).is_some_and(|property| {
        matches!(&property.value, Schema::Shape(tag)
            if tag.json_type.as_ref().is_some_and(|t| t.value == JsonType::String)
                && tag.values.len() == 1)
    });
    if !(object && requires && tagged) {
        let message = format!(
            "a union's variant is an object type that requires `{discriminator}` as a string \
             with exactly one `enum` value"
        );
        reader.refuse(Statement::Tool002, variant.span, &variant.node, message);
    }
}

/// Reads a schema written out in the subset's keywords; `header` names keys
/// that may stand beside them, a channel schema's `kind` and `schema_version`.
fn shape(reader: &mut Reader, fields: &Fields<'_>, context: Context, header: &[&str]) -> Shape {
    let allowed: Vec<&str> = KEYWORDS.iter().chain(header).copied().collect();
    reader.only(fields, &allowed, context.statement, "a schema");
    let mut properties = Vec::new();
    let declared = fields.get("properties").and_then(|field| {
        reader.fields(field.value, &field.path, context.statement, "`properties`")
    });
    for (name, field) in declared.iter().flat_map(Fields::each) {
        let Some(name) = name else { continue };
        if let Some(schema) = schema(reader, field.value, &field.path, context, false) {
            let name = field.keyed(name.to_owned());
            properties.push(NamedSchema { name, schema });
        }
    }
    let items = fields
        .get("items")
        .and_then(|field| schema(reader, field.value, &field.path, context, false))
        .map(Box::new);
    Shape {
        json_type: reader.pick_at(fields, "type", context.statement, &JSON_TYPES),
        properties,
        required: reader.texts_at(fields, "required", context.statement),
        items,
        values: values(reader, fields, context.statement),
        description: prose_at(fields, "description"),
    }
}

/// Reads `enum`, a sequence of values.
fn values(reader: &mut Reader, fields: &Fields<'_>, statement: Statement) -> Vec<Located<Value>> {
    let Some(field) = fields.get("enum") else {
        return Vec::new();
    };
    let Some(items) = reader.items(field.value, &field.path, statement, "`enum`") else {
        return Vec::new();
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| reader.written(item, &field.path.index(index)))
        .collect()
}

fn is_union(fields: &Fields<'_>) -> bool {
    UNION.iter().any(|key| fields.has(key))
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::findings;

    /// A declaration unit's first four lines, ending in `types:`; a case's
    /// types start on line 5.
    const HEAD: &str = "kind: tool-declaration\nschema_version: 1\nunit: u\ntypes:\n";

    #[test]
    fn schema_shapes_are_refused_where_they_are_written() {
        let cases: [(&str, String, &[&str]); 5] = [
            (
                "a union of one variant",
                format!(
                    "{HEAD}  - name: W\n    schema:\n      type: object\n      properties:\n        \
                     xs: {{type: array, items: {{oneOf: [{{$type: u.A}}], discriminator: kind}}}}\n"
                ),
                &["R-TOOL-002 9:42-9:56 /types/0/schema/properties/xs/items/oneOf"],
            ),
            (
                "a reference to a name that is not a type",
                format!("{HEAD}  - {{name: W, schema: {{$type: Item}}}}\n"),
                &["R-TOOL-002 5:31-5:35 /types/0/schema/$type"],
            ),
            (
                "a type without its schema",
                format!("{HEAD}  - {{name: W}}\n"),
                &["R-TOOL-002 5:5-5:14 /types/0"],
            ),
            (
                "types beside tools",
                "kind: tool-declaration\nschema_version: 1\nunit: u\ntools: []\ntypes: []\n"
                    .to_owned(),
                &["R-TOOL-002 5:1-5:6 /types"],
            ),
            (
                "a union inside a channel schema",
                "kind: channel-schema\nschema_version: 1\nproperties:\n  \
                 x: {oneOf: [{$type: u.A}, {$type: u.B}], discriminator: k}\n"
                    .to_owned(),
                &["R-TOOL-002 4:6-4:61 /properties/x"],
            ),
        ];
        for (name, text, want) in cases {
            assert_eq!(findings(&text), want, "case: {name}");
        }
    }
}
