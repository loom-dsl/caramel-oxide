// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! An exec tool's `argv`: how the fields of its input become arguments
//! (srd024-the-tool-kinds R1.2 to R1.4).
//!
//! An entry with a `source` takes a text. One without a source takes the field
//! of its name in the message, and reads more kinds of value as a text. The
//! texts of a failure are agent-kernel's, because a word prints them.

use thiserror::Error;

use crate::check::Types;
use crate::model::{JsonType, Located, ScalarKind, Shape, Value as Declared};

use super::exec::ExecConfigError;
use super::json::{self, Value};
use super::log::StepLog;
use super::selector::{Read, ReadError, Selector};

/// The keys an entry may have.
const KEYS: [&str; 8] = [
    "field",
    "source",
    "position",
    "positional",
    "flag",
    "bool_flag",
    "optional",
    "default",
];

/// The one text that sets a `bool_flag` without a source.
const TRUE: &str = "true";

/// Why a step's input cannot be built; its text is the step's output.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(super) enum InputError {
    /// The message's field is of a kind that no argument is made of.
    #[error("parameter {field} must be {want}, got {kind}")]
    Kind {
        field: String,
        want: &'static str,
        kind: &'static str,
    },
    /// The message has nothing for a field the input type requires.
    #[error("missing required parameter: {0}")]
    Missing(String),
    /// A source gave no text. `reader` names the part of the declaration that
    /// reads it.
    #[error("{tool}: resolve exec input: {reader}{fault}")]
    Source {
        tool: String,
        reader: String,
        fault: Fault,
    },
}

/// What is wrong with what a source gave.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(super) enum Fault {
    #[error(": {0}")]
    Read(#[from] ReadError),
    #[error(" resolved to {0}, want string")]
    NoText(&'static str),
    #[error(" holds {0}, want strings")]
    NoTexts(&'static str),
    #[error(" resolved to an empty string")]
    Empty,
    #[error(" resolved to no elements")]
    NoElements,
    #[error(" is {length} bytes, exceeds limit {limit}")]
    TooLong { length: usize, limit: usize },
}

/// The entries of an `argv`, in the order of their arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Argv(Vec<Entry>);

/// One entry: a field of the input and its place among the arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    field: String,
    source: Option<Selector>,
    /// Its place by number, or 0 without one.
    position: i64,
    place: Place,
    /// Whether the field's type is an array, whose every element is a value.
    list: bool,
    /// Whether the input type requires the field.
    required: bool,
    optional: bool,
    /// What stands for an empty text, which is empty without a `default`.
    default: String,
}

/// How an entry's values are written as arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    /// Each value alone.
    Positional,
    /// The flag before each value.
    Flag(String),
    /// The flag alone, when there is a value.
    BoolFlag(String),
    /// Not at all: the entry names no place.
    Nowhere,
}

impl Argv {
    /// Creates the entries `argv` declares over the tool's input type.
    pub(super) fn new(
        argv: Option<&Located<Declared>>,
        input: Option<&Shape>,
        types: &Types<'_>,
    ) -> Result<Self, ExecConfigError> {
        let items = match argv.map(|argv| &argv.value) {
            None => &[][..],
            Some(Declared::Sequence(items)) => items,
            Some(_) => return Err(ExecConfigError::Field("argv")),
        };
        let mut entries: Vec<Entry> = Vec::new();
        for item in items {
            let entry = Entry::new(&item.value, input, types)?;
            if entries.iter().any(|other| other.field == entry.field) {
                return Err(refused(&entry.field, "is mapped more than once"));
            }
            entries.push(entry);
        }
        // A tool without arguments may read its whole input in another way.
        let required = input.map_or(&[][..], |input| &input.required);
        let unmapped = required
            .iter()
            .find(|field| !entries.iter().any(|entry| entry.field == field.value));
        if let Some(field) = unmapped
            && !entries.is_empty()
        {
            let why = "is required by the input type and is not mapped";
            return Err(refused(&field.value, why));
        }
        // By position first, and then, as for one position, by the field's name.
        entries.sort_by(|a, b| {
            let key = |entry: &Entry| (entry.position == 0, entry.position);
            key(a).cmp(&key(b)).then_with(|| a.field.cmp(&b.field))
        });
        Ok(Self(entries))
    }

