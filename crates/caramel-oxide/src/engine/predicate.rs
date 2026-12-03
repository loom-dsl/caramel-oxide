// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `value_predicate`: compares two operands and raises one of two signals
//! (srd024-the-tool-kinds R2). The core decides it with no effect.

use std::cmp::Ordering;

use thiserror::Error;

use super::json::{self, Value};
use super::log::StepLog;
use super::selector::{ReadError, Selector};

/// Why a predicate's `config` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PredicateConfigError {
    /// A field the predicate needs is missing or is no text.
    #[error("config field {0:?} must be a text")]
    Field(&'static str),
    /// The operator is outside the closed set.
    #[error("unknown operator {0:?}; the operator set is closed")]
    Operator(String),
    /// The operand type is neither `string` nor `number`.
    #[error("unknown operand_type {0:?}, want string or number")]
    OperandType(String),
    /// A comparison has no right operand.
    #[error("operator {0:?} needs a right operand")]
    NoRight(String),
}

/// Why a predicate could not decide; its text is the step's output.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
enum PredicateError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error("{side} operand: {value} is not a number")]
    NotNumber { side: &'static str, value: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operator {
    Eq,
    Ne,
    Lt,
    Gt,
    Lte,
    Gte,
    Empty,
    NonEmpty,
}

impl Operator {
    const ALL: [(&'static str, Self); 8] = [
        ("eq", Self::Eq),
        ("ne", Self::Ne),
        ("lt", Self::Lt),
        ("gt", Self::Gt),
        ("lte", Self::Lte),
        ("gte", Self::Gte),
        ("empty", Self::Empty),
        ("non_empty", Self::NonEmpty),
    ];

    /// Says whether the operator looks at the left operand alone.
    fn is_unary(self) -> bool {
        matches!(self, Self::Empty | Self::NonEmpty)
    }

    /// Says whether a comparison with `order` holds. Operands that have no
    /// order, as a NaN has none, are only unequal.
    fn holds(self, order: Option<Ordering>) -> bool {
        match self {
            Self::Eq => order == Some(Ordering::Equal),
            Self::Ne => order != Some(Ordering::Equal),
            Self::Lt => order == Some(Ordering::Less),
            Self::Gt => order == Some(Ordering::Greater),
            Self::Lte => matches!(order, Some(Ordering::Less | Ordering::Equal)),
            Self::Gte => matches!(order, Some(Ordering::Greater | Ordering::Equal)),
            Self::Empty | Self::NonEmpty => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OperandType {
    Text,
    Number,
}

/// An operand: a selector that is read, or a text that stands for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Operand {
    Read(Selector),
    Literal(String),
}

impl Operand {
    fn new(text: &str) -> Self {
        Selector::parse(text).map_or_else(|| Self::Literal(text.to_owned()), Self::Read)
    }

    fn value(&self, log: &StepLog) -> Result<Value, ReadError> {
        match self {
            Self::Read(selector) => selector.read(log),
            Self::Literal(text) => Ok(Value::String(text.clone())),
        }
    }
}

/// How a step the core decides by itself ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decided {
    /// The signal it raised, or `None` for `CommandError`.
    pub signal: Option<String>,
    /// Its output, which is the reason for a `CommandError`.
    pub output: String,
}

/// A `value_predicate` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Predicate {
    tool: String,
    left: Operand,
    operator: Operator,
    operator_name: &'static str,
    right: Option<Operand>,
    operand_type: OperandType,
    satisfied: String,
    unsatisfied: String,
}

impl Predicate {
    /// Creates the predicate that `config` of the tool named `tool` declares.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(tool: &str, config: &Value) -> Result<Self, PredicateConfigError> {
        let name = text(config, "op")?;
        let Some((operator_name, operator)) = Operator::ALL.into_iter().find(|(n, _)| *n == name)
        else {
            return Err(PredicateConfigError::Operator(name.to_owned()));
        };
        let operand_type = match config.get("operand_type") {
            None => OperandType::Number,
            Some(_) => match text(config, "operand_type")? {
                "string" => OperandType::Text,
                "number" => OperandType::Number,
                other => return Err(PredicateConfigError::OperandType(other.to_owned())),
            },
        };
        // A right operand may be written as a number; the comparison reads it
        // as the text agent-kernel reports.
        let right = config
            .get("right")
            .map(json::plain)
            .filter(|t| !t.is_empty());
        if right.is_none() && !operator.is_unary() {
            return Err(PredicateConfigError::NoRight(name.to_owned()));
        }
        Ok(Self {
            tool: tool.to_owned(),
            left: Operand::new(text(config, "left")?),
            operator,
            operator_name,
            right: right
                .filter(|_| !operator.is_unary())
                .map(|t| Operand::new(&t)),
            operand_type,
            satisfied: text(config, "satisfied")?.to_owned(),
            unsatisfied: text(config, "unsatisfied")?.to_owned(),
        })
    }

