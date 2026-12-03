---
id: srd021-an-agents-lifecycle
title: "An agent's lifecycle from a workflow, on a cluster and on one host"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- component: runner

<!-- field: problem -->
## Problem

A workflow brings up the agents it needs and takes them down. An agent's definition is the body of a call to the Kubernetes API, the agent operator keeps the agent running, and a later call deletes it. This SRD states those calls for st017-the-agent-lifecycle-spec: what they are, when an agent counts as ready, what a repeated call does, who owns an agent when several instances run at once, and what answers the same calls on one host with no Kubernetes.

The Agent is the resource the operator publishes, and this SRD does not restate it. It was read in air-apparent's contract/agent-crd.yaml at 7b66333cb, as kind `Agent` of `declarative-agents.meshintelligence.ca/v1alpha1`. What the operator promises a runner is for air-apparent's st062-what-a-runner-relies-on to say.

A restart can repeat any of these calls, because an interrupted top-level task runs again from its first step (srd019 R4.4). The rule that keeps this safe is ownership. An instance owns the agents it created, the runner marks them, and no instance deletes an agent of another one. Nothing here has been built or tested, and R7 lists what it assumes.

<!-- field: goals -->
## Goals

- G1: An author of a workflow can state from this SRD the calls that bring an agent up and down, and what each does when it is repeated.
- G2: No agent outlives the instance that owns it, however the instance ended.
- G3: One document runs unchanged on a cluster and on one host.

<!-- req: R1 -->
## R1 - The calls

<!-- req: R1.1 -->
### R1.1

A workflow creates, reads, and deletes an Agent with the language's own `call: http` to `https://kubernetes.default.svc`, at the API's path for Agents. There is no function of the program's that hides the Kubernetes API.

<!-- req: R1.2 -->
### R1.2

The runner registers the function `http` itself, in place of the interpreter's. A call to the host `kubernetes.default.svc` is checked against the cluster's certificate authority and carries the token of the runner's service account. The runner reads the token from the pod's file at each call, because Kubernetes replaces it while the pod runs. A document holds no credential, and an `Authorization` header for that host is refused.

<!-- req: R1.3 -->
### R1.3

The function takes what the specification's HTTP call takes, with the endpoint as a plain URI and without its authentication object. Expressions in the endpoint, `headers`, `query`, and `body` are evaluated at any depth. A body is sent as JSON unless a header says otherwise. An answer outside 200 to 299 is the specification's error of type `communication` with the answer's status, so a document can tell a 404 from a 500.

<!-- req: R1.4 -->
### R1.4

A call to any other host is refused unless `--allow-host <host>` names the host when the runner starts. It carries no credential of the runner's and trusts the public certificate authorities.

<!-- req: R2 -->
## R2 - Creating an agent and waiting for it

<!-- req: R2.1 -->
### R2.1

The create call posts the Agent as its body. The runner adds the label `caramel-oxide.meshintelligence.ca/instance` with the instance's id to it, and records in the state file that the instance created it. This is the mark of ownership.

<!-- req: R2.2 -->
### R2.2

A create that an instance repeats has the result of the first. When the API answers 409 and the Agent that is there has this instance's label, the call's result is that Agent. Any other 409 is an error, since the agent belongs to someone else.

<!-- req: R2.3 -->
### R2.3

An agent is ready when its `Ready` condition is `True` and the condition's `observedGeneration` is the Agent's generation. An older condition speaks of an older definition. The workflow reads the Agent and raises an error while it is not ready, in a `try` whose `retry` has a delay.

<!-- req: R2.4 -->
### R2.4

A `retry` has a `limit.attempt.count`, and a `catch` with a `retry` has a `do`. A load refuses one without. The count is needed because an interpreter may read no other limit. The `do` is needed because the specification does not say what follows the last attempt, and an interpreter that then goes on would send items to an agent that is not ready. The `do` of a wait raises an error.

<!-- req: R2.5 -->
### R2.5

A workflow stops waiting at once when `PackageUnavailable` is `True`, or when `Degraded` is `True` with the reason `ReconcileFailed` or `UnresolvedBinding`. More time does not mend these. The last one means that the agent's replies have no address, and the operator reports it while `Ready` is `True`, so the wait reads both conditions.

<!-- req: R2.6 -->
### R2.6

Ready means that the agent can be sent an item. For an agent in task mode nothing of it has run by then. An agent that cannot do its work shows first as a step without a reply (srd020 R4.6).

<!-- req: R3 -->
## R3 - Deleting an agent

<!-- req: R3.1 -->
### R3.1

The delete call is one task after the `try` that holds the wait and the steps. The `catch` undoes what earlier steps did and keeps the error, and the workflow goes on to the delete and then raises the error again. So one task deletes the agent in every case. An undo that can fail stands in a `try` of its own, or its error would pass the delete by.

<!-- req: R3.2 -->
### R3.2

