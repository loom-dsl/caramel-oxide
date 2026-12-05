---
id: program-specifications
title: caramel-oxide Specification Index
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

We build a Rust library that interprets declarative agent control flow: a machine holds the transition table, and a fixed engine loads it, resolves tool names through a registry, validates that every signal each tool can emit is handled, and runs the dispatch loop. This document indexes every SRD, use case, and test suite of caramel-oxide and the releases they belong to. For goals and boundaries see docs/VISION.md; for components and interfaces see docs/ARCHITECTURE.md; for the releases see docs/road-map.md.

Nothing is implemented. The specification set is the deliverable at this stage, and every release below is a target rather than a record. Each release from 00.0 to 01.0 has one use case and one test suite; 01.1 schedules srd014-boundary-tool with neither yet; 99.0 to 99.2 hold rollback, parallel machines, and declarative REST tools unscheduled.

The corpus is Markdown in the program's format (GH-141): the foundation documents, the SRDs, the use cases, the test suites, and the planning hierarchy, which the program's check reads and gates. docs/road-map.yaml stays YAML as tracking data. The interface declarations under docs/interfaces/ and the constitutions other than design.md are YAML, kinds the format does not declare. The indexes below name each document where it lives.

<!-- field: roadmap_summary | form: "typed table" -->
## Roadmap summary

| version | name | use_cases_done | use_cases_total | status |
| --- | --- | --- | --- | --- |
| "00.0" | Core Engine and Machine Model | 0 | 1 | specified |
| "00.1" | Dispatch Loop | 0 | 1 | specified |
| "00.2" | File Read/Write Machine | 0 | 1 | specified |
| "00.3" | File Tools Exercise | 0 | 1 | specified |
| "00.4" | Dynamic Dispatch | 0 | 1 | specified |
| "00.5" | Budget Exhaustion | 0 | 1 | specified |
| "00.6" | Error Recovery | 0 | 1 | specified |
| "00.7" | OTel Tracer Integration | 0 | 1 | specified |
| "00.8" | Traceparent Linking | 0 | 1 | specified |
| "00.9" | Checkpoint and State Persistence | 0 | 1 | specified |
| "01.0" | Scoped Toolsets | 0 | 1 | specified |
| "01.1" | Boundary Tool | 0 | 0 | specified |
| "99.0" | Unscheduled | 0 | 1 | specified |
| "99.1" | Parallel Machines (unscheduled) | 0 | 1 | specified |
| "99.2" | Declarative REST Tools (unscheduled) | 0 | 1 | specified |

<!-- field: foundation_document_index -->
## Foundation document index

| path | id |
| --- | --- |
| docs/VISION.md | [program-vision](VISION.md) |
| docs/ARCHITECTURE.md | [program-architecture](ARCHITECTURE.md) |
| docs/constitutions/design.md | [design](constitutions/design.md) |
| docs/road-map.yaml | program-roadmap |

<!-- field: srd_index -->
## SRD index

