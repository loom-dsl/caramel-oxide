---
id: srd001-subsystem
title: "Subsystem: caramel-oxide checks and runs Loom 2.0"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: problem -->
## Problem

An engine that runs declared control flow is only as trustworthy as its load-time checks and its fidelity to the language it claims to run. caramel-oxide, written as agent-machine and renamed loom-engine, caramel, and then caramel-oxide, is a Rust crate specified to interpret a declarative transition table, scope tools to each state, and refuse at load time a table with an unhandled signal, an unresolved tool, or an unreachable terminal state. Its specifications are written to be complete enough that a coding agent builds it from them alone, and they target the engine's own machine format.

Loom 2.0 is now its target: 92 statements, 8 of them retired, and 283 fixtures, edited in mesh-intelligence/declarative-agents `spec/` until the cutover after 2026-11-27 and held in mesh-intelligence/loom-specification `v2.0/` after it. This SRD states the subsystem's requirements as the program's [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.11.0/docs/specs/software-requirements/srd070-loom-engine.md) states them, for the repository srd070 names as its one implementation target. The requirements of the engine's components are the YAML SRDs srd001-machine-core to srd017-declarative-rest-tools, and docs/ARCHITECTURE.md names the components.

<!-- field: goals -->
## Goals

- G1: caramel-oxide refuses every invalid Loom 2.0 declaration the specification's negative fixtures hold, and accepts and runs its positive ones.
- G2: caramel-oxide agrees with declarative-agents' engine on the definitions both accept.

<!-- req: R1 -->
## R1 - The engine

<!-- req: R1.1 -->
### R1.1

The processor checks and loads Loom 2.0 declarations, implementing every active statement that binds it. The load-time components of docs/ARCHITECTURE.md satisfy it: syntax, model, and check, which target Loom 2.0's kinds directly; ft001-the-verdict records the slice (decisions 2, 3, 5, and 6).

<!-- req: R1.2 -->
### R1.2

The runtime runs checked declarations, implementing every active statement that binds it, with each run recorded as a replayable transition trace. The run-time components of docs/ARCHITECTURE.md satisfy it: engine, driven by the host adapters; ft002-the-scripted-run and ft003-the-first-real-tool record the slices (decisions 1 and 4).

<!-- req: R2 -->
## R2 - Conformance

<!-- req: R2.1 -->
### R2.1

A conformance harness runs the specification's 2.0 fixtures against the engine and reports each statement's verdict; a gap the specification leaves pending is reported to loom-specification, not settled here. The check component's fixture harness holds it, and the results file publishes each verdict (ft001-the-verdict).

<!-- req: R2.2 -->
### R2.2

A differential runner executes shared machine definitions on caramel-oxide and declarative-agents' engine and compares their transition sequences. The engine's effect loop makes the runner a host that feeds both engines the same tool results (ft002-the-scripted-run).

<!-- field: non_goals -->
## Non-goals

- Changing the Loom 2.0 specification, which declarative-agents edits until the cutover and loom-specification holds after it; a gap found here is reported there.
- The retired 2.0 statements.
- Deploying agents in production, which declarative-agents' engine and operator do today.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The crate's tests pass, the processor and runtime suites among them.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- cargo test --workspace (R1.1, R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The conformance harness reports a passing verdict for every active 2.0 statement.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- conformance run (R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The differential runner reports no divergent transition sequence.

<!-- field: traces -->
#### Traces

- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- differential run (R2.2)

<!-- field: applicability -->
#### Applicability

local