    /// Returns the arguments of a step of `tool`. The fields of the message are
    /// read before any source is, so a fault in one of them is reported first.
    pub(super) fn arguments(&self, tool: &str, log: &StepLog) -> Result<Vec<Vec<u8>>, InputError> {
        let Self(entries) = self;
        let message = log.last().and_then(|step| json::parse(&step.output));
        let mut values = vec![Vec::new(); entries.len()];
        for (entry, values) in entries.iter().zip(&mut values) {
            if entry.source.is_none() {
                let value = message.as_ref().and_then(|body| body.get(&entry.field));
                *values = entry.of_message(value)?;
            }
        }
        for (entry, values) in entries.iter().zip(&mut values) {
            if let Some(source) = &entry.source {
                *values = entry
                    .of_source(source, log)
                    .map_err(|fault| entry.unread(tool, source, fault))?;
            }
        }
        let placed = entries.iter().zip(values);
        Ok(placed
            .flat_map(|(entry, values)| entry.place.arguments(values))
            .collect())
    }
}

impl Entry {
    fn new(
        declared: &Declared,
        input: Option<&Shape>,
        types: &Types<'_>,
    ) -> Result<Self, ExecConfigError> {
        let field = text_at(declared, "field", "field")?;
        let refuse = |why| Err(refused(&field, why));
        let keys = declared.entries().iter().map(|(key, _)| key.value.as_str());
        if keys.into_iter().any(|key| !KEYS.contains(&key)) {
            return refuse("has a key that no entry has");
        }
        let Some(property) = input.and_then(|input| input.property(&field)) else {
            return refuse("is not a field of the input type");
        };
        let list = types
            .shape(&property.value)
            .and_then(|shape| shape.json_type.as_ref())
            .is_some_and(|json_type| json_type.value == JsonType::Array);
        let required = input.is_some_and(|input| input.required.iter().any(|r| r.value == field));
        let source = text_at(declared, "source", &field)?;
        let source = if source.is_empty() {
            None
        } else if let Some(selector) = Selector::labelled(&source) {
            Some(selector)
        } else {
            return refuse("has a source that is no $from(label).path selector");
        };
        let optional = boolean_at(declared, "optional", &field)?;
        if optional && source.is_none() {
            return refuse("is optional without a source, and is left out without one anyway");
        }
        if optional && required {
            return refuse("is optional and required by the input type");
        }
        let flag = text_at(declared, "flag", &field)?;
        let place = if boolean_at(declared, "bool_flag", &field)? {
            if flag.is_empty() {
                return refuse("is a bool_flag without a flag");
            }
            if list {
                return refuse("is a bool_flag and an array");
            }
            Place::BoolFlag(flag)
        } else if boolean_at(declared, "positional", &field)? {
            Place::Positional
        } else if flag.is_empty() {
            Place::Nowhere
        } else {
            Place::Flag(flag)
        };
        let position = match declared.get("position") {
            None => 0,
            // agent-kernel has no one order for entries below 0.
            Some(position) => match position.value.integer() {
                Some(position @ 0..) => position,
                _ => return refuse("has a position that is no integer from 0"),
            },
        };
        Ok(Self {
            source,
            position,
            place,
            list,
            required,
            optional,
            default: text_at(declared, "default", &field)?,
            field,
        })
    }