| id | path | title | release |
| --- | --- | --- | --- |
| [srd001-subsystem](specs/software-requirements/srd001-subsystem.md) | docs/specs/software-requirements/srd001-subsystem.md | Subsystem: caramel-oxide checks and runs Loom 2.0 | 99.0 |
| [srd001-machine-core](specs/software-requirements/srd001-machine-core.md) | docs/specs/software-requirements/srd001-machine-core.md | Machine Core | 00.0 |
| [srd002-tool-contract](specs/software-requirements/srd002-tool-contract.md) | docs/specs/software-requirements/srd002-tool-contract.md | Tool Trait | 00.2 |
| [srd003-async-dispatcher](specs/software-requirements/srd003-async-dispatcher.md) | docs/specs/software-requirements/srd003-async-dispatcher.md | Async Dispatcher with Per-Tool Tasks | 00.1 |
| [srd004-exec-tool](specs/software-requirements/srd004-exec-tool.md) | docs/specs/software-requirements/srd004-exec-tool.md | Exec Tool (Configurable CLI Program Launcher) | 00.2 |
| [srd005-otel-trace-instrumentation](specs/software-requirements/srd005-otel-trace-instrumentation.md) | docs/specs/software-requirements/srd005-otel-trace-instrumentation.md | OpenTelemetry Trace Instrumentation with CLI Trace Context | 00.7 |
| [srd006-file-tools](specs/software-requirements/srd006-file-tools.md) | docs/specs/software-requirements/srd006-file-tools.md | File Tools (Read, Write, Edit, Find, List) via Native File I/O | 00.2 |
| [srd007-scoped-toolsets](specs/software-requirements/srd007-scoped-toolsets.md) | docs/specs/software-requirements/srd007-scoped-toolsets.md | Scoped Toolsets (Per-State Tool Visibility, Manifest Filtering, Hallucinated-Tool Rejection) | 01.0 |
| [srd008-outcome-classifier](specs/software-requirements/srd008-outcome-classifier.md) | docs/specs/software-requirements/srd008-outcome-classifier.md | Outcome Classifier (Clean, Recovery, Stuck, Divergent from Trace) | 00.5 |
| [srd009-checkpoint-port](specs/software-requirements/srd009-checkpoint-port.md) | docs/specs/software-requirements/srd009-checkpoint-port.md | Checkpoint Port (Serialize, Restore, Adapter Pattern) | 00.9 |
| [srd010-engine](specs/software-requirements/srd010-engine.md) | docs/specs/software-requirements/srd010-engine.md | Engine Composition Root | 00.0 |
| [srd011-registry](specs/software-requirements/srd011-registry.md) | docs/specs/software-requirements/srd011-registry.md | Registry (Tool Name Resolution, YAML Declarations, Factory) | 00.0 |
| [srd012-validator](specs/software-requirements/srd012-validator.md) | docs/specs/software-requirements/srd012-validator.md | Validator (Static Validation of Machine, Tools, Signals, Reachability) | 00.0 |
| [srd013-data-flow](specs/software-requirements/srd013-data-flow.md) | docs/specs/software-requirements/srd013-data-flow.md | Data Flow (Result-to-Parameter Builder Between Tools) | 00.1 |
| [srd014-boundary-tool](specs/software-requirements/srd014-boundary-tool.md) | docs/specs/software-requirements/srd014-boundary-tool.md | Boundary Tool (Recursive Agent Delegation via Sub-Machine) | 01.1 |
| [srd015-state-persistence](specs/software-requirements/srd015-state-persistence.md) | docs/specs/software-requirements/srd015-state-persistence.md | State Persistence Adapter (Versioned Key-Value) | 00.9 |
| [srd016-parallel-machines](specs/software-requirements/srd016-parallel-machines.md) | docs/specs/software-requirements/srd016-parallel-machines.md | Parallel Machines (Fan-Out, Join Policies, Concurrent Branches) | 99.1 |
| [srd017-declarative-rest-tools](specs/software-requirements/srd017-declarative-rest-tools.md) | docs/specs/software-requirements/srd017-declarative-rest-tools.md | Declarative REST Tools (HTTP Port, Load-Time Generation from Configuration) | 99.2 |
| [srd018-the-verdict](specs/software-requirements/srd018-the-verdict.md) | docs/specs/software-requirements/srd018-the-verdict.md | The verdict: the contract of caramel check | 99.0 |
| [srd019-the-workflow-runner](specs/software-requirements/srd019-the-workflow-runner.md) | docs/specs/software-requirements/srd019-the-workflow-runner.md | The workflow runner: one document, as a command and as a service | 99.0 |
| [srd020-the-agent-step](specs/software-requirements/srd020-the-agent-step.md) | docs/specs/software-requirements/srd020-the-agent-step.md | The agent step and the reply: one item out, one outcome back | 99.0 |
| [srd021-an-agents-lifecycle](specs/software-requirements/srd021-an-agents-lifecycle.md) | docs/specs/software-requirements/srd021-an-agents-lifecycle.md | An agent's lifecycle from a workflow, on a cluster and on one host | 99.0 |
| [srd022-a-workflow-as-a-tool](specs/software-requirements/srd022-a-workflow-as-a-tool.md) | docs/specs/software-requirements/srd022-a-workflow-as-a-tool.md | A workflow as a tool of an agent's machine | 99.0 |
| [srd023-the-run](specs/software-requirements/srd023-the-run.md) | docs/specs/software-requirements/srd023-the-run.md | The run of a word: its command, its loop, and its report | 99.0 |
| [srd024-the-tool-kinds](specs/software-requirements/srd024-the-tool-kinds.md) | docs/specs/software-requirements/srd024-the-tool-kinds.md | The kinds of tool that a word without a model uses | 99.0 |

<!-- field: config_format_index -->
## Config format index

<!-- field: semantic_model_index -->
## Semantic model index

<!-- field: use_case_index -->
## Use case index

