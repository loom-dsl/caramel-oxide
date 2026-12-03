// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The stub the documents call, and a wait for a condition.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use tokio::net::TcpListener;

/// What the stub does with a request to one path.
#[derive(Clone)]
pub enum Answer {
    /// Answers with this status and this JSON.
    With(u16, Value),
    /// Takes the request and never answers it.
    Hold,
}

#[derive(Default)]
struct Shared {
    answers: Mutex<HashMap<String, Answer>>,
    requests: Mutex<Vec<(String, Value)>>,
}

/// An HTTP server on the loopback that records what it is sent.
#[derive(Clone)]
pub struct Stub {
    /// The stub's URL, without a path.
    pub url: String,
    shared: Arc<Shared>,
}

impl Stub {
    /// Serves on a free port. A path with no answer set gets 200 and `{}`.
    pub async fn serve() -> Self {
        let shared = Arc::new(Shared::default());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let router = Router::new().fallback(take).with_state(shared.clone());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        Self { url, shared }
    }

    /// Sets what the stub does with requests to `path` from now on.
    pub fn set(&self, path: &str, answer: Answer) {
        let mut answers = self.shared.answers.lock().unwrap();
        answers.insert(path.to_string(), answer);
    }

    /// The bodies sent to `path` so far, in order.
    pub fn bodies(&self, path: &str) -> Vec<Value> {
        let requests = self.shared.requests.lock().unwrap();
        requests
            .iter()
            .filter(|(sent_to, _)| sent_to == path)
            .map(|(_, body)| body.clone())
            .collect()
    }

    /// Waits until `count` requests were sent to `path`.
    pub async fn received(&self, path: &str, count: usize) {
        until(&format!("{count} requests to {path}"), async || {
            self.bodies(path).len() >= count
        })
        .await;
    }
}

async fn take(State(shared): State<Arc<Shared>>, uri: Uri, body: Bytes) -> Response {
    let path = uri.path().to_string();
    let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
    shared.requests.lock().unwrap().push((path.clone(), body));
    let answer = shared.answers.lock().unwrap().get(&path).cloned();
    match answer.unwrap_or(Answer::With(200, json!({}))) {
        Answer::With(status, body) => (
            StatusCode::from_u16(status).unwrap(),
            [(header::CONTENT_TYPE, "application/json")],
            body.to_string(),
        )
            .into_response(),
        Answer::Hold => std::future::pending().await,
    }
}

/// Waits until `condition` holds, and fails the test after twenty seconds.
pub async fn until(what: &str, mut condition: impl AsyncFnMut() -> bool) {
    let started = Instant::now();
    while !condition().await {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "waited twenty seconds for {what}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}