    /// Returns the values the field of the message gives. A text takes a number
    /// without its fraction, and is empty for a 0, a null, and a boolean. An
    /// empty text is no value.
    fn of_message(&self, value: Option<&Value>) -> Result<Vec<Vec<u8>>, InputError> {
        let refuse = |want, kind| {
            let field = self.field.clone();
            Err(InputError::Kind { field, want, kind })
        };
        let values = if let Place::BoolFlag(_) = self.place {
            let set = match value {
                None => self.default == TRUE,
                Some(Value::Bool(set)) => *set,
                Some(Value::String(text)) => text == TRUE,
                Some(Value::Null | Value::Number(_)) => false,
                Some(Value::Array(_)) => return refuse("a boolean", "array"),
                Some(Value::Object(_)) => return refuse("a boolean", "object"),
            };
            return Ok(if set { vec![TRUE.into()] } else { Vec::new() });
        } else if self.list {
            match value {
                Some(Value::Bool(_)) => return refuse("an array of strings", "boolean"),
                Some(Value::Object(_)) => return refuse("an array of strings", "object"),
                Some(Value::Array(items)) => items.iter().filter_map(element).collect(),
                Some(value) => element(value).into_iter().collect(),
                None => Vec::new(),
            }
        } else {
            let text = match value {
                Some(Value::String(text)) => text.clone(),
                Some(Value::Number(number)) => match whole(json::float(number)) {
                    0 => String::new(),
                    number => number.to_string(),
                },
                Some(Value::Array(_)) => return refuse("a string", "array"),
                Some(Value::Object(_)) => return refuse("a string", "object"),
                Some(Value::Null | Value::Bool(_)) | None => String::new(),
            };
            vec![self.or_default(text.into_bytes())]
        };
        let values = without_empty(values);
        if self.required && values.is_empty() {
            return Err(InputError::Missing(self.field.clone()));
        }
        Ok(values)
    }

    /// Returns the values the source gives. An empty text is no value.
    fn of_source(&self, source: &Selector, log: &StepLog) -> Result<Vec<Vec<u8>>, Fault> {
        let read = match source.read(log) {
            Ok(read) => read,
            Err(error) if self.optional && error.is_absent() => Read::Output(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let (values, fault) = if self.list {
            (texts(read)?, Fault::NoElements)
        } else {
            (vec![self.or_default(text(read)?)], Fault::Empty)
        };
        let values = without_empty(values);
        if self.required && values.is_empty() {
            return Err(fault);
        }
        Ok(values)
    }

    fn or_default(&self, text: Vec<u8>) -> Vec<u8> {
        if text.is_empty() {
            self.default.clone().into_bytes()
        } else {
            text
        }
    }

    fn unread(&self, tool: &str, source: &Selector, fault: Fault) -> InputError {
        let required = match fault {
            Fault::Empty | Fault::NoElements => "required ",
            _ => "",
        };
        let (field, source) = (&self.field, source.text());
        InputError::Source {
            tool: tool.to_owned(),
            reader: format!("parameter source: {required}parameter {field:?} from {source:?}"),
            fault,
        }
    }
}

impl Place {
    fn arguments(&self, values: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
        match self {
            Self::Positional => values,
            Self::Flag(flag) => values
                .into_iter()
                .flat_map(|value| [flag.clone().into_bytes(), value])
                .collect(),
            Self::BoolFlag(flag) if !values.is_empty() => vec![flag.clone().into_bytes()],
            Self::BoolFlag(_) | Self::Nowhere => Vec::new(),
        }
    }
}

/// Returns what was read as the bytes of a text, which no other value has.
pub(super) fn text(read: Read) -> Result<Vec<u8>, Fault> {
    match read {
        Read::Output(bytes) => Ok(bytes),
        Read::Value(Value::String(text)) => Ok(text.into_bytes()),
        Read::Value(value) => Err(Fault::NoText(kind(&value))),
    }
}

/// Returns what was read as a list of texts, one value standing for a list.
fn texts(read: Read) -> Result<Vec<Vec<u8>>, Fault> {
    let items = match read {
        Read::Output(bytes) => return Ok(vec![bytes]),
        Read::Value(Value::Array(items)) => items,
        Read::Value(value) => vec![value],
    };
    if let Some(item) = items
        .iter()
        .find(|item| matches!(item, Value::Bool(_) | Value::Array(_) | Value::Object(_)))
    {
        return Err(Fault::NoTexts(kind(item)));
    }
    Ok(items.iter().filter_map(element).collect())
}

/// Returns an element of a list as a text, which only a text and a number are.
fn element(value: &Value) -> Option<Vec<u8>> {
    match value {
        Value::String(text) => Some(text.clone().into_bytes()),
        Value::Number(number) => Some(json::decimal(number).into_bytes()),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => None,
    }
}

fn without_empty(mut values: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    values.retain(|value| !value.is_empty());
    values
}

/// Returns a number without its fraction, as agent-kernel passes one on.
// The cut is what is asked for, and a number past the ends becomes the end.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn whole(number: f64) -> i64 {
    number as i64
}

/// Returns the kind of a value that is no text, by agent-kernel's name for it
/// (srd024-the-tool-kinds R1.3, R6.2).
fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "<nil>",
        Value::Bool(_) => "bool",
        Value::Number(_) => "float64",
        Value::String(_) => "string",
        Value::Array(_) => "[]interface {}",
        Value::Object(_) => "map[string]interface {}",
    }
}

