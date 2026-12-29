---
id: st018-the-workflow-tool-spec
title: "Running a workflow is specified as a kind of tool"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep004-workflows-around-agents.md
- as_a: author of an agent
- i_want: "an SRD for a tool that runs a workflow and gives back its output"
- so_that: "an agent's machine can have a side request answered by a workflow and go on"
- points: 2
- rank: 18
- depends_on:
  1. st015-the-workflow-runner-spec
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The owner's position is that calling a workflow through the runner also becomes a tool. An agent's machine then has one more kind of tool beside the ones it runs today, and no SRD says how it is declared, which signals it gives the machine, or when an author should use it and not the outer workflow.

Loom 2.0 in mesh-intelligence/loom-specification fixes the kinds of tool a declaration set may name. If the new kind cannot be stated within them, that is an issue there and not a decision of this repository (AGENTS.md, Clean room).

<!-- field: goals -->
## Goals

- G1: An author of an agent can say from the SRD how to declare such a tool, what the machine receives from it, and when not to use it.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/specs/software-requirements/srd022-a-workflow-as-a-tool.md specifies the tool's declaration: the workflow it names, the input it passes, and its timeout (ep004 R3.4).

<!-- req: R1.2 -->
### R1.2

It specifies the signals the tool gives the machine for a workflow that ended, that failed, and that did not end in time, and the output the machine receives (ep004 R3.4).

<!-- req: R1.3 -->
### R1.3

It says the tool is for a side request the agent needs answered to go on, and that work passing from one agent to the next belongs in the outer workflow (ep004 R3.4).

<!-- req: R1.4 -->
### R1.4

What Loom 2.0 does not allow for the declaration is filed as an issue in loom-specification, and the SRD names that issue.

<!-- req: R1.5 -->
### R1.5

Its last requirement group lists what it assumes that nothing has tested, each item with where it was read and which story of the trial would show it. st019-amended-from-the-trial empties the list or says what is still open (ep004 R6.1). docs/SPECIFICATIONS.md's index and docs/road-map.yaml name the new SRD, in release 99.0 until a Sprint Goal takes it.

<!-- field: non_goals -->
## Non-goals

- A change to Loom 2.0's kinds of tool in this repository.
- A workflow that starts another workflow by the specification's `run`, which st015-the-workflow-runner-spec decides.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and holds each point of ep004's R3.4.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- the corpus gate and the planning hierarchy's gate over the SRD (R1.1 to R1.3)
- a walkthrough from ep004's R3.4 into the SRD's requirements (R1.1 to R1.3)
- a read of the SRD's declaration against Loom 2.0's statements on tools (R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The SRD lists its untested assumptions and the index names it.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- the corpus gate over docs/SPECIFICATIONS.md and docs/road-map.yaml (R1.5)
- owner review of the list (R1.5)

<!-- field: applicability -->
#### Applicability

local
