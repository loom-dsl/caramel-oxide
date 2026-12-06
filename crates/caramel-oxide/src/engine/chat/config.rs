// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The `config` of the tools of a conversation, and why one is refused
//! (srd024-the-tool-kinds R7.1, R8.1, R9).

use std::time::Duration;

use thiserror::Error;

use crate::model::{INVOKE_LLM, Tool, ToolKind};

use super::super::config as tool_config;
use super::super::json::{self, Value};

/// The fields of an `invoke_llm`.
const INVOKE: [&str; 12] = [
    "model",
    "provider_url",
    DIALECT,
    PROVIDER,
    "manifest_state",
    "response_profile",
    "max_time",
    "system_prompt",
    "temperature",
    "seed",
    "num_ctx",
    NATIVE_TOOLS,
];
const NATIVE_TOOLS: &str = "native_tools";
const MANIFEST_STATE: &str = "manifest_state";
const DIALECT: &str = "dialect";
const PROVIDER: &str = "provider";
/// The provider that may stand in place of a dialect (srd024-the-tool-kinds
/// R7.1).
const OLLAMA: &str = "ollama";
const SEED: i64 = 42;

/// How a model is asked to write a call, and whether it is told to write
/// nothing else (srd024-the-tool-kinds R7.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ResponseProfile {
    pub(super) name: &'static str,
    /// The tags a call is asked for in.
    pub(super) envelope: (&'static str, &'static str),
    /// Whether the model is told to include no other text.
    pub(super) strict: bool,
}

/// The response profiles there are.
const PROFILES: [ResponseProfile; 2] = [
    ResponseProfile {
        name: "qwen",
        envelope: ("[tool_call]", "[/tool_call]"),
        strict: true,
    },
    ResponseProfile {
        name: "granite",
        envelope: ("[tool_call]", "[/tool_call]"),
        strict: false,
    },
];

/// Why a tool of a conversation is refused when the profile is loaded.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChatConfigError {
    /// A field is missing, empty, or of another type.
    #[error("config field {0:?} is missing, empty, or of another type")]
    Field(&'static str),
    /// A field is none of the tool's.
    #[error("config field {0:?} is none the tool has")]
    Unknown(String),
    /// The response profile is neither `qwen` nor `granite`.
    #[error("response_profile {0:?} is none the engine has")]
    ResponseProfile(String),
    /// Both a provider and a dialect are named.
    #[error(
        "invoke_llm config names both provider {provider:?} and dialect {dialect:?}; a dialect \
         replaces the provider"
    )]
    Both {
        /// The provider, as written.
        provider: String,
        /// The dialect's path, as written.
        dialect: String,
    },
    /// The provider is another than `ollama`.
    #[error("unsupported invoke_llm provider {0:?}; name a dialect instead")]
    Provider(String),
    /// The `dialect` leads to no model dialect.
    #[error("config field \"dialect\" leads to no model dialect")]
    NoDialect,
    /// A field of the dialect is missing, or nothing can be read by it.
    #[error("the model dialect has no {0} that can be used")]
    Dialect(&'static str),
    /// The provider takes a credential.
    #[error("the model dialect has the auth type {0:?}, and the engine has none but \"none\"")]
    Auth(String),
    /// A text in the dialect has a slot that no value of a request fills there.
    #[error("the model dialect has {0:?}, which is no slot that stands there")]
    Slot(String),
    /// The messages stand in the dialect's body not at all or more than once.
    #[error("the model dialect's body has to have the messages once")]
    Messages,
    /// The tools stand in the body of a dialect without native tool calls, or not
    /// once in that of one with them.
    #[error(
        "the model dialect's body has to have the tools once with native_tools, and not without"
    )]
    Tools,
    /// The binding has native tool calls on, and its dialect has none.
    #[error("config field \"native_tools\" is on, and the model dialect has no native_tools")]
    NativeTools,
}

/// What an `invoke_llm` asks, and with what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Config {
    pub(super) model: String,
    pub(super) provider_url: String,
    pub(super) manifest_state: String,
    pub(super) max_time: Duration,
    pub(super) system_prompt: String,
    pub(super) profile: ResponseProfile,
    /// The numbers of a request, as JSON.
    pub(super) temperature: String,
    pub(super) seed: String,
    pub(super) num_ctx: Option<String>,
    /// Whether the model makes native tool calls.
    pub(super) native_tools: bool,
}