A delete that is repeated is done. A 404 gives a null result and no error. The runner deletes only an Agent that has this instance's label, or the one of R4.2, and answers any other delete with an error of status 403. It names the Agent's `uid` in the call, so it cannot delete a new agent of the same name.

<!-- req: R3.3 -->
### R3.3

When an instance has ended, the runner deletes each agent the instance still owns by the state file. It tries again until it succeeds, also after a restart. This is for an instance that ended where no task of its own could run, by the workflow's `timeout` or an error in a `catch`. A document still deletes its agents itself, as soon as it is done with them.

<!-- req: R4 -->
## R4 - Instances that run at once

<!-- req: R4.1 -->
### R4.1

Instances that run at once share agents that none of them owns. The document they run creates and deletes nothing. Its agents are there before and stay after. Sharing costs nothing for an agent in task mode, since the operator runs each item in a Job of its own and two items never meet.

<!-- req: R4.2 -->
### R4.2

Shared agents can be brought up by a document of their own. An Agent whose body has the label `caramel-oxide.meshintelligence.ca/shared: "true"` gets no owner. It outlives the instance that created it. A repeated create of it is done when the Agent that is there has the same label, and any instance may delete it. One document brings the agents up, the requests run, and another document takes them down.

<!-- req: R4.3 -->
### R4.3

A document that creates agents of its own runs one instance at a time. A second instance meets the first one's agent, its create ends in the 409 of R2.2, and it has sent nothing and deletes nothing. The service does not queue it. The caller starts it again.

<!-- req: R4.4 -->
### R4.4

Agents for each instance alone are not offered. The operator names an agent's listener by its root and its channel, and lets one Agent in a namespace have that name. The root is fixed in the application's manifest. So instances would need a namespace each, and the runner the right to create namespaces, which is more than it should hold.

<!-- req: R5 -->
## R5 - The stand-in on one host

<!-- req: R5.1 -->
### R5.1

`caramel workflow run` and `caramel workflow serve` take `--stand-in`. The `http` function then hands each call for `kubernetes.default.svc` to a stand-in inside the runner, and agent steps go to it too. The rules of R2 to R4 are the runner's and hold unchanged, and a document cannot tell the difference.

<!-- req: R5.2 -->
### R5.2

The stand-in answers the create, the read, and the delete of an Agent with the API's statuses: 201, 200, and 200, 404 for an Agent that is not there, 409 for one that is, and 422 for a body without the fields it needs. It answers 404 to every other call. It takes any namespace.

<!-- req: R5.3 -->
### R5.3

It reads the Agent's `root`, `mode`, `profile`, `application`, `packages`, `bindings`, and `env`. A package's content comes from the directory that `--package <name>=<directory>` gives. A package without one makes the Agent `PackageUnavailable`. It logs each other field it passes over, such as the image, the replicas, and the volumes, since only a cluster can honour them.

<!-- req: R5.4 -->
### R5.4

It runs an agent as a child process in a working directory of its own, with the arguments the operator gives an engine. The program is this binary in its first role, or another engine that `--engine <path>` names. An agent in service mode is one process, and is ready when its health route answers. An agent in task mode is ready at once, and each item is one process.

<!-- req: R5.5 -->
### R5.5

It takes an item as the operator's intake does. It answers 202 with an id of its own, starts the process, hands it the item on its channel, and runs the item again when the process fails, at most twice. An attempt ends after ten minutes. It gives every agent the runner's own reply endpoint as the address of its reply channel.

<!-- req: R5.6 -->
### R5.6

Deleting an Agent ends its processes, and so does the end of the runner. Each gets a signal to terminate, and is killed when it is still there after thirty seconds. The stand-in's Agents and the items without an outcome are in the state file. A runner that starts again ends any process it finds left over, brings the Agents up again, and runs those items again.

<!-- req: R5.7 -->
### R5.7

The stand-in is for a developer's machine and for tests. It gives an agent no isolation, no limits, and no secrets beyond its environment.

<!-- req: R6 -->
## R6 - What the runner needs on a cluster

<!-- req: R6.1 -->
### R6.1

