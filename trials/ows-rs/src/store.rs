// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The `SQLite` store `ows-rs` ships, with the id of each new run announced.
//!
//! `Runtime::execute` answers with one execution id and records the run under
//! another, so the record is the only place the id a resume needs can be
//! learned from.

use async_trait::async_trait;
use ows_core::{ExecutionRecord, ExecutionStore, StoredEvent, WorkflowError};
use ows_stores::SqliteExecutionStore;
use tokio::sync::mpsc;

/// Passes every call to the `SQLite` store, and sends the execution id of each
/// record the runtime creates.
pub struct AnnouncingStore {
    inner: SqliteExecutionStore,
    created: mpsc::UnboundedSender<String>,
}

impl AnnouncingStore {
    /// Wraps `inner`, and answers the receiver of the ids with it.
    #[must_use]
    pub fn new(inner: SqliteExecutionStore) -> (Self, mpsc::UnboundedReceiver<String>) {
        let (created, ids) = mpsc::unbounded_channel();
        (Self { inner, created }, ids)
    }
}

#[async_trait]
impl ExecutionStore for AnnouncingStore {
    async fn create(&self, record: ExecutionRecord) -> Result<(), WorkflowError> {
        let id = record.execution_id.clone();
        self.inner.create(record).await?;
        // The runner holds the receiver for as long as the runtime lives.
        let _ = self.created.send(id);
        Ok(())
    }

    async fn load(&self, execution_id: &str) -> Result<Option<ExecutionRecord>, WorkflowError> {
        self.inner.load(execution_id).await
    }

    async fn update(&self, record: &ExecutionRecord) -> Result<(), WorkflowError> {
        self.inner.update(record).await
    }

    async fn append_event(&self, event: StoredEvent) -> Result<(), WorkflowError> {
        self.inner.append_event(event).await
    }

    async fn events(&self, execution_id: &str) -> Result<Vec<StoredEvent>, WorkflowError> {
        self.inner.events(execution_id).await
    }
}
