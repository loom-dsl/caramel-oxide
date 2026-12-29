---
id: st011-an-agents-lifecycle
title: "A workflow creates an agent, waits until it is ready, and deletes it"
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
- i_want: "an agent created, awaited, and deleted by the specification's own HTTP call to the Kubernetes API"
- so_that: a workflow holds the definitions of its agents and needs no function of the program's for their lifecycle
- points: 3
- rank: 11
- depends_on:
  1. st009-the-runner-on-one-host
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#air_apparent

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

An agent's definition is the body of a call to the Kubernetes API, and the agent operator keeps the agent running. The call is the specification's `http` call, which ows-rs implements with a client the embedding program cannot configure.

These facts were read on 2026-12-02, in ows-rs at 3e62718 and in air-apparent's operator at 7b66333cb, and have not been run. The story's tests decide them.

- The HTTP client trusts the public certificate authorities compiled into it and takes no other. The Kubernetes API's certificate is signed by the cluster's own authority, so the call fails as the client stands. Cargo builds one copy of the client for the whole program, so the trial crate can ask that copy to read the system's authorities as well, which a variable can point at the cluster's. This leaves ows-rs's source as it is.
- The service account's token is given to the document as a secret, which is read once when a run starts. Kubernetes replaces the token's file about every hour, so a longer run calls with an old one, which the API may refuse.
- A retry needs a count of attempts. The limit by duration is compiled and never read, and a retry without a count does not retry.
- A task agent reports Ready once the operator can take items for it, before any pod of it exists. The operator starts a pod for each item.
- A create that a resumed run repeats answers 409, and a repeated delete answers 404. Each reaches the document as an error with that status.

<!-- field: goals -->
## Goals

- G1: A document alone creates, awaits, and deletes an agent, and the program knows what stands between ows-rs's HTTP call and the Kubernetes API.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A task creates an Agent resource with an `http` call whose body is the Agent as the operator's custom resource defines it today, and whose bearer token is that of the runner's service account. The service account may create, read, and delete Agents in the trial's namespace, and nothing else (ep003 R3.1).

<!-- req: R1.2 -->
### R1.2

The call checks the API's certificate against the cluster's authority. If the trial crate cannot make the client do so without a change to ows-rs, the runner's pod reaches the API through a proxy on its own loopback address, and the notes say why. Turning the check off is not an option (ep003 R3.1).

<!-- req: R1.3 -->
### R1.3

A task reads the Agent's status and the workflow goes on only once its Ready condition is True for the generation that was created. It retries with a delay and a count of attempts, and ends in an error when the count is spent (ep003 R3.2).

<!-- req: R1.4 -->
### R1.4

A task deletes the Agent at the workflow's end, and the same task runs from a `catch`. A create that answers 409 and a delete that answers 404 count as done, so a resumed run passes over what it had already done (ep003 R3.3).

<!-- field: non_goals -->
## Non-goals

- A function of the program's that wraps the Kubernetes API.
- A change to the operator or to its custom resource.
- The two agents' own declarations, which st012-two-agents-on-kind brings. This story creates one agent and sends it nothing.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

On kind, a document run as the runner's service account creates one Agent, goes on only once it is Ready, and deletes it, at its end and from a catch.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- the crate's tests against a stub of the API that serves TLS with an authority of its own, refuses a request without the token, and reports Ready on the third read, in the container (R1.1, R1.2, R1.3)
- the crate's tests of a repeated create, a repeated delete, and a count of attempts that runs out (R1.3, R1.4)
- a script that runs the document in a pod on kind beside the operator, and finds the Agent and everything it owned gone (R1.1, R1.2, R1.3, R1.4)

<!-- field: applicability -->
#### Applicability

local
