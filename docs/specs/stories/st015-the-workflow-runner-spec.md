---
id: st015-the-workflow-runner-spec
title: "The workflow runner is specified"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/bc9ace8a952d6fb5a9936ebe05319d99aa6fdab7/docs/specs/epics/ep004-workflows-around-agents.md
- as_a: implementer of caramel-oxide
- i_want: "an SRD for the command that loads a workflow document and runs it"
- so_that: "the runner is built from this repository's documents, and the trial has a text to correct"
- points: 3
- rank: 15
- depends_on:
  1. st014-the-architecture-names-the-runner
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.33.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

No SRD says what the second role of the binary does: the command, the language it accepts, where a run's state is kept, and what happens to a run when the runner stops in the middle of it.

These facts were read in ows-rs at 3e62718, its SDK at 12d7c5b, and have not been run. They are why the SRD cannot leave these points to the interpreter.

- It accepts every document whose `dsl` starts with `1.`, and drops a field it does not know without an error.
- It writes a checkpoint between top-level tasks only. After a restart, steps grouped in one `try` run again from the first.
- Its store interface cannot list runs. Only its SQLite store has a listing.
- A run that was cancelled, or ended by its own timeout, can stay marked as running, so a runner that resumes every such run would start it again.
- A store that fails to write is a warning in its log.
- A workflow started by `run` gets a new id and a record of its own, so a restarted parent starts it a second time.

<!-- field: goals -->
## Goals

- G1: An implementer can say from the SRD what the runner does with a document, and with a run it finds unfinished.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/specs/software-requirements/srd019-the-workflow-runner.md specifies the command: the document and the input it takes, what it prints, and its exit codes (ep004 R3.1).

<!-- req: R1.2 -->
### R1.2

It names one version of the specification's language, proposed as 1.0.3, which is the one ows-rs targets. A document of another version is refused when it is loaded. So is one that uses a part the design leaves out, such as `listen` and `emit` (ep004 R3.1). The SRD decides whether `run` of another workflow is one of those parts.

<!-- req: R1.3 -->
### R1.3

It says where a run's state is kept, proposed as one SQLite file that the command names, and that a state that cannot be written stops the run with an error (ep004 R3.1).

<!-- req: R1.4 -->
### R1.4

It says that the runner, when it starts, finds the runs that did not finish and resumes them, which runs those are, and which steps run a second time (ep004 R3.1).

<!-- req: R1.5 -->
### R1.5

Its last requirement group lists what it assumes that nothing has tested, each item with where it was read and which story of the trial (st009 to st013) would show it. st019-amended-from-the-trial empties the list or says what is still open (ep004 R6.1). docs/SPECIFICATIONS.md's index and docs/road-map.yaml name the new SRD, in release 99.0 until a Sprint Goal takes it.

<!-- field: non_goals -->
## Non-goals

- The agent step, which st016-the-agent-step-spec brings.
- A server that takes workflows over HTTP, schedules, and more than one runner over one store. The epic asks for none of them.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and holds the four points of ep004's R3.1.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- the corpus gate and the planning hierarchy's gate over the SRD (R1.1 to R1.4)
- a walkthrough from ep004's R3.1 into the SRD's requirements (R1.1 to R1.4)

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
