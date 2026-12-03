// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `value_predicate`: compares two operands and raises one of two signals
//! (srd024-the-tool-kinds R2). The core decides it with no effect.

use std::cmp::Ordering;

use thiserror::Error;

use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::selector::{Malformed, Read, ReadError, Selector};

/// The fields a `config` may have.
const FIELDS: [&str; 6] = [
    "left",
    "op",
    "right",
    "operand_type",
    "satisfied",
    "unsatisfied",
];

/// Why a predicate's `config` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PredicateConfigError {
    /// A field the predicate needs is missing, empty, or of another type.
    #[error("config field {0:?} is missing, empty, or of another type")]
    Field(&'static str),
    /// A field is none a predicate has.
    #[error("config field {0:?} is none a value_predicate has")]
    Unknown(String),
    /// The operator is outside the closed set.
    #[error("unknown operator {0:?}; the operator set is closed")]
    Operator(String),
    /// The operand type is neither `string` nor `number`.
    #[error("unknown operand_type {0:?}, want string or number")]
    OperandType(String),
    /// A comparison has no right operand.
    #[error("operator {0:?} needs a right operand")]
    NoRight(String),
    /// An operand opens as a selector and is none.
    #[error("operand {0}")]
    Operand(#[from] Malformed),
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
    fn new(text: &str) -> Result<Self, Malformed> {
        let selector = Selector::parse(text)?;
        Ok(selector.map_or_else(|| Self::Literal(text.to_owned()), Self::Read))
    }

    fn read(&self, log: &StepLog) -> Result<Read, ReadError> {
        match self {
            Self::Read(selector) => selector.read_operand(log),
            Self::Literal(text) => Ok(Read::Value(text.as_str().into())),
        }
    }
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
        let mut fields = config.as_object().into_iter().flatten();
        if let Some((field, _)) = fields.find(|(field, _)| !FIELDS.contains(&field.as_str())) {
            return Err(PredicateConfigError::Unknown(field.clone()));
        }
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
        let right = match config.get("right") {
            Some(Value::Array(_) | Value::Object(_)) => {
                return Err(PredicateConfigError::Field("right"));
            }
            // A number or a boolean may be written here; the comparison reads
            // it as the text agent-kernel reports.
            right => right.map(json::plain).filter(|text| !text.is_empty()),
        };
        let right = match right {
            _ if operator.is_unary() => None,
            Some(text) => Some(Operand::new(&text)?),
            None => return Err(PredicateConfigError::NoRight(name.to_owned())),
        };
        Ok(Self {
            tool: tool.to_owned(),
            left: Operand::new(text(config, "left")?)?,
            operator,
            operator_name,
            right,
            operand_type,
            satisfied: text(config, "satisfied")?.to_owned(),
            unsatisfied: text(config, "unsatisfied")?.to_owned(),
        })
    }

    /// Decides the step over the steps of `log`.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        match self.compare(log) {
            Ok((true, output)) => Decided::json(&self.satisfied, output),
            Ok((false, output)) => Decided::json(&self.unsatisfied, output),
            Err(error) => Decided::failed(format!("{}: {error}", self.tool)),
        }
    }

    fn compare(&self, log: &StepLog) -> Result<(bool, String), PredicateError> {
        let left = self.left.read(log)?;
        let right = match &self.right {
            Some(operand) => Some(operand.read(log)?),
            None => None,
        };
        let held = match (&right, self.operand_type) {
            (None, _) => is_empty(&left.value()) == (self.operator == Operator::Empty),
            (Some(right), OperandType::Text) => self
                .operator
                .holds(Some(decimal(&left).cmp(&decimal(right)))),
            (Some(right), OperandType::Number) => {
                let left = float("left", &left.value())?;
                let right = float("right", &right.value())?;
                self.operator.holds(left.partial_cmp(&right))
            }
        };
        Ok((held, self.output(held, &left, right.as_ref())))
    }

    fn output(&self, held: bool, left: &Read, right: Option<&Read>) -> String {
        let operand_type = match self.operand_type {
            OperandType::Text => "string",
            OperandType::Number => "number",
        };
        let mut fields = serde_json::Map::new();
        fields.insert("held".to_owned(), held.into());
        fields.insert("left".to_owned(), left.value());
        fields.insert("op".to_owned(), self.operator_name.into());
        fields.insert("operand_type".to_owned(), operand_type.into());
        if let Some(right) = right {
            fields.insert("right".to_owned(), right.value());
        }
        json::json(&Value::Object(fields))
    }
}

