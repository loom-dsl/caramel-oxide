// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What was read in `ows-rs` at 3e62718, run: one test for each fact, over the
//! runtime itself and not over the trial's runner
//! (st009-the-runner-on-one-host R1.5). NOTES.md records what they show.

mod support;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use ows::Runtime;
use ows::service::{FunctionInvoker, FunctionRequest};
use ows_core::{
    ErrorKind, ExecutionRecord, ExecutionStore, InMemoryExecutionStore, Phase, RuntimePolicy,
    StandardErrorType, StoredEvent, WorkflowError,
};
use ows_stores::SqliteExecutionStore;
use serde_json::{Value, json};
use support::{Answer, Stub};

fn runtime(store: Arc<dyn ExecutionStore>) -> Runtime {
    Runtime::builder()
        .with_store(store)
        .with_policy(RuntimePolicy {
            allow_network: true,
            ..RuntimePolicy::default()
        })
        .build()
        .unwrap()
}

fn workflow(runtime: &Runtime, name: &str, rest: &str) -> Arc<ows::ir::CompiledWorkflow> {
    let head =
        format!("document: {{ dsl: '1.0.3', namespace: facts, name: {name}, version: '0.1.0' }}\n");
    let definition = ows_dsl::from_yaml(&(head + rest)).unwrap();
    runtime.register_definition(&definition).unwrap()
}

async fn only_record(store: &SqliteExecutionStore) -> ExecutionRecord {
    let mut records = store.all_records().await.unwrap();
    assert_eq!(records.len(), 1);
    records.remove(0)
}

#[tokio::test]
async fn a_checkpoint_falls_only_after_a_task_of_the_top_level() {
    let stub = Stub::serve().await;
    stub.set("/hold", Answer::Hold);
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = runtime(Arc::new(store.clone()));
    let workflow = workflow(
        &runtime,
        "nested",
        r#"
do:
  - before:
      set: { passed: true }
  - outer:
      do:
        - inner:
            call: http
            with: { method: post, endpoint: '${ $context.stub + "/inner" }' }
        - held:
            call: http
            with: { method: post, endpoint: '${ $context.stub + "/hold" }' }
"#,
    );

    let run = runtime
        .execute(workflow, json!({"stub": stub.url}))
        .await
        .unwrap();
    stub.received("/hold", 1).await;
    let id = only_record(&store).await.execution_id;
    assert_eq!(only_record(&store).await.pointer["next"], 1);

    // The inner task finished, and a resume repeats it all the same.
    run.cancel();
    assert!(run.wait().await.is_err());
    stub.set("/hold", Answer::With(200, json!({})));
    runtime.resume(&id).await.unwrap();
    assert_eq!(stub.bodies("/inner").len(), 2);
}

#[tokio::test]
async fn the_handle_and_the_record_have_different_ids() {
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = runtime(Arc::new(store.clone()));
    let workflow = workflow(
        &runtime,
        "ids",
        "do: [ { only: { set: { id: '${ $workflow.id }' } } } ]",
    );

    let run = runtime.execute(workflow, Value::Null).await.unwrap();
    let handle = run.execution_id.clone();
    let output = run.wait().await.unwrap();
    let record = only_record(&store).await.execution_id;
    assert_ne!(handle, record);
    assert_eq!(output["id"], record, "$workflow.id is the record's");
}

#[tokio::test]
async fn a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input() {
    let stub = Stub::serve().await;
    stub.set("/hold", Answer::Hold);
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = runtime(Arc::new(store.clone()));
    let workflow = workflow(
        &runtime,
        "input",
        r#"
do:
  - held:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/hold" }' }
  - seen:
      set: { input: '${ $workflow.input }', context: '${ $context }' }
"#,
    );
    let input = json!({"stub": stub.url});

    let run = runtime
        .execute(workflow.clone(), input.clone())
        .await
        .unwrap();
    stub.received("/hold", 1).await;
    run.cancel();
    assert_eq!(run.wait().await.unwrap_err().kind, ErrorKind::Cancelled);
    let record = only_record(&store).await;
    assert_eq!(record.phase, Phase::Running);

    stub.set("/hold", Answer::With(200, json!({})));
    let resumed = runtime.resume(&record.execution_id).await.unwrap();
    assert_eq!(resumed, json!({"input": null, "context": input}));
    let first = runtime.run(workflow, input.clone()).await.unwrap();
    assert_eq!(first, json!({"input": input, "context": input}));
}

