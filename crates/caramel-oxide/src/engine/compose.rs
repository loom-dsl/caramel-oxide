// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! `compose`: a text built from a template and values that were read
//! (srd024-the-tool-kinds R3). The core builds it with no effect.

use std::collections::BTreeMap;

use thiserror::Error;

use super::json::{self, Value};
use super::log::StepLog;
use super::predicate::Decided;
use super::selector::{ReadError, Selector};

/// The signal of a composed text whose `config` names none.
const COMPOSED: &str = "Composed";
const OPEN: &str = "{{";
const CLOSE: &str = "}}";

/// Why a `compose` tool's `config` is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ComposeConfigError {
    /// A field the tool needs is missing or has another type.
    #[error("config field {0:?} is missing or has another type")]
    Field(&'static str),
    /// An input is no selector.
    #[error("config input {0:?} must be a $.path or $from(label).path selector")]
    Input(String),
}

/// A `compose` tool, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compose {
    tool: String,
    template: String,
    inputs: BTreeMap<String, Selector>,
    fallbacks: BTreeMap<String, String>,
    signal: String,
}

impl Compose {
    /// Creates the tool that `config` of the tool named `tool` declares.
    ///
    /// # Errors
    ///
    /// Returns what is wrong with the `config`, which refuses the profile.
    pub fn new(tool: &str, config: &Value) -> Result<Self, ComposeConfigError> {
        let template = config
            .get("template")
            .and_then(Value::as_str)
            .ok_or(ComposeConfigError::Field("template"))?;
        let signal = match config.get("signal") {
            None => COMPOSED,
            Some(signal) => signal.as_str().ok_or(ComposeConfigError::Field("signal"))?,
        };
        let inputs = texts(config, "inputs")?
            .into_iter()
            .map(|(name, text)| match Selector::parse(&text) {
                Some(selector) => Ok((name, selector)),
                None => Err(ComposeConfigError::Input(name)),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            tool: tool.to_owned(),
            template: template.to_owned(),
            inputs,
            fallbacks: texts(config, "fallbacks")?,
            signal: signal.to_owned(),
        })
    }

    /// Builds the text from the steps of `log`.
    #[must_use]
    pub fn decide(&self, log: &StepLog) -> Decided {
        match self.render(log) {
            Ok(output) => Decided {
                signal: Some(self.signal.clone()),
                output,
            },
            Err(error) => Decided {
                signal: None,
                output: format!("{}: {error}", self.tool),
            },
        }
    }

    /// Puts each value in the place of its slot. What is put in is not searched
    /// for slots, and a slot no input names stays as it is.
    fn render(&self, log: &StepLog) -> Result<String, ReadError> {
        let mut out = String::new();
        let mut rest = self.template.as_str();
        while let Some(start) = rest.find(OPEN) {
            let (before, slot) = rest.split_at(start);
            out.push_str(before);
            let inside = &slot[OPEN.len()..];
            let named = inside
                .split_once(CLOSE)
                .and_then(|(name, after)| Some((self.inputs.get_key_value(name.trim())?, after)));
            if let Some(((name, selector), after)) = named {
                out.push_str(&self.value(name, selector, log)?);
                rest = after;
            } else {
                out.push_str(OPEN);
                rest = inside;
            }
        }
        out.push_str(rest);
        Ok(out)
    }

    fn value(&self, name: &str, selector: &Selector, log: &StepLog) -> Result<String, ReadError> {
        match selector.read(log) {
            Ok(value) => Ok(json::plain(&value)),
            Err(error) if error.is_absent() => {
                Ok(self.fallbacks.get(name).cloned().unwrap_or_default())
            }
            Err(error) => Err(error),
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

    const REQUEST: &str =
        r#"{"s": "{{ n }}", "n": 3, "o": {"z": 1, "a": "<"}, "z": null, "e": "", "t": true}"#;

    fn composed(template: &str) -> (Option<String>, String) {
        let config = format!(
            r#"{{"template": {}, "fallbacks": {{"m": "FB", "e": "FB", "z": "FB"}},
                "inputs": {{"s": "$from(seed).s", "n": "$from(seed).n", "o": "$from(seed).o",
                "z": "$from(seed).z", "e": "$from(seed).e", "t": "$from(seed).t",
                "m": "$from(seed).m", "q": "$from(other).$"}}}}"#,
            json::quoted(template)
        );
        let compose = Compose::new("c", &json::parse(&config).expect("a config")).expect("a tool");
        let decided = compose.decide(&StepLog::new(Some(REQUEST)));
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
            ("no slots\n\n", "no slots\n\n"),
        ] {
            let want = (Some("Composed".to_owned()), want.to_owned());
            assert_eq!(composed(template), want, "{template}");
        }
    }

    #[test]
    fn a_config_names_its_signal_and_only_selectors() {
        let tool = |text: &str| Compose::new("c", &json::parse(text).expect("a config"));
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
    }
}
