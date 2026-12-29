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

//! Parameters bound: the values an entry's arguments and a document's
//! defaults give its parameters, and the document written with them
//! (R-MACH-008, R-MODEL-005).
//!
//! Binding rewrites the document's tree, not its model, and the same readers
//! read the result. What a value makes wrong is therefore refused as it would
//! be had a person written it, at the node that holds the reference, and
//! nothing wrong can enter through a parameter unread.

use std::collections::BTreeMap;

use crate::finding::{Finding, Statement};
use crate::syntax::{Content, Node, Scalar, ScalarStyle};

use super::located::{Located, ScalarKind, Value};
use super::parameter::{Argument, Param, Piece, is_open, pieces, reference};

/// The parameter type that keeps its value as text.
const TEXT_TYPE: &str = "string";

/// The keyname that declares parameters; a bound document declares none.
const PARAMS: &str = "params";

/// The parameter types whose value is not text, each with the kinds of scalar
/// its value may be.
const SCALAR_TYPES: [(&str, &[ScalarKind]); 3] = [
    ("integer", &[ScalarKind::Integer]),
    ("number", &[ScalarKind::Integer, ScalarKind::Float]),
    ("boolean", &[ScalarKind::Boolean]),
];

/// The values a document's parameters take at one place it is used: what
/// R-MODEL-005 says an entry binds, decided here once for the model's
/// composition and the check of it.
#[derive(Debug, Default)]
pub(crate) struct Values {
    bound: BTreeMap<String, Scalar>,
    /// Each argument that names no parameter of the document.
    pub(crate) unknown: Vec<Located<String>>,
    /// Each parameter nothing binds.
    pub(crate) unbound: Vec<Located<String>>,
    /// Each value its parameter cannot take.
    pub(super) findings: Vec<Finding>,
}

impl Values {
    /// Binds each parameter to the argument that names it, or else to its
    /// default. An argument may itself reference a parameter of the document
    /// that passes it (R-MODEL-005).
    pub(crate) fn new(params: &[Located<Param>], args: &[Argument]) -> Self {
        let mut values = Self::default();
        for param in params {
            let param = &param.value;
            let name = &param.name;
            let argument = args.iter().find(|arg| arg.name.value == name.value);
            let Some(value) = argument.map(|arg| &arg.value).or(param.default.as_ref()) else {
                values.unbound.push(name.clone());
                continue;
            };
            let value_type = param.value_type.as_ref().map(|t| t.value.as_str());
            match taken(value, value_type) {
                Ok(scalar) => {
                    values.bound.insert(name.value.clone(), scalar);
                }
                Err(problem) => {
                    let message = format!("the parameter `{}` {problem}", name.value);
                    values
                        .findings
                        .push(value.finding(Statement::Mach008, message));
                }
            }
        }
        let known = |arg: &&Argument| {
            params
                .iter()
                .any(|param| param.value.name.value == arg.name.value)
        };
        values.unknown = args
            .iter()
            .filter(|arg| !known(arg))
            .map(|arg| arg.name.clone())
            .collect();
        values
    }

    /// Says why a reference to the parameter `name` is left after binding, or
    /// `None` when that is refused already: the document declares no such
    /// parameter, or the value bound to it is none it can take.
    pub(super) fn why_left(&self, name: &str) -> Option<&'static str> {
        if self.unbound.iter().any(|param| param.value == name) {
            return Some("nothing binds the parameter here, and it has no default");
        }
        self.bound
            .contains_key(name)
            .then_some("the value that stands for it is itself a reference")
    }

    /// Returns the document `root` roots with each bound parameter's value in
    /// its references' place, declaring no parameter of its own.
    pub(super) fn bind(&self, root: &Node) -> Node {
        let bound = root.with_scalars(&|scalar| self.substituted(scalar));
        let Content::Mapping(entries) = bound.content() else {
            return bound;
        };
        let entries = entries
            .iter()
            .filter(|entry| super::read::key_text(entry.key()) != Some(PARAMS))
            .cloned()
            .collect();
        let content = Content::Mapping(entries);
        Node::new(
            bound.span(),
            bound.anchor().cloned(),
            bound.tag().cloned(),
            content,
        )
    }

    /// Returns what a scalar becomes: the parameter's value, of its type,
    /// where the scalar is one reference, and text where it holds one.
    fn substituted(&self, scalar: &Scalar) -> Option<Scalar> {
        if !is_open(scalar.text()) {
            return None;
        }
        let pieces: Vec<Piece<'_>> = pieces(scalar.text()).collect();
        if let [Piece::Reference(name)] = pieces.as_slice() {
            return self.bound.get(*name).cloned();
        }
        let mut text = String::new();
        for piece in pieces {
            match piece {
                Piece::Text(piece) => text.push_str(piece),
                Piece::Reference(name) => match self.bound.get(name) {
                    Some(value) => text.push_str(value.text()),
                    None => text.push_str(&reference(name)),
                },
            }
        }
        Some(Scalar::new(text, ScalarStyle::DoubleQuoted))
    }
}