/// A task without a timeout takes the workflow's, counted from the task's own
/// start. So a limit that falls in a later task ends the run from outside, and
/// one that falls in the first task races with that task's. In a resumed run
/// the tasks have that limit still, and the run has none.
#[tokio::test]
async fn a_late_run_stays_recorded_as_running_and_resumes_without_its_timeout() {
    let stub = Stub::serve().await;
    stub.set("/hold", Answer::Hold);
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = runtime(Arc::new(store.clone()));
    let workflow = workflow(
        &runtime,
        "late",
        r#"
timeout: { after: { seconds: 1 } }
do:
  - earlier:
      wait: { milliseconds: 300 }
  - held:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/hold" }' }
  - later:
      wait: { milliseconds: 700 }
  - latest:
      wait: { milliseconds: 700 }
"#,
    );

    let late = runtime.run(workflow, json!({"stub": stub.url})).await;
    assert_eq!(late.unwrap_err().kind, ErrorKind::Timeout);
    let record = only_record(&store).await;
    assert_eq!(record.phase, Phase::Running);

    stub.set("/hold", Answer::With(200, json!({})));
    let started = std::time::Instant::now();
    runtime.resume(&record.execution_id).await.unwrap();
    assert!(started.elapsed() >= Duration::from_millis(1400));
}

#[tokio::test]
async fn a_finished_run_keeps_no_output_in_the_store() {
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = runtime(Arc::new(store.clone()));
    let workflow = workflow(
        &runtime,
        "output",
        "do: [ { only: { set: { answer: forty-two } } } ]",
    );

    let output = runtime.run(workflow, Value::Null).await.unwrap();
    assert_eq!(output["answer"], "forty-two");
    let record = only_record(&store).await;
    assert_eq!(record.phase, Phase::Completed);
    let events = store.events(&record.execution_id).await.unwrap();
    let held = format!("{record:?} {events:?}");
    assert!(!held.contains("forty-two"), "{held}");
}

/// A store that keeps a run's first record and refuses every later write.
#[derive(Default)]
struct Full(InMemoryExecutionStore);

#[async_trait]
impl ExecutionStore for Full {
    async fn create(&self, record: ExecutionRecord) -> Result<(), WorkflowError> {
        self.0.create(record).await
    }
    async fn load(&self, id: &str) -> Result<Option<ExecutionRecord>, WorkflowError> {
        self.0.load(id).await
    }
    async fn update(&self, _record: &ExecutionRecord) -> Result<(), WorkflowError> {
        Err(WorkflowError::standard(
            ErrorKind::Runtime,
            StandardErrorType::Runtime,
        ))
    }
    async fn append_event(&self, event: StoredEvent) -> Result<(), WorkflowError> {
        self.0.append_event(event).await
    }
    async fn events(&self, id: &str) -> Result<Vec<StoredEvent>, WorkflowError> {
        self.0.events(id).await
    }
}

#[tokio::test]
async fn a_run_goes_on_when_its_checkpoints_are_not_written() {
    let stub = Stub::serve().await;
    let runtime = runtime(Arc::new(Full::default()));
    let workflow = workflow(
        &runtime,
        "unwritten",
        r#"
do:
  - first:
      set: { passed: true }
  - second:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/second" }' }
"#,
    );

    let ended = runtime.run(workflow, json!({"stub": stub.url})).await;
    assert!(ended.is_ok(), "{ended:?}");
    assert_eq!(stub.bodies("/second").len(), 1);
}

