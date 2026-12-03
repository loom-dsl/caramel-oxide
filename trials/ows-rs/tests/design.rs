// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! What the specifications of caramel-oxide's workflow runner assume of
//! `ows-rs` at 3e62718 and no other test of the trial shows: one test for each
//! (st013-the-trial-report R1.3). docs/engineering/eng03-the-ows-rs-trial.md
//! says what follows from them.

mod support;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use ows::Runtime;
use ows::ir::CompiledWorkflow;
use ows::service::{FunctionInvoker, FunctionRequest};
use ows_core::{
    ErrorKind, ExecutionStore, ExpressionContext, ExpressionEngine, Phase, ProblemDetails,
    RuntimePolicy, StandardErrorType, UuidGenerator, WorkflowError,
};
use ows_stores::SqliteExecutionStore;
use ows_trial::{Agent, Replies, Reply, Runner, Settings};
use serde_json::{Value, json};
use support::jaq::Jaq;
use support::{Answer, Stub, until};
use tempfile::TempDir;
use uuid::Uuid;

fn head(name: &str) -> String {
    format!("document: {{ dsl: '1.0.3', namespace: design, name: {name}, version: '0.1.0' }}\n")
}

fn workflow(runtime: &Runtime, name: &str, rest: &str) -> Arc<CompiledWorkflow> {
    let definition = ows_dsl::from_yaml(&(head(name) + rest)).unwrap();
    runtime.register_definition(&definition).unwrap()
}

/// srd019 R3.2 and R6.1. One runtime is enough: it asks for an id for the
/// handle and for one for the record, and the embedder says which it gets until
/// the record is there.
#[tokio::test]
async fn an_instance_can_have_the_id_the_runner_chose() {
    #[derive(Default)]
    struct Chosen(Mutex<Uuid>);

    impl UuidGenerator for Chosen {
        fn new_v4(&self) -> Uuid {
            *self.0.lock().unwrap()
        }
    }

    let store = SqliteExecutionStore::in_memory().unwrap();
    let chosen = Arc::new(Chosen::default());
    let runtime = Runtime::builder()
        .with_store(Arc::new(store.clone()))
        .with_uuid(chosen.clone())
        .build()
        .unwrap();
    let only = "do: [ { only: { set: { id: '${ $workflow.id }' } } } ]";
    let workflow = workflow(&runtime, "ids", only);
    for _ in 0..3 {
        let id = Uuid::new_v4();
        *chosen.0.lock().unwrap() = id;
        let run = runtime.execute(workflow.clone(), Value::Null).await;
        let run = run.unwrap();
        assert_eq!(run.execution_id, id.to_string());
        assert_eq!(run.wait().await.unwrap()["id"], id.to_string());
        let record = store.load(&id.to_string()).await.unwrap().unwrap();
        assert_eq!(record.phase, Phase::Completed);
    }
}

/// srd019 R4.6 and R6.4. A resumed run has no handle to cancel. Dropping the
/// future it runs in ends it where it is.
#[tokio::test]
async fn a_timer_of_the_runners_ends_a_resumed_run() {
    let stub = Stub::serve().await;
    stub.set("/hold", Answer::Hold);
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = Runtime::builder()
        .with_store(Arc::new(store.clone()))
        .with_policy(RuntimePolicy {
            allow_network: true,
            ..RuntimePolicy::default()
        })
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "timer",
        r#"
do:
  - held:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/hold" }' }
  - after:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/after" }' }
"#,
    );
    let run = runtime.execute(workflow, json!({"stub": stub.url})).await;
    let run = run.unwrap();
    stub.received("/hold", 1).await;
    run.cancel();
    assert!(run.wait().await.is_err());
    let id = store.all_records().await.unwrap()[0].execution_id.clone();

    let limit = Duration::from_millis(300);
    assert!(
        tokio::time::timeout(limit, runtime.resume(&id))
            .await
            .is_err()
    );
    assert_eq!(stub.bodies("/hold").len(), 2);
    // Nothing of it goes on.
    stub.set("/hold", Answer::With(200, json!({})));
    tokio::time::sleep(limit).await;
    assert!(stub.bodies("/after").is_empty());
    // Its end is the runner's to record.
    let record = store.load(&id).await.unwrap().unwrap();
    assert_eq!(record.phase, Phase::Running);
}

