// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The system message of a request: the profile's prompt, how a call is
//! written, and the tools the model may choose (srd024-the-tool-kinds R7.4).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::check::body;
use crate::model::{Located, Tool, TypeDecl, TypeRef};

use super::super::json::{self, Value};

/// How a call is written, in the words of the response profile `qwen`.
const FORM: &str = "\n\n\n\n## Available Tools\n\n\
IMPORTANT: Every response must be exactly one tool call. Wrap it in [tool_call] / [/tool_call] \
tags. Call one tool at a time. Do not include any other text. The format is:\n\n\
[tool_call]\n{\"tool\": \"<tool_name>\", \"parameters\": {<parameters>}}\n[/tool_call]\n\n\
When you have completed the task, call the done tool:\n\n\
[tool_call]\n{\"tool\": \"done\", \"parameters\": {\"summary\": \
\"<brief summary of what you did>\"}}\n[/tool_call]\n\n\
The available tools and their parameter schemas are listed below.";

/// The key of a schema that names a type.
const REFERENCE: &str = "$type";
/// How deep types may name each other before they name themselves.
const DEPTH: usize = 64;

/// Returns the system message that has `prompt` and the part of each tool. A
/// model without a tool to choose is told only the prompt, without the newlines
/// at its end.
pub(super) fn system<'p>(prompt: &str, parts: impl IntoIterator<Item = &'p str>) -> String {
    let mut parts = parts.into_iter().peekable();
    if parts.peek().is_none() {
        return prompt.trim_end_matches('\n').to_owned();
    }
    let mut out = format!("{prompt}{FORM}");
    out.extend(parts);
    out
}

/// Returns the part of the message for one tool, or `None` when the type of its
/// input is none that a model can be shown.
pub(super) fn part(tool: &Tool, types: &BTreeMap<String, Located<TypeDecl>>) -> Option<String> {
    let input = tool.signature.as_ref()?.value.input.as_ref()?;
    let schema = match body(&input.value) {
        Some(body) => Types { types }.named(body, &BTreeMap::new(), 0)?,
        None => empty(),
    };
    let description = tool.description.as_ref();
    let description = description.map_or("", |text| text.value.as_str());
    let name = &tool.name.value;
    let mut out = format!("\n\n### {name}\n{description}\n\n```json\n");
    write(&mut out, &schema, 0);
    out.push_str("\n```");
    Some(out)
}

/// The schema of a message that carries nothing.
fn empty() -> Value {
    serde_json::json!({"type": "object", "properties": {}})
}

/// The types of an agent, each as its unit writes it.
struct Types<'t> {
    types: &'t BTreeMap<String, Located<TypeDecl>>,
}

impl Types<'_> {
    /// Returns the schema a type expression names, with the types that it names
    /// itself put in. `bound` are the arguments of the type it stands in.
    fn named(&self, name: &TypeRef, bound: &BTreeMap<&str, Value>, depth: usize) -> Option<Value> {
        let (name, args) = match name {
            TypeRef::Parameter(name) => return bound.get(name.as_str()).cloned(),
            TypeRef::Named { name, args } => (name, args),
        };
        match name.as_str() {
            "builtin.Text" => return Some(serde_json::json!({"type": "string"})),
            "builtin.Empty" => return Some(empty()),
            "builtin.Object" => {
                let open = "A value whose shape another party decides; paths into it are not \
                            checked.";
                return Some(serde_json::json!({"description": open}));
            }
            _ if depth == DEPTH => return None,
            _ => {}
        }
        let declared = &self.types.get(name)?.value;
        let args = args.iter().map(|arg| self.named(arg, bound, depth + 1));
        let names = declared.params.iter().map(|name| name.value.as_str());
        let bound = names.zip(args);
        let bound: Option<_> = bound.map(|(name, arg)| Some((name, arg?))).collect();
        let written = json::declared(&declared.written.as_ref()?.value);
        self.filled(&written, &bound?, depth + 1)
    }

    /// Puts the types that `schema` names in their places, at any depth.
    fn filled(&self, schema: &Value, bound: &BTreeMap<&str, Value>, depth: usize) -> Option<Value> {
        match schema {
            Value::Object(fields) => {
                if let Some(name) = fields.get(REFERENCE).and_then(Value::as_str) {
                    return self.named(&TypeRef::parse(name)?, bound, depth);
                }
                let fields = fields.iter();
                fields
                    .map(|(name, field)| Some((name.clone(), self.filled(field, bound, depth)?)))
                    .collect()
            }
            Value::Array(items) => {
                let items = items.iter();
                items.map(|item| self.filled(item, bound, depth)).collect()
            }
            value => Some(value.clone()),
        }
    }
}

