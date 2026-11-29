---
id: test-rel00.4-dynamic-dispatch
title: Release 00.4 test suite
release: "00.4"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case's test names the Rust function that implements it, per
  docs/constitutions/testing.yaml T1 and T3.

<!-- field: traces -->
## Traces

- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_4/uc001.rs
- suite_command: cargo test --test rel00_4
- case_command: cargo test rel00_4_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.4 implementation (the Dispatcher's $tool dynamic-resolution path and the BuilderRegistry with default builder forwarding)

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.4-uc001-S1-dollar-tool-resolves-from-previous-result -->
### rel00.4-uc001-S1-dollar-tool-resolves-from-previous-result

S1: The machine loads with a $tool action and the dispatch loop resolves the tool name from the previous result.

<!-- field: use_case -->
#### Use case

[rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md)

<!-- field: test -->
#### Test

rel00_4_uc001_s1_dollar_tool_resolves_from_previous_result

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), choose, succeeded (terminal)
  transitions:
    - state: start, signal: ToolDone, next: choose, action: parse_response
    - state: choose, signal: ToolDone, next: succeeded, action: "$tool"
- tools:
  1. - name: parse_response
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is "execute_task", with ToolDone
  1. - name: execute_task
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: Engine::new(machine, registry)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 2
- exec[0].state == "start", tool == "parse_response"
- exec[0].result.output == "execute_task"
- exec[1].state == "choose", tool == "execute_task"
- exec[1].signal == ToolDone
- the machine halts at terminal state "succeeded"

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC7](../software-requirements/srd001-machine-core.md#ac7)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC4](../software-requirements/srd003-async-dispatcher.md#ac4)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S1](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s1)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S2](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s2)

<!-- case: rel00.4-uc001-S2-dollar-tool-unknown-tool-routes-to-failed -->
### rel00.4-uc001-S2-dollar-tool-unknown-tool-routes-to-failed

S2: $tool resolves the tool name from the previous result and dispatches it. An unknown tool name produces ToolFailed.

<!-- field: use_case -->
#### Use case

[rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md)

<!-- field: test -->
#### Test

rel00_4_uc001_s2_dollar_tool_unknown_tool_routes_to_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), choose, dispatch, failed (terminal)
  transitions:
    - state: start, signal: ToolDone, next: choose, action: parse_response
    - state: choose, signal: ToolDone, next: dispatch, action: "$tool"
    - state: dispatch, signal: ToolFailed, next: failed, action: recover
    - state: dispatch, signal: ToolDone, next: failed, action: recover
- tools:
  1. - name: parse_response
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is "nonexistent", with ToolDone
  1. - name: recover
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: Engine::new(machine, registry)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 3
- exec[0].tool == "parse_response"
- exec[1].signal == ToolFailed
- exec[1].result.error is Some and contains "nonexistent"
- exec[2].tool == "recover"
- the machine halts at terminal state "failed"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC4](../software-requirements/srd003-async-dispatcher.md#ac4)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC6](../software-requirements/srd013-data-flow.md#ac6)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S2](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s2)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S3](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s3)

<!-- case: rel00.4-uc001-S2-dollar-tool-non-string-output-routes-to-failed -->
### rel00.4-uc001-S2-dollar-tool-non-string-output-routes-to-failed

S2: $tool resolves the tool name from the previous result and dispatches it. An unknown tool name produces ToolFailed.

<!-- field: use_case -->
#### Use case

[rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md)

<!-- field: test -->
#### Test

rel00_4_uc001_s2_dollar_tool_non_string_output_routes_to_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), choose, dispatch, failed (terminal)
  transitions:
    - state: start, signal: ToolDone, next: choose, action: parse_response
    - state: choose, signal: ToolDone, next: dispatch, action: "$tool"
    - state: dispatch, signal: ToolFailed, next: failed, action: recover
    - state: dispatch, signal: ToolDone, next: failed, action: recover
- tools:
  1. - name: parse_response
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is the JSON number 42, with ToolDone
  1. - name: recover
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is Value::Null, with ToolDone
- operation: Engine::new(machine, registry)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 3
- exec[1].signal == ToolFailed
- exec[1].result.error is Some and reports that the output was not a JSON string, so no tool name could be resolved
- exec[2].tool == "recover"
- the machine halts at terminal state "failed"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC4](../software-requirements/srd003-async-dispatcher.md#ac4)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC6](../software-requirements/srd013-data-flow.md#ac6)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S2](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s2)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S3](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s3)

<!-- case: rel00.4-uc001-S2-dollar-tool-with-builder-registry-and-default-builder -->
### rel00.4-uc001-S2-dollar-tool-with-builder-registry-and-default-builder

S2: $tool resolves the tool name from the previous result and dispatches it. An unknown tool name produces ToolFailed.

<!-- field: use_case -->
#### Use case

[rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md)

<!-- field: test -->
#### Test

rel00_4_uc001_s2_dollar_tool_with_builder_registry_and_default_builder

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), choose, succeeded (terminal)
  transitions:
    - state: start, signal: ToolDone, next: choose, action: parse_response
    - state: choose, signal: ToolDone, next: succeeded, action: "$tool"
- tools:
  1. - name: parse_response
     - emits:
       1. ToolDone
     - behavior: returns a result whose output is "execute_task", with ToolDone
  1. - name: execute_task
     - emits:
       1. ToolDone
     - behavior: captures params, returns a result whose output is Value::Null, with ToolDone
- operation:
  Engine::with_builders(machine, registry, builders, noop_tracer)?.run(&token).await,
  then inspect the params execute_task received

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 2
- exec[1].tool == "execute_task"
- execute_task receives params["input"] == "execute_task"
- the builder resolved the tool name before constructing parameters, so the map targets the resolved tool rather than the literal "$tool"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC4](../software-requirements/srd003-async-dispatcher.md#ac4)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC6](../software-requirements/srd013-data-flow.md#ac6)
- [rel00.4-uc001-dynamic-dispatch](../use-cases/rel00.4-uc001-dynamic-dispatch.md) [S2](../use-cases/rel00.4-uc001-dynamic-dispatch.md#s2)