/// srd019 R2.5 and R6.3. The other half of R6.3, the input, is
/// `facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input`.
#[tokio::test]
async fn a_resumed_run_has_a_new_start_time() {
    let stub = Stub::serve().await;
    let store = SqliteExecutionStore::in_memory().unwrap();
    let runtime = Runtime::builder()
        .with_store(Arc::new(store.clone()))
        .with_policy(RuntimePolicy {
            allow_network: true,
            ..RuntimePolicy::default()
        })
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "started",
        r#"
do:
  - noted:
      set: { at: '${ $workflow.startedAt }' }
      export: { as: '${ $context + {at: .at} }' }
  - held:
      call: http
      with: { method: post, endpoint: '${ $context.stub + "/hold" }' }
  - seen:
      set: { before: '${ $context.at }', after: '${ $workflow.startedAt }' }
"#,
    );
    let input = json!({"stub": stub.url});

    stub.set("/hold", Answer::With(200, json!({})));
    let whole = runtime.run(workflow.clone(), input.clone()).await.unwrap();
    // Seconds, where DSL 1.0.3 has an object with `iso8601` and `epoch`.
    assert!(whole["before"].is_u64());
    assert_eq!(whole["before"], whole["after"]);

    stub.set("/hold", Answer::Hold);
    let run = runtime.execute(workflow, input).await.unwrap();
    stub.received("/hold", 2).await;
    run.cancel();
    assert!(run.wait().await.is_err());
    let records = store.all_records().await.unwrap();
    let stopped = records.iter().find(|one| one.phase == Phase::Running);
    // A start time in whole seconds would differ too.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    stub.set("/hold", Answer::With(200, json!({})));
    let id = &stopped.unwrap().execution_id;
    let resumed = runtime.resume(id).await.unwrap();
    assert!(resumed["before"].as_u64().unwrap() < resumed["after"].as_u64().unwrap());
}

/// srd020 R4.6 and R6.3: the step's own time limit is an error the function
/// raises, and not the language's.
#[tokio::test]
async fn an_error_the_function_raises_reaches_the_catch_that_names_its_status() {
    struct Late;

    #[async_trait]
    impl FunctionInvoker for Late {
        async fn invoke(&self, _: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
            let problem = ProblemDetails::standard(StandardErrorType::Timeout);
            Err(WorkflowError::new(ErrorKind::Timeout, problem))
        }
    }

    let runtime = Runtime::builder()
        .register_function("late", Arc::new(Late))
        .build()
        .unwrap();
    let step = |name: &str, status: u16| {
        let rest = format!(
            r"
do:
  - step:
      try:
        - ask: {{ call: late }}
      catch:
        errors: {{ with: {{ status: {status} }} }}
        as: error
        do:
          - caught:
              set: {{ status: '${{ $error.status }}', type: '${{ $error.type }}' }}
"
        );
        workflow(&runtime, name, &rest)
    };

    let caught = runtime.run(step("named", 408), Value::Null).await.unwrap();
    assert_eq!(caught["status"], 408);
    assert!(
        caught["type"]
            .as_str()
            .unwrap()
            .ends_with("/errors/timeout")
    );
    let passed = runtime.run(step("other", 500), Value::Null).await;
    assert_eq!(passed.unwrap_err().problem.status, 408);
}

/// srd021 R1.2, R1.3, R7.1, and R7.2.
#[tokio::test]
async fn a_function_of_the_runners_takes_the_place_of_http() {
    struct Own;

    fn evaluated(value: &Value, context: &ExpressionContext) -> Value {
        match value {
            Value::Object(fields) => fields
                .iter()
                .map(|(name, value)| (name.clone(), evaluated(value, context)))
                .collect(),
            Value::Array(items) => items.iter().map(|item| evaluated(item, context)).collect(),
            Value::String(text) => Jaq
                .evaluate_interpolation(text, &context.input, &context.as_variable_map())
                .unwrap(),
            other => other.clone(),
        }
    }

    #[async_trait]
    impl FunctionInvoker for Own {
        async fn invoke(&self, req: FunctionRequest<'_>) -> Result<Value, WorkflowError> {
            let args: HashMap<String, Value> = req.args;
            Ok(evaluated(&json!(args), req.context))
        }
    }

    let runtime = Runtime::builder()
        .register_function("http", Arc::new(Own))
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "own-http",
        r"
do:
  - create:
      call: http
      with:
        method: post
        endpoint: https://kubernetes.default.svc/agents
        body:
          metadata: { name: '${ .name }' }
          list: [ '${ $context.name }', { deeper: '${ $workflow.id | length }' } ]
",
    );
    // The policy allows no network, so ows-rs's own call would be refused.
    let output = runtime.run(workflow, json!({"name": "n"})).await.unwrap();
    assert_eq!(
        output["body"],
        json!({"metadata": {"name": "n"}, "list": ["n", {"deeper": 36}]})
    );
}

