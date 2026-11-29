---
id: rel00.8-uc001-traceparent-linking
title: Traceparent Linking (CLI --traceparent Links Run to Upstream Trace)
test_suite: test-rel00.8-traceparent-linking
---

<!-- field: summary -->
## Summary

The engine accepts a --traceparent CLI flag carrying a W3C trace context
string, links its root run span to the upstream parent span, and both spans
share the same trace ID in the NDJSON output. This use case verifies that
the traceparent is parsed, the root span links to the parent, and the trace
ID is consistent across the output file.

<!-- field: actor -->
## Actor

Developer linking an caramel-oxide run into an upstream caller's trace

<!-- field: trigger -->
## Trigger

Running the engine with --traceparent 00-{trace_id}-{span_id}-{flags}

<!-- field: flow -->
## Flow

- F1: Parse the --traceparent CLI flag to extract the upstream trace ID and parent span ID
- F2: Create an NdjsonTracer writing to the --trace-file path
- F3: Start the root run span (agent.run) with the parent span ID set from the traceparent
- F4: Run the dispatch loop from initial state to terminal state, emitting cycle and tool spans
- F5: Flush the tracer so the trace file is complete
- F6: Verify the trace file contains the root span with the upstream trace ID and the parent span ID

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | The binary parses --traceparent through clap and extracts the W3C trace context (srd005-otel-trace-instrumentation R4) |  |
| T2 | Root run span links to the parent span via the shared trace ID (srd005-otel-trace-instrumentation R4) |  |
| T3 | NdjsonTracer writes spans with the upstream trace ID to the trace file (srd005-otel-trace-instrumentation R1) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The root run span in the trace file carries the upstream trace ID from the --traceparent flag

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)

<!-- sc: S2 -->
### S2

The root run span's parent_id matches the span ID from the --traceparent flag

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)

<!-- sc: S3 -->
### S3

A malformed traceparent is rejected at argument-parsing time with a message naming the expected format, rather than being ignored and starting an unlinked trace

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)

<!-- field: out_of_scope -->
## Out of scope

- Basic NDJSON tracing without traceparent (covered by rel00.7-uc001)
- OTel exporter adapter and OTLP export
- Distributed tracing across agent boundaries (srd014-boundary-tool)