| id | title | release | status | test_suite | path |
| --- | --- | --- | --- | --- | --- |
| [rel00.0-uc001-load-and-validate-machine](specs/use-cases/rel00.0-uc001-load-and-validate-machine.md) | Load and Validate Machine | 00.0 | specified | [test-rel00.0-load-and-validate-machine](specs/test-suites/test-rel00.0-load-and-validate-machine.md) | docs/specs/use-cases/rel00.0-uc001-load-and-validate-machine.md |
| [rel00.1-uc001-run-dispatch-loop](specs/use-cases/rel00.1-uc001-run-dispatch-loop.md) | Run Dispatch Loop | 00.1 | specified | [test-rel00.1-run-dispatch-loop](specs/test-suites/test-rel00.1-run-dispatch-loop.md) | docs/specs/use-cases/rel00.1-uc001-run-dispatch-loop.md |
| [rel00.2-uc001-read-write-file-machine](specs/use-cases/rel00.2-uc001-read-write-file-machine.md) | Read/Write File Machine | 00.2 | specified | [test-rel00.2-read-write-file-machine](specs/test-suites/test-rel00.2-read-write-file-machine.md) | docs/specs/use-cases/rel00.2-uc001-read-write-file-machine.md |
| [rel00.3-uc001-exercise-file-tools](specs/use-cases/rel00.3-uc001-exercise-file-tools.md) | Exercise File Tools (Read, Write, Edit, Find, List) | 00.3 | specified | [test-rel00.3-exercise-file-tools](specs/test-suites/test-rel00.3-exercise-file-tools.md) | docs/specs/use-cases/rel00.3-uc001-exercise-file-tools.md |
| [rel00.4-uc001-dynamic-dispatch](specs/use-cases/rel00.4-uc001-dynamic-dispatch.md) | Dynamic Dispatch ($tool Resolved from Previous Result) | 00.4 | specified | [test-rel00.4-dynamic-dispatch](specs/test-suites/test-rel00.4-dynamic-dispatch.md) | docs/specs/use-cases/rel00.4-uc001-dynamic-dispatch.md |
| [rel00.5-uc001-budget-exhaustion](specs/use-cases/rel00.5-uc001-budget-exhaustion.md) | Budget Exhaustion (Step Budget Enforced, BudgetExceeded Routes to Failed) | 00.5 | specified | [test-rel00.5-budget-exhaustion](specs/test-suites/test-rel00.5-budget-exhaustion.md) | docs/specs/use-cases/rel00.5-uc001-budget-exhaustion.md |
| [rel00.6-uc001-error-recovery](specs/use-cases/rel00.6-uc001-error-recovery.md) | Error Recovery (ToolFailed Routes to Recovery State) | 00.6 | specified | [test-rel00.6-error-recovery](specs/test-suites/test-rel00.6-error-recovery.md) | docs/specs/use-cases/rel00.6-uc001-error-recovery.md |
| [rel00.7-uc001-machine-to-otel-traces](specs/use-cases/rel00.7-uc001-machine-to-otel-traces.md) | Machine to OpenTelemetry Traces | 00.7 | specified | [test-rel00.7-machine-to-otel-traces](specs/test-suites/test-rel00.7-machine-to-otel-traces.md) | docs/specs/use-cases/rel00.7-uc001-machine-to-otel-traces.md |
| [rel00.8-uc001-traceparent-linking](specs/use-cases/rel00.8-uc001-traceparent-linking.md) | Traceparent Linking (CLI --traceparent Links Run to Upstream Trace) | 00.8 | specified | [test-rel00.8-traceparent-linking](specs/test-suites/test-rel00.8-traceparent-linking.md) | docs/specs/use-cases/rel00.8-uc001-traceparent-linking.md |
| [rel00.9-uc001-checkpoint-state-persistence](specs/use-cases/rel00.9-uc001-checkpoint-state-persistence.md) | Checkpoint and State Persistence (Save Timing, Resume, Persistent Adapter) | 00.9 | specified | [test-rel00.9-checkpoint-state-persistence](specs/test-suites/test-rel00.9-checkpoint-state-persistence.md) | docs/specs/use-cases/rel00.9-uc001-checkpoint-state-persistence.md |
| [rel01.0-uc001-scoped-toolsets](specs/use-cases/rel01.0-uc001-scoped-toolsets.md) | Scoped Toolsets (Per-State Visibility, Manifest Filtering, Hallucinated-Tool Rejection) | 01.0 | specified | [test-rel01.0-scoped-toolsets](specs/test-suites/test-rel01.0-scoped-toolsets.md) | docs/specs/use-cases/rel01.0-uc001-scoped-toolsets.md |
| [rel99.0-uc001-rollback-execution](specs/use-cases/rel99.0-uc001-rollback-execution.md) | Rollback Execution | 99.0 | specified | [test-rel99.0-rollback-execution](specs/test-suites/test-rel99.0-rollback-execution.md) | docs/specs/use-cases/rel99.0-uc001-rollback-execution.md |
| [rel99.1-uc001-parallel-fan-out-join](specs/use-cases/rel99.1-uc001-parallel-fan-out-join.md) | Parallel Fan-Out and Join | 99.1 | specified | [test-rel99.1-parallel-fan-out-join](specs/test-suites/test-rel99.1-parallel-fan-out-join.md) | docs/specs/use-cases/rel99.1-uc001-parallel-fan-out-join.md |
| [rel99.2-uc001-declared-rest-tool](specs/use-cases/rel99.2-uc001-declared-rest-tool.md) | Declared REST Tool | 99.2 | specified | [test-rel99.2-declared-rest-tool](specs/test-suites/test-rel99.2-declared-rest-tool.md) | docs/specs/use-cases/rel99.2-uc001-declared-rest-tool.md |

