---
id: st012-two-agents-on-kind
title: "On kind, the runner is a service that moves each request through two agents, and undoes the first when the second fails"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep003-ows-rs-trial.md
- as_a: technical program manager
- i_want: "one script that brings up kind, the operator, the runner as a service, and two Loom 2.0 agents, and sends the runner a request that passes, one that fails, two at once, and one whose runner is killed"
- so_that: the layering of workflows around agents has been seen to work before its documents are agreed
- points: 13
- rank: 12
- depends_on:
  1. st010-the-agent-step
  1. st011-an-agents-lifecycle
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#air_apparent

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

st010 and st011 prove the agent step and the lifecycle apart. This story puts them on a cluster with real agents, where the answer depends on the operator as much as on the runner. The runner is there as a service: started once, on the same cluster as the agents, and given its requests over HTTP (ep003 R4.1).

These facts were read on 2026-12-02, in air-apparent's operator and contract at 7b66333cb and in ows-rs at 3e62718, and have not been run. The story's script decides them.

- An agent addresses a peer by its root's name, and the operator turns the name into an address only when an Agent of that root in the namespace listens on the channel. A runner that is a Deployment of its own has no such Agent, so the agents' replies would have no address.
- The operator starts every Agent's image with agent-kernel's flags, its profile, directory, application, root, bindings, and listen address, and with no command of its own. It probes the health path on the listen port and asks for at least one package. A runner deployed as an Agent has to accept those flags and serve that path.
- An agent's listener takes an item only from a root its application manifest declares as an emitter of the channel, and refuses any other with 403 (Loom 2.0's R-RUN-007). The intake does not check this and answers 202 all the same, so the refusal shows in the Job and not to the runner.
- An Agent may name a service account, variables, and a volume claim, which is what the runner needs for its token and its store.
- A deleted pod's replacement starts while the old pod is still ending, so two runners can hold one store for a few seconds.
- For an agent in service mode the operator makes one Service for each channel it listens on, named after the root and the channel, and passes the agent one listen address. One port of the runner can then serve its callers and the agents' replies.
- Two Agents of one root cannot both listen on one channel in a namespace. The operator refuses the second one's Service, and an Agent of the same name is a 409. So two instances that each create the two agents cannot run at once, and the one that ends first would delete the agents the other uses.
- ows-rs's store keeps a finished run's phase, error, and context, and not its output. The service has to keep the output itself.
- The handle ows-rs gives for a started run carries another id than the store's (st009-the-runner-on-one-host). With several runs in flight, the service has to find which is which.
- ows-rs appends the name of each task it runs to a list that only the embedding program clears, so a runner that stays up grows until it does.
- The operator's kind commands build agent-kernel's image from air-apparent's checkout and push it to a registry on the host, so the cluster pulls nothing that needs a login. Every checkout on this host shares that one cluster.

<!-- field: goals -->
## Goals

- G1: One script shows a runner that stays up on the cluster take requests over HTTP and move them through two agents, with an undo, two requests at once, and a restart in the middle of a step.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A script in trials/ows-rs brings up a kind cluster with the operator and agent-kernel's image through the operator's own commands, from an air-apparent checkout at a commit the script names and checks. The runner's image is built in the container of st009 and loaded into the cluster's registry. No pod of the trial holds a credential other than its own service account's token (ep003 R4.1).

<!-- req: R1.2 -->
### R1.2

The runner is the trial's own binary, which embeds ows-rs as a library. Its image starts as `ows-trial serve` and takes the operator's flags after it. It is a pod that stays up behind a Kubernetes Service, on the same kind cluster as the operator and the two agents. It is given the workflow document when it starts, and its store is on a volume claim. It is deployed as an Agent in service mode. If the operator does not run it as one, it is a Deployment and a Service of its own with whatever makes its reply endpoint reachable, and the notes say which it was and why (ep003 R4.1).

<!-- req: R1.3 -->
### R1.3