#[tokio::test]
async fn http_is_refused_until_the_policy_allows_network_scheme_and_host() {
    let stub = Stub::serve().await;
    let allowed = RuntimePolicy {
        allow_network: true,
        allowed_schemes: vec!["http".into()],
        allowed_hosts: vec!["127.0.0.1".into()],
        ..RuntimePolicy::default()
    };
    let policies = [
        ("none", false, RuntimePolicy::default()),
        (
            "another-scheme",
            false,
            RuntimePolicy {
                allowed_schemes: vec!["https".into()],
                ..allowed.clone()
            },
        ),
        (
            "another-host",
            false,
            RuntimePolicy {
                allowed_hosts: vec!["example.com".into()],
                ..allowed.clone()
            },
        ),
        ("all-three", true, allowed),
    ];
    for (name, passes, policy) in policies {
        let runtime = Runtime::builder().with_policy(policy).build().unwrap();
        let workflow = workflow(
            &runtime,
            name,
            "do: [ { call: { call: http, with: { method: post, endpoint: '${ .stub }' } } } ]",
        );
        let ended = runtime.run(workflow, json!({"stub": stub.url})).await;
        assert_eq!(ended.is_ok(), passes, "{name}: {ended:?}");
    }
    assert_eq!(stub.bodies("/").len(), 1);
}

struct Nothing;

#[async_trait]
impl FunctionInvoker for Nothing {
    async fn invoke(&self, _req: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
        Ok(Value::Null)
    }
}

#[tokio::test]
async fn a_dropped_runtime_is_never_freed() {
    let function = Arc::new(Nothing);
    let runtime = Runtime::builder()
        .register_function("nothing", function.clone())
        .build()
        .unwrap();
    drop(runtime);
    assert_eq!(Arc::strong_count(&function), 2);
}

#[tokio::test]
async fn the_arguments_of_a_function_are_evaluated_one_level_deep() {
    struct Echo;

    #[async_trait]
    impl FunctionInvoker for Echo {
        async fn invoke(&self, req: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
            let args: HashMap<String, Value> = req.args;
            Ok(json!(args))
        }
    }

    let runtime = Runtime::builder()
        .register_function("echo", Arc::new(Echo))
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "arguments",
        r"
do:
  - echo:
      call: echo
      with:
        flat: ${ .name }
        nested: { name: '${ .name }' }
        whole: '${ { name: .name } }'
",
    );
    let output = runtime.run(workflow, json!({"name": "n"})).await.unwrap();
    assert_eq!(
        output,
        json!({"flat": "n", "nested": {"name": "${ .name }"}, "whole": {"name": "n"}})
    );
}

/// The limit of a registered function, with the policy's two limits set far
/// below the time it takes, and what it is told of its task.
#[tokio::test]
async fn the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task() {
    struct Slow;

    #[async_trait]
    impl FunctionInvoker for Slow {
        async fn invoke(&self, req: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
            tokio::time::sleep(Duration::from_millis(300)).await;
            Ok(json!({"task": req.context.task, "workflow": req.context.workflow}))
        }
    }

    let runtime = Runtime::builder()
        .register_function("slow", Arc::new(Slow))
        .with_policy(RuntimePolicy {
            max_task_time: Some(Duration::from_millis(10)),
            max_execution_time: Some(Duration::from_millis(10)),
            ..RuntimePolicy::default()
        })
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "limits",
        "do: [ { this-steps-name: { call: slow } } ]",
    );
    let told = runtime.run(workflow, Value::Null).await.unwrap();
    assert!(told["workflow"]["id"].is_string());
    // The whole definition is there, and which of its tasks this is, is not.
    assert!(
        told["workflow"]["definition"]
            .to_string()
            .contains("this-steps-name")
    );
    assert!(!told["task"].to_string().contains("this-steps-name"));
    println!("a function is told of its task: {}", told["task"]);
}

#[tokio::test]
async fn the_log_of_task_names_grows_until_it_is_taken() {
    let runtime = Runtime::builder().build().unwrap();
    let workflow = workflow(&runtime, "names", "do: [ { only: { set: { x: 1 } } } ]");
    for _ in 0..3 {
        runtime.run(workflow.clone(), Value::Null).await.unwrap();
    }
    assert_eq!(runtime.take_task_order().len(), 3);
    assert!(runtime.take_task_order().is_empty());
}
