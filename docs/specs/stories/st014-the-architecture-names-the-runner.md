---
id: st014-the-architecture-names-the-runner
title: "The architecture names the workflow runner beside the agent's engine"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep004-workflows-around-agents.md
- as_a: implementer of caramel-oxide
- i_want: "docs/ARCHITECTURE.md to name the four parts of the binary and what each may not do"
- so_that: "the SRDs and the code divide the work in one way, and a change of interpreter touches one part"
- points: 3
- rank: 14
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

docs/ARCHITECTURE.md describes one role: a pipeline that checks a Loom machine and runs it. The owner settled a second one on 2026-12-03. The same binary runs a workflow document of the Open Workflow Specification across agents, and the workflow is around the agents, not under them. It does so in two ways: as a command on one host, and as a service in the cluster where the agents are. No component of today's document holds that role.

The interpreter of the workflow's language is ows-rs, embedded unchanged, subject to the trial that tpm's ep003-ows-rs-trial plans. So the document also has to say where ows-rs ends, so that the program's own interpreter could take its place.

<!-- field: goals -->
## Goals

- G1: A reader of docs/ARCHITECTURE.md can say which component sends an agent its work, which receives the answer, and which one a replaced interpreter changes.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/ARCHITECTURE.md names the agent's engine, which is today's engine and host running a machine and its tools; the workflow runner; the agent step; and the reply endpoint. Each gets its boundary: what it takes, what it gives back, and what it never does. The engine knows nothing of workflows, and the runner never reads a machine's states (ep004 R2.1).

<!-- req: R1.2 -->
### R1.2

One interface stands between the runner and the interpreter. It names what the runner needs: load a document, start a run, resume a run, register a function, and read and write a run's state. No type of ows-rs passes it. A design decision records ows-rs as the first interpreter and the program's own as the fallback (ep004 R2.1).

<!-- req: R1.3 -->
### R1.3

A design decision records the two roles in one binary, and that an agent's machine and its tools are built whatever the trial finds. The rule that the core crate performs no I/O stands, and the runner is outside the core.

<!-- req: R1.4 -->
### R1.4

The document shows the runner in both places. On one host it is a command that runs one document to its end. On Kubernetes it is a service in the same cluster as the agents, which stays up, holds several instances at once, and serves the reply endpoint the agents answer to. The components are the same in both, and only what starts an instance differs.

<!-- req: R1.5 -->
### R1.5

The components and the decisions that exist are kept. The implementation status says the new components are specified and not built, and lists what the document assumes that nothing has tested (ep004 R6.1).

<!-- field: non_goals -->
## Non-goals

- The content of the SRDs, which st015 to st018 bring.
- Rewriting the spindle-era SRDs, or the architecture's first role.
- The program's own architecture, which tpm's ep004 R1 changes in tpm.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The document names the four components with their boundaries, and the interface behind which the interpreter sits, and it shows the runner as a command and as a service.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- the corpus gate over docs/ARCHITECTURE.md (R1.1 to R1.4)
- owner review (R1.1 to R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

What was there stands, and the untested assumptions are listed.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- a diff of the components and decisions 1 to 6 against main (R1.5)
- owner review of the list (R1.5)

<!-- field: applicability -->
#### Applicability

local
