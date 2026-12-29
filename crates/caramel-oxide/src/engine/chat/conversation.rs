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

//! The one conversation of a run (srd023-the-run R9.1), with what is counted of
//! it: the replies in a row that were no call, and the tokens.

use super::super::{json, lines};
use super::native::{Call, NativeTools};

/// The tokens that the replies of a run took (srd023-the-run R9.7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    /// The tokens of what the model was sent.
    pub input: i64,
    /// The tokens of what it answered.
    pub output: i64,
}

impl Tokens {
    /// Returns the sum of both, which `max_tokens` is held against.
    pub(in super::super) fn sum(self) -> i64 {
        self.input.saturating_add(self.output)
    }

    fn add(&mut self, more: Self) {
        self.input = self.input.saturating_add(more.input);
        self.output = self.output.saturating_add(more.output);
    }
}

/// A conversation, from its first message on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in super::super) struct Conversation {
    messages: Vec<Message>,
    /// The replies in a row that were reported to be no call.
    pub(super) refused: u64,
    pub(in super::super) tokens: Tokens,
}

/// A message, by whom it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Message {
    User(String),
    /// What the model said, with the native call it made beside that.
    Assistant(String, Option<Call>),
}

impl Conversation {
    /// Adds what the model is told. Of a text with more lines than `cap` it is
    /// told that many, and how many are left out (srd024-the-tool-kinds R7.3).
    pub(super) fn user(&mut self, text: &[u8], cap: Option<usize>) {
        let content = match cap {
            Some(most) => json::text(&lines::cut(text.to_vec(), most)).into_owned(),
            None => json::text(text).into_owned(),
        };
        self.messages.push(Message::User(content));
    }

    /// Adds what the model answered. What it is told next is the result of its
    /// native call (srd024-the-tool-kinds R7.11).
    pub(super) fn assistant(&mut self, said: String, call: Option<Call>) {
        self.messages.push(Message::Assistant(said, call));
    }

    /// Takes every message out, and counts on.
    pub(super) fn reset(&mut self) {
        self.messages.clear();
    }

    pub(super) fn count(&mut self, tokens: Tokens) {
        self.tokens.add(tokens);
    }

    /// Returns the messages of a request as JSON, the system's before them. A
    /// provider that takes native calls is sent them in the form of `native`, and
    /// another one as texts.
    pub(super) fn json(&self, system: &str, native: Option<&NativeTools>) -> String {
        let mut messages = vec![message("system", system)];
        let mut before = None;
        for now in &self.messages {
            messages.push(match now {
                Message::User(told) => match (native, before) {
                    (Some(native), Some(call)) => native.result_message(told, call),
                    _ => message("user", told),
                },
                Message::Assistant(said, Some(call)) => match native {
                    Some(native) => native.call_message(said, call),
                    None => message("assistant", &call.told(said)),
                },
                Message::Assistant(said, None) => message("assistant", said),
            });
            before = match now {
                Message::User(_) => None,
                Message::Assistant(_, call) => call.as_ref(),
            };
        }
        format!("[{}]", messages.join(","))
    }
}

fn message(role: &str, content: &str) -> String {
    format!(r#"{{"content":{},"role":"{role}"}}"#, json::quoted(content))
}

#[cfg(test)]
mod tests {
    use super::{Conversation, Tokens};

    #[test]
    fn the_system_is_first_and_a_reset_keeps_what_is_counted() {
        let mut conversation = Conversation::default();
        conversation.user(b"a\xff<\nb", Some(1));
        conversation.assistant("b\n\"".to_owned(), None);
        let told = r#"[{"content":"S","role":"system"},{"content":"a�\u003c\n\n... 1 lines omitted","role":"user"},"#;
        let answer = r#"{"content":"b\n\"","role":"assistant"}]"#;
        assert_eq!(conversation.json("S", None), format!("{told}{answer}"));
        for (input, output) in [(3, 4), (i64::MAX, -1)] {
            conversation.count(Tokens { input, output });
        }
        conversation.refused = 2;
        conversation.reset();
        let emptied = conversation.json("", None);
        assert_eq!(emptied, r#"[{"content":"","role":"system"}]"#);
        assert_eq!(conversation.refused, 2);
        assert_eq!(
            conversation.tokens,
            Tokens {
                input: i64::MAX,
                output: 3
            }
        );
        assert_eq!(conversation.tokens.sum(), i64::MAX);
    }
}
