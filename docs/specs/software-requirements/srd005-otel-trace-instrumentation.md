---
id: srd005-otel-trace-instrumentation
title: OpenTelemetry Trace Instrumentation with CLI Trace Context
---

<!-- field: problem -->
## Problem

Agent execution is opaque. Without instrumentation, debugging and evaluation
fall back on ad-hoc logging — log scraping to reconstruct what happened, when,
and why. The execution record (srd003) gives the semantic trace as a flat
tuple sequence, but an operator needs a different view: timed, hierarchical,
cross-service, and visualizable in standard backends.

An OpenTelemetry trace is that view. Each dispatch cycle and tool execution
becomes a span with wall-clock timing, attributes, and a parent-child
hierarchy. The engine must not depend on an OpenTelemetry exporter directly —
doing so forces the dependency tree on every consumer. Instead the engine
defines a Tracer port and adapters implement it. A CLI parameter accepts a
W3C traceparent so runs link into upstream caller traces.

<!-- field: goals -->
## Goals

- G1: Emit OTel spans for each dispatch cycle and tool execution
- G2: Accept a trace context via CLI parameters so runs link to upstream callers
- G3: Define a Tracer port so the engine does not depend on an exporter directly
- G4: Span hierarchy mirrors the machine structure (run span, cycle span, tool span)
- G5: Spans and execution record share step IDs so traces and execution are joinable
- G6: Configurable exporter (stdout for dev, OTLP for production, no-op for tests)

<!-- req: R1 -->
## R1 - Tracer Port

<!-- req: R1.1 -->
### R1.1

The engine must define a Tracer trait with async methods to start a span, end a span, record an event, set an attribute, and propagate context.

<!-- req: R1.2 -->
### R1.2

The engine must not depend on an OpenTelemetry exporter crate in its own module graph; it depends only on the Tracer port. Adapters that need an exporter carry that dependency behind an optional cargo feature so a consumer that supplies its own adapter does not compile it.

<!-- req: R1.3 -->
### R1.3

A NoopTracer adapter must implement the Tracer port and discard all telemetry, for tests and benchmarks.

<!-- req: R1.4 -->
### R1.4

An OTelTracer adapter must implement the Tracer port using the opentelemetry crate.

<!-- req: R1.5 -->
### R1.5

An NdjsonTracer adapter must implement the Tracer port by writing spans as newline-delimited JSON to a file, for CLI default usage without a collector.

<!-- req: R1.6 -->
### R1.6

The Tracer trait must be object-safe so adapters are held as trait objects per docs/ARCHITECTURE.yaml design decision 7.

<!-- req: R2 -->
## R2 - Span Per Dispatch Cycle

<!-- req: R2.1 -->
### R2.1

The dispatcher must start a span for each dispatch cycle with the span name "invoke_agent".

<!-- req: R2.2 -->
### R2.2

The dispatch cycle span must carry attributes for the current state, the received signal, and the step index.

<!-- req: R2.3 -->
### R2.3

The dispatch cycle span must end when the transition is resolved and the next tool is dispatched or the machine halts.

<!-- req: R3 -->
## R3 - Span Per Tool Execution

<!-- req: R3.1 -->
### R3.1

The dispatcher must start a span for each tool execution with the span name "execute_tool".

<!-- req: R3.2 -->
### R3.2

The tool execution span must carry attributes for the tool name, the resolved signal, and the duration.

<!-- req: R3.3 -->
### R3.3

For a $tool dynamic dispatch, the span must be created with a generic name and overridden with the resolved tool name before execute begins.

<!-- req: R3.4 -->
### R3.4

The tool execution span must end when the tool task sends its result back on the channel.

<!-- req: R3.5 -->
### R3.5

Span emission must not take the run's cancellation token. A span write abandoned partway leaves a truncated record, so emission completes even while the run is cancelling, per docs/ARCHITECTURE.yaml design decision 6.

<!-- req: R4 -->
## R4 - CLI Trace Context

<!-- req: R4.1 -->
### R4.1

The engine must accept a --traceparent CLI parameter carrying a W3C trace context string (format: 00-{trace_id}-{span_id}-{flags}), declared on the clap parser per docs/constitutions/rust-style.yaml.

