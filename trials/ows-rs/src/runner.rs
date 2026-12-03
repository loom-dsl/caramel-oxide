// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! Runs a workflow document on one host and resumes a run that was stopped
//! (st009-the-runner-on-one-host R1.3 and R1.4).

use std::fs::{File, TryLockError};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, anyhow};
use ows::Runtime;
use ows::ir::CompiledWorkflow;
use ows_core::{
    ErrorKind, ExecutionRecord, ExecutionStore, Phase, RuntimePolicy, StoredEvent, WorkflowError,
};
use ows_stores::SqliteExecutionStore;
use serde_json::Value;
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinHandle;

use crate::agent::Agent;
use crate::secrets::SecretFiles;
use crate::store::AnnouncingStore;

/// The event the runner keeps a finished run's output in. `ows-rs` keeps none.
const OUTPUT: &str = "ows-trial.output";

/// A workflow document the runtime has checked and holds ready to run.
#[derive(Clone)]
pub struct Document {
    compiled: Arc<CompiledWorkflow>,
}

impl Document {
    /// The document's `namespace/name/version`, which the store files its runs
    /// under.
    #[must_use]
    pub fn key(&self) -> String {
        self.compiled.id.key()
    }
}

/// A run in flight.
pub struct Run {
    /// The id the store holds the run under. A run whose input its document
    /// refuses ends before the runtime records it, and has none.
    pub id: Option<String>,
    outcome: JoinHandle<Result<Value, WorkflowError>>,
}

impl Run {
    /// Waits for the run's end and answers the workflow's output.
    ///
    /// # Errors
    ///
    /// The error the workflow ended with.
    pub async fn wait(self) -> Result<Value, WorkflowError> {
        match self.outcome.await {
            Ok(outcome) => outcome,
            Err(_) => Err(WorkflowError::cancelled()),
        }
    }
}

/// What a runner gives its documents.
#[derive(Default)]
pub struct Settings {
    /// The hosts a document may call by HTTP. It may call no other.
    pub allowed_hosts: Vec<String>,
    /// The secrets a document may name.
    pub secrets: SecretFiles,
    /// The function `agent`. Without one a document cannot call an agent.
    pub agent: Option<Agent>,
}

/// One `ows-rs` runtime over one `SQLite` store.
///
/// The runner keeps one runtime for all its runs. A runtime holds its built-in
/// functions and each of them holds the runtime, so one that is dropped is
/// never freed, and a runtime for each run would be a leak for each run.
pub struct Runner {
    runtime: Runtime,
    store: SqliteExecutionStore,
    /// The ids of new runs. Its lock is held from the start of a run until the
    /// run's id is known, so an id belongs to the run that waits for it.
    ids: Mutex<mpsc::UnboundedReceiver<String>>,
    /// Held for as long as the runner is, so no other runner has the store.
    _lock: File,
}

impl Runner {
    /// Opens the store at `store`, creating it if it is absent. It waits while
    /// another runner has the store, as one whose pod is ending may.
    ///
    /// # Errors
    ///
    /// The store cannot be opened, or the runtime refuses its configuration.
    pub fn open(store: &Path, settings: Settings) -> anyhow::Result<Self> {
        let Settings {
            allowed_hosts,
            secrets,
            agent,
        } = settings;
        let lock = hold(store)?;
        let store = SqliteExecutionStore::open(store)
            .map_err(described)
            .with_context(|| format!("open the store {}", store.display()))?;
        let (announcing, ids) = AnnouncingStore::new(store.clone());
        let mut builder = Runtime::builder()
            .with_store(Arc::new(announcing))
            .with_secret_resolver(Arc::new(secrets))
            .with_policy(RuntimePolicy {
                // With the network allowed, an empty list of hosts allows all.
                allow_network: !allowed_hosts.is_empty(),
                allowed_hosts,
                ..RuntimePolicy::default()
            });
        if let Some(agent) = agent {
            builder = builder.register_function("agent", Arc::new(agent));
        }
        let runtime = builder
            .build()
            .map_err(described)
            .context("build the runtime")?;
        Ok(Self {
            runtime,
            store,
            ids: Mutex::new(ids),
            _lock: lock,
        })
    }

    /// Parses and checks a document of DSL 1.0.3, and registers it.
    ///
    /// # Errors
    ///
    /// The document does not parse, or the runtime refuses it.
    pub fn load(&self, yaml: &str) -> anyhow::Result<Document> {
        let definition = ows_dsl::from_yaml(yaml).context("parse the document")?;
        let compiled = self
            .runtime
            .register_definition(&definition)
            .map_err(described)
            .context("check the document")?;
        Ok(Document { compiled })
    }

    /// The runs of `document` that the store holds as unfinished, oldest first.
    ///
    /// # Errors
    ///
    /// The store cannot be read.
    pub async fn unfinished(&self, document: &Document) -> anyhow::Result<Vec<ExecutionRecord>> {
        let key = document.key();
        let records = self
            .store
            .all_records()
            .await
            .map_err(described)
            .context("read the store")?;
        Ok(records
            .into_iter()
            .filter(|record| record.workflow == key && !record.phase.is_terminal())
            .collect())
    }

