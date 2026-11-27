// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! A tool's signature: its input message and the message each signal it
//! emits carries (the shape of R-TOOL-001).
//!
//! A type is read as written, a name with its type arguments, and refused
//! here only for what its text alone decides: a name not of the form
//! `<unit>.<Name>`, a message that is not `builtin.Message`, and a type
//! argument that is itself a bound generic. Whether a named type exists and
//! takes as many arguments as it is given needs the closure's declarations,
//! and is the check component's (R-TOOL-001's unknown type and arity).

use std::fmt;

use crate::finding::{NodePath, Statement};
use crate::syntax::Node;

use super::located::Located;
use super::read::{Fields, Reader};

/// The one message type.
const MESSAGE: &str = "builtin.Message";

/// The one generic a message's type argument may bind (R-TOOL-011).
const APPROVED: &str = "builtin.Approved";

/// How deep a type expression may nest, bounding the parse of a long text.
const MAX_DEPTH: usize = 8;

/// A tool's signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    /// The message the tool takes.
    pub input: Option<Located<TypeRef>>,
    /// Each signal the tool can raise, with the message it carries.
    pub emits: Vec<Located<Emit>>,
}

/// One entry of a signature's `emits`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emit {
    /// The signal raised.
    pub signal: Located<String>,
    /// The message it carries.
    pub message: Option<Located<TypeRef>>,
}

/// A type as written: a parameter, or a name with its type arguments.
#[derive(Clone, PartialEq, Eq)]
pub enum TypeRef {
    /// A type parameter, `$T`, by its name without the `$`.
    Parameter(String),
    /// A named type, `<unit>.<Name>` or `builtin.<Name>`, and its arguments.
    Named {
        /// The qualified name.
        name: String,
        /// The type arguments, empty for a type used without them.
        args: Vec<TypeRef>,
    },
}

impl TypeRef {
    /// Parses a type expression, or returns `None` when `text` is not one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (parsed, rest) = parse_type(text, 0)?;
        rest.trim().is_empty().then_some(parsed)
    }
}

/// Reads a tool's `signature`, which every tool of a declaration unit
/// carries; only a REST word, in a REST unit, may leave it out (R-TOOL-001).
pub(super) fn read(reader: &mut Reader, tool: &Fields<'_>) -> Option<Located<Signature>> {
    const STATEMENT: Statement = Statement::Tool001;
    reader.forbid(
        tool,
        "parameters",
        STATEMENT,
        "the input message types a tool's input",
    );
    let field = reader.require(tool, "signature", STATEMENT, "a tool of a declaration unit")?;
    let signature = reader.fields(field.value, &field.path, STATEMENT, "`signature`")?;
    reader.forbid(
        &signature,
        "output",
        STATEMENT,
        "the emitted messages type the output",
    );
    reader.forbid(
        &signature,
        "parameters",
        STATEMENT,
        "the input message types the input",
    );
    let input = reader
        .require(&signature, "input", STATEMENT, "a signature")
        .and_then(|field| message(reader, field.value, &field.path, "`input`"));
    let emits = emits(reader, &signature);
    let signature = Signature { input, emits };
    Some(Located::new(signature, field.value.span(), field.path))
}

fn emits(reader: &mut Reader, signature: &Fields<'_>) -> Vec<Located<Emit>> {
    const STATEMENT: Statement = Statement::Tool001;
    let Some(field) = reader.require(signature, "emits", STATEMENT, "a signature") else {
        return Vec::new();
    };
    let Some(items) = reader.items(field.value, &field.path, STATEMENT, "`emits`") else {
        return Vec::new();
    };
    let mut emits = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let path = field.path.index(index);
        let Some(entry) = reader.fields(item, &path, STATEMENT, "an entry of `emits`") else {
            continue;
        };
        let signal = reader.required_text(&entry, "signal", STATEMENT, "an entry of `emits`");
        let message = reader
            .require(&entry, "message", STATEMENT, "an entry of `emits`")
            .and_then(|field| message(reader, field.value, &field.path, "`message`"));
        if let Some(signal) = signal {
            emits.push(Located::new(Emit { signal, message }, item.span(), path));
        }
    }
    emits
}

/// Reads a message type, `builtin.Message` or `builtin.Message<T>`.
fn message(
    reader: &mut Reader,
    node: &Node,
    path: &NodePath,
    what: &str,
) -> Option<Located<TypeRef>> {
    const STATEMENT: Statement = Statement::Tool001;
    let text = reader.text(node, path, STATEMENT, what)?;
    let Some(parsed) = TypeRef::parse(&text.value) else {
        let message = format!(
            "{what} is `{}`, not a type: a type is `<unit>.<Name>`, `builtin.<Name>`, or a parameter `$T`",
            text.value
        );
        reader.refuse(STATEMENT, text.span, &text.node, message);
        return None;
    };
    if let Some(problem) = message_problem(&parsed) {
        let message = format!("{what} is `{parsed}`: {problem}");
        reader.refuse(STATEMENT, text.span, &text.node, message);
    }
    Some(Located::new(parsed, text.span, text.node))
}

