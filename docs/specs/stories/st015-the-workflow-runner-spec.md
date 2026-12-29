---
id: st015-the-workflow-runner-spec
title: "The workflow runner is specified"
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
- i_want: "an SRD for the command and for the service that run a workflow document"
- so_that: "the runner is built from this repository's documents, and the trial has a text to correct"
- points: 3
- rank: 15
- depends_on:
  1. st014-the-architecture-names-the-runner
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

No SRD says what the second role of the binary does: how it is started, the language it accepts, where a run's state is kept, and what happens to a run when the runner stops in the middle of it.

There are two ways to run the one binary (ep004 R3.1). On one host it is a command that runs a document to its end. On Kubernetes it is a service in the agents' cluster that stays up and holds several runs at once. A run of a document is called an instance.

These facts were read in ows-rs at 3e62718, its SDK at 12d7c5b, and have not been run. They are why the SRD cannot leave these points to the interpreter.

- It accepts every document whose `dsl` starts with `1.`, and drops a field it does not know without an error.
- It writes a checkpoint between top-level tasks only. After a restart, steps grouped in one `try` run again from the first.
- Its store interface cannot list runs. Only its SQLite store has a listing.
- A run that was cancelled, or ended by its own timeout, can stay marked as running, so a runner that resumes every such run would start it again.
- A store that fails to write is a warning in its log.
- It serves no HTTP of its own. Each run it starts is a task of its own, so one process can hold several.
- Its record of a run has no field for the output, and the handle of a started run carries another id than the record. A service that gives back an instance's output keeps the output and the id itself.
- A workflow started by `run` gets a new id and a record of its own, so a restarted parent starts it a second time.

<!-- field: goals -->
## Goals

- G1: An implementer can say from the SRD what the runner does with a document, as a command and as a service, and with an instance it finds unfinished.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/specs/software-requirements/srd019-the-workflow-runner.md specifies the command for one host. It loads a document, runs one instance of it to its end, and stops. The SRD gives the document and the input it takes, what it prints, and its exit codes (ep004 R3.1).

<!-- req: R1.2 -->
### R1.2

It specifies the service for Kubernetes, which is the same binary in the same cluster as the agents. It stays up and holds several instances at once. Its HTTP surface is three operations: start an instance, read an instance's result, and receive an agent's reply. Beside them it answers the cluster's health probe (ep004 R3.1). The details of this surface stand among the untested assumptions until the trial has run it on kind.

<!-- req: R1.3 -->
### R1.3

It names one version of the specification's language, proposed as 1.0.3, which is the one ows-rs targets. A document of another version is refused when it is loaded. So is one that uses a part the design leaves out, such as `listen` and `emit` (ep004 R3.1). The SRD decides whether `run` of another workflow is one of those parts.

<!-- req: R1.4 -->
### R1.4

It says where an instance's state is kept, proposed as one SQLite file, on a volume when the runner is a service. An instance's output is kept with it. A state that cannot be written ends that instance with an error (ep004 R3.1).

<!-- req: R1.5 -->
### R1.5

It says that the runner, when it starts, finds the instances that did not finish and resumes them, which ones those are, and which steps run a second time. The service answers for an instance under the same id after a restart (ep004 R3.1).

<!-- req: R1.6 -->
### R1.6

Its last requirement group lists what it assumes that nothing has tested, each item with where it was read and which story of the trial would show it. st019-amended-from-the-trial empties the list or says what is still open (ep004 R6.1). docs/SPECIFICATIONS.md's index and docs/road-map.yaml name the new SRD, in release 99.0 until a Sprint Goal takes it.

<!-- field: non_goals -->
## Non-goals

- The agent step, which st016-the-agent-step-spec brings.
- More of an HTTP surface than the three operations: no list of instances, no cancel, no upload of documents, and no access from outside the cluster.
- Schedules, and more than one runner over one store.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRD passes the corpus gate and holds each point of ep004's R3.1, for the command and for the service.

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
- a walkthrough from ep004's R3.1 into the SRD's requirements, once for the command and once for the service (R1.1 to R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The SRD lists its untested assumptions, the HTTP surface's details among them, and the index names it.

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