    /// Decides the step over the steps of `log`.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        match self.compare(log) {
            Ok((held, output)) => Decided {
                signal: Some(
                    if held {
                        &self.satisfied
                    } else {
                        &self.unsatisfied
                    }
                    .clone(),
                ),
                output,
            },
            Err(error) => Decided {
                signal: None,
                output: format!("{}: {error}", self.tool),
            },
        }
    }

    fn compare(&self, log: &StepLog) -> Result<(bool, String), PredicateError> {
        let left = self.left.value(log)?;
        let right = match &self.right {
            Some(operand) => Some(operand.value(log)?),
            None => None,
        };
        let held = match (&right, self.operand_type) {
            (None, _) => is_empty(&left) == (self.operator == Operator::Empty),
            (Some(right), OperandType::Text) => self
                .operator
                .holds(Some(decimal(&left).cmp(&decimal(right)))),
            (Some(right), OperandType::Number) => {
                let (left, right) = (float("left", &left)?, float("right", right)?);
                self.operator.holds(left.partial_cmp(&right))
            }
        };
        Ok((held, self.output(held, &left, right.as_ref())))
    }

    fn output(&self, held: bool, left: &Value, right: Option<&Value>) -> String {
        let operand_type = match self.operand_type {
            OperandType::Text => "string",
            OperandType::Number => "number",
        };
        let mut fields = serde_json::Map::new();
        fields.insert("held".to_owned(), held.into());
        fields.insert("left".to_owned(), left.clone());
        fields.insert("op".to_owned(), self.operator_name.into());
        fields.insert("operand_type".to_owned(), operand_type.into());
        if let Some(right) = right {
            fields.insert("right".to_owned(), right.clone());
        }
        json::json(&Value::Object(fields))
    }
}

fn text<'a>(config: &'a Value, field: &'static str) -> Result<&'a str, PredicateConfigError> {
    config
        .get(field)
        .and_then(Value::as_str)
        .ok_or(PredicateConfigError::Field(field))
}

/// Says whether `value` is null, or a text, an array, or an object with nothing
/// in it.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    }
}

/// Writes an operand as text, a number in decimal digits and no exponent.
fn decimal(value: &Value) -> String {
    match value {
        Value::Number(number) => json::float(number).to_string(),
        Value::Null | Value::Bool(_) | Value::String(_) | Value::Array(_) | Value::Object(_) => {
            json::plain(value)
        }
    }
}

