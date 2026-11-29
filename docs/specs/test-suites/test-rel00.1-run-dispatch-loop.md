---
id: test-rel00.1-run-dispatch-loop
title: Release 00.1 test suite
release: "00.1"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Cases that drive the dispatch loop are async and carry #[tokio::test],
  the native test harness's async entry point.
  Each case's test names the Rust function that implements it, per
  docs/constitutions/testing.yaml T1 and T3.

<!-- field: traces -->
## Traces

- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_1/uc001.rs
- suite_command: cargo test --test rel00_1
- case_command: cargo test rel00_1_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.1 implementation (Dispatcher, the default builder, and the Engine::run dispatch loop)
- The crate builds with the unwind panic strategy, which srd003-async-dispatcher R2.3 requires so a panicking tool surfaces as a JoinError rather than aborting the process

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.1-uc001-S1-halts-at-terminal-with-complete-record -->
### rel00.1-uc001-S1-halts-at-terminal-with-complete-record

S1: The dispatch loop halts at a terminal state with a complete execution record of (state, signal, tool, result) tuples.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_halts_at_terminal_with_complete_record

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), done (terminal)
  transitions:
    - state: start, signal: ToolDone, next: done, action: step1
- tools:
  1. - name: step1
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await with initial signal ToolDone

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 1
- exec[0].state == "start"
- exec[0].signal == ToolDone
- exec[0].tool == "step1"
- the machine halts at terminal state "done"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC3](../software-requirements/srd003-async-dispatcher.md#ac3)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S1-multi-step-records-each-transition -->
### rel00.1-uc001-S1-multi-step-records-each-transition

S1: The dispatch loop halts at a terminal state with a complete execution record of (state, signal, tool, result) tuples.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_multi_step_records_each_transition

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: s1 (initial), s2, s3 (terminal)
  transitions:
    - state: s1, signal: ToolDone, next: s2, action: toolA
    - state: s2, signal: ToolDone, next: s3, action: toolB
- tools:
  1. - name: toolA
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is "fromA", with ToolDone
  1. - name: toolB
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await with initial signal ToolDone

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 2
- exec[0].state == "s1", exec[0].tool == "toolA"
- exec[1].state == "s2", exec[1].tool == "toolB"
- the machine halts at terminal state "s3"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S1-per-tool-task-sends-result-on-channel -->
### rel00.1-uc001-S1-per-tool-task-sends-result-on-channel

S1: The dispatch loop halts at a terminal state with a complete execution record of (state, signal, tool, result) tuples.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_per_tool_task_sends_result_on_channel

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), done (terminal)
  transitions:
    - state: start, signal: ToolDone, next: done, action: step1
- tools:
  1. - name: step1
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await — the dispatcher runs each tool dispatch as a concurrent task per srd003 R2.1

<!-- field: expected -->
#### Expected

- the tool's execute is called from a spawned task, not inline on the dispatch loop
- the result is sent back on the mpsc channel, which is created with capacity 1 so the dispatcher observes each result before the next is produced
- the dispatcher receives it and records the entry

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC2](../software-requirements/srd003-async-dispatcher.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC3](../software-requirements/srd003-async-dispatcher.md#ac3)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S2-default-builder-forwards-output-as-input -->
### rel00.1-uc001-S2-default-builder-forwards-output-as-input

S2: The default builder forwards the previous tool's result output as the next tool's input parameter, with no custom builder or builder registry.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s2_default_builder_forwards_output_as_input

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: s1 (initial), s2, s3 (terminal)
  transitions:
    - state: s1, signal: ToolDone, next: s2, action: toolA
    - state: s2, signal: ToolDone, next: s3, action: toolB
- tools:
  1. - name: toolA
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is "payload-from-A", with ToolDone
  1. - name: toolB
     - emits:
       1. ToolDone
     - behavior: captures params, returns a result whose output is Value::Null, with ToolDone
- operation:
  engine.run(&token).await with initial signal ToolDone, then inspect
  toolB's received params

<!-- field: expected -->
#### Expected

- toolB receives params["input"] == "payload-from-A"
- the execution has length 2
- exec[0].tool == "toolA", exec[1].tool == "toolB"

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC5](../software-requirements/srd003-async-dispatcher.md#ac5)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S2](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s2)

<!-- case: rel00.1-uc001-S2-default-builder-returns-empty-map-for-null-output -->
### rel00.1-uc001-S2-default-builder-returns-empty-map-for-null-output

S2: The default builder forwards the previous tool's result output as the next tool's input parameter, with no custom builder or builder registry.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s2_default_builder_returns_empty_map_for_null_output

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: DefaultBuilder.build(&result_with_output(Value::Null), "s1", &signal)

<!-- field: expected -->
#### Expected

- returns an empty map with no "input" key
- returns Ok

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S2](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s2)

<!-- case: rel00.1-uc001-S2-default-builder-forwards-non-null-output -->
### rel00.1-uc001-S2-default-builder-forwards-non-null-output

