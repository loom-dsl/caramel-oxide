---
id: program-roadmap
title: caramel-oxide Road Map
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

The releases build the engine one capability at a time, each specified end to end, with requirements, a use case, and a test suite, before any Rust is written. Releases 00.0 to 00.4 build the core: the machine loader, registry, validator, dispatch loop, file and exec tools, the data-flow builder, and dynamic tool resolution. 00.5 and 00.6 add budget control and fault routing, 00.7 and 00.8 trace instrumentation, 00.9 checkpointing and state persistence, 01.0 scoped toolsets, and 01.1 the boundary tool. The 99 releases hold work not yet assigned a numbered release: rollback in 99.0, parallel machines in 99.1, and declarative REST tools in 99.2, which carry the engine toward the wasmCloud target as their specifications land.

No release is implemented; each is specified. Work goes to the earliest incomplete release, a later use case may be built in part when it shares functionality with the current release, and each issue maps to a use case here. Each release proves itself with `cargo xtask audit` and its test suite, run as `cargo test --test relNN_N`.

These releases target the engine's own machine format. The Loom 2.0 work of ep001-loom-2-engine, under initiative in004-loom-2-rust, has no numbered release yet: srd001-subsystem, which states it, sits in 99.0 until the epic is agreed and planned. Features ft001-the-verdict to ft006-the-served-endpoint record its tracer use cases, in build order, for that planning.

<!-- release: 00.0 | status: specified -->
## 00.0 - Core Engine and Machine Model

The core library with the machine, the registry, the validator, and the `Engine::new` and `Engine::from_file` constructors. It delivers load-time validation of every referenced tool and every emittable signal against the transition table.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd010-engine
- srd011-registry
- srd012-validator

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.0-uc001-load-and-validate-machine | Load machine.yaml and profile.yaml, validate tool references and signal coverage, and reject on any failure. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.0 | 14 test cases for loading and validating a machine. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_0

<!-- release: 00.1 | status: specified -->
## 00.1 - Dispatch Loop

The async dispatcher with the fixed dispatch loop from the initial state to a terminal state. It delivers `Engine::run` and the per-transition execution record, built on the machine, registry, and validator of 00.0.

<!-- field: srds -->
### SRDs

- srd003-async-dispatcher
- srd013-data-flow

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.1-uc001-run-dispatch-loop | Run the dispatch loop from the initial state to a terminal state, recording each transition. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.1 | 10 test cases for the dispatch loop. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_1

<!-- release: 00.2 | status: specified -->
## 00.2 - File Read/Write Machine

ExecTool, ReadTool, and WriteTool through native file I/O, and the data-flow builder that turns one tool's result into the next tool's parameters. It exercises the dispatch loop of 00.1 against file tools and delivers ExecTool as a standalone dispatchable tool.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd002-tool-contract
- srd003-async-dispatcher
- srd004-exec-tool
- srd006-file-tools
- srd013-data-flow

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.2-uc001-read-write-file-machine | A machine reads a source file, writes a transformed version, and validates the result. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.2 | 24 test cases for the read/write file machine. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_2

<!-- release: 00.3 | status: specified -->
## 00.3 - File Tools Exercise

EditTool, FindTool, and ListTool through native file I/O. It exercises the file tools against the dispatcher of 00.2.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd006-file-tools

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.3-uc001-exercise-file-tools | A machine dispatches the read, write, edit, find, and list tools in sequence. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.3 | 17 test cases for the five file tools. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_3

<!-- release: 00.4 | status: specified -->
## 00.4 - Dynamic Dispatch

`$tool` resolution from the previous result's output. It delivers runtime tool-name resolution against the data-flow builder of 00.2.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd003-async-dispatcher
- srd013-data-flow

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.4-uc001-dynamic-dispatch | A machine uses `$tool` dynamic dispatch, the tool name resolved from the previous result. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.4 | 4 test cases for dynamic dispatch. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_4

<!-- release: 00.5 | status: specified -->
## 00.5 - Budget Exhaustion

Step budget enforcement, with the BudgetExceeded signal routed to a Failed terminal state. It delivers budget control on the dispatcher of 00.1.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd003-async-dispatcher
- srd008-outcome-classifier

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.5-uc001-budget-exhaustion | A machine loops until its step budget is exceeded, and BudgetExceeded routes to Failed. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.5 | 14 test cases for budget exhaustion. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_5

<!-- release: 00.6 | status: specified -->
## 00.6 - Error Recovery

ToolFailed routing to a recovery state, where a corrective tool succeeds and the machine continues to a terminal state. It delivers fault routing on the dispatcher of 00.1.

<!-- field: srds -->
### SRDs

- srd002-tool-contract
- srd003-async-dispatcher
- srd008-outcome-classifier

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.6-uc001-error-recovery | A tool emits ToolFailed, the machine routes to a recovery state, and the corrective tool succeeds. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.6 | 10 test cases for error recovery. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_6

<!-- release: 00.7 | status: specified -->
## 00.7 - OTel Tracer Integration

The tracer port integrated with the engine. It delivers NDJSON OpenTelemetry spans for each dispatch cycle and each tool execution, against the engine and dispatcher of 00.1.

<!-- field: srds -->
### SRDs

- srd001-machine-core
- srd003-async-dispatcher
- srd005-otel-trace-instrumentation

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.7-uc001-machine-to-otel-traces | The engine reads machine.yaml, runs the dispatch loop, and writes the execution as NDJSON OTel spans. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.7 | 8 test cases for OpenTelemetry traces. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_7

