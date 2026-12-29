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

//! `compose`: a text built from a template and values that were read
//! (srd024-the-tool-kinds R3). The core builds it with no effect.
//!
//! A slot `{{ name }}` puts a value in as plain text, and `{{ json name }}` as
//! JSON (R3.4). An input `$.` is the output of the step that ended last as the
//! text it is (R3.5), which compose alone reads.

use std::collections::BTreeMap;

use thiserror::Error;

use super::config;
use super::json::{self, Value};
use super::log::{Decided, StepLog};
use super::selector::{Read, Selector};
use super::signal::COMPOSED;

/// The fields a `config` may have.
const FIELDS: [&str; 4] = ["template", "inputs", "fallbacks", "signal"];
const OPEN: &str = "{{";
const CLOSE: &str = "}}";
/// What opens a slot that puts its value in as JSON, before the input's name.
const JSON: &str = "json ";
/// The input that is the output of the step that ended last, as it is.
const PREVIOUS: &str = "$.";
/// The JSON of an empty text, which a null and a value that cannot be read give.
const EMPTY: &str = r#""""#;

/// Why a `compose` tool's `config` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ComposeConfigError {
    /// A field the tool needs is missing or has another type.
    #[error("config field {0:?} is missing or has another type")]
    Field(&'static str),
    /// A field is none a composed text has.
    #[error("config field {0:?} is none a compose has")]
    Unknown(String),
    /// A fallback stands for no input.
    #[error("config fallback {0:?} names no input")]
    Fallback(String),
    /// An input is no selector.
    #[error("config input {0:?} must be a $.path or $from(label).path selector")]
    Input(String),
    /// A slot that puts its value in as JSON names no input.
    #[error("config template's slot {0:?} names no input")]
    Slot(String),
}

/// A `compose` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compose {
    template: String,
    inputs: BTreeMap<String, Input>,
    fallbacks: BTreeMap<String, String>,
    signal: String,
}