/// Writes a value over several lines, each level two spaces further in, with
/// the names of an object sorted.
fn write(out: &mut String, value: &Value, level: usize) {
    let line = |out: &mut String, level| {
        // Writing to a String cannot fail.
        let _ = write!(out, "\n{:1$}", "", 2 * level);
    };
    match value {
        Value::Array(items) if !items.is_empty() => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                out.push_str(if index > 0 { "," } else { "" });
                line(out, level + 1);
                self::write(out, item, level + 1);
            }
            line(out, level);
            out.push(']');
        }
        Value::Object(fields) if !fields.is_empty() => {
            let fields: BTreeMap<_, _> = fields.iter().collect();
            out.push('{');
            for (index, (name, field)) in fields.into_iter().enumerate() {
                out.push_str(if index > 0 { "," } else { "" });
                line(out, level + 1);
                out.push_str(&json::quoted(name));
                out.push_str(": ");
                self::write(out, field, level + 1);
            }
            line(out, level);
            out.push('}');
        }
        value => out.push_str(&json::exact(value)),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::part;
    use crate::model::{Body, map};

    /// Returns the schema in the part of a tool whose input has the type
    /// `types.<name>`.
    fn shown(name: &str) -> Option<String> {
        let unit = format!(
            "kind: tool-declaration\nschema_version: 1\nunit: types\ntypes:\n  \
             - {{name: Self, schema: {{type: object, properties: {{me: {{$type: types.Self}}}}}}}}\n  \
             - {{name: Pair, params: [A, B], schema: {{type: array, items: {{oneOf: [{{$type: $A}}, {{$type: types.One<$B>}}]}}}}}}\n  \
             - {{name: One, params: [B], schema: {{minItems: 1, of: {{$type: $B}}}}}}\n  \
             - {{name: Both, schema: {{$type: 'types.Pair<builtin.Text, types.None>'}}}}\n  \
             - {{name: None, schema: {{}}}}\n  \
             - {{name: Lost, schema: {{$type: types.Nothing}}}}\n\
             tools:\n  - {{name: a, type: exec, binary: a, signature: {{input: builtin.Message<types.{name}>}}}}\n"
        );
        let (document, _) = map("u.yaml", &unit).into_parts();
        let Some(Body::Declarations(unit)) = document.map(|document| document.body) else {
            panic!("the text is no unit");
        };
        let types = unit.types.iter().map(|declared| {
            let name = format!("types.{}", declared.value.name.value);
            (name, declared.clone())
        });
        let part = part(&unit.tools[0].value, &types.collect::<BTreeMap<_, _>>())?;
        let schema = part.strip_prefix("\n\n### a\n\n\n```json\n")?;
        Some(schema.strip_suffix("\n```")?.to_owned())
    }

    #[test]
    fn a_type_is_shown_with_those_it_names_in_their_places() {
        let want = "{
  \"items\": {
    \"oneOf\": [
      {
        \"type\": \"string\"
      },
      {
        \"minItems\": 1,
        \"of\": {}
      }
    ]
  },
  \"type\": \"array\"
}";
        assert_eq!(shown("Both").as_deref(), Some(want));
    }

    #[test]
    fn a_type_that_never_ends_or_is_not_there_is_not_shown() {
        assert_eq!(shown("Self"), None);
        assert_eq!(shown("Lost"), None);
        assert_eq!(shown("Nothing"), None);
    }
}
