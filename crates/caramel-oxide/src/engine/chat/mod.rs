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

//! The six builtins of a conversation with a model: `invoke_llm` asks it,
//! `parse_response` reads its reply as the call of a tool, and the four small
//! ones are about a reply that is no call, about the conversation, and about its
//! end (srd024-the-tool-kinds R7 to R9).
//!
//! Only `invoke_llm` needs a host. The core builds its whole request, the
//! system message with the tools' schemas among it, and reads the answer, so a
//! host sends bytes and gives bytes back. The conversation is the run's, not a
//! tool's, so that every step that asks a model uses the same one
//! (srd023-the-run R9.1).

mod choice;
mod config;
mod conversation;
mod manifest;
mod native;
mod provider;
mod reply;
pub(super) mod scan;
mod template;
mod written;

use std::collections::BTreeMap;
use std::time::Duration;

use crate::model::{Classification, Dialect, INVOKE_LLM, Tool};

use super::go;
use super::json::{self, Value};
use super::log::{Decided, LogStep, SEED, StepLog};
use super::signal::{
    ARGUMENTS_REJECTED, BUDGET_EXHAUSTED, LLM_RESPONDED, PARSE_FAILED, TASK_COMPLETED, TOOL_DONE,
};

pub use config::ChatConfigError;
pub use conversation::Tokens;

pub(super) use choice::{Choices, agree};
pub(super) use conversation::Conversation;
pub(super) use reply::Chosen;

use config::Config;
use native::Call;
use provider::Provider;
use reply::Known;

const PARSE_RESPONSE: &str = "parse_response";
const REPORT_PARSE_ERROR: &str = "report_parse_error";
const RESET_HISTORY: &str = "reset_history";
const NUDGE_REREAD: &str = "nudge_reread";
const DONE: &str = "done";

/// What the model is told at the start, and after an empty request.
const BEGIN: &str = "Begin.";
const RESUME: &str = "Resume.";
/// The slot of a `feedback_template`.
const ERROR: &str = "{{error}}";

/// The status of an answer that holds a reply.
const OK: u16 = 200;
/// The most bytes that an answer may have (srd024-the-tool-kinds R7.6).
const MAX_RESPONSE: usize = 1_048_576;
/// The most bytes of a refused request's answer that a step's output has.
const MAX_SHOWN: usize = 4_096;

/// The effect of an `invoke_llm` step, which a host performs
/// (srd024-the-tool-kinds R7.2, R7.7). It is a POST of JSON, with no credential
/// and no network policy: the profile itself names the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatRequest {
    /// The URL.
    pub url: String,
    /// The body, which is JSON.
    pub body: Vec<u8>,
    /// How long the exchange may take, its redirects among it.
    pub timeout: Duration,
    /// The most bytes an answer's body may have.
    pub max_response_bytes: usize,
}

/// How a request to a provider ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatEnd {
    /// The provider answered, with any status.
    Answered {
        /// The HTTP status.
        status: u16,
        /// The whole body, decompressed.
        body: Vec<u8>,
    },
    /// No answer began: there was no connection, it broke, or the time was up.
    NoAnswer {
        /// The URL of the request that had none, which is another one after a
        /// redirect. It holds no password.
        url: String,
        /// The host's own words.
        reason: String,
    },
    /// An answer began, and its body is too long, broke off, or cannot be
    /// decompressed.
    Unread,
}

/// What a provider's answer holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Reply {
    text: String,
    /// The native call it makes beside its text.
    call: Option<Call>,
    tokens: Tokens,
}

/// A builtin of a conversation, read from its `config`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ChatTool {
    Invoke(Box<Invoke>),
    Parse(Parse),
    Report(Report),
    Reset,
    /// With the text that is added.
    Nudge(String),
    Done,
}

/// An `invoke_llm`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Invoke {
    config: Config,
    provider: Provider,
    /// The system message, which is the same for each request.
    system: String,
    /// The tools beside it, when the model makes native calls and has any.
    tools: Option<String>,
}

/// A `parse_response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Parse {
    state: String,
    tools: BTreeMap<String, Known>,
    /// Whether the reply may be one call as a whole (R8.2).
    whole: bool,
    /// What every reply that is a call fails with.
    unkept: bool,
}