impl Compose {
    /// Creates the tool that `config` declares.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(config: &Value) -> Result<Self, ComposeConfigError> {
        config::known(config, &FIELDS).map_err(ComposeConfigError::Unknown)?;
        let template = config
            .get("template")
            .and_then(Value::as_str)
            .ok_or(ComposeConfigError::Field("template"))?;
        let signal = match config.get("signal") {
            None => COMPOSED,
            Some(signal) => match signal.as_str() {
                Some("") => COMPOSED,
                Some(signal) => signal,
                None => return Err(ComposeConfigError::Field("signal")),
            },
        };
        let inputs: BTreeMap<String, Input> = texts(config, "inputs")?
            .into_iter()
            .map(|(name, text)| match Selector::parse(&text) {
                _ if text == PREVIOUS => Ok((name, Input::Previous)),
                Ok(Some(selector)) => Ok((name, Input::Read(selector))),
                Ok(None) | Err(_) => Err(ComposeConfigError::Input(name)),
            })
            .collect::<Result<_, _>>()?;
        let fallbacks = texts(config, "fallbacks")?;
        if let Some(name) = fallbacks.keys().find(|name| !inputs.contains_key(*name)) {
            return Err(ComposeConfigError::Fallback(name.clone()));
        }
        let compose = Self {
            template: template.to_owned(),
            inputs,
            fallbacks,
            signal: signal.to_owned(),
        };
        compose.hold_slots()?;
        Ok(compose)
    }

    /// Refuses a slot that would put a value in as JSON and names no input: a
    /// slot that caramel-oxide cannot fill is not left for a model to read
    /// (srd024-the-tool-kinds R3.4).
    fn hold_slots(&self) -> Result<(), ComposeConfigError> {
        let mut rest = self.template.as_str();
        while let Some(start) = rest.find(OPEN) {
            let slot = &rest[start..];
            if let Some((inside, _)) = slot.strip_prefix(OPEN).and_then(|s| s.split_once(CLOSE))
                && self.slot_in(inside).is_none()
                && let Some(name) = json_name(inside)
            {
                let written = format!("{OPEN}{inside}{CLOSE}");
                debug_assert!(!name.is_empty());
                return Err(ComposeConfigError::Slot(written));
            }
            rest = &slot[1..];
        }
        Ok(())
    }

    /// Builds the text from the steps of `log`, which never fails.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        Decided::raised(&self.signal, self.render(log))
    }

    /// Puts each value in the place of its slot. What is put in is not searched
    /// for slots, and a slot no input names stays as it is.
    fn render(&self, log: &StepLog) -> Vec<u8> {
        let mut out = Vec::new();
        let mut rest = self.template.as_str();
        while let Some(start) = rest.find(OPEN) {
            let (before, slot) = rest.split_at(start);
            out.extend_from_slice(before.as_bytes());
            if let Some((name, input, form, after)) = self.slot(slot) {
                out.extend(self.value(name, input, form, log));
                rest = after;
            } else {
                // The second brace may open a slot, as in `{{{name}}}`.
                let (brace, after) = slot.split_at(1);
                out.extend_from_slice(brace.as_bytes());
                rest = after;
            }
        }
        out.extend_from_slice(rest.as_bytes());
        out
    }

    /// Returns the input whose slot `text` begins with, how the slot puts it
    /// in, and what follows it.
    fn slot<'a>(&self, text: &'a str) -> Option<(&str, &Input, Form, &'a str)> {
        let (inside, after) = text.strip_prefix(OPEN)?.split_once(CLOSE)?;
        let (name, input, form) = self.slot_in(inside)?;
        Some((name, input, form, after))
    }

    /// Returns the input that the text between a slot's braces names, and how
    /// it is put in. The text holds the name alone, or `json` and one space
    /// before it, with one space on each side of it all or none.
    fn slot_in(&self, inside: &str) -> Option<(&str, &Input, Form)> {
        let spaced = inside.strip_prefix(' ').and_then(|n| n.strip_suffix(' '));
        let mut texts = [Some(inside), spaced].into_iter().flatten();
        texts
            .find_map(|text| {
                let plain = self
                    .inputs
                    .get_key_value(text)
                    .map(|(n, i)| (n, i, Form::Plain));
                let json = text
                    .strip_prefix(JSON)
                    .and_then(|name| self.inputs.get_key_value(name));
                plain.or_else(|| json.map(|(name, input)| (name, input, Form::Json)))
            })
            .map(|(name, input, form)| (name.as_str(), input, form))
    }

    /// Reads an input and writes it as its slot puts it in, and takes its
    /// fallback when there is nothing to read, a field of an output that is no
    /// JSON object among that (R3.3).
    fn value(&self, name: &str, input: &Input, form: Form, log: &StepLog) -> Vec<u8> {
        let read = match input {
            Input::Read(selector) => selector.read(log).ok(),
            Input::Previous => log.last().map(|step| Read::Output(step.output.clone())),
        };
        match (read, form) {
            (Some(read), Form::Plain) => read.plain(),
            (Some(Read::Output(bytes)), Form::Json) => json::quoted(&json::text(&bytes)).into(),
            (Some(Read::Value(Value::Null)), Form::Json) => EMPTY.into(),
            (Some(Read::Value(value)), Form::Json) => json::json(&value).into(),
            (None, form) => {
                let fallback = self.fallbacks.get(name);
                match (fallback, form) {
                    (Some(text), Form::Plain) => text.clone().into(),
                    (Some(text), Form::Json) => json::quoted(text).into(),
                    (None, Form::Plain) => Vec::new(),
                    (None, Form::Json) => EMPTY.into(),
                }
            }
        }
    }
}

/// What a `compose` input reads.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Input {
    /// A value that a selector reads.
    Read(Selector),
    /// `$.`: the output of the step that ended last, as the text it is
    /// (srd023-the-run R3.5).
    Previous,
}

