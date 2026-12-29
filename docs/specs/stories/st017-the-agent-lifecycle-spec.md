---
id: st017-the-agent-lifecycle-spec
title: "An agent's lifecycle from a workflow is specified, on a cluster and on one host"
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
- i_want: "an SRD for creating an agent, waiting for it, and deleting it from a workflow"
- so_that: "a workflow brings its agents up and takes them down, and the same document runs on a developer's machine"
- points: 3
- rank: 17
- depends_on:
  1. st015-the-workflow-runner-spec
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#air_apparent

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The owner's position is that an agent's definition goes in a function call to the Kubernetes operator. The operator keeps the agent running, and a later step deletes it. No SRD says which calls those are, when an agent counts as ready, or what stands in for the operator where there is no cluster.

These facts were read in ows-rs at 3e62718 and in air-apparent's operator at 7b66333cb, and have not been run.

- ows-rs's own HTTP call takes no certificate, so it should not reach a Kubernetes API whose certificate a private authority signed. A program may register its own function named `http` in its place.
- A retry with no count of attempts does not retry, and a limit on its duration is not read.
- An Agent that takes items is Ready when its intake takes them, and nothing of the agent has run yet.
- The operator's chart gives nobody the right to create or delete an Agent.
- The runner as a service holds several instances at once. Two that create an Agent of the same name collide, and the one that ends first deletes the agent the other still uses.

<!-- field: goals -->
## Goals

- G1: An implementer can say from the SRD which calls bring an agent up and down, and what the stand-in answers to each of them.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/specs/software-requirements/srd021-an-agents-lifecycle.md specifies the create call, with the Agent's definition as its body, and what a repeated create does. It says how two instances held at once keep their agents apart, or share ones that neither of them deletes (ep004 R3.3).

<!-- req: R1.2 -->
### R1.2

It specifies the wait for readiness, what it reads, and how it ends when the agent does not become ready (ep004 R3.3).

<!-- req: R1.3 -->
### R1.3

It specifies the delete call, at the end of a workflow and from a `catch` after a later step failed, and what a repeated delete does (ep004 R3.3).

<!-- req: R1.4 -->
### R1.4

It specifies the stand-in on one host with no Kubernetes. It answers the same calls by starting and stopping child processes, takes the items the intake would take, and ends its children when it ends (ep004 R3.3).

<!-- req: R1.5 -->
### R1.5

It says what the runner needs to make the calls, its service account and the cluster's certificate, and leaves the rights themselves to the operator's document (ep004 R4.1).

<!-- req: R1.6 -->
### R1.6

Its last requirement group lists what it assumes that nothing has tested, each item with where it was read and which story of the trial would show it. st019-amended-from-the-trial empties the list or says what is still open (ep004 R6.1). docs/SPECIFICATIONS.md's index and docs/road-map.yaml name the new SRD, in release 99.0 until a Sprint Goal takes it.

<!-- field: non_goals -->
## Non-goals

- The Agent resource's schema, which the operator's repository holds.
- Scaling, updates of a running agent, and any other resource than the Agent.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and holds each point of ep004's R3.3.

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
- a walkthrough from ep004's R3.3 into the SRD's requirements (R1.1 to R1.5)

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