/// Says what keeps a type from being a message, if anything does.
fn message_problem(message: &TypeRef) -> Option<&'static str> {
    let TypeRef::Named { name, args } = message else {
        return Some("a message is `builtin.Message<T>`, not a bare parameter");
    };
    if name != MESSAGE {
        return Some("the one message type is `builtin.Message<T>`");
    }
    match args.as_slice() {
        [] | [TypeRef::Parameter(_)] => None,
        [TypeRef::Named { name, args }] if name == APPROVED => match args.as_slice() {
            [TypeRef::Named { args, .. }] if args.is_empty() => None,
            _ => Some("`builtin.Approved` takes one concrete type"),
        },
        [TypeRef::Named { args, .. }] if args.is_empty() => None,
        [_] => Some("its type argument is itself a bound generic, and binding goes one level deep"),
        _ => Some("`builtin.Message` takes one type argument"),
    }
}

/// Parses one type from the start of `text`, returning it and what follows.
fn parse_type(text: &str, depth: usize) -> Option<(TypeRef, &str)> {
    if depth > MAX_DEPTH {
        return None;
    }
    let text = text.trim_start();
    if let Some(rest) = text.strip_prefix('$') {
        let end = rest.find(|c: char| !is_name_char(c)).unwrap_or(rest.len());
        return (end > 0).then(|| (TypeRef::Parameter(rest[..end].to_owned()), &rest[end..]));
    }
    let end = text
        .find(|c: char| !is_name_char(c) && c != '.')
        .unwrap_or(text.len());
    let name = &text[..end];
    let (unit, local) = name.split_once('.')?;
    if unit.is_empty() || local.is_empty() || local.contains('.') {
        return None;
    }
    let mut rest = &text[end..];
    let mut args = Vec::new();
    if let Some(inner) = rest.strip_prefix('<') {
        rest = inner;
        loop {
            let (arg, after) = parse_type(rest, depth + 1)?;
            args.push(arg);
            let after = after.trim_start();
            if let Some(next) = after.strip_prefix(',') {
                rest = next;
            } else {
                rest = after.strip_prefix('>')?;
                break;
            }
        }
    }
    let named = TypeRef::Named {
        name: name.to_owned(),
        args,
    };
    Some((named, rest))
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// Writes the type as it is written in a document.
impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parameter(name) => write!(f, "${name}"),
            Self::Named { name, args } if args.is_empty() => f.write_str(name),
            Self::Named { name, args } => {
                write!(f, "{name}<")?;
                for (index, arg) in args.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{arg}")?;
                }
                f.write_str(">")
            }
        }
    }
}

impl fmt::Debug for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_parse_and_messages_take_one_level_of_binding() {
        struct Case {
            text: &'static str,
            problem: Option<&'static str>,
        }
        let cases = [
            Case {
                text: "builtin.Message",
                problem: None,
            },
            Case {
                text: "builtin.Message<$T>",
                problem: None,
            },
            Case {
                text: "builtin.Message<typed-example-types.Item>",
                problem: None,
            },
            Case {
                text: "builtin.Message<builtin.Approved<a.Plan>>",
                problem: None,
            },
            Case {
                text: "builtin.Message<a.Batch<a.Item>>",
                problem: Some(
                    "its type argument is itself a bound generic, and binding goes one level deep",
                ),
            },
            Case {
                text: "builtin.Message<builtin.Approved<$T>>",
                problem: Some("`builtin.Approved` takes one concrete type"),
            },
            Case {
                text: "a.Item",
                problem: Some("the one message type is `builtin.Message<T>`"),
            },
            Case {
                text: "builtin.Message<a.K, a.V>",
                problem: Some("`builtin.Message` takes one type argument"),
            },
        ];
        for case in cases {
            let parsed = TypeRef::parse(case.text).expect("a type");
            assert_eq!(parsed.to_string(), case.text, "round trip: {}", case.text);
            assert_eq!(
                message_problem(&parsed),
                case.problem,
                "case: {}",
                case.text
            );
        }
        for text in [
            "Text",
            "builtin.Message<",
            "a.b.C",
            "$",
            "a.B>",
            "builtin.Message<a.B",
        ] {
            assert!(TypeRef::parse(text).is_none(), "refuses {text:?}");
        }
        let deep = format!("{}a.B{}", "a.B<".repeat(50), ">".repeat(50));
        assert!(
            TypeRef::parse(&deep).is_none(),
            "refuses nesting past the bound"
        );
    }
}