<!-- field: test_suite_index | form: "typed table" -->
## Test suite index

| id | title | release | test_case_count | traces | path |
| --- | --- | --- | --- | --- | --- |
| [test-rel00.0-load-and-validate-machine](specs/test-suites/test-rel00.0-load-and-validate-machine.md) | Release 00.0 test suite | "00.0" | 14 | [[rel00.0-uc001-load-and-validate-machine](specs/use-cases/rel00.0-uc001-load-and-validate-machine.md)] | docs/specs/test-suites/test-rel00.0-load-and-validate-machine.md |
| [test-rel00.1-run-dispatch-loop](specs/test-suites/test-rel00.1-run-dispatch-loop.md) | Release 00.1 test suite | "00.1" | 10 | [[rel00.1-uc001-run-dispatch-loop](specs/use-cases/rel00.1-uc001-run-dispatch-loop.md)] | docs/specs/test-suites/test-rel00.1-run-dispatch-loop.md |
| [test-rel00.2-read-write-file-machine](specs/test-suites/test-rel00.2-read-write-file-machine.md) | Release 00.2 test suite | "00.2" | 24 | [[rel00.2-uc001-read-write-file-machine](specs/use-cases/rel00.2-uc001-read-write-file-machine.md)] | docs/specs/test-suites/test-rel00.2-read-write-file-machine.md |
| [test-rel00.3-exercise-file-tools](specs/test-suites/test-rel00.3-exercise-file-tools.md) | Release 00.3 test suite | "00.3" | 17 | [[rel00.3-uc001-exercise-file-tools](specs/use-cases/rel00.3-uc001-exercise-file-tools.md)] | docs/specs/test-suites/test-rel00.3-exercise-file-tools.md |
| [test-rel00.4-dynamic-dispatch](specs/test-suites/test-rel00.4-dynamic-dispatch.md) | Release 00.4 test suite | "00.4" | 4 | [[rel00.4-uc001-dynamic-dispatch](specs/use-cases/rel00.4-uc001-dynamic-dispatch.md)] | docs/specs/test-suites/test-rel00.4-dynamic-dispatch.md |
| [test-rel00.5-budget-exhaustion](specs/test-suites/test-rel00.5-budget-exhaustion.md) | Release 00.5 test suite | "00.5" | 14 | [[rel00.5-uc001-budget-exhaustion](specs/use-cases/rel00.5-uc001-budget-exhaustion.md)] | docs/specs/test-suites/test-rel00.5-budget-exhaustion.md |
| [test-rel00.6-error-recovery](specs/test-suites/test-rel00.6-error-recovery.md) | Release 00.6 test suite | "00.6" | 10 | [[rel00.6-uc001-error-recovery](specs/use-cases/rel00.6-uc001-error-recovery.md)] | docs/specs/test-suites/test-rel00.6-error-recovery.md |
| [test-rel00.7-machine-to-otel-traces](specs/test-suites/test-rel00.7-machine-to-otel-traces.md) | Release 00.7 test suite | "00.7" | 8 | [[rel00.7-uc001-machine-to-otel-traces](specs/use-cases/rel00.7-uc001-machine-to-otel-traces.md)] | docs/specs/test-suites/test-rel00.7-machine-to-otel-traces.md |
| [test-rel00.8-traceparent-linking](specs/test-suites/test-rel00.8-traceparent-linking.md) | Release 00.8 test suite | "00.8" | 4 | [[rel00.8-uc001-traceparent-linking](specs/use-cases/rel00.8-uc001-traceparent-linking.md)] | docs/specs/test-suites/test-rel00.8-traceparent-linking.md |
| [test-rel00.9-checkpoint-state-persistence](specs/test-suites/test-rel00.9-checkpoint-state-persistence.md) | Release 00.9 test suite | "00.9" | 22 | [[rel00.9-uc001-checkpoint-state-persistence](specs/use-cases/rel00.9-uc001-checkpoint-state-persistence.md)] | docs/specs/test-suites/test-rel00.9-checkpoint-state-persistence.md |
| [test-rel01.0-scoped-toolsets](specs/test-suites/test-rel01.0-scoped-toolsets.md) | Release 01.0 test suite | "01.0" | 0 | [[rel01.0-uc001-scoped-toolsets](specs/use-cases/rel01.0-uc001-scoped-toolsets.md)] | docs/specs/test-suites/test-rel01.0-scoped-toolsets.md |
| [test-rel99.0-rollback-execution](specs/test-suites/test-rel99.0-rollback-execution.md) | Release 99.0 test suite | "99.0" | 0 | [[rel99.0-uc001-rollback-execution](specs/use-cases/rel99.0-uc001-rollback-execution.md)] | docs/specs/test-suites/test-rel99.0-rollback-execution.md |
| [test-rel99.1-parallel-fan-out-join](specs/test-suites/test-rel99.1-parallel-fan-out-join.md) | Release 99.1 test suite | "99.1" | 14 | [[rel99.1-uc001-parallel-fan-out-join](specs/use-cases/rel99.1-uc001-parallel-fan-out-join.md)] | docs/specs/test-suites/test-rel99.1-parallel-fan-out-join.md |
| [test-rel99.2-declared-rest-tool](specs/test-suites/test-rel99.2-declared-rest-tool.md) | Release 99.2 test suite | "99.2" | 15 | [[rel99.2-uc001-declared-rest-tool](specs/use-cases/rel99.2-uc001-declared-rest-tool.md)] | docs/specs/test-suites/test-rel99.2-declared-rest-tool.md |
| [test-rel99.0-fixture-sweep](specs/test-suites/test-rel99.0-fixture-sweep.md) | The fixture sweep over Loom 2.0.0's static statements | "99.0" | 52 | [] | docs/specs/test-suites/test-rel99.0-fixture-sweep.md |

