---
id: ep001-loom-2-engine
title: caramel-oxide implements Loom 2.0
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: technical program manager
- horizon: 2026-W48..2027-W13
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.18.0/docs/specs/initiatives/in004-loom-2-rust.md

<!-- field: problem -->
## Problem

This crate, written as agent-machine from its own specifications, interprets a declarative transition table, scopes tools to each state, and proves at load time that every signal a dispatched tool can emit is handled. It implements its own machine format, not Loom: Loom 2.0, edited in mesh-intelligence/declarative-agents `spec/` until the cutover after 2026-11-27 and in mesh-intelligence/loom-specification `v2.0/` after it, declares agents, machines, tools, and applications in its own YAML kinds, with 92 statements, 8 of them retired, and 283 fixtures. The repository took the name caramel-oxide, its flavour among the program's Loom engines, on 2026-11-24, and its corpus is YAML, which the program's checks do not read. The features ft001-the-verdict to ft006-the-served-endpoint slice the work as tracer bullets in the build order docs/ARCHITECTURE.md sets, each rewriting the specification it needs. Comparing this engine with declarative-agents' is not this repository's to run: the differential suite in020 R5 plans, working name touchstone, runs both engines' releases and arbitrates each divergence by the specification, so this repository's part is to publish what it compares. Conforming means passing loom-specification's conformance suite, its fixtures and the examples' expected traces (in020 R5.1).

<!-- field: goals -->
## Goals

- G1: caramel-oxide checks and runs Loom 2.0 declarations, shown statement by statement by the specification's fixtures.
- G2: Where caramel-oxide and declarative-agents' engine both accept a definition, they agree on its runs, and the specification, not either engine, decides each divergence.

<!-- req: R1 -->
## R1 - The repository

<!-- req: R1.1 -->
### R1.1

The crate and its binaries take the name caramel-oxide, and the README and documents name the repository mesh-intelligence/caramel-oxide.

<!-- req: R1.2 -->
### R1.2

The YAML corpus, the vision, architecture, specifications index, road map, SRDs, use cases, and test suites, moves to the program's Markdown format, so the program's checks read it.

<!-- req: R2 -->
## R2 - Loom 2.0 in the engine

<!-- req: R2.1 -->
### R2.1

The processor loads Loom 2.0's kinds and refuses what the 2.0 statements binding the processor refuse, each active statement implemented.

<!-- req: R2.2 -->
### R2.2

The runtime runs checked 2.0 declarations as the statements binding the runtime require, each active statement implemented and carrying evidence.

<!-- req: R3 -->
## R3 - Conformance and comparison

<!-- req: R3.1 -->
### R3.1

A conformance harness runs the 2.0 fixtures against the engine and reports each statement's verdict; a gap the specification leaves pending is reported to loom-specification, not settled here.

<!-- req: R3.2 -->
### R3.2

Each release publishes the artifacts the differential suite compares, its results file and the traces of its scripted runs, in loom-specification's formats; the suite (in020 R5) runs them beside declarative-agents' engine on shared definitions, and each divergence is decided by a Loom statement or filed with loom-specification, never settled by matching the other engine.

<!-- req: R3.3 -->
### R3.3

A run can write, beside its trace and never into it, a timing file the benchmark suite reads (in020 R6.3): the time spent parsing, mapping, and checking the declarations, and in each transition and each effect.

<!-- field: non_goals -->
## Non-goals

- Changing the Loom 2.0 specification, which loom-specification owns.
- The retired 2.0 statements.
- Deploying agents in production.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The crate builds and tests as caramel-oxide, and the check profile reads the Markdown corpus with no finding.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- cargo test --workspace (R1.1)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The conformance harness reports a passing verdict for every active 2.0 statement binding the processor or the runtime.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- conformance run (R2.1, R2.2, R3.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The differential suite's run over shared definitions reports no divergence a Loom statement decides against caramel-oxide, and every divergence no statement decides is an open loom-specification issue.

<!-- field: traces -->
#### Traces

- [R3.2](#r32)

<!-- field: tests -->
#### Tests

- validation of a release's results and trace files against loom-specification's schemas (R3.2)
- the differential suite's run over shared definitions (R3.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

A run with timing on writes a timing file covering each phase, transition, and effect, and its trace is byte-identical to the same run with timing off.

<!-- field: traces -->
#### Traces

- [R3.3](#r33)

<!-- field: tests -->
#### Tests

- a timing-file test over a scripted run (R3.3)
- a byte comparison of the traces with timing on and off (R3.3)

<!-- field: applicability -->
#### Applicability

local
