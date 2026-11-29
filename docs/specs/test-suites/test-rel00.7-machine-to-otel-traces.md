---
id: test-rel00.7-machine-to-otel-traces
title: Release 00.7 test suite
release: "00.7"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case writes its trace file into its own temporary directory, because
  cargo runs tests in parallel. Each case's test names the Rust function
  that implements it.

<!-- field: traces -->
## Traces

- [rel00.7-uc001-machine-to-otel-traces](../use-cases/rel00.7-uc001-machine-to-otel-traces.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_7/uc001.rs
- suite_command: cargo test --test rel00_7
- case_command: cargo test rel00_7_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.7 implementation (the Tracer port emitting agent.run, invoke_agent, and execute_tool spans with typed attributes and step_index per srd005 R2, R3, R5, R6, R7)
- A machine.yaml fixture available
- A writable --trace-file path

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.7-uc001-S1-engine-runs-to-terminal-state -->
### rel00.7-uc001-S1-engine-runs-to-terminal-state

S1: The engine loads machine.yaml and the dispatch loop reaches a terminal state (srd001 AC5, srd003 AC1).

<!-- field: use_case -->
#### Use case

[rel00.7-uc001-machine-to-otel-traces](../use-cases/rel00.7-uc001-machine-to-otel-traces.md)

<!-- field: test -->
#### Test

rel00_7_uc001_s1_engine_runs_to_terminal_state

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-smoke
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- operation:
  let engine = Engine::with_tracer(machine, registry, Box::new(NoopTracer::new()), None)?;
  let exec = engine.run(&token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution record holds at least one entry
- the final entry reaches the Done terminal state

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)

<!-- case: rel00.7-uc001-S2-trace-file-contains-one-agent-run-root-span -->
### rel00.7-uc001-S2-trace-file-contains-one-agent-run-root-span

S2: The trace file contains valid NDJSON with one agent.run root span (srd005 AC1).

<!-- field: test -->
#### Test

rel00_7_uc001_s2_trace_file_contains_one_agent_run_root_span

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-root
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);

<!-- field: expected -->
#### Expected

- run returns Ok
- the trace file exists and is non-empty
- exactly one span has name "agent.run"
- the agent.run span has no parent_id, so it is the root
- every span carries the same trace_id

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC1](../software-requirements/srd005-otel-trace-instrumentation.md#ac1)

<!-- case: rel00.7-uc001-S3-each-cycle-emits-invoke-agent-span -->
### rel00.7-uc001-S3-each-cycle-emits-invoke-agent-span

S3: Each dispatch cycle produces an invoke_agent span with state, signal, and step_index attributes (srd005 AC2).

<!-- field: test -->
#### Test

rel00_7_uc001_s3_each_cycle_emits_invoke_agent_span

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-cycles
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Middle, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Middle, action: step}
    - {state: Middle, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let cycle_spans = filter_by_name(&parse_ndjson(&trace_file), "invoke_agent");

<!-- field: expected -->
#### Expected

- run returns Ok
- the number of invoke_agent spans equals the number of dispatch cycles in the execution record
- each invoke_agent span carries machine.state.from, machine.signal, and machine.state.to string attributes
- each invoke_agent span carries a step_index integer attribute matching its cycle position

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC2](../software-requirements/srd005-otel-trace-instrumentation.md#ac2)

<!-- case: rel00.7-uc001-S4-span-hierarchy-mirrors-machine-structure -->
### rel00.7-uc001-S4-span-hierarchy-mirrors-machine-structure

S4: The span hierarchy has agent.run as root, invoke_agent as children, and execute_tool as grandchildren (srd005 AC6).

<!-- field: test -->
#### Test

rel00_7_uc001_s4_span_hierarchy_mirrors_machine_structure

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-hierarchy
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);
  let root = find_span_by_name(&spans, "agent.run");
  let cycle = find_span_by_name(&spans, "invoke_agent");
  let tool = find_span_by_name(&spans, "execute_tool");

<!-- field: expected -->
#### Expected