<!-- req: R4.2 -->
### R4.2

When a traceparent is provided, the engine must link its root run span to the parent span so both share a trace ID.

<!-- req: R4.3 -->
### R4.3

When no traceparent is provided, the engine starts a new trace with a fresh trace ID.

<!-- req: R4.4 -->
### R4.4

The engine must expose the traceparent via the Tracer port so adapters propagate context correctly.

<!-- req: R4.5 -->
### R4.5

A malformed traceparent must be rejected at argument-parsing time with a message naming the expected format, not silently ignored and not carried into the run as an absent parent.

<!-- req: R5 -->
## R5 - Span Attributes

<!-- req: R5.1 -->
### R5.1

The root run span must carry attributes for the machine name, the profile name, and the step budget.

<!-- req: R5.2 -->
### R5.2

Each dispatch cycle span must carry machine.state.from, machine.signal, and machine.state.to attributes.

<!-- req: R5.3 -->
### R5.3

Each tool execution span must carry tool.name, tool.signal, and tool.error attributes.

<!-- req: R5.4 -->
### R5.4

Span attributes must use string, integer, or bool types per the OTel attribute model, modelled as an enum over those three variants rather than a dynamically typed value.

<!-- req: R6 -->
## R6 - Span Hierarchy

<!-- req: R6.1 -->
### R6.1

The root span must be named "agent.run" and span the entire run from initial state to terminal state.

<!-- req: R6.2 -->
### R6.2

Each dispatch cycle span must be a child of the root run span.

<!-- req: R6.3 -->
### R6.3

Each tool execution span must be a child of the dispatch cycle span that dispatched it.

<!-- req: R6.4 -->
### R6.4

The hierarchy must mirror the machine structure so a trace visualization shows the run, its cycles, and each tool within a cycle.

<!-- req: R6.5 -->
### R6.5

Parent-child linkage must be carried explicitly through a SpanContext value passed into each start-span call. The engine must not use a task-local or thread-local ambient context, because tool spans are opened inside spawned tasks that do not inherit the dispatcher's local state.

<!-- req: R7 -->
## R7 - Execution Record Integration

<!-- req: R7.1 -->
### R7.1

Each dispatch cycle span and tool execution span must carry a step_index attribute matching the execution record's step index.

<!-- req: R7.2 -->
### R7.2

The step_index attribute allows joining the OTel trace with the execution record for combined analysis.

<!-- req: R7.3 -->
### R7.3

The execution record and the OTel trace are complementary — one is the semantic record, the other the operational record — and both come from the same run.

<!-- field: non_goals -->
## Non-goals

- We do not implement metrics collection or log shipping. Those are separate concerns.
- We do not implement a dashboard UI. Visualization is handled by OTel backends (Jaeger, Tempo, and similar).
- We do not implement distributed tracing across agent boundaries. That is srd014-boundary-tool, which nests sub-machine spans under the parent's execute_tool span.
- We do not implement an OTel exporter. We define a port and adapters.
- We do not implement the dispatch loop. That is srd003-async-dispatcher.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Tracer port is defined as an object-safe trait with span lifecycle methods and three adapters (noop, OTel, NDJSON), with exporter dependencies behind a feature, as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- ac: AC2 -->
### AC2

Each dispatch cycle emits a span with state, signal, and step index attributes as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- ac: AC3 -->
### AC3

Each tool execution emits a span with tool name, signal, and duration, $tool dispatch overrides the span name, and emission completes during cancellation as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- ac: AC4 -->
### AC4

The --traceparent CLI parameter links the root run span to an upstream caller trace and a malformed value is rejected at parse time as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)

<!-- ac: AC5 -->
### AC5

Span attributes on run, cycle, and tool spans use a string, integer, or bool enum as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- ac: AC6 -->
### AC6

The span hierarchy (agent.run, invoke_agent, execute_tool) mirrors the machine structure and linkage is carried explicitly rather than through ambient context as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)

<!-- ac: AC7 -->
### AC7

Spans carry step_index matching the execution record so traces and execution are joinable as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