S2: The default builder forwards the previous tool's result output as the next tool's input parameter, with no custom builder or builder registry.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s2_default_builder_forwards_non_null_output

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: DefaultBuilder.build(&result_with_output(json!("hello")), "s1", &signal)

<!-- field: expected -->
#### Expected

- returns a map with the single key "input" holding "hello"
- returns Ok

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S2](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s2)

<!-- case: rel00.1-uc001-S1-panic-produces-tool-failed -->
### rel00.1-uc001-S1-panic-produces-tool-failed

Panic handling: a fake tool that panics produces a ToolFailed signal without terminating the engine.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_panic_produces_tool_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), mid, recover_state, done (terminal), failed (terminal)
  transitions:
    - state: start, signal: ToolDone, next: mid, action: panicker
    - state: start, signal: ToolFailed, next: recover_state, action: recover
    - state: mid, signal: ToolDone, next: done, action: recover
    - state: mid, signal: ToolFailed, next: failed, action: recover
    - state: recover_state, signal: ToolDone, next: done, action: recover
    - state: recover_state, signal: ToolFailed, next: failed, action: recover
- tools:
  1. - name: panicker
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: panics with "boom"
  1. - name: recover
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await with initial signal ToolDone

<!-- field: expected -->
#### Expected

- run returns Ok — the engine does not terminate
- the spawned task's JoinError reports is_panic, and the dispatcher maps it to ToolFailed rather than propagating the panic
- the execution has length 2
- exec[0].tool == "panicker", exec[0].signal == ToolFailed
- exec[0].result.error is Some and contains "boom"
- exec[1].tool == "recover", exec[1].signal == ToolDone
- the machine halts at terminal state "done"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC2](../software-requirements/srd003-async-dispatcher.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S1-tool-error-produces-tool-failed-signal -->
### rel00.1-uc001-S1-tool-error-produces-tool-failed-signal

Panic handling: a fake tool that panics produces a ToolFailed signal without terminating the engine.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_tool_error_produces_tool_failed_signal

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), mid, failed (terminal)
  transitions:
    - state: start, signal: ToolDone, next: mid, action: badtool
    - state: start, signal: ToolFailed, next: mid, action: badtool
    - state: mid, signal: ToolDone, next: failed, action: recover
    - state: mid, signal: ToolFailed, next: failed, action: recover
- tools:
  1. - name: badtool
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: returns Err with "tool failed", producing signal ToolFailed
  1. - name: recover
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await with initial signal ToolDone

<!-- field: expected -->
#### Expected

- run returns Ok
- exec[0].signal == ToolFailed
- the machine halts at terminal state "failed"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S1-dispatcher-closes-result-channel-on-halt -->
### rel00.1-uc001-S1-dispatcher-closes-result-channel-on-halt

Panic handling: a fake tool that panics produces a ToolFailed signal without terminating the engine.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_dispatcher_closes_result_channel_on_halt

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), done (terminal)
  transitions:
    - state: start, signal: ToolDone, next: done, action: step1
- tools:
  1. - name: step1
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: engine.run(&token).await — the dispatcher drops the sender on halt

<!-- field: expected -->
#### Expected

- run returns Ok
- the sender is dropped on halt, closing the channel so no task waits forever
- the test completes without a timeout

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC3](../software-requirements/srd003-async-dispatcher.md#ac3)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)

<!-- case: rel00.1-uc001-S1-cancellation-halts-at-recorded-boundary -->
### rel00.1-uc001-S1-cancellation-halts-at-recorded-boundary

Panic handling: a fake tool that panics produces a ToolFailed signal without terminating the engine.

<!-- field: use_case -->
#### Use case

[rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md)

<!-- field: test -->
#### Test

rel00_1_uc001_s1_cancellation_halts_at_recorded_boundary

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: s1 (initial), s2, s3 (terminal)
  transitions:
    - state: s1, signal: ToolDone, next: s2, action: toolA
    - state: s2, signal: ToolDone, next: s3, action: toolB
- tools:
  1. - name: toolA
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone, then the test cancels the token
  1. - name: toolB
     - emits:
       1. ToolDone
     - behavior: records that it ran; the test asserts it did not
- operation: cancel the token after toolA completes, then await engine.run(&token)

<!-- field: expected -->
#### Expected

- run returns with the execution recorded so far rather than an incomplete or torn record
- the execution has length 1 and exec[0].tool == "toolA"
- toolB never ran, because the token is checked between transitions after the completed tool's tuple is recorded
- the halt is reported as cancellation, distinguishable from reaching a terminal state and from budget exhaustion

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC8](../software-requirements/srd003-async-dispatcher.md#ac8)
- [rel00.1-uc001-run-dispatch-loop](../use-cases/rel00.1-uc001-run-dispatch-loop.md) [S1](../use-cases/rel00.1-uc001-run-dispatch-loop.md#s1)