- run returns Ok
- root is present and has no parent_id
- cycle.parent_id equals root.span_id
- tool.parent_id equals cycle.span_id
- the tool span is parented correctly even though it opens inside a spawned task, because the parent span context is passed explicitly rather than read from task-local state
- no span outside this hierarchy exists

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC6](../software-requirements/srd005-otel-trace-instrumentation.md#ac6)

<!-- case: rel00.7-uc001-S5-each-tool-emits-execute-tool-span -->
### rel00.7-uc001-S5-each-tool-emits-execute-tool-span

S5: Each tool execution produces an execute_tool span with tool name, signal, and duration attributes (srd005 AC3).

<!-- field: test -->
#### Test

rel00_7_uc001_s5_each_tool_emits_execute_tool_span

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-tools
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let tool_spans = filter_by_name(&parse_ndjson(&trace_file), "execute_tool");

<!-- field: expected -->
#### Expected

- run returns Ok
- the number of execute_tool spans equals the number of tool dispatches in the execution record
- each execute_tool span carries tool.name, tool.signal, and tool.error string attributes
- each execute_tool span has an end time after its start time, so a duration is recorded

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC3](../software-requirements/srd005-otel-trace-instrumentation.md#ac3)

<!-- case: rel00.7-uc001-S6-span-attributes-use-typed-values -->
### rel00.7-uc001-S6-span-attributes-use-typed-values

S6: Span attributes on run, cycle, and tool spans use string, integer, or bool types (srd005 AC5).

<!-- field: test -->
#### Test

rel00_7_uc001_s6_span_attributes_use_typed_values

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-typed-attrs
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);

<!-- field: expected -->
#### Expected

- run returns Ok
- the root span's step_budget is a JSON number, not a quoted string
- the cycle span's step_index is a JSON number, not a quoted string
- the tool span's step_index is a JSON number, not a quoted string
- machine.state.from, machine.signal, and machine.state.to are JSON strings
- tool.name, tool.signal, and tool.error are JSON strings
- the attribute type is carried by an enum over string, integer, and bool, so no other JSON type can reach the output

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC5](../software-requirements/srd005-otel-trace-instrumentation.md#ac5)

<!-- case: rel00.7-uc001-S7-step-index-joins-trace-to-execution-record -->
### rel00.7-uc001-S7-step-index-joins-trace-to-execution-record

S7: Each span carries a step_index attribute matching the execution record's step index (srd005 AC7).

<!-- field: test -->
#### Test

rel00_7_uc001_s7_step_index_joins_trace_to_execution_record

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-step-index
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Middle, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Middle, action: step}
    - {state: Middle, signal: ToolDone, next: Done, action: step}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), None)?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);

<!-- field: expected -->
#### Expected

- run returns Ok
- each invoke_agent span's step_index equals the index of the corresponding entry in the execution record
- each execute_tool span's step_index equals the index of the corresponding entry in the execution record
- joining spans to entries by step_index produces a one-to-one mapping with no orphans on either side

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC7](../software-requirements/srd005-otel-trace-instrumentation.md#ac7)

<!-- case: rel00.7-uc001-S2-tracer-flushes-on-error-path -->
### rel00.7-uc001-S2-tracer-flushes-on-error-path

Tracer flush on the failure path (srd010 AC6, srd005 AC3).

<!-- field: test -->
#### Test

rel00_7_uc001_s2_tracer_flushes_on_error_path

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: trace-error-flush
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: badtool}
- trace_file: <tmpdir>/trace.ndjson
- operation:
  run a machine whose tool emits an unhandled signal, so run returns Err,
  then parse the trace file

<!-- field: expected -->
#### Expected

- run returns Err
- the trace file is still complete, with the agent.run span opened and closed
- the spans that explain the failure are present, because the flush runs on every exit path rather than only on success

<!-- field: traces -->
#### Traces

- [srd010-engine](../software-requirements/srd010-engine.md) [AC6](../software-requirements/srd010-engine.md#ac6)
- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC3](../software-requirements/srd005-otel-trace-instrumentation.md#ac3)
- [rel00.7-uc001-machine-to-otel-traces](../use-cases/rel00.7-uc001-machine-to-otel-traces.md) [S8](../use-cases/rel00.7-uc001-machine-to-otel-traces.md#s8)