fn text<'a>(config: &'a Value, field: &'static str) -> Result<&'a str, PredicateConfigError> {
    let text = config.get(field).and_then(Value::as_str);
    text.filter(|text| !text.is_empty())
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

/// Writes an operand as text, a number in decimal digits and no exponent, and an
/// array and an object as agent-kernel prints one.
fn decimal(read: &Read) -> Vec<u8> {
    match read {
        Read::Value(Value::Number(number)) => json::decimal(number).into_bytes(),
        Read::Value(value @ (Value::Array(_) | Value::Object(_))) => json::bare(value).into_bytes(),
        Read::Value(_) | Read::Output(_) => read.plain(),
    }
}

fn float(side: &'static str, value: &Value) -> Result<f64, PredicateError> {
    let number = match value {
        Value::Number(number) => Some(json::float(number)),
        Value::String(text) => spelled(text.trim()),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => None,
    };
    number.ok_or_else(|| PredicateError::NotNumber {
        side,
        value: match value {
            Value::Null => json::json(value),
            Value::String(text) => quoted(text),
            _ => json::bare(value),
        },
    })
}

/// Reads a text as a number. One too large for a number is none, unless it
/// spells an infinity, and a NaN has no sign.
fn spelled(text: &str) -> Option<f64> {
    let number: f64 = text.parse().ok()?;
    let digits = text.contains(|c: char| c.is_ascii_digit());
    let signed_nan = number.is_nan() && text.starts_with(['+', '-']);
    (!signed_nan && (number.is_finite() || !digits)).then_some(number)
}

/// Quotes a text as agent-kernel does where it names one, which is not as JSON.
fn quoted(text: &str) -> String {
    let inside: String = text.chars().map(escaped).collect();
    format!("\"{inside}\"")
}

fn escaped(c: char) -> String {
    // Rust escapes the characters that do not print, and a mark only where it
    // stands first.
    let prints = c == '{' || !format!("a{c}").escape_debug().any(|e| e == '{');
    match (c, u32::from(c)) {
        ('"' | '\\', _) => format!("\\{c}"),
        ('\n', _) => "\\n".to_owned(),
        ('\r', _) => "\\r".to_owned(),
        ('\t', _) => "\\t".to_owned(),
        ('\x07', _) => "\\a".to_owned(),
        ('\x08', _) => "\\b".to_owned(),
        ('\x0b', _) => "\\v".to_owned(),
        ('\x0c', _) => "\\f".to_owned(),
        _ if prints => c.to_string(),
        (_, code @ ..0x80) => format!("\\x{code:02x}"),
        (_, code @ ..0x1_0000) => format!("\\u{code:04x}"),
        (_, code) => format!("\\U{code:08x}"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::super::log::{LogStep, StepLog};
    use super::super::selector::Malformed;
    use super::{Predicate, PredicateConfigError};

    /// The request agent-kernel v0.20261127.0 was probed with.
    const REQUEST: &[u8] = br#"{"s": "str", "n": 3, "f": 1.5, "t": true, "bf": false, "z": null,
        "a": [], "a1": ["x"], "o": {}, "e": "", "sp": " ", "n60": "6.0", "big": 1e21,
        "m": [1000000, "x", null, {"l": 0.5, "k": true}], "c": "a\"\\\n\u0001\u00a0<e\u0301"}"#;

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
        let output = json::text(&decided.output).into_owned();
        decided.signal.unwrap_or(output)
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
            ("m", "eq", "[1e+06 x <nil> map[k:true l:0.5]]", "Yes"),
            ("o", "eq", "map[]", "Yes"),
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
            ("n", "eq", " 3\n", "Yes"),
            ("n", "lt", "Inf", "Yes"),
            ("n", "ne", "nan", "Yes"),
            (
                "n",
                "lt",
                "1e999",
                r#"p: right operand: "1e999" is not a number"#,
            ),
            (
                "n",
                "ne",
                "-nan",
                r#"p: right operand: "-nan" is not a number"#,
            ),
            ("s", "gt", "1", r#"p: left operand: "str" is not a number"#),
            ("z", "gt", "0", "p: left operand: null is not a number"),
            ("t", "gt", "0", "p: left operand: true is not a number"),
            ("e", "gt", "0", r#"p: left operand: "" is not a number"#),
            (
                "c",
                "gt",
                "0",
                "p: left operand: \"a\\\"\\\\\\n\\x01\\u00a0<e\u{301}\" is not a number",
            ),
            (
                "m",
                "gt",
                "0",
                "p: left operand: [1e+06 x <nil> map[k:true l:0.5]] is not a number",
            ),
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

    /// The five operators that sdlc-manager/v0.20261203.2 uses, each in the form
    /// its words declare it in (st025-predicates-and-children AC1).
    #[test]
    fn each_operator_of_the_release_takes_a_missing_value_and_a_number_in_a_text() {
        for (field, rest, three, zero) in [
            // admit_moves, admit_creates, assign_nobody, cleanup_has_worktree, and
            // approve_not_author.
            (
                "change_count",
                r#""op": "gt", "right": 0, "operand_type": "number""#,
                "Yes",
                "No",
            ),
            (
                "create",
                r#""op": "eq", "right": "3", "operand_type": "string""#,
                "Yes",
                "No",
            ),
            (
                "mapped.assignees",
                r#""op": "empty", "operand_type": "string""#,
                "No",
                "No",
            ),
            (
                "worktree",
                r#""op": "non_empty", "operand_type": "string""#,
                "Yes",
                "Yes",
            ),
            (
                "mapped.login",
                r#""op": "ne", "right": "3", "operand_type": "string""#,
                "No",
                "Yes",
            ),
        ] {
            let config = format!(
                r#"{{"left": "$from(facts).{field}", {rest}, "satisfied": "Yes", "unsatisfied": "No"}}"#
            );
            let config = json::parse(&config).expect("a config");
            let predicate = Predicate::new("p", &config).expect("a predicate");
            let decide = |facts: &str| {
                let mut log = StepLog::default();
                log.push(LogStep {
                    tool: "facts".to_owned(),
                    label: None,
                    signal: "ToolDone".to_owned(),
                    output: facts.into(),
                });
                predicate.decide(&log)
            };
            let given = |value: &str| {
                let facts = match field.split_once('.') {
                    Some((outer, inner)) => format!(r#"{{"{outer}": {{"{inner}": {value}}}}}"#),
                    None => format!(r#"{{"{field}": {value}}}"#),
                };
                decide(&facts).signal
            };
            assert_eq!(given(r#""3""#).as_deref(), Some(three), "{rest}");
            assert_eq!(given(r#""0""#).as_deref(), Some(zero), "{rest}");
            let missing = decide("{}");
            assert_eq!(missing.signal, None, "{rest}");
            let reason = format!(r#"p: selector "$from(facts).{field}": path "#);
            let said = json::text(&missing.output).into_owned();
            assert!(said.starts_with(&reason), "{said}");
        }
    }

    #[test]
    fn the_output_holds_the_comparison_with_its_operands() {
        let log = StepLog::new(Some(REQUEST));
        let decided = predicate("$from(seed).n", "gt", Some("2"), "number").decide(&log);
        assert_eq!(
            json::text(&decided.output),
            r#"{"held":true,"left":3,"op":"gt","operand_type":"number","right":"2"}"#
        );
        let decided = predicate("$from(seed).s", "empty", None, "string").decide(&log);
        assert_eq!(
            json::text(&decided.output),
            r#"{"held":false,"left":"str","op":"empty","operand_type":"string"}"#
        );
    }

    #[test]
    fn a_text_before_the_predicate_is_the_field_output() {
        let log = StepLog::new(Some(b"a\n"));
        for (left, want) in [
            ("$.output", r#""left":"a\n""#),
            ("$.$", r#""left":{"output":"a\n"}"#),
            (
                "$.x",
                r#"p: operand "$.x" did not resolve against the previous result"#,
            ),
        ] {
            let output = predicate(left, "empty", None, "string").decide(&log).output;
            assert!(json::text(&output).contains(want), "{left}");
        }
    }

    #[test]
    fn whole_outputs_are_compared_as_the_bytes_they_are() {
        let log = StepLog::new(Some(b"a\xff"));
        let same = predicate("$from(seed).$", "eq", Some("$from(seed).$"), "string");
        assert_eq!(same.decide(&log).signal.as_deref(), Some("Yes"));
        let replaced = predicate("$from(seed).$", "eq", Some("a\u{fffd}"), "string");
        let decided = replaced.decide(&log);
        assert_eq!(decided.signal.as_deref(), Some("No"));
        assert!(json::text(&decided.output).contains("\"left\":\"a\u{fffd}\""));
    }

    #[test]
    fn an_operand_that_opens_as_a_selector_and_is_none_is_refused() {
        let config =
            r#"{"left": "$from(seed)", "op": "empty", "satisfied": "Y", "unsatisfied": "N"}"#;
        assert_eq!(
            Predicate::new("p", &json::parse(config).expect("a config")),
            Err(PredicateConfigError::Operand(Malformed(
                "$from(seed)".to_owned()
            )))
        );
    }

    #[test]
    fn a_config_no_predicate_has_is_refused() {
        let field = PredicateConfigError::Field;
        for (fields, want) in [
            (
                r#""op": "ge", "right": "y""#,
                PredicateConfigError::Operator("ge".to_owned()),
            ),
            (
                r#""op": "eq", "right": """#,
                PredicateConfigError::NoRight("eq".to_owned()),
            ),
            (r#""op": "eq", "right": ["y"]"#, field("right")),
            (r#""op": "empty", "left": """#, field("left")),
            (r#""op": "empty", "left": 3"#, field("left")),
            (r#""op": "empty", "satisfied": """#, field("satisfied")),
            (
                r#""op": "empty", "unsatisfied": null"#,
                field("unsatisfied"),
            ),
            (
                r#""op": "empty", "operand_type": "text""#,
                PredicateConfigError::OperandType("text".to_owned()),
            ),
            (
                r#""op": "empty", "labels": []"#,
                PredicateConfigError::Unknown("labels".to_owned()),
            ),
        ] {
            let whole = r#""left": "x", "satisfied": "Y", "unsatisfied": "N""#;
            let config = json::parse(format!("{{{whole}, {fields}}}")).expect("a config");
            assert_eq!(Predicate::new("p", &config), Err(want), "{fields}");
        }
    }
}
