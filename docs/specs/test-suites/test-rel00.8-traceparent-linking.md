---
id: test-rel00.8-traceparent-linking
title: Release 00.8 test suite
release: "00.8"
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

- [rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_8/uc001.rs
- suite_command: cargo test --test rel00_8
- case_command: cargo test rel00_8_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.8 implementation (traceparent parsing, the engine's traceparent option, and NdjsonTracer span trace-ID inheritance per srd005 R4)
- A machine.yaml fixture available
- A writable --trace-file path
- A W3C traceparent fixture (00-{trace_id}-{span_id}-{flags})

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.8-uc001-S1-root-span-carries-upstream-trace-id -->
### rel00.8-uc001-S1-root-span-carries-upstream-trace-id

S1: The root run span in the trace file carries the upstream trace ID from the --traceparent flag (srd005 R4.2, AC4).

<!-- field: use_case -->
#### Use case

[rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md)

<!-- field: test -->
#### Test

rel00_8_uc001_s1_root_span_carries_upstream_trace_id

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: traceparent-link
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- traceparent: 00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let parent = TraceParent::from_str(traceparent)?;
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), Some(parent))?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);
  let root = find_span_by_name(&spans, "agent.run");

<!-- field: expected -->
#### Expected

- run returns Ok
- the root agent.run span carries trace_id equal to the upstream trace ID from the traceparent (0af7651916cd43dd8448eb211c80319c)
- every span in the trace shares the upstream trace ID

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)
- [rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md) [S1](../use-cases/rel00.8-uc001-traceparent-linking.md#s1)

<!-- case: rel00.8-uc001-S2-root-span-parent-id-matches-traceparent -->
### rel00.8-uc001-S2-root-span-parent-id-matches-traceparent

S2: The root run span's parent_id matches the span ID from the --traceparent flag (srd005 R4.2, AC4).

<!-- field: test -->
#### Test

rel00_8_uc001_s2_root_span_parent_id_matches_traceparent

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: traceparent-parent
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: composing}
    - {name: Done, role: plain}
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step}
- traceparent: 00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01
- trace_file: <tmpdir>/trace.ndjson
- operation:
  let parent = TraceParent::from_str(traceparent)?;
  let tracer = NdjsonTracer::new(&trace_file);
  let engine = Engine::with_tracer(machine, registry, Box::new(tracer), Some(parent))?;
  let exec = engine.run(&token).await?;
  let spans = parse_ndjson(&trace_file);
  let root = find_span_by_name(&spans, "agent.run");
  let cycle = find_span_by_name(&spans, "invoke_agent");

<!-- field: expected -->
#### Expected

- run returns Ok
- the root agent.run span's parent_id equals the traceparent span ID (b7ad6b7169203331)
- the invoke_agent span is parented to the local root span, not to the upstream parent

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)
- [rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md) [S2](../use-cases/rel00.8-uc001-traceparent-linking.md#s2)

<!-- case: rel00.8-uc001-S1-no-traceparent-fresh-trace-id -->
### rel00.8-uc001-S1-no-traceparent-fresh-trace-id

R4.3 regression guard: when no traceparent is provided, the root span has a fresh trace ID and no parent (srd005 R4.3).

<!-- field: test -->
#### Test

rel00_8_uc001_s1_no_traceparent_fresh_trace_id

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: traceparent-absent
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

<!-- field: expected -->
#### Expected

- run returns Ok
- the root agent.run span has no parent_id
- the root agent.run span has a fresh, non-empty trace ID
- every span shares the fresh trace ID

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [R4.3](../software-requirements/srd005-otel-trace-instrumentation.md#r43)
- [rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md) [S1](../use-cases/rel00.8-uc001-traceparent-linking.md#s1)

<!-- case: rel00.8-uc001-S3-malformed-traceparent-rejected-at-parse -->
### rel00.8-uc001-S3-malformed-traceparent-rejected-at-parse

R4.5: a malformed traceparent is rejected at parse time rather than silently starting an unlinked trace (srd005 R4.5, AC4).

<!-- field: test -->
#### Test

rel00_8_uc001_s3_malformed_traceparent_rejected_at_parse

<!-- field: inputs | form: "tree" -->
#### Inputs

- traceparent_values:
  1. not-a-traceparent
  1. 00-0af7651916cd43dd8448eb211c80319c-01
  1. 00-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331
  1. 99-0af7651916cd43dd8448eb211c80319c-b7ad6b7169203331-01
- operation:
  for value in traceparent_values {
      let err = TraceParent::from_str(value).unwrap_err();
  }

<!-- field: expected -->
#### Expected

- each value returns Err
- the error names the expected format 00-{trace_id}-{span_id}-{flags}
- clap surfaces the failure at argument-parsing time, so the run never starts with an ignored traceparent and a fresh unlinked trace

<!-- field: traces -->
#### Traces

- [srd005-otel-trace-instrumentation](../software-requirements/srd005-otel-trace-instrumentation.md) [AC4](../software-requirements/srd005-otel-trace-instrumentation.md#ac4)
- [rel00.8-uc001-traceparent-linking](../use-cases/rel00.8-uc001-traceparent-linking.md) [S3](../use-cases/rel00.8-uc001-traceparent-linking.md#s3)
