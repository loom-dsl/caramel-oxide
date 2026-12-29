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

//! The `config` of the tools of a conversation, and why one is refused
//! (srd024-the-tool-kinds R7.1, R7.12 to R7.14, R8.1, R9).

use std::time::Duration;

use thiserror::Error;

use crate::model::{INVOKE_LLM, Tool, ToolKind};

use super::super::config as tool_config;
use super::super::json::{self, Value};
use super::super::selector::Selector;

/// The fields of an `invoke_llm`.
const INVOKE: [&str; 15] = [
    "model",
    "provider_url",
    DIALECT,
    PROVIDER,
    "manifest_state",
    "response_profile",
    MAX_TIME,
    LLM_TIMEOUT,
    "system_prompt",
    "temperature",
    "seed",
    "num_ctx",
    NATIVE_TOOLS,
    ANSWER_ONLY,
    USER_PROMPT_FROM,
];
const MAX_TIME: &str = "max_time";
const LLM_TIMEOUT: &str = "llm_timeout";
const NATIVE_TOOLS: &str = "native_tools";
const ANSWER_ONLY: &str = "answer_only";
const USER_PROMPT_FROM: &str = "user_prompt_from";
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
    /// Neither `max_time` nor `llm_timeout` is there.
    #[error("config field \"max_time\" or \"llm_timeout\" has to be there")]
    Time,
    /// The user's turn is to be read from no step.
    #[error("config field \"user_prompt_from\" is {0:?}, which is no $from(label) selector")]
    UserPromptFrom(String),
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
    /// How long a call may take: `llm_timeout`, or `max_time` without it.
    pub(super) call_time: Duration,
    /// The longer of the two, which the machine's `command_timeout` has to
    /// pass.
    pub(super) longest: Duration,
    pub(super) system_prompt: String,
    pub(super) profile: ResponseProfile,
    /// The numbers of a request, as JSON.
    pub(super) temperature: String,
    pub(super) seed: String,
    pub(super) num_ctx: Option<String>,
    /// Whether the model makes native tool calls.
    pub(super) native_tools: bool,
    /// Whether the system message is the prompt alone.
    pub(super) answer_only: bool,
    /// The step whose output is the user's turn, in place of the last one's.
    pub(super) user_prompt_from: Option<Selector>,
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
        let max_time = seconds(config, MAX_TIME)?;
        let llm_timeout = seconds(config, LLM_TIMEOUT)?;
        let call_time = llm_timeout.or(max_time).ok_or(ChatConfigError::Time)?;
        let num_ctx = whole(config, "num_ctx")?.filter(|number| *number > 0);
        Ok(Self {
            model: text(config, "model")?,
            provider_url: text(config, "provider_url")?,
            manifest_state: manifest_state(config)?,
            call_time,
            longest: max_time.max(llm_timeout).unwrap_or(call_time),
            system_prompt: prompt.to_owned(),
            profile,
            temperature: json::number(temperature),
            seed: whole(config, "seed")?.unwrap_or(SEED).to_string(),
            num_ctx: num_ctx.map(|number| number.to_string()),
            native_tools: native_tools(config)?,
            answer_only: flag(config, ANSWER_ONLY)?,
            user_prompt_from: user_prompt_from(config)?,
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
    flag(config, NATIVE_TOOLS)
}

/// Returns a flag, which is off where it is not there.
fn flag(config: &Value, field: &'static str) -> Result<bool, ChatConfigError> {
    let on = given(config, field).map(Value::as_bool);
    on.unwrap_or(Some(false))
        .ok_or(ChatConfigError::Field(field))
}

/// Returns a time of a call, a whole number of seconds above 0. Unlike other
/// fields, a null is there and refused (srd024-the-tool-kinds R7.14).
fn seconds(config: &Value, field: &'static str) -> Result<Option<Duration>, ChatConfigError> {
    if config.get(field).is_some_and(Value::is_null) {
        return Err(ChatConfigError::Field(field));
    }
    let Some(seconds) = whole(config, field)? else {
        return Ok(None);
    };
    let seconds = u64::try_from(seconds).ok().filter(|seconds| *seconds > 0);
    let seconds = seconds.ok_or(ChatConfigError::Field(field))?;
    Ok(Some(Duration::from_secs(seconds)))
}

/// Returns the selector of the user's turn: `$from(label).path`, or
/// `$from(label)` for that step's whole output (srd024-the-tool-kinds R7.13).
fn user_prompt_from(config: &Value) -> Result<Option<Selector>, ChatConfigError> {
    if given(config, USER_PROMPT_FROM).is_none() {
        return Ok(None);
    }
    let text = text(config, USER_PROMPT_FROM)?;
    let selector = Selector::labelled(&text).or_else(|| Selector::whole(&text));
    selector
        .map(Some)
        .ok_or(ChatConfigError::UserPromptFrom(text))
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

    use super::{ChatConfigError, Config, Selector, Value, only, parse_response};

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
            assert_eq!(config.call_time.as_secs(), 600);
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
    fn a_call_takes_llm_timeout_in_the_place_of_max_time() {
        let seconds = |config: Config| (config.call_time.as_secs(), config.longest.as_secs());
        for (more, want) in [
            (json!({}), (600, 600)),
            (json!({"llm_timeout": 30}), (30, 600)),
            (json!({"llm_timeout": 900}), (900, 900)),
            (json!({"max_time": null, "llm_timeout": 30}), (0, 0)),
            (json!({"max_time": 600.0, "llm_timeout": 30.0}), (30, 600)),
        ] {
            let config = config(&more);
            if want == (0, 0) {
                assert_eq!(config, Err(ChatConfigError::Field("max_time")), "{more}");
            } else {
                assert_eq!(config.map(seconds), Ok(want), "{more}");
            }
        }
        let mut alone = json!({"llm_timeout": 5});
        alone["max_time"] = Value::Null;
        let field = ChatConfigError::Field;
        for (more, want) in [
            (json!({"llm_timeout": 0}), field("llm_timeout")),
            (json!({"llm_timeout": -1}), field("llm_timeout")),
            (json!({"llm_timeout": 1.5}), field("llm_timeout")),
            (json!({"llm_timeout": "1"}), field("llm_timeout")),
            (json!({"llm_timeout": null}), field("llm_timeout")),
        ] {
            assert_eq!(config(&more), Err(want), "{more}");
        }
    }

    #[test]
    fn the_users_turn_is_read_from_a_step() {
        for (from, want) in [
            ("$from(ctx)", Some("$from(ctx)")),
            ("$from(ctx).$", Some("$from(ctx).$")),
            ("$from(ctx).body.q", Some("$from(ctx).body.q")),
            ("$from(ctx:Ran).q", Some("$from(ctx:Ran).q")),
            ("$.q", None),
            ("$from(ctx).", None),
            ("$from()", None),
            ("the question", None),
        ] {
            let config = config(&json!({"user_prompt_from": from}));
            match want {
                Some(text) => {
                    let read = config.expect("a config").user_prompt_from;
                    assert_eq!(read.as_ref().map(Selector::text), Some(text));
                }
                None => assert_eq!(
                    config,
                    Err(ChatConfigError::UserPromptFrom(from.to_owned()))
                ),
            }
        }
        let read = |more| config(&more).map(|config| config.user_prompt_from.is_some());
        assert_eq!(read(json!({})), Ok(false));
        assert_eq!(read(json!({"user_prompt_from": null})), Ok(false));
        let field = Err(ChatConfigError::Field("user_prompt_from"));
        assert_eq!(read(json!({"user_prompt_from": ""})), field);
        assert_eq!(read(json!({"user_prompt_from": 5})), field);
        let only = |more| config(&more).map(|config| config.answer_only);
        assert_eq!(only(json!({"answer_only": true})), Ok(true));
        assert_eq!(only(json!({})), Ok(false));
        let field = Err(ChatConfigError::Field("answer_only"));
        assert_eq!(only(json!({"answer_only": "true"})), field);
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
