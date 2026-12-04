// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The one conversation of a run (srd023-the-run R9.1), with what is counted of
//! it: the replies in a row that were no call, and the tokens.

use super::super::{json, lines};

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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Message {
    role: &'static str,
    content: String,
}

impl Conversation {
    /// Adds what the model is told. Of a text with more lines than `cap` it is
    /// told that many, and how many are left out (srd024-the-tool-kinds R7.3).
    pub(super) fn user(&mut self, text: &[u8], cap: Option<usize>) {
        let content = match cap {
            Some(most) => json::text(&lines::cut(text.to_vec(), most)).into_owned(),
            None => json::text(text).into_owned(),
        };
        self.push("user", content);
    }

    /// Adds what the model answered.
    pub(super) fn assistant(&mut self, reply: &str) {
        self.push("assistant", reply.to_owned());
    }

    /// Takes every message out, and counts on.
    pub(super) fn reset(&mut self) {
        self.messages.clear();
    }

    pub(super) fn count(&mut self, tokens: Tokens) {
        self.tokens.add(tokens);
    }

    /// Returns the messages of a request as JSON, the system's before them.
    pub(super) fn json(&self, system: &str) -> String {
        let system = message("system", system);
        let others = self.messages.iter();
        let others = others.map(|Message { role, content }| message(role, content));
        let messages: Vec<String> = [system].into_iter().chain(others).collect();
        format!("[{}]", messages.join(","))
    }

    fn push(&mut self, role: &'static str, content: String) {
        self.messages.push(Message { role, content });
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
        conversation.assistant("b\n\"");
        let told = r#"[{"content":"S","role":"system"},{"content":"a�\u003c\n\n... 1 lines omitted","role":"user"},"#;
        let answer = r#"{"content":"b\n\"","role":"assistant"}]"#;
        assert_eq!(conversation.json("S"), format!("{told}{answer}"));
        for (input, output) in [(3, 4), (i64::MAX, -1)] {
            conversation.count(Tokens { input, output });
        }
        conversation.refused = 2;
        conversation.reset();
        assert_eq!(conversation.json(""), r#"[{"content":"","role":"system"}]"#);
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