<!-- field: coverage_gaps -->
## Coverage gaps

| id | gap |
| --- | --- |
| GAP1 | The engine is not implemented. 17 engine SRDs, 14 use cases, and 15 test suites holding 208 test cases are authored, the only Rust in the workspace is the xtask build tooling, and every engine acceptance criterion is uncovered by a passing test. This is the expected state of a specification seed; the gap closes one release at a time from 00.0. |
| GAP2 | srd014-boundary-tool is scheduled as release 01.1, but 01.1 holds no use case or test suite yet, so nothing exercises the BoundaryTool trait, the recursive adapter, or the nesting of a sub-machine's execution record and trace spans. |
| GAP3 | test-rel01.0-scoped-toolsets and test-rel99.0-rollback-execution are stubs with no test cases, because their releases are unstarted, so the acceptance criteria of srd007-scoped-toolsets and srd002-tool-contract R5 are unreached even at the specification level. |
| GAP4 | srd001-subsystem's requirements, the Loom 2.0 processor and runtime, the conformance harness, and the differential runner against declarative-agents' engine, have no use case or test suite and no numbered release; they sit in 99.0 until ep001-loom-2-engine is agreed and planned. |
| GAP5 | ep001-loom-2-engine R1.2 is done for every kind the program's format declares (GH-141). Still YAML: the 9 interface declarations under docs/interfaces/ and the constitutions other than design.md, which mage markdown does not convert, and which still name the corpus's old YAML paths in their examples. |
| GAP6 | The SRD-to-use-case mapping, which names the requirement groups each use case exercises in each SRD, has no field in this document's Markdown format; each use case's touchpoints carry it. |
| GAP7 | srd001-subsystem.md and srd001-machine-core.yaml share the number srd001; converting the YAML SRDs has to resolve the collision. |
| GAP8 | Nothing checks the interface declarations under docs/interfaces/: GH-141 removed `cargo xtask audit`, whose interface checks held each file's id, its unique name, and its references, and sprint-weaver's check, which gates the corpus, declares no interface kind. docs/constitutions/interface.yaml's rules stand unenforced until the interfaces move into a kind the format declares. |