/// Returns the scalar a parameter of `value_type` takes from `value`, or what
/// keeps it from taking one: substitution fills a scalar and gives it the
/// parameter's type, so no argument adds structure (R-MACH-008).
fn taken(value: &Located<Value>, value_type: Option<&str>) -> Result<Scalar, String> {
    let Value::Scalar(scalar) = &value.value else {
        return Err("takes a scalar, and this value is none".to_owned());
    };
    let text = scalar.text.clone();
    let expected = SCALAR_TYPES
        .iter()
        .find(|(name, _)| Some(*name) == value_type);
    if let Some((name, kinds)) = expected {
        if !is_open(&text) && !kinds.contains(&ScalarKind::of_plain(&text)) {
            return Err(format!("is of type `{name}`, and `{text}` is not"));
        }
        return Ok(Scalar::new(text, ScalarStyle::Plain));
    }
    let is_text = value_type == Some(TEXT_TYPE) || scalar.kind == ScalarKind::Text;
    let style = if is_text {
        ScalarStyle::DoubleQuoted
    } else {
        ScalarStyle::Plain
    };
    Ok(Scalar::new(text, style))
}

#[cfg(test)]
mod tests {
    use super::super::document::{Body, map};
    use super::super::set::gather;
    use super::super::tests_support::{SIGNATURE, assembled, refused};
    use super::super::tool::ToolKind;
    use super::*;

    /// Returns the parameters `text`, a flow sequence, declares.
    fn params(text: &str) -> Vec<Located<Param>> {
        let unit = format!(
            "kind: tool-declaration\nschema_version: 1\nunit: u\nparams: {text}\ntools: []\n"
        );
        let body = map("u.yaml", &unit).into_parts().0.map(|unit| unit.body);
        body.map_or_else(Vec::new, |body| body.params().to_vec())
    }

    #[test]
    fn a_parameter_without_an_argument_takes_its_default() {
        let params = params("[{name: a}, {name: b, default: x}]");
        let values = Values::new(&params, &[]);
        let unbound: Vec<&str> = values.unbound.iter().map(|p| p.value.as_str()).collect();
        assert_eq!(unbound, ["a"]);
        assert_eq!(values.bound["b"].text(), "x");
        assert!(values.why_left("a").is_some(), "nothing binds it");
        assert!(values.why_left("z").is_none(), "refused where it stands");
    }

    /// A fragment whose one exec tool is `body`, with the parameter `p` of
    /// type `value_type`.
    fn fragment(value_type: &str, body: &str) -> String {
        format!(
            "kind: tool-declaration\nschema_version: 1\nunit: f\n\
             params: [{{name: p, type: {value_type}}}]\ntools:\n  - {{name: t, binary: b, {SIGNATURE}, {body}}}\n"
        )
    }

    #[test]
    fn a_value_takes_its_parameters_type_and_fills_only_the_scalar() {
        let scalar = |text: &str, kind: ScalarKind| {
            let text = text.to_owned();
            Ok(Value::Scalar(super::super::located::Scalar { text, kind }))
        };
        let cases = [
            (
                "integer",
                "20",
                "$param(p)",
                scalar("20", ScalarKind::Integer),
            ),
            ("string", "20", "$param(p)", scalar("20", ScalarKind::Text)),
            (
                "boolean",
                "true",
                "$param(p)",
                scalar("true", ScalarKind::Boolean),
            ),
            (
                "integer",
                "20",
                "n$param(p)n",
                scalar("n20n", ScalarKind::Text),
            ),
            (
                "string",
                "\"a: [b]\"",
                "$param(p)",
                scalar("a: [b]", ScalarKind::Text),
            ),
            ("integer", "many", "$param(p)", Err("/expand/0/args/p")),
            ("boolean", "1", "$param(p)", Err("/expand/0/args/p")),
            ("string", "[a]", "$param(p)", Err("/expand/0/args/p")),
        ];
        for (value_type, argument, written, want) in cases {
            let unit = format!(
                "kind: tool-declaration\nschema_version: 1\nunit: u\ntools: []\n\
                 expand: [{{fragment: f.yaml, args: {{p: {argument}}}}}]\n"
            );
            let fragment = fragment(value_type, &format!("output_cap: {written}"));
            let set = gather("u.yaml", &[("u.yaml", &unit), ("f.yaml", &fragment)]);
            let case = format!("{written} with {argument} as {value_type}");
            let findings = refused(&set);
            match want {
                Ok(value) => {
                    let Body::Declarations(unit) = assembled(&set, "u.yaml") else {
                        panic!("case: {case}");
                    };
                    let Some(ToolKind::Exec(exec)) = &unit.tools[0].value.kind else {
                        panic!("case: {case}");
                    };
                    let cap = exec.output_cap.as_ref().map(|cap| &cap.value);
                    assert_eq!(cap, Some(&value), "case: {case}");
                }
                Err(node) => {
                    let refusal = format!("R-MACH-008 u.yaml 5:39 {node}");
                    assert_eq!(findings, [refusal], "case: {case}");
                }
            }
        }
    }

    #[test]
    fn what_a_value_makes_wrong_is_refused_where_the_reference_stands() {
        let unit = "kind: tool-declaration\nschema_version: 1\nunit: u\ntools: []\n\
                    expand: [{fragment: f.yaml, args: {p: sideways}}]\n";
        let fragment = fragment("string", "visibility: $param(p)");
        let set = gather("u.yaml", &[("u.yaml", unit), ("f.yaml", &fragment)]);
        assert_eq!(
            refused(&set),
            ["R-TOOL-006 f.yaml 6:130 /tools/0/visibility"]
        );
    }
}
