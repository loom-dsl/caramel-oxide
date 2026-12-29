---
id: st016-the-agent-step-spec
title: "The agent step and the reply contract are specified"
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
- i_want: "an SRD for the step that sends an agent one message and takes its one answer"
- so_that: "a workflow's `switch` can pick the next agent, and the agent's side can be built against the same text"
- points: 3
- rank: 16
- depends_on:
  1. st015-the-workflow-runner-spec
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The design rests on one contract: a step sends an agent one message, the agent answers the runner, and it never calls the next agent. Nothing states it.

These facts were read in ows-rs at 3e62718 and in air-apparent's operator at 7b66333cb, and have not been run.

- ows-rs tells a registered function neither the name nor the place of the task that called it, so an id derived from the task needs the runner's help.
- A loop, or a `then` that goes back, runs one task twice in one workflow, so the workflow and the task alone do not make a unique id.
- The operator's intake makes its own id for each post and reads none from the sender. An item posted twice runs the agent twice.
- An item whose agent fails is tried again, twice by default, so one item can give more than one reply, and it can give none.

<!-- field: goals -->
## Goals

- G1: An implementer of the runner and an author of an agent can each say from the SRD what an item and a reply hold, and what happens to a second one and to a missing one.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/specs/software-requirements/srd020-the-agent-step.md specifies the step's arguments, the message it sends, and the step's id. The id is derived from the workflow's instance and the step, also for a step that runs more than once, and it travels inside the item, since the intake gives each post an id of its own (ep004 R3.2).

<!-- req: R1.2 -->
### R1.2

It specifies the reply's three fields, the id, the terminal state, and the output, and the endpoint that takes it, which the command and the service both serve. Where several instances wait at once, the id alone finds the step a reply belongs to. The step's result is the terminal state and the output (ep004 R3.2).

<!-- req: R1.3 -->
### R1.3

It says what a repeated id does. The proposal: a step whose reply is recorded takes it and sends nothing, a step whose item was accepted waits and sends nothing, and a later reply to a taken id changes nothing. It names the moment in which a restart can still send an item twice (ep004 R3.2).

<!-- req: R1.4 -->
### R1.4

It says what a missing reply does: the step ends at its timeout in an error the workflow can catch. A terminal state, also one that means failure, is a result and never an error (ep004 R3.2).

<!-- req: R1.5 -->
### R1.5

It says that an agent's terminal states are a closed set, which the step names and the workflow's `switch` must cover, and that a reply outside the set is an error. The proof before a run is loom-specification's, which ep004 R5.1 plans (ep004 R3.2).

<!-- req: R1.6 -->
### R1.6

Its last requirement group lists what it assumes that nothing has tested, each item with where it was read and which story of the trial would show it. st019-amended-from-the-trial empties the list or says what is still open (ep004 R6.1). docs/SPECIFICATIONS.md's index and docs/road-map.yaml name the new SRD, in release 99.0 until a Sprint Goal takes it.

<!-- field: non_goals -->
## Non-goals

- The operator's side of the contract, which ep004 R4.1 gives the operator's repository.
- The specification's `listen` and `emit`, which the settled design does not use.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and holds each point of ep004's R3.2.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- the corpus gate and the planning hierarchy's gate over the SRD (R1.1 to R1.5)
- a walkthrough from ep004's R3.2 into the SRD's requirements (R1.1 to R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The SRD lists its untested assumptions and the index names it.

<!-- field: traces -->
#### Traces

- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- the corpus gate over docs/SPECIFICATIONS.md and docs/road-map.yaml (R1.6)
- owner review of the list (R1.6)

<!-- field: applicability -->
#### Applicability

local