impl Config {
    /// Reads the `config` of an `invoke_llm`. A null is a field that is not
    /// there.
    pub(super) fn new(config: &Value) -> Result<Self, ChatConfigError> {
        known(config, &INVOKE)?;
        dialect(config)?;
        let profile = text(config, "response_profile")?;
        let profile = PROFILES
            .into_iter()
            .find(|known| known.name == profile)
            .ok_or(ChatConfigError::ResponseProfile(profile))?;
        let prompt = match given(config, "system_prompt") {
            None => "",
            Some(prompt) => prompt
                .as_str()
                .ok_or(ChatConfigError::Field("system_prompt"))?,
        };
        let temperature = match given(config, "temperature") {
            None => 0.0,
            Some(number) => number
                .as_f64()
                .ok_or(ChatConfigError::Field("temperature"))?,
        };
        let max_time = whole(config, "max_time")?;
        let max_time = max_time.and_then(|seconds| u64::try_from(seconds).ok());
        let max_time = max_time.filter(|seconds| *seconds > 0);
        let num_ctx = whole(config, "num_ctx")?.filter(|number| *number > 0);
        Ok(Self {
            model: text(config, "model")?,
            provider_url: text(config, "provider_url")?,
            manifest_state: manifest_state(config)?,
            max_time: Duration::from_secs(max_time.ok_or(ChatConfigError::Field("max_time"))?),
            system_prompt: prompt.to_owned(),
            profile,
            temperature: json::number(temperature),
            seed: whole(config, "seed")?.unwrap_or(SEED).to_string(),
            num_ctx: num_ctx.map(|number| number.to_string()),
            native_tools: native_tools(config)?,
        })
    }
}

/// Returns the state of an `invoke_llm` that has native tool calls on.
pub(super) fn native_state(tool: &Tool) -> Option<String> {
    let Some(ToolKind::Builtin(builtin)) = &tool.kind else {
        return None;
    };
    let asks = builtin.init.as_ref()?.value == INVOKE_LLM;
    let config = json::declared(&builtin.config.as_ref()?.value);
    let native = asks && native_tools(&config).unwrap_or_default();
    native.then(|| manifest_state(&config).ok())?
}

/// Reads the `config` of a `parse_response`, which is a state alone.
pub(super) fn parse_response(config: &Value) -> Result<String, ChatConfigError> {
    known(config, &[MANIFEST_STATE])?;
    manifest_state(config)
}

/// Reads a `config` that has one text alone.
pub(super) fn only(config: &Value, field: &'static str) -> Result<String, ChatConfigError> {
    known(config, &[field])?;
    text(config, field)
}

/// Holds the config to a dialect, or to the provider `ollama` in its place,
/// and to not both (srd024-the-tool-kinds R7.1).
fn dialect(config: &Value) -> Result<(), ChatConfigError> {
    match (given(config, DIALECT), given(config, PROVIDER)) {
        (Some(_), None) => text(config, DIALECT).map(drop),
        (Some(_), Some(_)) => Err(ChatConfigError::Both {
            dialect: text(config, DIALECT)?,
            provider: text(config, PROVIDER)?,
        }),
        (None, Some(_)) => match text(config, PROVIDER)? {
            provider if provider == OLLAMA => Ok(()),
            provider => Err(ChatConfigError::Provider(provider)),
        },
        (None, None) => Err(ChatConfigError::Field(DIALECT)),
    }
}

fn native_tools(config: &Value) -> Result<bool, ChatConfigError> {
    let on = given(config, NATIVE_TOOLS).map(Value::as_bool);
    on.unwrap_or(Some(false))
        .ok_or(ChatConfigError::Field(NATIVE_TOOLS))
}

fn manifest_state(config: &Value) -> Result<String, ChatConfigError> {
    text(config, MANIFEST_STATE)
}

fn known(config: &Value, fields: &[&str]) -> Result<(), ChatConfigError> {
    tool_config::known(config, fields).map_err(ChatConfigError::Unknown)
}

/// Returns a field that is there.
fn given<'c>(config: &'c Value, field: &str) -> Option<&'c Value> {
    config.get(field).filter(|value| !value.is_null())
}

/// Returns a text that is there and not empty.
fn text(config: &Value, field: &'static str) -> Result<String, ChatConfigError> {
    let text = tool_config::text(config, field).map(str::to_owned);
    text.ok_or(ChatConfigError::Field(field))
}