/// A `report_parse_error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Report {
    template: String,
    /// The replies in a row that may be no call, or 0 without a limit.
    limit: u64,
    unkept: bool,
}

impl ChatTool {
    /// Creates the builtin `init` that `tool` declares, or returns `None` when it
    /// is none of a conversation. `limit` is the machine's
    /// `max_consecutive_parse_errors`, or 0.
    pub(super) fn new(
        init: &str,
        tool: &Tool,
        config: &Value,
        dialect: Option<&Dialect>,
        choices: &Choices,
        limit: u64,
    ) -> Option<Result<Self, ChatConfigError>> {
        // The count of the replies is what the two tools that keep it leave for
        // their undo, and without a limit nothing is counted (R-TOOL-008,
        // srd023-the-run R9.5).
        let unkept = limit == 0 && !tool.side_effects.is_empty() && is_reversible(tool);
        Some(match init {
            INVOKE_LLM => {
                Invoke::new(config, dialect, choices).map(|invoke| Self::Invoke(Box::new(invoke)))
            }
            PARSE_RESPONSE => config::parse_response(config).map(|state| {
                Self::Parse(Parse {
                    tools: choices.known(&state),
                    whole: choices.is_native(&state),
                    state,
                    unkept,
                })
            }),
            REPORT_PARSE_ERROR => config::only(config, "feedback_template").map(|template| {
                Self::Report(Report {
                    template,
                    limit,
                    unkept,
                })
            }),
            RESET_HISTORY => Ok(Self::Reset),
            NUDGE_REREAD => config::only(config, "nudge_text").map(Self::Nudge),
            DONE => Ok(Self::Done),
            _ => return None,
        })
    }

    /// Returns how long the tool may take by itself, when it waits for a model.
    pub(super) fn limit(&self) -> Option<Duration> {
        match self {
            Self::Invoke(invoke) => Some(invoke.config.longest),
            _ => None,
        }
    }

    /// Returns the state whose tools it offers a model or takes a call of.
    pub(super) fn manifest_state(&self) -> Option<&str> {
        match self {
            Self::Invoke(invoke) => Some(&invoke.config.manifest_state),
            Self::Parse(parse) => Some(&parse.state),
            _ => None,
        }
    }

    /// Returns the request the step needs a host for, or how the step ended.
    /// The step that ended last in `log` is the one before it, whose output a
    /// model is told at most `cap` lines of.
    pub(super) fn request(
        &self,
        tool: &str,
        conversation: &mut Conversation,
        log: &StepLog,
        cap: Option<usize>,
    ) -> Result<ChatRequest, Decided> {
        let arrived = log.last();
        let output = arrived.map_or(&[][..], |step| &step.output);
        Err(match self {
            Self::Invoke(invoke) => {
                // The user's turn read from another step is told whole, and a
                // read that fails asks no model (srd024-the-tool-kinds R7.13).
                match &invoke.config.user_prompt_from {
                    None => conversation.user(told(arrived), cap),
                    Some(from) => match from.read(log) {
                        Ok(read) => conversation.user(&read.plain(), None),
                        Err(error) => return Err(Decided::failed(error.to_string())),
                    },
                }
                return Ok(invoke.request(conversation));
            }
            Self::Parse(parse) => parse.decide(tool, conversation, output),
            Self::Report(report) => report.decide(tool, conversation, output),
            Self::Reset => {
                conversation.reset();
                Decided::raised(TOOL_DONE, BEGIN)
            }
            Self::Nudge(text) => {
                Decided::raised(TOOL_DONE, [output, b"\n\n", text.as_bytes()].concat())
            }
            Self::Done => Decided::raised(TASK_COMPLETED, "task completed"),
        })
    }

    /// Reads the provider's answer.
    pub(super) fn decide(&self, conversation: &mut Conversation, end: ChatEnd) -> Decided {
        let Self::Invoke(invoke) = self else {
            return Decided::failed("the tool asks no model");
        };
        match invoke.read(end) {
            Ok(Reply { text, call, tokens }) => {
                let output = call.as_ref().map_or(&text, |call| &call.text).clone();
                conversation.assistant(text, call);
                conversation.count(tokens);
                Decided::raised(LLM_RESPONDED, output)
            }
            Err(reason) => {
                let error = json::text(&reason).into_owned();
                Decided::broken(reason, error)
            }
        }
    }

