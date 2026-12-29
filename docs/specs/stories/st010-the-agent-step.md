---
id: st010-the-agent-step
title: "A workflow's step sends an agent one item and waits for its answer"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep003-ows-rs-trial.md
- as_a: author of a workflow over agents
- i_want: "a function, `agent`, that sends an agent an item and gives back its terminal state and its output"
- so_that: "the workflow's `switch` picks the next agent from how the last one ended"
- points: 3
- rank: 10
- depends_on:
  1. st009-the-runner-on-one-host
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The design rests on one registered function that stays open while an agent works, which can be minutes. The operator's intake answers a posted item with 202 and an id, and the agent's result leaves later on the agent's own output channel, so the function must match a reply to the item it sent.

These facts were read on 2026-12-02, in ows-rs at 3e62718 and in air-apparent's operator at 7b66333cb, and have not been run. The story's tests decide them.

- ows-rs awaits a registered function with no limit of its own. Two things end the wait early: the task's timeout, or the workflow's when the task has none. The policy fields for the longest task and the longest run are declared and never read. So a wait of minutes holds, by reading.
- A function receives the workflow's id and the task's definition, and neither the task's name nor its reference. It cannot derive an id from the task unless the document tells it which step it is.
- The `with` of a call has its expressions evaluated one level deep. An item with expressions inside it must be given as one expression.
- The intake makes a random id for each post and reads none from the item. The same item posted twice becomes two Jobs, and the agent runs twice. The intake's id reaches the agent's process as its instance name and is not in the item.
- A Job whose agent ends as failed is run again, twice by default, so one item can give more than one reply. An agent that dies before it emits gives none.

<!-- field: goals -->
## Goals

- G1: The program knows that a registered function holds a wait of minutes, and what the runner, the intake, and the agent each do with an item sent twice.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The crate registers the function `agent` through ows-rs's builder. Its arguments are the intake's address, the channel, the step's name, and the item's input. It opens the wait for the reply first, then posts the item, so a reply that comes before the post returns is not lost. The post names the runner's root in its Loom-Root header, as Loom 2.0's R-RUN-007 asks of an emitter (ep003 R2.1).

<!-- req: R1.2 -->
### R1.2

The runner serves an endpoint at the path an agent's output channel posts to, and takes a reply of three fields: the step's id, the agent's terminal state, and its output. The function's result is the terminal state and the output. Steps of several instances may wait at once, and each gets only the reply that carries its own id. The runner keeps a reply whose id no step waits for until a step asks for it, takes the first reply for an id, and logs each later one (ep003 R2.1).

<!-- req: R1.3 -->
### R1.3

The step's id is derived from the workflow's instance id and the step's name, and travels inside the item, where the agent's machine copies it to the reply. A step repeated by a resumed run sends the same id. A test posts one item twice to a stub that behaves as the intake was read to, and the notes record what the runner does with the second reply. What the operator and the agent do with it is recorded when st012-two-agents-on-kind runs (ep003 R2.2).

<!-- req: R1.4 -->
### R1.4

A step with no reply within its task's timeout ends in an error of status 408 that a `catch` around it receives, and its wait is closed (ep003 R2.3).

<!-- req: R1.5 -->
### R1.5

One test holds a wait of five minutes inside the function and then receives the reply. If the wait does not hold, the trial stops here: the evidence is written down, the owner is told, and no later story starts.

<!-- field: non_goals -->
## Non-goals

- The specification's `listen` and `emit`, which the settled design does not use.
- Making the intake recognise an item it has seen. That would be a change to the operator, which is an issue in air-apparent and a line of the report.
- A wait that survives a restart. The restarted run sends the item again.
- A step that a loop runs twice in one workflow. Both runs would have the same id, and the report says so.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

On one host, a document calls `agent` against a stub intake, and its `switch` takes the branch of the terminal state that came back, after a wait of five minutes as after a short one.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- the crate's tests with a stub that answers 202 and replies later, in the container (R1.1, R1.2)
- a test whose stub replies before it answers the post (R1.1)
- a test of two instances that wait at once, whose stub replies to the second first (R1.2)
- the five-minute test, which the script runs by name since it is too long for every run (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A repeated step sends the same id, a second reply changes nothing, and a step with no reply ends in an error the document catches.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- a test that kills the command during the wait, starts it again, and compares the ids of the two posts (R1.3)
- a test whose stub sends two replies for one id (R1.3)
- a test whose stub never replies, with a `catch` on status 408 (R1.4)

<!-- field: applicability -->
#### Applicability

local
