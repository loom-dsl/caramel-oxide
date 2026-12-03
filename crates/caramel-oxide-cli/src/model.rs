// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The refusal of a word with a model (srd023-the-run R2.5, st030).
//!
//! caramel-oxide has no tool that asks a model. A word has one when a tool that
//! its profile selects is the builtin `invoke_llm`, and a word that would start
//! such a word is refused for it too. This is found before the engine is built,
//! so that the person reads this message, and not the first builtin that the
//! engine lacks.

use std::collections::{BTreeSet, VecDeque};

use caramel_oxide::check::{Agent, Checked};
use caramel_oxide::model::{Target, ToolKind};

/// The builtin that sends a conversation to a model.
const ASKS_A_MODEL: &str = "invoke_llm";

/// The variable that the canary's launcher reads to choose the Go engine. It is
/// the cli's alone: the engine core does not name it.
const ENGINE_VARIABLE: &str = "AGENT_KERNEL_ENGINE";

/// Returns the message for the nearest word with a model that the word of
/// `profile` is or would start, when there is one. `child` loads the agent of a
/// child's profile; a child that it cannot load is left to the check of the
/// children.
pub(crate) fn refusal<E>(
    profile: &str,
    agent: &Checked<Agent>,
    mut child: impl FnMut(&str) -> Result<Checked<Agent>, E>,
) -> Option<String> {
    let first = name(profile, agent.get());
    let mut seen = BTreeSet::from([profile.to_owned()]);
    let mut open = VecDeque::from([(profile.to_owned(), agent.get().clone())]);
    while let Some((path, agent)) = open.pop_front() {
        if asks_a_model(&agent) {
            return Some(message(&first, &name(&path, &agent)));
        }
        for target in agent.children.values() {
            if let Target::Path(path) = target
                && seen.insert(path.clone())
                && let Ok(found) = child(path)
            {
                open.push_back((path.clone(), found.get().clone()));
            }
        }
    }
    None
}

/// Whether a tool that the profile selects is the builtin that asks a model.
fn asks_a_model(agent: &Agent) -> bool {
    agent.tools.values().any(|tool| match &tool.value.kind {
        Some(ToolKind::Builtin(builtin)) => builtin
            .init
            .as_ref()
            .is_some_and(|init| init.value == ASKS_A_MODEL),
        _ => false,
    })
}

/// Returns what the word is called: the name its profile gives, or else the
/// path of the profile.
fn name(path: &str, agent: &Agent) -> String {
    let named = agent.profile.name.as_ref().map(|name| name.value.clone());
    named.unwrap_or_else(|| path.to_owned())
}

/// Says why `word` is refused when `with_model` is the word that asks a model.
fn message(word: &str, with_model: &str) -> String {
    let subject = if word == with_model {
        format!("{word} has a model")
    } else {
        format!("{word} starts {with_model}, which has a model")
    };
    format!(
        "{subject}, and caramel-oxide has no tool that asks a model. While the canary is on, \
         start the command with {ENGINE_VARIABLE}=agent-kernel before it to run {word} on the \
         Go engine"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_names_the_word_and_the_way_back() {
        let said = message("plan", "plan");
        assert!(said.starts_with("plan has a model, and caramel-oxide has no tool that asks"));
        assert!(said.contains("AGENT_KERNEL_ENGINE=agent-kernel"), "{said}");
    }

    #[test]
    fn a_word_that_starts_one_names_it() {
        let said = message("outer", "inner");
        assert!(
            said.starts_with("outer starts inner, which has a model,"),
            "{said}"
        );
    }
}
