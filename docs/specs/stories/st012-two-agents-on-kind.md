---
id: st012-two-agents-on-kind
title: "On kind, one workflow moves a request through two agents, and undoes the first when the second fails"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/bc9ace8a952d6fb5a9936ebe05319d99aa6fdab7/docs/specs/epics/ep003-ows-rs-trial.md
- as_a: technical program manager
- i_want: "one script that brings up kind, the operator, the runner, and two Loom 2.0 agents, and runs a passing workflow, a failing one, and one whose runner is killed"
- so_that: the layering of workflows around agents has been seen to work before its documents are agreed
- points: 8
- rank: 12
- depends_on:
  1. st010-the-agent-step
  1. st011-an-agents-lifecycle
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.33.0/docs/ARCHITECTURE.md#caramel_oxide
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.33.0/docs/ARCHITECTURE.md#air_apparent

<!-- field: problem -->
## Problem

st010 and st011 prove the agent step and the lifecycle apart. This story puts them on a cluster with real agents, where the answer depends on the operator as much as on the runner.

These facts were read in air-apparent's operator and contract at 7b66333cb on 2026-12-02 and have not been run. The story's script decides them.

- An agent addresses a peer by its root's name, and the operator turns the name into an address only when an Agent of that root in the namespace listens on the channel. A runner that is a Deployment of its own has no such Agent, so the agents' replies would have no address.
- The operator starts every Agent's image with agent-kernel's flags, its profile, directory, application, root, bindings, and listen address, and with no command of its own. It probes the health path on the listen port and asks for at least one package. A runner deployed as an Agent has to accept those flags and serve that path.
- An agent's listener takes an item only from a root its application manifest declares as an emitter of the channel, and refuses any other with 403 (Loom 2.0's R-RUN-007). The intake does not check this and answers 202 all the same, so the refusal shows in the Job and not to the runner.
- An Agent may name a service account, variables, and a volume claim, which is what the runner needs for its token and its store.
- A deleted pod's replacement starts while the old pod is still ending, so two runners can hold one store for a few seconds.
- The operator's kind commands build agent-kernel's image from air-apparent's checkout and push it to a registry on the host, so the cluster pulls nothing that needs a login. Every checkout on this host shares that one cluster.

<!-- field: goals -->
## Goals

- G1: One command on this host shows a request going through two agents, an undo, and a restart in the middle of a step.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A script in trials/ows-rs brings up a kind cluster with the operator and agent-kernel's image through the operator's own commands, from an air-apparent checkout at a commit the script names and checks. The runner's image is built in the container of st009 and loaded into the cluster's registry. No pod of the trial holds a credential other than its own service account's token (ep003 R4.1).

<!-- req: R1.2 -->
### R1.2

The runner is deployed as an Agent in service mode. If the operator does not run it as one, it is a Deployment of its own with whatever makes its reply endpoint reachable, and the notes say which it was and why (ep003 R4.1).

<!-- req: R1.3 -->
### R1.3

Two Loom 2.0 agents in task mode run on agent-kernel, each with its own machine, one command-line tool, and no model. Each takes an item on its own channel, runs its tool, and sends the item's id, its terminal state, and its output on its reply channel, whose peer is the runner. Neither names the other. The application manifest they share declares the runner as a root that emits their request channels and consumes their reply channels. The first one's machine also takes a request to undo. Both are written from loom-specification and the operator's contract packages, and agent-core's source is not read (ep003 R4.2).

<!-- req: R1.4 -->
### R1.4

One document creates both agents, sends a request to the first, switches on its terminal state, sends its output to the second, returns the second's output, and deletes both (ep003 R4.3).

<!-- req: R1.5 -->
### R1.5

The same document, given a request the second agent's tool fails on, catches the failure, sends the first agent its undo, ends with an output that says so, and deletes both. The script shows that the undo ran (ep003 R4.3).

<!-- req: R1.6 -->
### R1.6

The script deletes the runner's pod while the second agent works, and records what the restarted runner does, how many Jobs each agent had, how often each tool ran, and what became of each reply (ep003 R2.2, R4.4).

<!-- req: R1.7 -->
### R1.7

The script keeps each run's evidence in one directory: the workflow's output, the runner's log, the Agents, the Jobs, and the agents' logs. It exits 0 only when R1.4 and R1.5 gave what they say. It deletes what it made in the cluster.

<!-- field: non_goals -->
## Non-goals

- An agent that calls a model.
- An edit to air-apparent. What the operator has to change is an issue there and a line of the report.
- Making the restarted run send no second item. The story records what happens.
- Running in CI, or on any cluster but kind.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The script's passing run returns the second agent's output, its failing run shows the first agent's undo, and neither leaves an Agent behind.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- the trial's kind script, passing run (R1.1, R1.2, R1.3, R1.4, R1.7)
- the trial's kind script, failing run (R1.5, R1.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The evidence of the run whose runner was killed says what the restarted runner did and whether an agent ran twice.

<!-- field: traces -->
#### Traces

- [R1.6](#r16)
- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- the trial's kind script, with the runner's pod deleted during the second step (R1.6, R1.7)

<!-- field: applicability -->
#### Applicability

local
