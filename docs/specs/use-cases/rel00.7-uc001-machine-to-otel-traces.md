---
id: rel00.7-uc001-machine-to-otel-traces
title: Machine to OpenTelemetry Traces
test_suite: test-rel00.7-machine-to-otel-traces
---

<!-- field: summary -->
## Summary

The engine reads a machine.yaml file, loads it via Machine::from_path, runs
the dispatch loop from the initial state to a terminal state, and writes the
full execution as NDJSON OpenTelemetry spans to a trace file passed via
--trace-file. This is the simplest end-to-end path that produces a trace
file, exercising the machine core, async dispatcher, tracer port, and
NDJSON tracer adapter together.

<!-- field: actor -->
## Actor

Developer running the engine with tracing enabled

<!-- field: trigger -->
## Trigger

Running the engine with a machine.yaml and a --trace-file path

<!-- field: flow -->
## Flow

- F1: Create an NdjsonTracer from the --trace-file path
- F2: Start the root run span (agent.run) carrying the machine name and step budget
- F3: Load machine.yaml via Machine::from_path into a Machine
- F4: Enter the dispatch loop at the initial state with a Seed signal
- F5: For each dispatch cycle, start an invoke_agent span with state, signal, and step index attributes
- F6: Look up the transition via Machine::lookup and dispatch the tool in a task, passing the cycle span context explicitly
- F7: Start an execute_tool span for the tool execution with tool name and signal attributes
- F8: When the tool task returns, end the execute_tool span and record the result
- F9: End the invoke_agent span and loop with the returned signal
- F10: When the machine halts at a terminal state, end the root run span and flush the tracer
- F11: The trace file contains NDJSON spans: one agent.run, one invoke_agent per cycle, one execute_tool per tool dispatch

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine loader: reads machine.yaml into a Machine (srd001-machine-core R5) |  |
| T2 | Machine::lookup: finds the transition for each (state, signal) pair (srd001-machine-core R6) |  |
| T3 | Dispatcher task: routes transitions via the result channel (srd003-async-dispatcher R1, R4) |  |
| T4 | Tracer port: start and end spans for run, cycle, and tool spans (srd005-otel-trace-instrumentation R1) |  |
| T5 | NdjsonTracer: writes spans as newline-delimited JSON to the trace file (srd005-otel-trace-instrumentation R1) |  |
| T6 | Span hierarchy: agent.run contains invoke_agent spans containing execute_tool spans, linked by explicit span context rather than ambient state (srd005-otel-trace-instrumentation R6) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The engine loads machine.yaml and the dispatch loop reaches a terminal state

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)

<!-- sc: S2 -->
### S2

The trace file contains valid NDJSON with one agent.run root span

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC1](../software-requirements/srd005-otel-trace-instrumentation.md#ac1)

<!-- sc: S3 -->
### S3

Each dispatch cycle produces an invoke_agent span with state, signal, and step_index attributes

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC2](../software-requirements/srd005-otel-trace-instrumentation.md#ac2)

<!-- sc: S4 -->
### S4

The span hierarchy has agent.run as root, invoke_agent as children, and execute_tool as grandchildren, with parent linkage carried explicitly into the spawned tool task

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC6](../software-requirements/srd005-otel-trace-instrumentation.md#ac6)

<!-- sc: S5 -->
### S5

Each tool execution produces an execute_tool span with tool name, signal, and duration attributes

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC3](../software-requirements/srd005-otel-trace-instrumentation.md#ac3)

<!-- sc: S6 -->
### S6

Span attributes on run, cycle, and tool spans use string, integer, or bool types

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC5](../software-requirements/srd005-otel-trace-instrumentation.md#ac5)

<!-- sc: S7 -->
### S7

Each span carries a step_index attribute matching the execution record's step index

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC7](../software-requirements/srd005-otel-trace-instrumentation.md#ac7)

<!-- sc: S8 -->
### S8

The tracer is flushed on every exit path, so a run that ends in error still produces a complete trace file

<!-- field: traces -->
#### Traces

- [srd010-engine](../software-requirements/srd010-engine.md) [AC6](../software-requirements/srd010-engine.md#ac6)

<!-- field: out_of_scope -->
## Out of scope

- File tools (read, write, edit, find, list) — covered by rel00.2-uc001
- Concurrent tool dispatch — one tool at a time via the dispatcher
- Checkpoint and resume (release 00.9, srd009-checkpoint-port)
- Outcome classification (exercised by releases 00.5 and 00.6, srd008-outcome-classifier)
- OTel exporter adapter (OTLP export) — NDJSON adapter only in this use case