/// The expressions `ows-rs` refuses or gets wrong, by jaq
/// (`facts::the_expressions_are_a_part_of_jq`).
#[tokio::test]
async fn jaq_can_take_the_place_of_the_expressions() {
    let runtime = Runtime::builder()
        .with_expression(Arc::new(Jaq))
        .build()
        .unwrap();
    let workflow = workflow(
        &runtime,
        "jaq",
        r#"
do:
  - all:
      set:
        descent: '${ [..] | length }'
        optional: '${ [.list[]?, .absent[]?] | length }'
        bound: '${ .list as $all | $all[0] + ($all | length) }'
        slice: '${ .list[1:] }'
        reduced: '${ reduce .list[] as $n (0; . + $n) }'
        matched: '${ .name | test("^a") }'
        context: '${ $context.name }'
  - chosen:
      switch:
        - sorted: { when: '.slice | any(. == 3)', then: yes }
        - otherwise: { then: no }
  - no:
      raise: { error: { type: 'https://example.com/no', title: No, status: 500 } }
  - yes:
      output: { as: '. + {switched: true}' }
      set: '${ . }'
"#,
    );
    let input = json!({"name": "ab", "list": [1, 2, 3]});
    assert_eq!(
        runtime.run(workflow, input).await.unwrap(),
        json!({
            "descent": 6, "optional": 3, "bound": 4, "slice": [2, 3], "reduced": 6,
            "matched": true, "context": "ab", "switched": true
        })
    );
}

/// The one-step document of the trial, unchanged, with jaq.
#[tokio::test]
async fn a_document_of_the_trials_runs_on_jaq() {
    let intake = Stub::serve().await;
    intake.set(
        "/channels/requests",
        Answer::With(202, json!({"item": "4f2c"})),
    );
    let replies = Arc::new(Replies::default());
    let runtime = Runtime::builder()
        .with_expression(Arc::new(Jaq))
        .register_function("agent", Arc::new(Agent::new("trial", replies.clone())))
        .build()
        .unwrap();
    let definition = ows_dsl::from_yaml(include_str!("../documents/agent-step.yaml")).unwrap();
    let workflow = runtime.register_definition(&definition).unwrap();
    let input = json!({"intake": intake.url, "topic": "tides"});
    let run = runtime.execute(workflow, input).await.unwrap();
    intake.received("/channels/requests", 1).await;
    let item = intake.bodies("/channels/requests").remove(0);
    assert_eq!(item["input"], json!({"topic": "tides"}));
    replies.take(Reply {
        id: item["id"].as_str().unwrap().to_string(),
        state: "Written".to_string(),
        output: json!({"text": "The sea"}),
    });
    let output = run.wait().await.unwrap();
    assert_eq!(output, json!({"result": "accepted", "text": "The sea"}));
}

/// srd019 R2.4.
#[tokio::test]
async fn a_switch_in_which_no_case_matches_goes_on_to_the_next_task() {
    let runtime = Runtime::builder().build().unwrap();
    let workflow = workflow(
        &runtime,
        "no-match",
        r#"
do:
  - chosen:
      switch:
        - first: { when: '.state == "A"', then: end }
        - second: { when: '.state == "B"', then: end }
  - next:
      set: { went: 'on' }
"#,
    );
    let output = runtime.run(workflow, json!({"state": "C"})).await.unwrap();
    assert_eq!(output, json!({"went": "on"}));
}

/// srd019 R2.1, R2.2, and R6.5: these checks are the runner's own.
#[tokio::test]
async fn another_version_and_a_misspelt_field_are_taken() {
    let runtime = Runtime::builder().build().unwrap();
    let document = head("loose").replace("1.0.3", "1.9.0")
        + r"
do:
  - only:
      iff: ${ false }
      set: { ran: true }
";
    let definition = ows_dsl::from_yaml(&document).unwrap();
    let workflow = runtime.register_definition(&definition).unwrap();
    let output = runtime.run(workflow, Value::Null).await.unwrap();
    assert_eq!(output, json!({"ran": true}));
}

/// srd019 R1.3 and R6.7: one process holds many instances that wait.
#[tokio::test]
async fn a_thousand_instances_wait_for_an_agent_at_once() {
    const COUNT: usize = 1000;
    let intake = Stub::serve().await;
    intake.set(
        "/channels/requests",
        Answer::With(202, json!({"item": "4f2c"})),
    );
    let replies = Arc::new(Replies::default());
    let dir = TempDir::new().unwrap();
    let settings = Settings {
        agent: Some(Agent::new("trial", replies.clone())),
        ..Settings::default()
    };
    let runner = Runner::open(&dir.path().join("runs.db"), settings).unwrap();
    let document = runner
        .load(include_str!("../documents/agent-step.yaml"))
        .unwrap();
    let mut runs = Vec::new();
    for number in 0..COUNT {
        let input = json!({"intake": intake.url, "topic": number.to_string()});
        runs.push(runner.start(&document, input).await.unwrap());
    }
    until("all of them to wait", async || {
        replies.waiting() == COUNT && intake.bodies("/channels/requests").len() == COUNT
    })
    .await;
    // The last one gets its reply first.
    for item in intake.bodies("/channels/requests").iter().rev() {
        replies.take(Reply {
            id: item["id"].as_str().unwrap().to_string(),
            state: "Written".to_string(),
            output: json!({"text": item["input"]["topic"]}),
        });
    }
    for (number, run) in runs.into_iter().enumerate() {
        assert_eq!(run.wait().await.unwrap()["text"], number.to_string());
    }
}