    /// The record of the run `id`.
    ///
    /// # Errors
    ///
    /// The store cannot be read.
    pub async fn record(&self, id: &str) -> anyhow::Result<Option<ExecutionRecord>> {
        self.store
            .load(id)
            .await
            .map_err(described)
            .context("read the store")
    }

    /// The output of the run `id`, if it completed.
    ///
    /// # Errors
    ///
    /// The store cannot be read.
    pub async fn output(&self, id: &str) -> anyhow::Result<Option<Value>> {
        let events = self
            .store
            .events(id)
            .await
            .map_err(described)
            .context("read the store")?;
        Ok(events
            .into_iter()
            .find(|event| event.event_type == OUTPUT)
            .map(|event| event.payload))
    }

    /// Starts a run of `document` and answers once the store holds its record.
    ///
    /// # Errors
    ///
    /// The runtime does not start the run.
    pub async fn start(&self, document: &Document, input: Value) -> anyhow::Result<Run> {
        let mut ids = self.ids.lock().await;
        // The runtime logs every task's name for its own tests and drops none.
        drop(self.runtime.take_task_order());
        let handle = self
            .runtime
            .execute(document.compiled.clone(), input)
            .await
            .map_err(described)
            .context("start the run")?;
        let mut running = tokio::spawn(handle.wait());
        let (id, ended) = tokio::select! {
            biased;
            id = ids.recv() => (id, None),
            ended = &mut running => (ids.try_recv().ok(), Some(ended)),
        };
        drop(ids);

        let store = self.store.clone();
        let recorded = id.clone();
        let outcome = tokio::spawn(async move {
            let joined = match ended {
                Some(joined) => joined,
                None => running.await,
            };
            let outcome = joined.unwrap_or_else(|_| Err(WorkflowError::cancelled()));
            if let Some(id) = recorded {
                close(&store, &id, &outcome).await;
            }
            outcome
        });
        Ok(Run { id, outcome })
    }

    /// Resumes the unfinished run `id` at the top-level task the store says is
    /// next. The run keeps its id. It has neither `$workflow.input` nor the
    /// document's timeout any more: `ows-rs` gives a resumed run neither.
    #[must_use]
    pub fn resume(&self, id: &str) -> Run {
        let runtime = self.runtime.clone();
        let store = self.store.clone();
        let execution = id.to_string();
        let outcome = tokio::spawn(async move {
            let outcome = runtime.resume(&execution).await;
            close(&store, &execution, &outcome).await;
            outcome
        });
        Run {
            id: Some(id.to_string()),
            outcome,
        }
    }
}

/// Records what the runtime leaves out of a run's end: the output of one that
/// completed, and the phase of one that its workflow's timeout ended or that
/// was cancelled. The runtime drops those before it writes their last phase,
/// and they would be resumed at the next start as if they had been stopped.
async fn close(store: &SqliteExecutionStore, id: &str, outcome: &Result<Value, WorkflowError>) {
    let closed = async {
        let Some(mut record) = store.load(id).await? else {
            return Ok(());
        };
        match outcome {
            Ok(output) => {
                let event = StoredEvent {
                    execution_id: id.to_string(),
                    sequence: 3,
                    event_type: OUTPUT.to_string(),
                    payload: output.clone(),
                    timestamp: record.started_at,
                };
                store.append_event(event).await
            }
            Err(_) if record.phase.is_terminal() => Ok(()),
            Err(error) => {
                record.phase = if error.kind == ErrorKind::Cancelled {
                    Phase::Cancelled
                } else {
                    Phase::Faulted
                };
                record.error = Some(error.to_problem_json());
                store.update(&record).await
            }
        }
    }
    .await;
    if let Err(failed) = closed {
        let failed = described(failed);
        eprintln!("ows-trial: the end of run {id} is not recorded: {failed}");
    }
}

/// Takes the lock of the store at `store`, or waits for it.
fn hold(store: &Path) -> anyhow::Result<File> {
    let path = store.with_extension("lock");
    let held = || -> std::io::Result<File> {
        let file = File::create(&path)?;
        if let Err(TryLockError::WouldBlock) = file.try_lock() {
            eprintln!("ows-trial: another runner has {}, wait", store.display());
            file.lock()?;
        }
        Ok(file)
    };
    held().with_context(|| format!("lock {}", path.display()))
}

/// An error of the runtime with its detail, which its `Display` leaves out.
#[must_use]
#[allow(clippy::needless_pass_by_value, reason = "made for map_err")]
pub fn described(error: WorkflowError) -> anyhow::Error {
    match &error.problem.detail {
        Some(detail) => anyhow!("{error}: {detail}"),
        None => anyhow!("{error}"),
    }
}