The runner needs a service account that may create, read, and delete Agents in its own namespace and nothing else, with its token and the cluster's certificate authority in the files where Kubernetes puts them. Who grants it is the operator's document to say (air-apparent's st062).

<!-- req: R6.2 -->
### R6.2

The right to create an Agent is the right to run any image in the namespace, under any service account an Agent may name. Whoever gives the runner its documents has that right. A caller of the service gives an input and no document, and an author puts nothing from the input into an Agent's `runtime`, `packages`, or `serviceAccount`.

<!-- req: R7 -->
## R7 - What is assumed and not tested

<!-- req: R7.1 -->
### R7.1

A function the runner registers under the name `http` is assumed to take the place of the interpreter's own, so ows-rs stays unchanged. Its own client trusts only the authorities compiled into it. Read in ows-rs at 3e62718. The trial tries other ways to the API first, so st011 shows whether this one is needed.

<!-- req: R7.2 -->
### R7.2

An interpreter's adapter is assumed to be able to evaluate the expressions nested in a call's arguments before the runner's function sees them (R1.3). ows-rs evaluates the top level only and leaves the rest to the function. Read in ows-rs at 3e62718; st011 would show it.

<!-- req: R7.3 -->
### R7.3

ows-rs goes on after the last attempt of a `retry` when its `catch` has no `do`, and never retries without a count (R2.4). Read in ows-rs at 3e62718; st011 would show it.

<!-- req: R7.4 -->
### R7.4

The conditions and their reasons are assumed to mean what R2.3, R2.5, and R2.6 say. Read in air-apparent's operator at 7b66333cb; st011 would show `Ready`, and st012 an unresolved binding.

<!-- req: R7.5 -->
### R7.5

The operator is assumed to keep a label it does not know, and an Agent's deletion to end its Jobs through their owner reference. Read in the operator at 7b66333cb; st011 and st012 would show it.

<!-- req: R7.6 -->
### R7.6

Sharing agents is this SRD's recommendation for instances that run at once, with ownership by a label and a second label for shared ones (R2.1, R4). The epic leaves the choice open. The trial's concurrent run uses agents that already exist, so st012 would show the sharing and not the labels.

<!-- req: R7.7 -->
### R7.7

That the runner deletes what an ended instance still owns (R3.3) is this SRD's choice as well. No story of the trial shows it.

<!-- req: R7.8 -->
### R7.8

The stand-in is assumed to be close enough to the operator that a document tested on one host runs on a cluster (R5). How it hands an item to an engine was read in the operator's documents at 7b66333cb, and its own engine, this binary's first role, does not listen on a channel yet. No story of the trial builds the stand-in.

<!-- field: non_goals -->
## Non-goals

- The Agent resource's schema, its conditions, and the rights to it, which the operator's repository holds.
- Updating or scaling an agent that runs, and any other resource than the Agent.
- Agents on a cluster without the operator.
- Sandboxing a child process on one host.
- A queue for a document that runs one instance at a time.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

On a cluster, a document creates an agent, goes on only once it is ready, and deletes it at its end and after a failed step, with no credential in the document.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R2.1](#r21)
- [R2.3](#r23)
- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- a test on kind with a document that passes and one whose later step fails, asserting the Agent is gone after both (R1.1, R1.2, R2.1, R2.3, R3.1)
- a test with a token file that changes between two calls (R1.2)
- tests of the function against a local server over each answer and over nested expressions (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A host that was not named is not called.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- a test with and without `--allow-host` (R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

An agent that never becomes ready ends the wait in an error, and at once where waiting is of no use.

<!-- field: traces -->
#### Traces

- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)

<!-- field: tests -->
#### Tests

- a test with an Agent whose package does not exist, and one with an unresolved binding (R2.5)
- a test that spends the attempts, and negative tests of the load over a `retry` without a count and a `catch` without a `do` (R2.4)
- owner review (R2.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

A repeated create and a repeated delete are done, and no instance touches another's agent.

<!-- field: traces -->
#### Traces

- [R2.2](#r22)
- [R3.2](#r32)
- [R3.3](#r33)
- [R4.3](#r43)

<!-- field: tests -->
#### Tests

- a test that kills the runner after the create and after the delete and starts it again (R2.2, R3.2)
- a test that starts a second instance of a document that creates agents while the first one waits (R2.2, R3.2, R4.3)
- a test whose workflow `timeout` passes, and one whose `catch` fails, asserting the Agents are gone (R3.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

Two instances at once use the same shared agents, which a document brought up before and another takes down after.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.4](#r44)

<!-- field: tests -->
#### Tests

- a test with the three documents and two instances in flight (R4.1, R4.2)
- owner review (R4.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

The document of the first criterion, unchanged, gives the same result on one host with the stand-in.

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)
- [R5.6](#r56)
- [R5.7](#r57)

<!-- field: tests -->
#### Tests

- the first criterion's two documents run with `--stand-in` (R5.1, R5.4, R5.5)
- HTTP tests over each call and status, and over a package without a directory (R5.2, R5.3)
- a test whose process fails twice and then replies (R5.5)
- a test that stops the runner and one that kills it, asserting no process is left after the next start has ended (R5.6)
- owner review (R5.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

The runner's service account has the rights of R6.1 and no other.

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)

<!-- field: tests -->
#### Tests

- a test on kind with exactly those rights (R6.1)
- owner review (R6.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC8 -->
### AC8

What nothing has tested is listed, with the story that would show it.

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)
- [R7.5](#r75)
- [R7.6](#r76)
- [R7.7](#r77)
- [R7.8](#r78)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md when st019 runs (R7.1 to R7.8)

<!-- field: applicability -->
#### Applicability

local