<!-- release: 00.8 | status: specified -->
## 00.8 - Traceparent Linking

The `--traceparent` command-line flag, linking the root run span to an upstream caller's trace. It delivers W3C trace context parsing on the tracer of 00.7.

<!-- field: srds -->
### SRDs

- srd005-otel-trace-instrumentation

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.8-uc001-traceparent-linking | The engine accepts the `--traceparent` flag and links the root run span to the upstream trace. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.8 | 4 test cases for traceparent linking. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_8

<!-- release: 00.9 | status: specified -->
## 00.9 - Checkpoint and State Persistence

Checkpoint save timing, resume, and the adapters of srd009, with the persistent schema, commit per step, and concurrent branches of srd015. The engine calls `Checkpoint::save` after each tool completes and resumes through load at the restored position without re-executing recorded tools, and the persistent adapter writes schema-versioned envelopes under run-prefixed keys, replayed in scan order. Rollback is excluded: `Tool::undo` stays on the Tool trait, but the rollback walk that consumes it is not specified in 00.x.

<!-- field: srds -->
### SRDs

- srd009-checkpoint-port
- srd015-state-persistence

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel00.9-uc001-checkpoint-state-persistence | The engine saves a checkpoint after each tool and resumes through load, and the persistent adapter writes versioned envelopes under run-prefixed keys with scan-ordered replay. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-00.9 | 22 test cases for checkpointing and state persistence. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel00_9

<!-- release: 01.0 | status: specified -->
## 01.0 - Scoped Toolsets

Per-state `visible_tools` declarations, manifest filtering in the prompt assembler, and rejection of hallucinated tool calls from srd007. The machine declares which tools each state may call; the prompt assembler builds a filtered ToolManifest from the current state's visible list and the registry; a model call naming a tool absent from the manifest is rejected before dispatch with a ToolFailed manifest-violation error. A state that omits the declaration sees the full registry.

<!-- field: srds -->
### SRDs

- srd007-scoped-toolsets
- srd011-registry

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel01.0-uc001-scoped-toolsets | A machine declares visible_tools per state, the prompt assembler builds a filtered manifest, and the dispatcher rejects a hallucinated tool name before dispatch. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-01.0 | A stub with no test cases yet. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel01_0

<!-- release: 01.1 | status: specified -->
## 01.1 - Boundary Tool

The model-call boundary tool of srd014: a tool that carries a request across the engine boundary to an external model or a nested engine, propagates cancellation into the nested run, and maps the response to a declared signal set. It is scheduled here because the declarative end-state leans on it: a platform whose tools are declared rather than coded still needs one tool that reaches the model. The use case and test suite are authored in a follow-up issue; this entry records the scheduling decision.

<!-- field: srds -->
### SRDs

- srd014-boundary-tool

<!-- field: proof -->
### Proof

- cargo xtask audit

<!-- release: 99.0 | status: specified -->
## 99.0 - Unscheduled

Work not yet assigned to a release. Rollback is deferred here: the engine's rollback walk over the execution, calling `Tool::undo`, is specified in no 00.x or 01.0 release, though the method stays on the Tool trait and existing tools implement it. srd001-subsystem's Loom 2.0 requirements wait here too, until ep001-loom-2-engine is agreed and planned.

<!-- field: srds -->
### SRDs

- srd001-subsystem
- srd002-tool-contract
- srd009-checkpoint-port

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel99.0-uc001-rollback-execution | Walk the execution backward, calling undo on each tool with its recorded result (deferred). | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-99.0 | A stub with no test cases yet. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel99_0

<!-- release: 99.1 | status: specified -->
## 99.1 - Parallel Machines (unscheduled)

Fan-out and join from srd016: parallel states running concurrent branches, join states resolving under all_branches, first_success, or quorum, branch-aware execution recording, cancellation propagation, and interleaving-invariant classification. It is assigned a numbered release when the core engine work it composes with is complete.

<!-- field: srds -->
### SRDs

- srd003-async-dispatcher
- srd008-outcome-classifier
- srd012-validator
- srd016-parallel-machines

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel99.1-uc001-parallel-fan-out-join | A machine fans out to concurrent branches and a join state merges them under a declared policy, with deterministic recording and classification. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-99.1 | 14 test cases for parallel fan-out and join. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel99_1

<!-- release: 99.2 | status: specified -->
## 99.2 - Declarative REST Tools (unscheduled)

REST tools generated from profile declarations per srd017: endpoint, method, located parameters, and an ordered response-to-signal mapping, dispatched through the host-bound HTTP capability port. It is assigned a numbered release when the core engine work it composes with is complete.

<!-- field: srds -->
### SRDs

- srd011-registry
- srd012-validator
- srd013-data-flow
- srd017-declarative-rest-tools

<!-- field: use_cases -->
### Use cases

| id | summary | status |
| --- | --- | --- |
| rel99.2-uc001-declared-rest-tool | A machine dispatches a tool that exists only as a declaration, generated at load time and exercised against a scripted stub through the HTTP port. | specified |

<!-- field: test_suites -->
### Test suites

| id | summary | status |
| --- | --- | --- |
| test-rel-99.2 | 15 test cases for a declared REST tool. | specified |

<!-- field: proof -->
### Proof

- cargo xtask audit
- cargo test --test rel99_2
