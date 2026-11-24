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

The corpus is in two formats while ep001-loom-2-engine R1.2 moves it to Markdown. The foundation documents, srd001-subsystem, and the epic ep001-loom-2-engine are Markdown, which the program's check reads. The other SRDs, the use cases, the test suites, and the interface declarations are YAML, which `cargo xtask audit` reads together with docs/ARCHITECTURE.yaml, docs/SPECIFICATIONS.yaml, and docs/road-map.yaml. The indexes below name each YAML file where it lives, and the coverage gaps list what remains to convert.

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
| docs/road-map.md | [program-roadmap](road-map.md) |

<!-- field: srd_index -->
## SRD index

| id | path | title | release |
| --- | --- | --- | --- |
| [srd001-subsystem](specs/software-requirements/srd001-subsystem.md) | docs/specs/software-requirements/srd001-subsystem.md | Subsystem: caramel-oxide checks and runs Loom 2.0 | 99.0 |
| srd001-machine-core | docs/specs/software-requirements/srd001-machine-core.yaml | Machine Core | 00.0 |
| srd002-tool-contract | docs/specs/software-requirements/srd002-tool-contract.yaml | Tool Trait | 00.2 |
| srd003-async-dispatcher | docs/specs/software-requirements/srd003-async-dispatcher.yaml | Async Dispatcher with Per-Tool Tasks | 00.1 |
| srd004-exec-tool | docs/specs/software-requirements/srd004-exec-tool.yaml | Exec Tool (Configurable CLI Program Launcher) | 00.2 |
| srd005-otel-trace-instrumentation | docs/specs/software-requirements/srd005-otel-trace-instrumentation.yaml | OpenTelemetry Trace Instrumentation with CLI Trace Context | 00.7 |
| srd006-file-tools | docs/specs/software-requirements/srd006-file-tools.yaml | File Tools (Read, Write, Edit, Find, List) via Native File I/O | 00.2 |
| srd007-scoped-toolsets | docs/specs/software-requirements/srd007-scoped-toolsets.yaml | Scoped Toolsets (Per-State Tool Visibility, Manifest Filtering, Hallucinated-Tool Rejection) | 01.0 |
| srd008-outcome-classifier | docs/specs/software-requirements/srd008-outcome-classifier.yaml | Outcome Classifier (Clean, Recovery, Stuck, Divergent from Trace) | 00.5 |
| srd009-checkpoint-port | docs/specs/software-requirements/srd009-checkpoint-port.yaml | Checkpoint Port (Serialize, Restore, Adapter Pattern) | 00.9 |
| srd010-engine | docs/specs/software-requirements/srd010-engine.yaml | Engine Composition Root | 00.0 |
| srd011-registry | docs/specs/software-requirements/srd011-registry.yaml | Registry (Tool Name Resolution, YAML Declarations, Factory) | 00.0 |
| srd012-validator | docs/specs/software-requirements/srd012-validator.yaml | Validator (Static Validation of Machine, Tools, Signals, Reachability) | 00.0 |
| srd013-data-flow | docs/specs/software-requirements/srd013-data-flow.yaml | Data Flow (Result-to-Parameter Builder Between Tools) | 00.1 |
| srd014-boundary-tool | docs/specs/software-requirements/srd014-boundary-tool.yaml | Boundary Tool (Recursive Agent Delegation via Sub-Machine) | 01.1 |
| srd015-state-persistence | docs/specs/software-requirements/srd015-state-persistence.yaml | State Persistence Adapter (Versioned Key-Value) | 00.9 |
| srd016-parallel-machines | docs/specs/software-requirements/srd016-parallel-machines.yaml | Parallel Machines (Fan-Out, Join Policies, Concurrent Branches) | 99.1 |
| srd017-declarative-rest-tools | docs/specs/software-requirements/srd017-declarative-rest-tools.yaml | Declarative REST Tools (HTTP Port, Load-Time Generation from Configuration) | 99.2 |

<!-- field: config_format_index -->
## Config format index

<!-- field: semantic_model_index -->
## Semantic model index

<!-- field: use_case_index -->
## Use case index