/// Returns a whole number, which may be written with a fraction that is 0.
fn whole(config: &Value, field: &'static str) -> Result<Option<i64>, ChatConfigError> {
    let Some(value) = given(config, field) else {
        return Ok(None);
    };
    let float = || {
        let number = value.as_f64().filter(|number| number.fract() == 0.0)?;
        let whole = json::whole(number);
        // A number past the ends of a whole number is none.
        (whole > i64::MIN && whole < i64::MAX).then_some(whole)
    };
    let number = value.as_i64().or_else(float);
    number.map(Some).ok_or(ChatConfigError::Field(field))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ChatConfigError, Config, Value, only, parse_response};

    /// The fields an `invoke_llm` has to have, with those of `more` in their
    /// places.
    fn config(more: &Value) -> Result<Config, ChatConfigError> {
        let mut config = json!({
            "model": "m", "provider_url": "http://h", "dialect": "d.yaml",
            "manifest_state": "Work", "response_profile": "qwen", "max_time": 600,
            "system_prompt": "",
        });
        let fields = config.as_object_mut().expect("an object");
        for (name, value) in more.as_object().expect("an object") {
            fields.insert(name.clone(), value.clone());
        }
        Config::new(&config)
    }

    #[test]
    fn the_numbers_of_a_request_are_written_as_json() {
        for (more, temperature, seed, num_ctx) in [
            (json!({}), "0", "42", None),
            (json!({"seed": null, "num_ctx": null}), "0", "42", None),
            (
                json!({"temperature": 1.10, "seed": -5, "num_ctx": 2.0}),
                "1.1",
                "-5",
                Some("2"),
            ),
            (
                json!({"temperature": 1e-7, "seed": 123_456_789_012_345_678_i64, "num_ctx": 0}),
                "1e-7",
                "123456789012345678",
                None,
            ),
            (json!({"seed": 1e3, "num_ctx": -3}), "0", "1000", None),
        ] {
            let config = config(&more).expect("a config");
            assert_eq!(config.temperature, temperature, "{more}");
            assert_eq!(config.seed, seed);
            assert_eq!(config.num_ctx.as_deref(), num_ctx);
            assert_eq!(config.max_time.as_secs(), 600);
        }
    }

    #[test]
    fn native_tool_calls_are_off_where_nothing_turns_them_on() {
        for (more, want) in [
            (json!({}), false),
            (json!({"native_tools": null}), false),
            (json!({"native_tools": false}), false),
            (json!({"native_tools": true}), true),
        ] {
            assert_eq!(config(&more).expect("a config").native_tools, want);
        }
    }

    #[test]
    fn a_system_prompt_may_be_left_out() {
        for (more, want) in [
            (json!({"system_prompt": null}), ""),
            (json!({"system_prompt": "S"}), "S"),
        ] {
            assert_eq!(config(&more).expect("a config").system_prompt, want);
        }
    }

    #[test]
    fn a_config_that_asks_nothing_is_refused() {
        let field = ChatConfigError::Field;
        for (more, want) in [
            (json!({"model": ""}), field("model")),
            (json!({"provider_url": 5}), field("provider_url")),
            (json!({"dialect": null}), field("dialect")),
            (json!({"manifest_state": null}), field("manifest_state")),
            (json!({"max_time": 0}), field("max_time")),
            (json!({"max_time": "600"}), field("max_time")),
            (json!({"max_time": 1.5}), field("max_time")),
            (json!({"max_time": 1e30}), field("max_time")),
            (json!({"system_prompt": 5}), field("system_prompt")),
            (json!({"temperature": "0"}), field("temperature")),
            (json!({"seed": 0.5}), field("seed")),
            (json!({"num_ctx": true}), field("num_ctx")),
            (json!({"native_tools": "true"}), field("native_tools")),
            (json!({"native_tools": 1}), field("native_tools")),
            (
                json!({"response_profile": "gemma"}),
                ChatConfigError::ResponseProfile("gemma".to_owned()),
            ),
            (
                json!({"top_p": 1}),
                ChatConfigError::Unknown("top_p".to_owned()),
            ),
        ] {
            assert_eq!(config(&more), Err(want), "{more}");
        }
    }

    #[test]
    fn the_small_tools_have_one_text_each() {
        let state = json!({"manifest_state": "Work"});
        assert_eq!(parse_response(&state).as_deref(), Ok("Work"));
        let more = json!({"manifest_state": "Work", "response_profile": "qwen"});
        let unknown = ChatConfigError::Unknown("response_profile".to_owned());
        assert_eq!(parse_response(&more), Err(unknown));
        let text = |config| only(&config, "nudge_text");
        assert_eq!(text(json!({"nudge_text": " "})).as_deref(), Ok(" "));
        let missing = Err(ChatConfigError::Field("nudge_text"));
        assert_eq!(text(json!({})), missing);
        assert_eq!(text(json!({"nudge_text": ""})), missing);
        assert_eq!(text(Value::Null), missing);
    }
}