/// How a slot puts its value in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// As plain text (srd023-the-run R3.7).
    Plain,
    /// As JSON (srd024-the-tool-kinds R3.4).
    Json,
}

/// Returns the name of the text between a slot's braces when it is written as
/// a slot that puts its value in as JSON, whether or not an input has it.
fn json_name(inside: &str) -> Option<&str> {
    let spaced = inside.strip_prefix(' ').and_then(|n| n.strip_suffix(' '));
    let mut texts = [Some(inside), spaced].into_iter().flatten();
    texts.find_map(|text| {
        let name = text.strip_prefix(JSON)?;
        let bare = !name.is_empty() && name.trim() == name;
        bare.then_some(name)
    })
}

/// Reads the map from names to texts that `config` holds under `field`.
fn texts(
    config: &Value,
    field: &'static str,
) -> Result<BTreeMap<String, String>, ComposeConfigError> {
    let Some(value) = config.get(field) else {
        return Ok(BTreeMap::new());
    };
    let fields = value.as_object().ok_or(ComposeConfigError::Field(field))?;
    fields
        .iter()
        .map(|(name, text)| {
            let text = text.as_str().ok_or(ComposeConfigError::Field(field))?;
            Ok((name.clone(), text.to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::json;
    use super::super::log::StepLog;
    use super::{Compose, ComposeConfigError};

    type Ended = (Option<String>, Vec<u8>);

    const REQUEST: &[u8] =
        br#"{"s": "{{ n }}", "n": 3, "o": {"z": 1, "a": "<"}, "z": null, "e": "", "t": true}"#;

    fn composed(template: &str, request: &[u8]) -> Ended {
        let config = format!(
            r#"{{"template": {}, "fallbacks": {{"m": "FB", "e": "FB", "z": "FB"}},
                "inputs": {{"s": "$from(seed).s", "n": "$from(seed).n", "o": "$from(seed).o",
                "z": "$from(seed).z", "e": "$from(seed).e", "t": "$from(seed).t",
                "m": "$from(seed).m", "q": "$from(other).$", "w": "$from(seed).$"}}}}"#,
            json::quoted(template)
        );
        let compose = Compose::new(&json::parse(&config).expect("a config")).expect("a tool");
        let decided = compose.decide(&StepLog::new(Some(request)));
        (decided.signal, decided.output)
    }

    #[test]
    fn each_slot_takes_its_value_as_plain_text() {
        for (template, want) in [
            ("A {{ n }} B{{n}}C", "A 3 B3C"),
            ("{{ s }}", "{{ n }}"),
            ("{{ o }}|{{ t }}", r#"{"a":"\u003c","z":1}|true"#),
            ("{{ z }}|{{ e }}|", "||"),
            ("{{ m }}|{{ q }}", "FB|"),
            (
                "{{ other }} {{n | upper}} {{",
                "{{ other }} {{n | upper}} {{",
            ),
            (
                "{{ n}}{{n }}{{  n  }}{{\tn\t}}",
                "{{ n}}{{n }}{{  n  }}{{\tn\t}}",
            ),
            ("{{{n}}} {{{{ n }}}} {{ {{n}} }}", "{3} {{3}} {{ 3 }}"),
            ("no slots\n\n", "no slots\n\n"),
        ] {
            let want = (Some("Composed".to_owned()), want.into());
            assert_eq!(composed(template, REQUEST), want, "{template}");
        }
    }

    #[test]
    fn a_whole_output_stays_the_bytes_it_is_and_a_field_of_a_text_is_absent() {
        let want = (Some("Composed".to_owned()), b"\xc3\xa9a\xff\n|FB|".to_vec());
        assert_eq!(composed("\u{e9}{{ w }}|{{ m }}|{{ s }}", b"a\xff\n"), want);
    }

    #[test]
    fn a_config_names_its_signal_and_only_selectors() {
        let tool = |text: &str| Compose::new(&json::parse(text).expect("a config"));
        let named = tool(r#"{"template": "x", "signal": "ToolDone"}"#).expect("a tool");
        assert_eq!(
            named.decide(&StepLog::default()).signal.as_deref(),
            Some("ToolDone")
        );
        assert_eq!(
            tool(r#"{"template": "x", "inputs": {"a": "literal"}}"#),
            Err(ComposeConfigError::Input("a".to_owned()))
        );
        assert_eq!(tool("{}"), Err(ComposeConfigError::Field("template")));
        assert_eq!(
            tool(r#"{"template": "x", "fallbacks": {"a": "A"}}"#),
            Err(ComposeConfigError::Fallback("a".to_owned()))
        );
        assert_eq!(
            tool(r#"{"template": "x", "labels": []}"#),
            Err(ComposeConfigError::Unknown("labels".to_owned()))
        );
    }

    /// The template of a run of air-apparent v0.20261203.0, with the slots of
    /// srd024-the-tool-kinds R3.4 and R3.5, but for one that names no input,
    /// which caramel-oxide refuses.
    const TEMPLATE: &str = r"js={{ json s }}
s={{ s }}
jn={{ json n }}
jbig={{ json big }}
jt={{ json t }}
jz={{ json z }}
z=[{{ z }}]
jo={{ json o }}
o={{ o }}
jarr={{ json arr }}
jwhole={{ json whole }}
whole={{ whole }}
jall={{ json all }}
jmissing=[{{ json missing }}]
missing=[{{ missing }}]
jfb={{ json fb }}
nospace={{json s}}
twospace={{  json s }}
inner={{ json  s }}
upper={{ JSON s }}
jsonx={{ jsonx s }}";

    const INPUTS: &str = r#"{"s": "$.s", "n": "$.n", "big": "$.i", "t": "$.t", "z": "$.z",
        "o": "$.o", "arr": "$.arr", "whole": "$.", "all": "$.$", "missing": "$.nope",
        "fb": "$.nope"}"#;

    /// The output of the step before, in the run.
    const SEED: &str = r#"{"s":"a\"<b>é\n","n":1.50,"i":12345678901234567890,"t":true,"z":null,"o":{"b":2,"a":[1,{"d":1,"c":2}]},"arr":[1,"x",2.0e3],"txt":"plain"}"#;

    /// What air-apparent composed from it.
    const FROM_JSON: &str = r#"js="a\"\u003cb\u003eé\n"
s=a"<b>é

jn=1.5
jbig=12345678901234567000
jt=true
jz=""
z=[]
jo={"a":[1,{"c":2,"d":1}],"b":2}
o={"a":[1,{"c":2,"d":1}],"b":2}
jarr=[1,"x",2000]
jwhole="{\"s\":\"a\\\"\u003cb\u003eé\\n\",\"n\":1.50,\"i\":12345678901234567890,\"t\":true,\"z\":null,\"o\":{\"b\":2,\"a\":[1,{\"d\":1,\"c\":2}]},\"arr\":[1,\"x\",2.0e3],\"txt\":\"plain\"}"
whole={"s":"a\"<b>é\n","n":1.50,"i":12345678901234567890,"t":true,"z":null,"o":{"b":2,"a":[1,{"d":1,"c":2}]},"arr":[1,"x",2.0e3],"txt":"plain"}
jall={"arr":[1,"x",2000],"i":12345678901234567000,"n":1.5,"o":{"a":[1,{"c":2,"d":1}],"b":2},"s":"a\"\u003cb\u003eé\n","t":true,"txt":"plain","z":null}
jmissing=[""]
missing=[]
jfb="{\"x\": 1}"
nospace="a\"\u003cb\u003eé\n"
twospace={{  json s }}
inner={{ json  s }}
upper={{ JSON s }}
jsonx={{ jsonx s }}"#;

    /// What air-apparent composed from the output `just text, not json`.
    const FROM_TEXT: &str = r#"js=""
s=
jn=""
jbig=""
jt=""
jz=""
z=[]
jo=""
o=
jarr=""
jwhole="just text, not json"
whole=just text, not json
jall=""
jmissing=[""]
missing=[]
jfb="{\"x\": 1}"
nospace=""
twospace={{  json s }}
inner={{ json  s }}
upper={{ JSON s }}
jsonx={{ jsonx s }}"#;

    fn tool(template: &str, inputs: &str) -> Result<Compose, ComposeConfigError> {
        let config = format!(
            r#"{{"template": {}, "inputs": {inputs}, "fallbacks": {{"fb": "{{\"x\": 1}}"}}}}"#,
            json::quoted(template)
        );
        Compose::new(&json::parse(&config).expect("a config"))
    }

    fn text(decided: &super::Decided) -> String {
        String::from_utf8(decided.output.clone()).expect("a text")
    }

    #[test]
    fn compose_json_slot() {
        let compose = tool(TEMPLATE, INPUTS).expect("a tool");
        for (previous, want) in [(SEED, FROM_JSON), ("just text, not json", FROM_TEXT)] {
            let decided = compose.decide(&StepLog::new(Some(previous.as_bytes())));
            assert_eq!(text(&decided), want, "{previous}");
        }
        let amp = tool("{{ json s }}|{{ json n }}", INPUTS).expect("a tool");
        let decided = amp.decide(&StepLog::new(Some(br#"{"s":"a&b","n":"x"}"#)));
        assert_eq!(text(&decided), r#""a\u0026b"|"x""#);
    }

    #[test]
    fn compose_whole_previous() {
        let compose = tool("[{{ whole }}][{{ json whole }}][{{ json all }}]", INPUTS);
        let compose = compose.expect("a tool");
        for (previous, want) in [
            (&b"{\"b\": 1.0, \"a\": \"<\"}\n"[..], &b"[{\"b\": 1.0, \"a\": \"<\"}\n][\"{\\\"b\\\": 1.0, \\\"a\\\": \\\"\\u003c\\\"}\\n\"][{\"a\":\"\\u003c\",\"b\":1}]"[..]),
            (b"a\xff", b"[a\xff][\"a\xef\xbf\xbd\"][\"\"]"),
            (b"", b"[][\"\"][\"\"]"),
        ] {
            let decided = compose.decide(&StepLog::new(Some(previous)));
            assert_eq!(decided.output, want, "{}", String::from_utf8_lossy(previous));
        }
        let first = compose.decide(&StepLog::new(None));
        assert_eq!(text(&first), r#"[][""][""]"#);
    }

    #[test]
    fn compose_json_refusals() {
        for (template, slot) in [
            ("a {{ json undeclared }} b", "{{ json undeclared }}"),
            ("{{json nope}}", "{{json nope}}"),
            ("{{{ json x }}}", "{{ json x }}"),
            ("{{ json a b }}", "{{ json a b }}"),
        ] {
            let refused = Err(ComposeConfigError::Slot(slot.to_owned()));
            assert_eq!(tool(template, INPUTS), refused, "{template}");
        }
        for template in [
            "{{  json nope }}",
            "{{ json  nope }}",
            "{{ JSON nope }}",
            "{{ jsonx nope }}",
            "{{ json }}",
            "{{ json nope }",
        ] {
            let compose = tool(template, INPUTS).expect("a tool");
            let decided = compose.decide(&StepLog::new(Some(SEED.as_bytes())));
            assert_eq!(text(&decided), template);
        }
        let named = tool(
            "{{ json s }}",
            r#"{"json s": "$.n", "s": "$.s", "fb": "$.nope"}"#,
        )
        .expect("a tool");
        let decided = named.decide(&StepLog::new(Some(br#"{"s": "x", "n": 2}"#)));
        assert_eq!(text(&decided), "2");
    }
}