| id | title | release | status | test_suite | path |
| --- | --- | --- | --- | --- | --- |
| rel00.0-uc001-load-and-validate-machine | Load and Validate Machine | 00.0 | specified | test-rel-00.0 | docs/specs/use-cases/rel00.0-uc001-load-and-validate-machine.yaml |
| rel00.1-uc001-run-dispatch-loop | Run Dispatch Loop | 00.1 | specified | test-rel-00.1 | docs/specs/use-cases/rel00.1-uc001-run-dispatch-loop.yaml |
| rel00.2-uc001-read-write-file-machine | Read/Write File Machine | 00.2 | specified | test-rel-00.2 | docs/specs/use-cases/rel00.2-uc001-read-write-file-machine.yaml |
| rel00.3-uc001-exercise-file-tools | Exercise File Tools (Read, Write, Edit, Find, List) | 00.3 | specified | test-rel-00.3 | docs/specs/use-cases/rel00.3-uc001-exercise-file-tools.yaml |
| rel00.4-uc001-dynamic-dispatch | Dynamic Dispatch ($tool Resolved from Previous Result) | 00.4 | specified | test-rel-00.4 | docs/specs/use-cases/rel00.4-uc001-dynamic-dispatch.yaml |
| rel00.5-uc001-budget-exhaustion | Budget Exhaustion (Step Budget Enforced, BudgetExceeded Routes to Failed) | 00.5 | specified | test-rel-00.5 | docs/specs/use-cases/rel00.5-uc001-budget-exhaustion.yaml |
| rel00.6-uc001-error-recovery | Error Recovery (ToolFailed Routes to Recovery State) | 00.6 | specified | test-rel-00.6 | docs/specs/use-cases/rel00.6-uc001-error-recovery.yaml |
| rel00.7-uc001-machine-to-otel-traces | Machine to OpenTelemetry Traces | 00.7 | specified | test-rel-00.7 | docs/specs/use-cases/rel00.7-uc001-machine-to-otel-traces.yaml |
| rel00.8-uc001-traceparent-linking | Traceparent Linking (CLI --traceparent Links Run to Upstream Trace) | 00.8 | specified | test-rel-00.8 | docs/specs/use-cases/rel00.8-uc001-traceparent-linking.yaml |
| rel00.9-uc001-checkpoint-state-persistence | Checkpoint and State Persistence (Save Timing, Resume, Persistent Adapter) | 00.9 | specified | test-rel-00.9 | docs/specs/use-cases/rel00.9-uc001-checkpoint-state-persistence.yaml |
| rel01.0-uc001-scoped-toolsets | Scoped Toolsets (Per-State Visibility, Manifest Filtering, Hallucinated-Tool Rejection) | 01.0 | specified | test-rel-01.0 | docs/specs/use-cases/rel01.0-uc001-scoped-toolsets.yaml |
| rel99.0-uc001-rollback-execution | Rollback Execution | 99.0 | specified | test-rel-99.0 | docs/specs/use-cases/rel99.0-uc001-rollback-execution.yaml |
| rel99.1-uc001-parallel-fan-out-join | Parallel Fan-Out and Join | 99.1 | specified | test-rel-99.1 | docs/specs/use-cases/rel99.1-uc001-parallel-fan-out-join.yaml |
| rel99.2-uc001-declared-rest-tool | Declared REST Tool | 99.2 | specified | test-rel-99.2 | docs/specs/use-cases/rel99.2-uc001-declared-rest-tool.yaml |

<!-- field: test_suite_index | form: "typed table" -->
## Test suite index

