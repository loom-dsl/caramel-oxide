// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The registered function `agent`: sends an agent one item and waits for its
//! reply (st010-the-agent-step R1.1 and R1.3).
//!
//! A document calls it with four arguments:
//!
//! - `intake`, the address the agent's channel is at, without a path;
//! - `channel`, the channel's name;
//! - `step`, the step's name, which is different for each step of a document;
//! - `input`, the item's input. `ows-rs` evaluates the arguments one level
//!   deep, so an input with expressions inside it is one expression.
//!
//! Its result is `{"state": ..., "output": ...}`.

use std::sync::Arc;

use async_trait::async_trait;
use ows::service::{FunctionInvoker, FunctionRequest};
use ows_core::{ErrorKind, ProblemDetails, StandardErrorType, WorkflowError};
use serde_json::{Value, json};

use crate::replies::Replies;

/// The function `agent`, over the replies its runner receives.
pub struct Agent {
    root: String,
    replies: Arc<Replies>,
    client: reqwest::Client,
}

impl Agent {
    /// The function of a runner whose application root is `root`. A listener
    /// admits only the roots its application declares as emitters of the
    /// channel (Loom 2.0, R-RUN-007), so each post names it.
    #[must_use]
    pub fn new(root: &str, replies: Arc<Replies>) -> Self {
        Self {
            root: root.to_string(),
            replies,
            client: reqwest::Client::new(),
        }
    }

    async fn post(&self, url: &str, item: &Value) -> Result<(), WorkflowError> {
        let answer = self
            .client
            .post(url)
            .header("Loom-Root", &self.root)
            .json(item)
            .send()
            .await
            .map_err(|error| not_sent(500, format!("post the item to {url}: {error}")))?;
        let status = answer.status();
        if !status.is_success() {
            let why = answer.text().await.unwrap_or_default();
            return Err(not_sent(
                status.as_u16(),
                format!("{url} answered {status}: {}", why.trim()),
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl FunctionInvoker for Agent {
    async fn invoke(&self, req: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
        let argument = |name: &str| {
            req.args
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(|| misused(format!("the agent step needs `{name}`, a string")))
        };
        let intake = argument("intake")?;
        let channel = argument("channel")?;
        let step = argument("step")?;
        let input = req.args.get("input").cloned().unwrap_or(Value::Null);
        let instance = req
            .context
            .workflow
            .as_ref()
            .and_then(|workflow| workflow["id"].as_str())
            .ok_or_else(|| misused("the workflow has no id".to_string()))?;
        // The same in a resumed run, which keeps its instance's id.
        let id = format!("{instance}#{step}");

        // The wait is open before the item is sent, so a reply cannot come too
        // early for it.
        let wait = self
            .replies
            .open(&id)
            .ok_or_else(|| misused(format!("another step named `{step}` waits already")))?;
        if wait.earlier().is_none() {
            let url = format!("{}/channels/{channel}", intake.trim_end_matches('/'));
            self.post(&url, &json!({"id": id, "input": input})).await?;
            tracing::info!(id, url, "the item is sent, and the step waits");
        }
        let reply = wait.reply().await;
        Ok(json!({"state": reply.state, "output": reply.output}))
    }
}

/// The item was not taken, so no reply will come.
fn not_sent(status: u16, detail: String) -> WorkflowError {
    let mut problem = ProblemDetails::standard(StandardErrorType::Communication);
    problem.status = status;
    WorkflowError::new(ErrorKind::Communication, problem.with_detail(detail))
}

/// The document calls the function in a way it does not take.
fn misused(detail: String) -> WorkflowError {
    WorkflowError::new(
        ErrorKind::Semantic,
        ProblemDetails::standard(StandardErrorType::Configuration).with_detail(detail),
    )
}