The service's HTTP surface is three operations, and the health path the operator probes. The first starts an instance of the document with the request's body as its input, and answers 202 with the instance's id once the store holds the instance. The second reads an instance by its id, and gives its phase and, once it ended, its output or its error. The third receives the agents' replies, and the agents reach it through the same Service as a caller does.

<!-- req: R1.4 -->
### R1.4

Several instances may be in flight at once. When the service starts, it resumes each unfinished instance in its store, and it answers for each instance it was given, finished ones included, under the id it gave before.

<!-- req: R1.5 -->
### R1.5

Two Loom 2.0 agents in task mode run on agent-kernel, each with its own machine, one command-line tool, and no model. Each takes an item on its own channel, runs its tool, and sends the step's id, its terminal state, and its output on its reply channel, whose peer is the runner. Neither names the other. The application manifest they share declares the runner as a root that emits their request channels and consumes their reply channels. The first one's machine also takes a request to undo. Both are written from loom-specification and the operator's contract packages, and agent-core's source is not read (ep003 R4.2).

<!-- req: R1.6 -->
### R1.6

In the passing run, one document creates both agents, sends a request to the first, switches on its terminal state, sends its output to the second, returns the second's output, and deletes both. This run and each one below starts from a request that a pod on the cluster sends to the runner's Service, and its result is read there too. No run starts from a command on the host (ep003 R4.1, R4.3).

<!-- req: R1.7 -->
### R1.7

In the failing run, the same document, given a request the second agent's tool fails on, catches the failure, sends the first agent its undo, ends with an output that says so, and deletes both. The script shows that the undo ran (ep003 R4.3).

<!-- req: R1.8 -->
### R1.8

In the concurrent run, two requests with different inputs are in flight at once, and each instance ends with the output of its own input. The script shows that both instances waited for an agent at the same time, and which reply each one took. The two use agents that are already there: the document passes over its create and delete tasks when its input says so, and the script creates both agents before the run and deletes them after it (ep003 R4.5).

<!-- req: R1.9 -->
### R1.9

In the deleted-pod run, the script deletes the runner's pod while the second agent works, and reads the instance's result from the Service under the id it was given before. It records what the restarted runner does, how many Jobs each agent had, how often each tool ran, and what became of each reply (ep003 R2.2, R4.4).

<!-- req: R1.10 -->
### R1.10

The script keeps each run's evidence in one directory: the requests and their answers, the runner's log, the Agents, the Jobs, and the agents' logs. It exits 0 only when R1.6, R1.7, and R1.8 gave what they say. It deletes what it made in the cluster.

<!-- field: non_goals -->
## Non-goals

- An agent that calls a model.
- More of an interface than the three operations: no list of instances, no cancel, no second document, no authentication of callers, and no access from outside the cluster.
- Two instances that each create and delete the same agents at once. The report says what that would need.
- An edit to air-apparent. What the operator has to change is an issue there and a line of the report.
- Making the restarted run send no second item. The story records what happens.
- Running in CI, or on any cluster but kind.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Requests sent to the runner's Service give the second agent's output in the passing run and the first agent's undo in the failing run, and neither run leaves an Agent of the two behind.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)
- [R1.10](#r110)

<!-- field: tests -->
#### Tests

- the crate's tests of the service's three operations, in the container (R1.3)
- the trial's kind script, passing run (R1.1, R1.2, R1.3, R1.5, R1.6, R1.10)
- the trial's kind script, failing run (R1.7, R1.10)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

With two requests in flight at once, each reply reaches the instance it belongs to.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)
- [R1.8](#r18)

<!-- field: tests -->
#### Tests

- the crate's test of two instances in flight, and of a service started again with two unfinished instances and one finished, in the container (R1.4)
- the trial's kind script, concurrent run (R1.8)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The evidence of the run whose runner was killed says what the restarted runner did and whether an agent ran twice.

<!-- field: traces -->
#### Traces

- [R1.9](#r19)
- [R1.10](#r110)

<!-- field: tests -->
#### Tests

- the trial's kind script, with the runner's pod deleted during the second step (R1.9, R1.10)

<!-- field: applicability -->
#### Applicability

local