| id | title | release | test_case_count | traces | path |
| --- | --- | --- | --- | --- | --- |
| test-rel-00.0 | Release 00.0 test suite | "00.0" | 14 | [rel00.0-uc001-load-and-validate-machine] | docs/specs/test-suites/test-rel-00.0.yaml |
| test-rel-00.1 | Release 00.1 test suite | "00.1" | 10 | [rel00.1-uc001-run-dispatch-loop] | docs/specs/test-suites/test-rel-00.1.yaml |
| test-rel-00.2 | Release 00.2 test suite | "00.2" | 24 | [rel00.2-uc001-read-write-file-machine] | docs/specs/test-suites/test-rel-00.2.yaml |
| test-rel-00.3 | Release 00.3 test suite | "00.3" | 17 | [rel00.3-uc001-exercise-file-tools] | docs/specs/test-suites/test-rel-00.3.yaml |
| test-rel-00.4 | Release 00.4 test suite | "00.4" | 4 | [rel00.4-uc001-dynamic-dispatch] | docs/specs/test-suites/test-rel-00.4.yaml |
| test-rel-00.5 | Release 00.5 test suite | "00.5" | 14 | [rel00.5-uc001-budget-exhaustion] | docs/specs/test-suites/test-rel-00.5.yaml |
| test-rel-00.6 | Release 00.6 test suite | "00.6" | 10 | [rel00.6-uc001-error-recovery] | docs/specs/test-suites/test-rel-00.6.yaml |
| test-rel-00.7 | Release 00.7 test suite | "00.7" | 8 | [rel00.7-uc001-machine-to-otel-traces] | docs/specs/test-suites/test-rel-00.7.yaml |
| test-rel-00.8 | Release 00.8 test suite | "00.8" | 4 | [rel00.8-uc001-traceparent-linking] | docs/specs/test-suites/test-rel-00.8.yaml |
| test-rel-00.9 | Release 00.9 test suite | "00.9" | 22 | [rel00.9-uc001-checkpoint-state-persistence] | docs/specs/test-suites/test-rel-00.9.yaml |
| test-rel-01.0 | Release 01.0 test suite | "01.0" | 0 | [rel01.0-uc001-scoped-toolsets] | docs/specs/test-suites/test-rel-01.0.yaml |
| test-rel-99.0 | Release 99.0 test suite | "99.0" | 0 | [rel99.0-uc001-rollback-execution] | docs/specs/test-suites/test-rel-99.0.yaml |
| test-rel-99.1 | Release 99.1 test suite | "99.1" | 14 | [rel99.1-uc001-parallel-fan-out-join] | docs/specs/test-suites/test-rel-99.1.yaml |
| test-rel-99.2 | Release 99.2 test suite | "99.2" | 15 | [rel99.2-uc001-declared-rest-tool] | docs/specs/test-suites/test-rel-99.2.yaml |

<!-- field: coverage_gaps -->
## Coverage gaps

| id | gap |
| --- | --- |
| GAP1 | The engine is not implemented. 17 YAML SRDs, 14 use cases, and 14 test suites holding 156 test cases are authored, the only Rust in the workspace is the xtask build tooling, and every engine acceptance criterion is uncovered by a passing test. This is the expected state of a specification seed; the gap closes one release at a time from 00.0. |
| GAP2 | srd014-boundary-tool is scheduled as release 01.1, but 01.1 holds no use case or test suite yet, so nothing exercises the BoundaryTool trait, the recursive adapter, or the nesting of a sub-machine's execution record and trace spans. |
| GAP3 | test-rel-01.0 and test-rel-99.0 are stubs with no test cases, because their releases are unstarted, so the acceptance criteria of srd007-scoped-toolsets and srd002-tool-contract R5 are unreached even at the specification level. |
| GAP4 | srd001-subsystem's requirements, the Loom 2.0 processor and runtime, the conformance harness, and the differential runner against declarative-agents' engine, have no use case or test suite and no numbered release; they sit in 99.0 until ep001-loom-2-engine is agreed and planned. |
| GAP5 | ep001-loom-2-engine R1.2 is done for the foundation documents only. Still YAML: the 17 SRDs srd001-machine-core to srd017-declarative-rest-tools, the 14 use cases, the 14 test suites, the 9 interface declarations under docs/interfaces/, the constitutions other than design.md, and docs/engineering/eng01-loc-estimation-lifecycle.yaml. docs/VISION.yaml, docs/ARCHITECTURE.yaml, docs/SPECIFICATIONS.yaml, and docs/road-map.yaml stay beside the Markdown, because `cargo xtask audit` reads the last three and the YAML SRDs and constitutions cite them, so until they retire the two forms are kept in step by hand. |
| GAP6 | The SRD-to-use-case mapping, which names the requirement groups each use case exercises in each SRD, has no field in this document's Markdown format; it stays in docs/SPECIFICATIONS.yaml and in each use case's touchpoints until the use cases convert. |
| GAP7 | srd001-subsystem.md and srd001-machine-core.yaml share the number srd001; converting the YAML SRDs has to resolve the collision. |
| GAP8 | docs/constitutions/interface.yaml's validation section still describes the specification consistency check as absent, though `cargo xtask audit` runs its nine checks, the interface checks among them, in every `cargo xtask ci` pass. |