fn float(side: &'static str, value: &Value) -> Result<f64, PredicateError> {
    let number = match value {
        Value::Number(number) => Some(json::float(number)),
        Value::String(text) => text.parse().ok(),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => None,
    };
    number.ok_or_else(|| PredicateError::NotNumber {
        side,
        value: json::json(value),
    })
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::super::log::StepLog;
    use super::{Predicate, PredicateConfigError};

    /// The request agent-kernel v0.20261127.0 was probed with.
    const REQUEST: &str = r#"{"s": "str", "n": 3, "f": 1.5, "t": true, "bf": false, "z": null,
        "a": [], "a1": ["x"], "o": {}, "e": "", "sp": " ", "n60": "6.0", "big": 1e21}"#;

    fn predicate(left: &str, op: &str, right: Option<&str>, ty: &str) -> Predicate {
        let right = right.map_or(String::new(), |r| {
            format!(r#""right": {},"#, json::quoted(r))
        });
        let config = format!(
            r#"{{"left": "{left}", "op": "{op}", {right} "operand_type": "{ty}",
                "satisfied": "Yes", "unsatisfied": "No"}}"#
        );
        Predicate::new("p", &json::parse(&config).expect("a config")).expect("a predicate")
    }

    fn signal(field: &str, op: &str, right: Option<&str>, ty: &str) -> String {
        let decided = predicate(&format!("$from(seed).{field}"), op, right, ty)
            .decide(&StepLog::new(Some(REQUEST)));
        decided.signal.unwrap_or(decided.output)
    }

    #[test]
    fn empty_holds_for_what_has_nothing_in_it() {
        for (field, want) in [
            ("s", "No"),
            ("e", "Yes"),
            ("sp", "No"),
            ("z", "Yes"),
            ("a", "Yes"),
            ("a1", "No"),
            ("o", "Yes"),
            ("bf", "No"),
            ("n", "No"),
        ] {
            assert_eq!(signal(field, "empty", None, "string"), want, "{field}");
            let opposite = if want == "Yes" { "No" } else { "Yes" };
            assert_eq!(
                signal(field, "non_empty", None, "number"),
                opposite,
                "{field}"
            );
        }
    }

    #[test]
    fn texts_are_compared_whole_and_numbers_in_decimal_digits() {
        for (field, op, right, want) in [
            ("s", "eq", "str", "Yes"),
            ("s", "eq", "STR", "No"),
            ("s", "ne", "q", "Yes"),
            ("t", "eq", "true", "Yes"),
            ("bf", "eq", "false", "Yes"),
            ("n", "eq", "3", "Yes"),
            ("n", "eq", "3.0", "No"),
            ("z", "eq", "null", "No"),
            ("z", "eq", "$from(seed).e", "Yes"),
            ("big", "eq", "1e+21", "No"),
            ("s", "gt", "a", "Yes"),
        ] {
            assert_eq!(
                signal(field, op, Some(right), "string"),
                want,
                "{field} {op} {right}"
            );
        }
    }

    #[test]
    fn numbers_are_compared_as_numbers_and_a_text_may_be_one() {
        for (field, op, right, want) in [
            ("n", "gt", "2", "Yes"),
            ("n", "gt", "3", "No"),
            ("n", "lte", "3", "Yes"),
            ("n", "gte", "4", "No"),
            ("n60", "eq", "6", "Yes"),
            ("n", "lt", "$from(seed).n60", "Yes"),
            ("s", "gt", "1", r#"p: left operand: "str" is not a number"#),
            ("z", "gt", "0", "p: left operand: null is not a number"),
            ("t", "gt", "0", "p: left operand: true is not a number"),
            ("e", "gt", "0", r#"p: left operand: "" is not a number"#),
        ] {
            assert_eq!(
                signal(field, op, Some(right), "number"),
                want,
                "{field} {op} {right}"
            );
        }
    }

    #[test]
    fn a_missing_operand_is_a_command_error_for_every_operator() {
        let want = r#"p: selector "$from(seed).no": path "no" not found in step "seed" output"#;
        for (op, right) in [("empty", None), ("non_empty", None), ("eq", Some("x"))] {
            assert_eq!(signal("no", op, right, "string"), want, "{op}");
        }
    }

    #[test]
    fn the_output_holds_the_comparison_with_its_operands() {
        let log = StepLog::new(Some(REQUEST));
        let decided = predicate("$from(seed).n", "gt", Some("2"), "number").decide(&log);
        assert_eq!(
            decided.output,
            r#"{"held":true,"left":3,"op":"gt","operand_type":"number","right":"2"}"#
        );
        let decided = predicate("$from(seed).s", "empty", None, "string").decide(&log);
        assert_eq!(
            decided.output,
            r#"{"held":false,"left":"str","op":"empty","operand_type":"string"}"#
        );
    }

    #[test]
    fn a_config_outside_the_operators_is_refused() {
        for (op, want) in [
            ("ge", PredicateConfigError::Operator("ge".to_owned())),
            ("eq", PredicateConfigError::NoRight("eq".to_owned())),
        ] {
            let config = format!(
                r#"{{"left": "x", "op": "{op}", "right": "", "satisfied": "Y", "unsatisfied": "N"}}"#
            );
            let config = json::parse(&config).expect("a config");
            assert_eq!(Predicate::new("p", &config), Err(want));
        }
    }
}
