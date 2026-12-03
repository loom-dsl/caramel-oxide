// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The replies of agents, and the steps that wait for them
//! (st010-the-agent-step R1.2).
//!
//! A step's id has one reply, the first that came. A step that asks for the id
//! again is given the same one. All of it is in memory: a runner that is
//! started again knows no reply, and its steps send their items again.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::oneshot;

/// What an agent sends back for the item of a step.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Reply {
    /// The step's id, copied from the item.
    pub id: String,
    /// The name of the terminal state the agent ended in.
    pub state: String,
    /// The agent's output.
    pub output: Value,
}

/// What became of a reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// A step was waiting for it and has it now.
    ByStep,
    /// No step waits for it yet, and it is kept for the one that asks.
    Kept,
    /// The id has a reply already, so this one changes nothing.
    Later,
}

enum Slot {
    Waits(oneshot::Sender<Reply>),
    Has(Reply),
}

/// The replies that came and the steps that wait.
#[derive(Default)]
pub struct Replies {
    slots: Mutex<HashMap<String, Slot>>,
}

impl Replies {
    /// Opens the wait of the step `id`. A reply that came before is in it.
    ///
    /// Answers `None` when a step of this id waits already, which two steps of
    /// one name in one workflow do.
    pub fn open(self: &Arc<Self>, id: &str) -> Option<Wait> {
        let mut slots = self.slots();
        let came = match slots.get(id) {
            Some(Slot::Waits(_)) => return None,
            Some(Slot::Has(reply)) => Came::Has(reply.clone()),
            None => {
                let (sender, receiver) = oneshot::channel();
                slots.insert(id.to_string(), Slot::Waits(sender));
                Came::Waits(receiver)
            }
        };
        Some(Wait {
            id: id.to_string(),
            replies: self.clone(),
            came,
        })
    }

    /// Takes a reply that came.
    pub fn take(&self, reply: Reply) -> Taken {
        let mut slots = self.slots();
        match slots.insert(reply.id.clone(), Slot::Has(reply.clone())) {
            None => {
                tracing::info!(id = reply.id, "a reply no step waits for is kept");
                Taken::Kept
            }
            Some(Slot::Waits(step)) => {
                tracing::info!(id = reply.id, state = reply.state, "the step has its reply");
                // A wait that closed in this moment leaves the reply kept.
                let _ = step.send(reply);
                Taken::ByStep
            }
            Some(first @ Slot::Has(_)) => {
                tracing::warn!(
                    id = reply.id,
                    state = reply.state,
                    "a later reply changes nothing"
                );
                slots.insert(reply.id, first);
                Taken::Later
            }
        }
    }

    /// How many steps wait for a reply.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.slots()
            .values()
            .filter(|slot| matches!(slot, Slot::Waits(_)))
            .count()
    }

    /// The endpoint an agent's output channel posts to,
    /// `POST /channels/<channel>`, which is the path the operator gives a
    /// channel. It answers 202 to a reply and 400 to anything else.
    pub fn router(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/channels/{channel}", post(receive))
            .with_state(self.clone())
    }

    fn slots(&self) -> std::sync::MutexGuard<'_, HashMap<String, Slot>> {
        // No holder of the lock can panic with the map half changed.
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn receive(
    State(replies): State<Arc<Replies>>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, String) {
    // An agent names its root, as any emitter does (Loom 2.0, R-RUN-007). The
    // trial takes a reply from any root and says which it was.
    let root = headers.get("Loom-Root").and_then(|root| root.to_str().ok());
    match serde_json::from_slice::<Reply>(&body) {
        Ok(reply) => {
            tracing::info!(id = reply.id, root, "a reply came");
            replies.take(reply);
            (StatusCode::ACCEPTED, String::new())
        }
        Err(error) => {
            tracing::warn!(root, %error, "a post that is no reply is refused");
            (StatusCode::BAD_REQUEST, format!("not a reply: {error}\n"))
        }
    }
}

enum Came {
    Waits(oneshot::Receiver<Reply>),
    Has(Reply),
}

/// The wait of one step. Dropping it closes the wait, which is how `ows-rs`
/// ends a step whose task's timeout passed.
pub struct Wait {
    id: String,
    replies: Arc<Replies>,
    came: Came,
}

impl Wait {
    /// The reply, if it came before the step asked.
    #[must_use]
    pub fn earlier(&self) -> Option<Reply> {
        match &self.came {
            Came::Has(reply) => Some(reply.clone()),
            Came::Waits(_) => None,
        }
    }

    /// Waits for the reply, with no limit of its own.
    pub async fn reply(mut self) -> Reply {
        match &mut self.came {
            Came::Has(reply) => reply.clone(),
            Came::Waits(receiver) => match receiver.await {
                Ok(reply) => reply,
                // The sender is in the map for as long as this wait is.
                Err(_) => std::future::pending().await,
            },
        }
    }
}

impl Drop for Wait {
    fn drop(&mut self) {
        if matches!(self.came, Came::Waits(_)) {
            let mut slots = self.replies.slots();
            if matches!(slots.get(&self.id), Some(Slot::Waits(_))) {
                slots.remove(&self.id);
            }
        }
    }
}