    /// Takes the reply that a script has in place of a model's, which the
    /// conversation then has too.
    pub(super) fn raised(&self, conversation: &mut Conversation, signal: &str, output: &[u8]) {
        if matches!(self, Self::Invoke(_)) && signal == LLM_RESPONDED {
            conversation.assistant(json::text(output).into_owned(), None);
        }
    }
}

/// Says whether a tool is declared to be reversible, as one of these categories
/// is without a word about it.
fn is_reversible(tool: &Tool) -> bool {
    if let Some(class) = &tool.reversibility {
        return class.value == Classification::Reversible;
    }
    let category = tool.category.as_ref().map(|at| at.value.as_str());
    matches!(category, Some("word" | "stateful_internal"))
}

/// Returns what the model is told: the output of the step before, or at the
/// start the run's request.
fn told(arrived: Option<&LogStep>) -> &[u8] {
    match arrived {
        None => BEGIN.as_bytes(),
        Some(step) if step.tool == SEED && step.output.is_empty() => RESUME.as_bytes(),
        Some(step) => &step.output,
    }
}

impl Invoke {
    fn new(
        config: &Value,
        dialect: Option<&Dialect>,
        choices: &Choices,
    ) -> Result<Self, ChatConfigError> {
        let config = Config::new(config)?;
        let mut provider = Provider::new(dialect.ok_or(ChatConfigError::NoDialect)?)?;
        let shown = choices.shown(&config.manifest_state);
        let prompt = &config.system_prompt;
        let (system, tools) = if config.native_tools {
            let native = provider.native.as_ref();
            let native = native.ok_or(ChatConfigError::NativeTools)?;
            (
                manifest::native_system(prompt, &shown),
                native.tools(&shown),
            )
        } else {
            // What the dialect says of native calls is held to its rules and not
            // used.
            provider.native = None;
            (manifest::system(prompt, &config.profile, &shown), None)
        };
        // With answer_only the system message is the prompt alone
        // (srd024-the-tool-kinds R7.12).
        let system = if config.answer_only {
            prompt.clone()
        } else {
            system
        };
        Ok(Self {
            config,
            provider,
            system,
            tools,
        })
    }

    fn request(&self, conversation: &Conversation) -> ChatRequest {
        let Self {
            config, provider, ..
        } = self;
        let model = json::quoted(&config.model);
        let messages = conversation.json(&self.system, provider.native.as_ref());
        let values = [
            (provider::MODEL, Some(&*model)),
            (provider::MESSAGES, Some(&*messages)),
            (provider::TEMPERATURE, Some(&*config.temperature)),
            (provider::SEED, Some(&*config.seed)),
            (provider::NUM_CTX, config.num_ctx.as_deref()),
            (provider::TOOLS, self.tools.as_deref()),
        ];
        let base = config.provider_url.trim_end_matches('/');
        ChatRequest {
            url: format!("{base}{}", provider.path),
            body: provider.body(&values).into_bytes(),
            timeout: config.call_time,
            max_response_bytes: MAX_RESPONSE,
        }
    }

    /// Returns what an answer holds, or the output of the step that failed
    /// (srd024-the-tool-kinds R7.6).
    fn read(&self, end: ChatEnd) -> Result<Reply, Vec<u8>> {
        let Provider { name, path, .. } = &self.provider;
        match end {
            ChatEnd::Answered { status: OK, body } => {
                self.provider.read(&body).map_err(String::into_bytes)
            }
            ChatEnd::Answered { status, body } => {
                let signal = self.provider.signal(status).unwrap_or("unmapped");
                let said = format!("{name} {path} returned status {status} ({signal}): ");
                let body = body.get(..MAX_SHOWN).unwrap_or(&body);
                Err([said.as_bytes(), trimmed(body)].concat())
            }
            ChatEnd::NoAnswer { url, reason } => {
                let url = go::quoted(&url);
                Err(format!("{name} chat request failed: Post {url}: {reason}").into_bytes())
            }
            ChatEnd::Unread => Err(format!(
                "read {name} chat response: exceeds {MAX_RESPONSE} bytes or failed"
            )
            .into_bytes()),
        }
    }
}