fn refused(field: &str, why: &'static str) -> ExecConfigError {
    ExecConfigError::Entry {
        field: field.to_owned(),
        why,
    }
}

/// Returns the text of a scalar an entry has under `key`, which is empty when
/// it has none or a null.
fn text_at(entry: &Declared, key: &str, field: &str) -> Result<String, ExecConfigError> {
    match entry.get(key).map(|value| &value.value) {
        None => Ok(String::new()),
        Some(Declared::Scalar(scalar)) if scalar.kind == ScalarKind::Null => Ok(String::new()),
        Some(Declared::Scalar(scalar)) => Ok(scalar.text.clone()),
        Some(_) => Err(refused(
            field,
            "has a value that is no text where a text stands",
        )),
    }
}

fn boolean_at(entry: &Declared, key: &str, field: &str) -> Result<bool, ExecConfigError> {
    match entry.get(key) {
        None => Ok(false),
        Some(value) => value
            .value
            .boolean()
            .ok_or_else(|| refused(field, "has no boolean where a boolean stands")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::exec::ExecConfigError;
    use super::super::json;
    use super::super::log::StepLog;
    use super::super::tests_support::exec;

    /// Returns the arguments of a step with the entries `argv`, each in
    /// brackets, or the text of its failure, whose signal says whether a field
    /// of the message or a source was at fault.
    fn step(argv: &str, schema: &str, request: &str) -> String {
        let tool = exec(&format!("argv: [{argv}],"), schema).expect("a tool");
        let text = |bytes: &Vec<u8>| json::text(bytes).into_owned();
        match tool.request(&StepLog::new(Some(request.as_bytes()))) {
            Ok(request) => {
                let arguments: Vec<String> = request.arguments.iter().map(text).collect();
                arguments
                    .iter()
                    .flat_map(|argument| ["[", argument, "]"])
                    .collect()
            }
            Err(decided) => {
                let reason = text(&decided.output);
                let source = reason.starts_with("a: resolve exec input: ");
                let signal = (!source).then_some("ToolFailed");
                assert_eq!(decided.signal.as_deref(), signal, "{reason}");
                reason
            }
        }
    }

    /// Returns the schema of an object with a field `f` of the type given.
    fn field(declared: &str, required: &str) -> String {
        format!("{{type: object, properties: {{f: {declared}}}, required: [{required}]}}")
    }

    /// Returns the text of a failure to read `$from(seed).f` for the field `f`.
    fn unread(required: &str, why: &str) -> String {
        format!(
            "a: resolve exec input: parameter source: {required}parameter \"f\" from \
             \"$from(seed).f\"{why}"
        )
    }

    #[test]
    fn arguments_stand_by_position_and_then_by_the_field_s_name() {
        let names = "abcdefgh".chars();
        let properties: Vec<String> = names.clone().map(|name| format!("{name}: {{}}")).collect();
        let schema = format!(
            "{{type: object, properties: {{{}}}}}",
            properties.join(", ")
        );
        let request: Vec<String> = names.map(|name| format!("\"{name}\":\"{name}\"")).collect();
        let request = format!("{{{}}}", request.join(","));
        for (entries, want) in [
            ("c g+ d h+1 a1 e+", "[a][--h][h][c][d][--e][e][--g][g]"),
            ("h a+ c", "[--a][a][c][h]"),
            ("h+ a c", "[a][c][--h][h]"),
            ("b1 a1 c+1", "[a][b][--c][c]"),
            ("b2 a0 c h1", "[h][b][a][c]"),
        ] {
            let argv: Vec<String> = entries
                .split(' ')
                .map(|entry| {
                    let (name, rest) = entry.split_at(1);
                    let (place, position) = match rest.strip_prefix('+') {
                        Some(position) => (format!("flag: --{name}"), position),
                        None => ("positional: true".to_owned(), rest),
                    };
                    let position = if position.is_empty() { "0" } else { position };
                    format!(
                        "{{field: {name}, {place}, position: {position}, source: $from(seed).{name}}}"
                    )
                })
                .collect();
            assert_eq!(step(&argv.join(", "), &schema, &request), want, "{entries}");
        }
    }

    #[test]
    fn a_source_gives_a_text_whatever_the_field_s_type() {
        let entry = "{field: f, positional: true, source: $from(seed).f}";
        let kind = |kind: &str| unread("", &format!(" resolved to {kind}, want string"));
        for declared in ["{type: string}", "{type: integer}", "{description: any}"] {
            for (value, want) in [
                (r#""v""#, "[v]".to_owned()),
                (r#""""#, String::new()),
                ("3", kind("float64")),
                ("true", kind("bool")),
                ("null", kind("<nil>")),
                (r#"["v"]"#, kind("[]interface {}")),
                (r#"{"v": 1}"#, kind("map[string]interface {}")),
            ] {
                let request = format!(r#"{{"f": {value}}}"#);
                let got = step(entry, &field(declared, ""), &request);
                assert_eq!(got, want, "{declared} {value}");
            }
        }
    }

    #[test]
    fn a_source_gives_each_element_for_an_array() {
        let entry = "{field: f, flag: --f, source: $from(seed).f}";
        let holds = |kind: &str| unread("", &format!(" holds {kind}, want strings"));
        for declared in ["{type: array, items: {type: string}}", "{$type: t.Texts}"] {
            for (value, want) in [
                (
                    r#"["x", "", "y z", null, 1.5, 1e21]"#,
                    "[--f][x][--f][y z][--f][1.5][--f][1000000000000000000000]".to_owned(),
                ),
                (r#""x""#, "[--f][x]".to_owned()),
                ("3", "[--f][3]".to_owned()),
                ("null", String::new()),
                ("[]", String::new()),
                ("true", holds("bool")),
                (r#"["x", {}]"#, holds("map[string]interface {}")),
                (r#"["x", []]"#, holds("[]interface {}")),
            ] {
                let request = format!(r#"{{"f": {value}}}"#);
                let got = step(entry, &field(declared, ""), &request);
                assert_eq!(got, want, "{declared} {value}");
            }
        }
        assert_eq!(
            step(entry, &field("{type: array}", "f"), r#"{"f": [""]}"#),
            unread("required ", " resolved to no elements")
        );
    }

    #[test]
    fn an_absent_or_empty_value_takes_the_default_or_gives_no_argument() {
        let absent = ": selector \"$from(seed).f\": path \"f\" not found in step \"seed\" output";
        let no_object = ": selector \"$from(seed).f\": step \"seed\" output is not a JSON object";
        let null = " resolved to <nil>, want string";
        for (rest, required, request, want) in [
            ("optional: true", "", "{}", String::new()),
            ("optional: true, default: D", "", "{}", "[D]".to_owned()),
            ("optional: true, default: 4", "", "{}", "[4]".to_owned()),
            (
                "optional: true, default: $from(seed).g",
                "",
                "{}",
                "[$from(seed).g]".to_owned(),
            ),
            (
                "optional: true, default: D",
                "",
                r#"{"f": ""}"#,
                "[D]".to_owned(),
            ),
            (
                "optional: true, default: D",
                "",
                r#"{"f": null}"#,
                unread("", null),
            ),
            (
                "optional: true, default: D",
                "",
                "text",
                unread("", no_object),
            ),
            ("default: D", "", r#"{"f": ""}"#, "[D]".to_owned()),
            ("default: D", "", "{}", unread("", absent)),
            ("default: D", "f", r#"{"f": ""}"#, "[D]".to_owned()),
            ("default: ~", "", r#"{"f": ""}"#, String::new()),
            (
                "default: \"\"",
                "f",
                r#"{"f": ""}"#,
                unread("required ", " resolved to an empty string"),
            ),
        ] {
            let entry = format!("{{field: f, positional: true, source: $from(seed).f, {rest}}}");
            let got = step(&entry, &field("{type: string}", required), request);
            assert_eq!(got, want, "{rest} {request}");
        }
        let no_step = exec(
            "argv: [{field: f, positional: true, source: $from(seed).$, optional: true, default: D}],",
            &field("{type: string}", ""),
        );
        let request = no_step.expect("a tool").request(&StepLog::default());
        assert_eq!(request.expect("a request").arguments, [b"D"]);
        // An absent one between others leaves no gap.
        let entries = "{field: a, positional: true, position: 1, source: $from(seed).a}, \
                       {field: b, flag: -b, position: 2, source: $from(seed).b, optional: true}, \
                       {field: c, positional: true, position: 3, source: $from(seed).c}";
        let schema = "{type: object, properties: {a: {}, b: {}, c: {}}}";
        assert_eq!(step(entries, schema, r#"{"a": "1", "c": "3"}"#), "[1][3]");
    }

    #[test]
    fn a_field_without_a_source_is_read_from_the_message() {
        let kind = |want, kind| format!("parameter f must be {want}, got {kind}");
        for (declared, value, want) in [
            ("{type: string}", r#""v""#, "[v]".to_owned()),
            ("{type: string}", "1.5", "[1]".to_owned()),
            ("{type: integer}", "10000000", "[10000000]".to_owned()),
            (
                "{type: string}",
                "-1e21",
                "[-9223372036854775808]".to_owned(),
            ),
            ("{type: integer}", "0", "[D]".to_owned()),
            ("{type: boolean}", "true", "[D]".to_owned()),
            ("{type: string}", "null", "[D]".to_owned()),
            ("{type: string}", r#""""#, "[D]".to_owned()),
            ("{type: string}", "[]", kind("a string", "array")),
            ("{type: string}", "{}", kind("a string", "object")),
            (
                "{type: array}",
                r#"["x", "", 1.5, null, true, {}, []]"#,
                "[x][1.5]".to_owned(),
            ),
            ("{type: array}", r#""x""#, "[x]".to_owned()),
            ("{type: array}", "[]", String::new()),
            (
                "{type: array}",
                "true",
                kind("an array of strings", "boolean"),
            ),
            ("{type: array}", "{}", kind("an array of strings", "object")),
        ] {
            let request = format!(r#"{{"f": {value}}}"#);
            let entry = "{field: f, positional: true, default: D}";
            let got = step(entry, &field(declared, ""), &request);
            assert_eq!(got, want, "{declared} {value}");
        }
        // A message that is no object has no field.
        let entry = "{field: f, flag: --f}";
        let optional = field("{type: string}", "");
        assert_eq!(step(entry, &optional, r#"[{"f": "v"}]"#), "");
        assert_eq!(step(entry, &optional, ""), "");
        for declared in ["{type: string}", "{type: array}"] {
            let got = step(entry, &field(declared, "f"), "text");
            assert_eq!(got, "missing required parameter: f", "{declared}");
        }
    }

    #[test]
    fn a_bool_flag_stands_for_any_text_of_a_source_and_for_true_in_the_message() {
        let schema = field("{type: boolean}", "");
        let of_source = |rest: &str, request: &str| {
            let entry =
                format!("{{field: f, flag: --f, bool_flag: true, source: $from(seed).f, {rest}}}");
            step(&entry, &schema, request)
        };
        for (value, want) in [
            (r#""true""#, "[--f]".to_owned()),
            (r#""false""#, "[--f]".to_owned()),
            (r#""""#, String::new()),
            ("true", unread("", " resolved to bool, want string")),
        ] {
            let request = format!(r#"{{"f": {value}}}"#);
            assert_eq!(of_source("", &request), want, "{value}");
        }
        assert_eq!(of_source("optional: true", "{}"), "");
        assert_eq!(of_source("optional: true, default: x", "{}"), "[--f]");
        let of_message = |default: &str, request: &str| {
            let entry = format!("{{field: f, flag: --f, bool_flag: true, default: \"{default}\"}}");
            step(&entry, &schema, request)
        };
        for (value, want) in [
            ("true", "[--f]"),
            ("false", ""),
            (r#""true""#, "[--f]"),
            (r#""TRUE""#, ""),
            ("1", ""),
            ("null", ""),
            ("[]", "parameter f must be a boolean, got array"),
            ("{}", "parameter f must be a boolean, got object"),
        ] {
            let request = format!(r#"{{"f": {value}}}"#);
            assert_eq!(of_message("true", &request), want, "{value}");
        }
        assert_eq!(of_message("true", "{}"), "[--f]");
        assert_eq!(of_message("x", "{}"), "");
    }

    #[test]
    fn the_first_fault_in_the_order_of_the_arguments_is_reported() {
        let schema = "{type: object, properties: {a: {}, m: {}, z: {}}, required: [m]}";
        let request = r#"{"n": 3, "e": "", "m": "", "z": [1]}"#;
        for (entries, want) in [
            // A field of the message goes before any source.
            (
                "{field: a, positional: true, position: 1, source: $from(seed).n}, \
                 {field: m, positional: true, position: 2, source: $from(seed).e}, \
                 {field: z, positional: true, position: 3}",
                "parameter z must be a string, got array",
            ),
            (
                "{field: m, positional: true, position: 1}, {field: z, positional: true, position: 2}",
                "missing required parameter: m",
            ),
            (
                "{field: m, positional: true, position: 2, source: $from(seed).e}, \
                 {field: z, positional: true, position: 1, source: $from(seed).n}",
                "a: resolve exec input: parameter source: parameter \"z\" from \"$from(seed).n\" \
                 resolved to float64, want string",
            ),
        ] {
            assert_eq!(step(entries, schema, request), want, "{entries}");
        }
        // An entry without a place gives no argument, and its faults are faults.
        let entry = "{field: m, source: $from(seed).n}";
        assert_eq!(step(entry, schema, r#"{"n": "v"}"#), "");
        assert!(step(entry, schema, request).contains("resolved to float64"));
        // Standard input is read after every argument.
        let tool = exec(
            "stdin_source: $from(seed).no, argv: [{field: f, positional: true}],",
            &field("{type: string}", ""),
        );
        let request = tool
            .expect("a tool")
            .request(&StepLog::new(Some(br#"{"f": []}"#)));
        let output = request.expect_err("a failure").output;
        assert_eq!(output, b"parameter f must be a string, got array");
    }

    #[test]
    fn an_entry_that_fits_no_input_is_refused_before_a_run() {
        for (entries, fault) in [
            (
                "{field: g, positional: true}",
                "is not a field of the input type",
            ),
            ("{positional: true}", "is not a field of the input type"),
            ("f", "is not a field of the input type"),
            ("{field: f, wat: 1}", "has a key that no entry has"),
            (
                "{field: f}, {field: f, flag: -f}",
                "is mapped more than once",
            ),
            (
                "{field: l, positional: true}",
                "is required by the input type and is not mapped",
            ),
            (
                "{field: f, source: $.f}",
                "has a source that is no $from(label).path selector",
            ),
            (
                "{field: f, source: lit}",
                "has a source that is no $from(label).path selector",
            ),
            (
                "{field: f, positional: true, optional: true}",
                "is optional without a source, and is left out without one anyway",
            ),
            (
                "{field: f, positional: true, optional: true, source: $from(seed).f}",
                "is optional and required by the input type",
            ),
            (
                "{field: f, bool_flag: true}",
                "is a bool_flag without a flag",
            ),
            (
                "{field: l, bool_flag: true, flag: -l}",
                "is a bool_flag and an array",
            ),
            (
                "{field: f, positional: \"yes\"}",
                "has no boolean where a boolean stands",
            ),
            (
                "{field: f, position: first}",
                "has a position that is no integer from 0",
            ),
            (
                "{field: f, position: -1}",
                "has a position that is no integer from 0",
            ),
            (
                "{field: f, flag: [-f]}",
                "has a value that is no text where a text stands",
            ),
        ] {
            let schema = "{type: object, properties: {f: {type: string}, l: {$type: t.Texts}}, \
                          required: [f]}";
            match exec(&format!("argv: [{entries}],"), schema) {
                Err(ExecConfigError::Entry { why, .. }) => assert_eq!(why, fault, "{entries}"),
                other => panic!("{entries}: {other:?}"),
            }
        }
        // A type that lists no field takes no entry.
        assert!(exec("argv: [{field: f}],", "{type: object}").is_err());
        assert!(
            exec(
                "argv: [],",
                "{type: object, properties: {f: {}}, required: [f]}"
            )
            .is_ok()
        );
    }
}
