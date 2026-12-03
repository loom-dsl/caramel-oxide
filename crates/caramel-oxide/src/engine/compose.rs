// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `compose`: a text built from a template and values that were read
//! (srd024-the-tool-kinds R3). The core builds it with no effect.

use std::collections::BTreeMap;

use thiserror::Error;

use super::json::Value;
use super::log::{Decided, StepLog};
use super::selector::Selector;

/// The signal of a composed text whose `config` names none.
const COMPOSED: &str = "Composed";
/// The fields a `config` may have.
const FIELDS: [&str; 4] = ["template", "inputs", "fallbacks", "signal"];
const OPEN: &str = "{{";
const CLOSE: &str = "}}";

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
}

/// A `compose` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compose {
    template: String,
    inputs: BTreeMap<String, Selector>,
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
        let mut fields = config.as_object().into_iter().flatten();
        if let Some((field, _)) = fields.find(|(field, _)| !FIELDS.contains(&field.as_str())) {
            return Err(ComposeConfigError::Unknown(field.clone()));
        }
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
        let inputs: BTreeMap<String, Selector> = texts(config, "inputs")?
            .into_iter()
            .map(|(name, text)| match Selector::parse(&text) {
                Ok(Some(selector)) => Ok((name, selector)),
                Ok(None) | Err(_) => Err(ComposeConfigError::Input(name)),
            })
            .collect::<Result<_, _>>()?;
        let fallbacks = texts(config, "fallbacks")?;
        if let Some(name) = fallbacks.keys().find(|name| !inputs.contains_key(*name)) {
            return Err(ComposeConfigError::Fallback(name.clone()));
        }
        Ok(Self {
            template: template.to_owned(),
            inputs,
            fallbacks,
            signal: signal.to_owned(),
        })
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
            if let Some((name, selector, after)) = self.slot(slot) {
                out.extend(self.value(name, selector, log));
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

    /// Returns the input whose slot `text` begins with, and what follows it. A
    /// slot holds the name alone, or with one space on each side.
    fn slot<'a>(&self, text: &'a str) -> Option<(&str, &Selector, &'a str)> {
        let (inside, after) = text.strip_prefix(OPEN)?.split_once(CLOSE)?;
        let spaced = inside.strip_prefix(' ').and_then(|n| n.strip_suffix(' '));
        let mut names = [Some(inside), spaced].into_iter().flatten();
        let (name, selector) = names.find_map(|name| self.inputs.get_key_value(name))?;
        Some((name, selector, after))
    }

    /// Reads an input as plain text, and takes its fallback when there is
    /// nothing to read, a field of an output that is no JSON object among that.
    fn value(&self, name: &str, selector: &Selector, log: &StepLog) -> Vec<u8> {
        match selector.read(log) {
            Ok(read) => read.plain(),
            Err(_) => self.fallbacks.get(name).cloned().unwrap_or_default().into(),
        }
    }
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
}
