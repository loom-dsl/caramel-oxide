// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The runner as a service: one document, many instances, all over HTTP
//! (st012-two-agents-on-kind R1.3 and R1.4).
//!
//! - `POST /instances` starts an instance with the body as its input and
//!   answers 202 with its id once the store holds it.
//! - `GET /instances/<id>` gives its phase and, once it ended, its output or
//!   its error.
//! - `POST /channels/<channel>` takes the replies of agents.
//! - `GET /api/lifecycle/health` is the path the operator probes.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::replies::Replies;
use crate::runner::{Document, Run, Runner};

/// One document and the instances of it.
pub struct Service {
    runner: Runner,
    document: Document,
    replies: Arc<Replies>,
    /// The instances in flight in this process.
    running: Mutex<HashSet<String>>,
}

type Answer = (StatusCode, Json<Value>);

impl Service {
    /// Makes the service and resumes each instance of `document` that the store
    /// holds as unfinished.
    ///
    /// # Errors
    ///
    /// The store cannot be read.
    pub async fn open(
        runner: Runner,
        document: Document,
        replies: Arc<Replies>,
    ) -> anyhow::Result<Arc<Self>> {
        let service = Arc::new(Self {
            runner,
            document,
            replies,
            running: Mutex::default(),
        });
        for record in service.runner.unfinished(&service.document).await? {
            tracing::info!(
                instance = record.execution_id,
                next = %record.pointer["next"],
                "resume the instance"
            );
            let run = service.runner.resume(&record.execution_id);
            service.follow(record.execution_id, run);
        }
        Ok(service)
    }

    /// The service's HTTP surface.
    pub fn router(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/instances", post(start))
            .route("/instances/{id}", get(read))
            .route("/api/lifecycle/health", get(|| async { "ok\n" }))
            .with_state(self.clone())
            .merge(self.replies.router())
    }

    /// Keeps `id` as running until its run has ended and the store says so.
    fn follow(self: &Arc<Self>, id: String, run: Run) {
        self.running().insert(id.clone());
        let service = self.clone();
        tokio::spawn(async move {
            match run.wait().await {
                Ok(_) => tracing::info!(instance = id, "the instance completed"),
                Err(error) => tracing::warn!(instance = id, %error, "the instance failed"),
            }
            service.running().remove(&id);
        });
    }

    fn running(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn start(State(service): State<Arc<Service>>, body: Bytes) -> Answer {
    let input: Value = match serde_json::from_slice(&body) {
        Ok(input) => input,
        Err(error) => return refuse(StatusCode::BAD_REQUEST, &format!("not JSON: {error}")),
    };
    let mut run = match service.runner.start(&service.document, input).await {
        Ok(run) => run,
        Err(error) => return refuse(StatusCode::INTERNAL_SERVER_ERROR, &format!("{error:#}")),
    };
    let Some(id) = run.id.take() else {
        // It ended before the runtime recorded it: the document refuses its
        // input, or the store did not take it.
        return match run.wait().await {
            Ok(_) => refuse(StatusCode::INTERNAL_SERVER_ERROR, "the run has no record"),
            Err(error) => (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": error.to_problem_json()})),
            ),
        };
    };
    tracing::info!(instance = id, "start the instance");
    service.follow(id.clone(), run);
    (StatusCode::ACCEPTED, Json(json!({"id": id})))
}

async fn read(State(service): State<Arc<Service>>, Path(id): Path<String>) -> Answer {
    // Asked before the store is read, so an instance that ends in between is
    // given as running and not without its output.
    let running = service.running().contains(&id);
    let record = match service.runner.record(&id).await {
        Ok(Some(record)) => record,
        Ok(None) => return refuse(StatusCode::NOT_FOUND, "no such instance"),
        Err(error) => return refuse(StatusCode::INTERNAL_SERVER_ERROR, &format!("{error:#}")),
    };
    if running {
        return (
            StatusCode::OK,
            Json(json!({"id": id, "phase": "running", "next": record.pointer["next"]})),
        );
    }
    let mut instance = json!({"id": id, "phase": record.phase});
    if let Some(error) = record.error {
        instance["error"] = error;
    }
    match service.runner.output(&id).await {
        Ok(Some(output)) => instance["output"] = output,
        Ok(None) => {}
        Err(error) => return refuse(StatusCode::INTERNAL_SERVER_ERROR, &format!("{error:#}")),
    }
    (StatusCode::OK, Json(instance))
}

fn refuse(status: StatusCode, why: &str) -> Answer {
    (status, Json(json!({"error": why})))
}
