---
id: st004-the-verdict-spec
title: "The verdict's contract is specified before it is built"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ft001-the-verdict
- as_a: implementer of caramel-oxide
- i_want: "the check pipeline's requirements written down: what `caramel check` loads, what a finding carries, and how the run exits"
- so_that: the slice is built from the specification alone and the clean room holds
- points: 2
- rank: 4
- architecture:
  1. syntax
  1. model
  1. check
  1. cli

<!-- field: problem -->
## Problem

ft001, agreed on 2026-11-25, slices the pipeline through syntax, model, check, and cli, and no document in the corpus's Markdown format specifies the tool those components make. srd001-subsystem states the subsystem at feature grain, and the spindle-era YAML corpus is the record `cargo xtask audit` checks until features rewrite it slice by slice (docs/ARCHITECTURE.md, implementation_status). The checks' meaning is not this story's to specify: the 84 active Loom 2.0 statements and their fixtures in mesh-intelligence/loom-specification are the specification of what is checked, and this repository specifies only the tool around them. The contract has to settle the invocation, the findings (statement id, source span, message, per decision 6), the exit behavior, and the constraint that the core stays free of I/O and builds for wasm32 (decisions 1 and 4).

<!-- field: goals -->
## Goals

- G1: An implementer can state, from this repository's documents and loom-specification alone, what `caramel check` does on a passing and on a failing declaration set.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

An SRD states the tool's requirements for the slice: loading a declaration set from paths, the findings a run yields and what each carries, the exit behavior, and the core's wasm32 constraint, each citing the architecture decisions it leans on.

<!-- req: R1.2 -->
### R1.2

The same SRD states the slice's coverage: every active specification and processor statement, with the fixtureless ones named as specification gaps rather than silently skipped.

<!-- req: R1.3 -->
### R1.3

What the SRD settles that docs/ARCHITECTURE.md's interfaces do not yet carry goes back into them, through a design issue when a decision changes.

<!-- field: non_goals -->
## Non-goals

- Specifying the machine's execution, which ft002's stories bring.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and each of ft001's requirements traces to one of its requirements.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- the corpus gate over the new SRD (R1.1, R1.2)
- a walkthrough tracing ft001's R1.1 to R1.3 into the SRD (R1.1, R1.2)
- a diff of docs/ARCHITECTURE.md's interfaces against the SRD (R1.3)

<!-- field: applicability -->
#### Applicability

local