/// Returns `bytes` without the white space at its ends. Bytes that are no UTF-8
/// are none.
fn trimmed(bytes: &[u8]) -> &[u8] {
    let length = |text: &str, rest: &str| text.len() - rest.len();
    let mut chunks = bytes.utf8_chunks();
    let first = chunks.next().map_or("", |chunk| chunk.valid());
    let start = length(first, first.trim_start());
    let rest = &bytes[start..];
    let last = rest.utf8_chunks().last();
    let last = last.filter(|chunk| chunk.invalid().is_empty());
    let last = last.map_or("", |chunk| chunk.valid());
    &rest[..rest.len() - length(last, last.trim_end())]
}

impl Parse {
    fn decide(&self, tool: &str, conversation: &mut Conversation, reply: &[u8]) -> Decided {
        let reply = json::text(reply);
        let read = reply::read(&reply, self.whole, &self.state, &self.tools);
        let (signal, output) = match read {
            reply::Reply::Call(message) => (TOOL_DONE, message),
            reply::Reply::Done(summary) => (TASK_COMPLETED, summary),
            reply::Reply::Refused(reason) => return Decided::raised(PARSE_FAILED, reason),
        };
        conversation.refused = 0;
        if self.unkept {
            return Decided::failed(no_receipt(tool, signal));
        }
        Decided::raised(signal, output)
    }
}

impl Report {
    /// Tells the model what was wrong with its reply, until it was told so too
    /// often in a row (srd023-the-run R9.5).
    fn decide(&self, tool: &str, conversation: &mut Conversation, error: &[u8]) -> Decided {
        if self.unkept {
            return Decided::failed(no_receipt(tool, TOOL_DONE));
        }
        conversation.refused += 1;
        if self.limit > 0 && conversation.refused >= self.limit {
            let said = b"parse error retry limit reached: ";
            return Decided::raised(BUDGET_EXHAUSTED, [said, error].concat());
        }
        let mut output = Vec::new();
        for (index, text) in self.template.split(ERROR).enumerate() {
            output.extend_from_slice(if index > 0 { error } else { &[] });
            output.extend_from_slice(text.as_bytes());
        }
        Decided::raised(TOOL_DONE, output)
    }
}

fn no_receipt(tool: &str, signal: &str) -> String {
    format!(
        "tool {tool} changed state and reported {signal} without a receipt, so its effect could \
         not be reversed after a restart"
    )
}

/// Returns the end of a step whose tool did not run, because the model gave it
/// arguments with this `fault` (srd023-the-run R9.4).
pub(super) fn rejected(tool: &str, fault: &str) -> Decided {
    let (tool, fault) = (json::quoted(tool), json::quoted(fault));
    let output = format!(r#"{{"tool":{tool},"reason":{fault}}}"#);
    Decided::raised(ARGUMENTS_REJECTED, output)
}

#[cfg(test)]
mod tests {
    use super::{ChatTool, Conversation, StepLog, rejected, trimmed};

    #[test]
    fn done_says_that_the_task_is_completed() {
        let log = StepLog::default();
        let done = ChatTool::Done.request("done", &mut Conversation::default(), &log, None);
        let done = done.expect_err("the tool needs no host");
        assert_eq!(done.signal.as_deref(), Some("TaskCompleted"));
        assert_eq!(done.output, b"task completed");
    }

    #[test]
    fn arguments_are_rejected_with_the_tool_and_the_reason() {
        let output = rejected("a", "b is \"<\"").output;
        let want = r#"{"tool":"a","reason":"b is \"\u003c\""}"#;
        assert_eq!(String::from_utf8_lossy(&output), want);
    }

    #[test]
    fn the_white_space_around_a_body_is_left_out() {
        for (body, want) in [
            (&b" \n a b \r\n"[..], &b"a b"[..]),
            (b"\xc2\xa0a\xe3\x80\x80", b"a"),
            (b" \xff \xc3", b"\xff \xc3"),
            (b"a \xff ", b"a \xff"),
            (b" ", b""),
            (b"", b""),
        ] {
            assert_eq!(trimmed(body), want, "{body:?}");
        }
    }
}
