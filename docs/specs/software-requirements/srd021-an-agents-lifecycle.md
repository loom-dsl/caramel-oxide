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

A restart can repeat any of these calls, because an interrupted top-level task runs again from its first step (srd019 R4.4). The rule that keeps this safe is ownership. An instance owns the agents it created, the runner marks them, and no instance deletes an agent of another one.

The runner is not built. Where a requirement rests on what ows-rs or the operator does, it names the trial's test or run that showed it, as srd019 explains. docs/engineering/eng03-the-ows-rs-trial.md reports them. R7 lists what is still open, under the numbers by which the report names them.

<!-- field: goals -->
## Goals

- G1: An author of a workflow can state from this SRD the calls that bring an agent up and down, and what each does when it is repeated.
- G2: No agent outlives the instance that owns it, however the instance ended.
- G3: One document runs unchanged on a cluster and on one host.

<!-- req: R1 -->
## R1 - The calls

<!-- req: R1.1 -->
### R1.1

A workflow creates, reads, and deletes an Agent with the language's own `call: http` to `https://kubernetes.default.svc`, at the API's path for Agents. There is no function of the program's that hides the Kubernetes API. On kind a document alone did all three (`kind.sh lifecycle`).

<!-- req: R1.2 -->
### R1.2

The runner registers the function `http` itself, in place of the interpreter's. A call to the host `kubernetes.default.svc` is checked against the cluster's certificate authority and carries the token of the runner's service account. The runner reads the token from the pod's file at each call, because Kubernetes replaces it while the pod runs. A document holds no credential, and an `Authorization` header for that host is refused. The interpreter's own call can reach the API too (`lifecycle::the_apis_certificate_is_checked_and_the_token_is_asked_for`), so the certificate is not the reason for a function of the runner's. The reasons are a token read at each call and not once for an instance, no token in a document, expressions evaluated at any depth, and the labels of R2 to R4. ows-rs gives a function registered as `http` the place of its own (`design::a_function_of_the_runners_takes_the_place_of_http`).

<!-- req: R1.3 -->
### R1.3

The function takes what the specification's HTTP call takes, with the endpoint as a plain URI and without its authentication object. Expressions in the endpoint, `headers`, `query`, and `body` are evaluated at any depth, which the function does itself (the same test). With `output: response` the request in the result has the document's headers and not the runner's token. The one of ows-rs has the token, and a checkpoint then writes it to the store (`facts::the_whole_response_of_an_http_call_holds_its_bearer_token`). A body is sent as JSON unless a header says otherwise. An answer outside 200 to 299 is the specification's error of type `communication` with the answer's status, so a document can tell a 404 from a 500.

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

An agent is ready when its `Ready` condition is `True` and the condition's `observedGeneration` is the Agent's generation. An older condition speaks of an older definition. The trial's documents wait for the same (`kind.sh lifecycle`). The workflow reads the Agent and raises an error while it is not ready, in a `try` whose `retry` has a delay.

<!-- req: R2.4 -->
### R2.4

A `retry` has a `limit.attempt.count`, and a `catch` with a `retry` has a `do`. A load refuses one without. The count is needed because an interpreter may read no other limit. The `do` is needed because the specification does not say what follows the last attempt, and an interpreter that then goes on would send items to an agent that is not ready. The `do` of a wait raises an error. ows-rs does both: it reads no limit but the count, and it ends a task well when the count is used up and no `do` raises (`facts::a_retry_whose_count_is_spent_ends_well_unless_the_catch_raises`).

<!-- req: R2.5 -->
### R2.5

A workflow stops waiting at once when `PackageUnavailable` is `True`, or when `Degraded` is `True` with the reason `ReconcileFailed` or `UnresolvedBinding`. More time does not mend these. The last one means that the agent's replies have no address, and the operator reports it while `Ready` is `True`, so the wait reads both conditions (`kind.sh runs limits`). `Degraded` for `JobsExhausted` is no reason to stop. It says that some item has used up its attempts, which may be another instance's. It goes away with the failed Job, which the operator keeps for ten minutes by default and for one on the trial's cluster.

<!-- req: R2.6 -->
### R2.6

Ready means that the agent can be sent an item. For an agent in task mode nothing of it has run by then: its `Ready` has the reason `IntakeServing`, and it has no pod (`kind.sh lifecycle`). An agent that cannot do its work shows first as a step without a reply (srd020 R4.6).

<!-- req: R3 -->
## R3 - Deleting an agent

<!-- req: R3.1 -->
### R3.1

The delete call is one task after the `try` that holds the wait and the steps. The `catch` undoes what earlier steps did and keeps the error, and the workflow goes on to the delete and then raises the error again. So one task deletes the agent in every case. An undo that can fail stands in a `try` of its own, or its error would pass the delete by. A `try` that a restart interrupts runs again from its first step, and the steps that have an outcome send nothing (srd020 R4.2). The trial's runner keeps no outcomes, so its document has each step and the undo as a task of the top level instead.

<!-- req: R3.2 -->
### R3.2

A delete that is repeated is done. A 404 gives a null result and no error. The runner deletes only an Agent that has this instance's label, or the one of R4.2, and answers any other delete with an error of status 403. It names the Agent's `uid` in the call, so it cannot delete a new agent of the same name.

<!-- req: R3.3 -->
### R3.3

When an instance has ended, the runner deletes each agent the instance still owns by the state file. It tries again until it succeeds, also after a restart. This is for an instance that ended where no task of its own could run, by the workflow's `timeout` or an error in a `catch`. A document still deletes its agents itself, as soon as it is done with them.

<!-- req: R3.4 -->
### R3.4

Deleting an Agent ends its Jobs, also one that is in the middle of its work (`kind.sh runs deleted`). A workflow therefore deletes an agent when it waits for nothing more of it. Where a step ended at its time limit, the agent may still be at work, and the delete stops it there. An author whose tool is not safe to stop halfway gives the step a longer limit (srd020 R4.7).

<!-- req: R4 -->
## R4 - Instances that run at once

<!-- req: R4.1 -->
### R4.1

Instances that run at once share agents that none of them owns. The document they run creates and deletes nothing. Its agents are there before and stay after. Sharing costs nothing for an agent in task mode, since the operator runs each item in a Job of its own and two items never meet. Two instances of the trial shared both agents on kind, and each got its own reply (`kind.sh runs concurrent`).

<!-- req: R4.2 -->
### R4.2

Shared agents can be brought up by a document of their own. An Agent whose body has the label `caramel-oxide.meshintelligence.ca/shared: "true"` gets no owner. It outlives the instance that created it. A repeated create of it is done when the Agent that is there has the same label, and any instance may delete it. One document brings the agents up, the requests run, and another document takes them down.

<!-- req: R4.3 -->
### R4.3

A document that creates agents of its own runs one instance at a time. A second instance meets the first one's agent, its create ends in the 409 of R2.2, and it has sent nothing and deletes nothing. The service does not queue it. The caller starts it again.

<!-- req: R4.4 -->
### R4.4

Agents for each instance alone are not offered. The operator names an agent's listener by its root and its channel, and lets one Agent in a namespace have that name. A second one is `Degraded` for `ReconcileFailed` (`kind.sh runs limits`). The root is fixed in the application's manifest. So instances would need a namespace each, and the runner the right to create namespaces, which is more than it should hold.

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

The runner needs a service account that may create, read, and delete Agents in its own namespace and nothing else, with its token and the cluster's certificate authority in the files where Kubernetes puts them. The trial's runner had this right and no other it tried, and it was enough (`kind.sh lifecycle`). Who grants it is the operator's document to say (air-apparent's st062).

<!-- req: R6.2 -->
### R6.2

The right to create an Agent is the right to run any image in the namespace, under any service account an Agent may name. Whoever gives the runner its documents has that right. A caller of the service gives an input and no document, and R6.3 keeps the input away from what this right covers.

<!-- req: R6.3 -->
### R6.3

An Agent that a workflow creates is defined in the workflow's document, which is committed and released as a chart is. The body of the create call and its `spec` are written out there. The `runtime`, the `packages`, the `closure`, the `serviceAccount`, and the `volumes` in the `spec` are constants, with no expression in them at any depth. Any other field may have one. The `closure` is an image that the operator mounts in place of the packages, and a volume can name a Secret, which no caller may choose. The owner decided this on 2026-12-04, and Loom 3.0 states it as R-FLOW-010 (loom-specification's docs/engineering/eng02-loom-3-0-language.md). The trial is older, and its document takes the images from the input (trials/ows-rs/documents/agent-lifecycle.yaml), so a runner that holds the rule refuses it.

A load refuses a document whose create call breaks the rule, also by an expression in the place of the body or of the `spec`. Where the method or the host of a call is an expression, only the run shows that the call creates an Agent. So the function `http` holds each create to the same rule, by the call as the document writes it and before it evaluates anything. It sends nothing then, and the call ends in an error of status 403.

<!-- req: R7 -->
## R7 - What the trial left open

<!-- req: R7.4 -->
### R7.4

Open. `PackageUnavailable` was only seen as `False`. That it turns `True` for a package that is not there, and stays so, was read in air-apparent's operator at 7b66333cb (R2.5).

<!-- req: R7.5 -->
### R7.5

Open. The operator is assumed to keep a label it does not know (R2.1). No run had one.

<!-- req: R7.6 -->
### R7.6

Open. Ownership by a label, and a second label for shared agents, are this SRD's recommendation (R2.1, R4.2, R4.3). The epic leaves the choice open. The trial showed that instances can share agents, with agents its script had made, and no label.

<!-- req: R7.7 -->
### R7.7

Open. That the runner deletes what an ended instance still owns (R3.3) is this SRD's choice as well, and the trial's runner does not do it.

<!-- req: R7.8 -->
### R7.8

Open. The stand-in is assumed to be close enough to the operator that a document tested on one host runs on a cluster (R5). How it hands an item to an engine was read in the operator's documents at 7b66333cb, and its own engine, this binary's first role, does not listen on a channel yet. The trial built no stand-in, and no story builds one yet.

<!-- req: R7.9 -->
### R7.9

Open. A token read at each call is assumed to carry a document of more than an hour on a cluster that refuses an old token (R1.2). kind's tokens are accepted for a year, so the trial could not show it.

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
- tests of the function against a local server over each answer, over nested expressions, and over `output: response`, asserting the result holds no token (R1.3)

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

- a test with an Agent whose package does not exist, one with an unresolved binding, and one that is `Degraded` for `JobsExhausted` and whose wait goes on (R2.5)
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
- [R3.4](#r34)

<!-- field: tests -->
#### Tests

- a test that kills the runner after the create and after the delete and starts it again (R2.2, R3.2)
- a test that starts a second instance of a document that creates agents while the first one waits (R2.2, R3.2, R4.3)
- a test whose workflow `timeout` passes, and one whose `catch` fails, asserting the Agents are gone (R3.3)
- a test on kind that deletes an agent in the middle of an item, asserting its Job is gone (R3.4)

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

The runner's service account has the rights of R6.1 and no other, and no input changes the image, the packages, the closure, the service account, or the volumes of an Agent.

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)

<!-- field: tests -->
#### Tests

- a test on kind with exactly those rights (R6.1)
- negative tests of the load over an expression in the `runtime`, in a package's image, in the `closure`, in the `serviceAccount`, in the name of a volume's Secret, in the place of the `spec`, and in the place of the body (R6.3)
- a test whose create has its method and its host from expressions and breaks the rule, asserting the 403 and that nothing was sent, and one that keeps the rule and has an expression in its `env`, asserting the Agent is created (R6.3)
- owner review (R6.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC8 -->
### AC8

What the trial left open is listed.

<!-- field: traces -->
#### Traces

- [R7.4](#r74)
- [R7.5](#r75)
- [R7.6](#r76)
- [R7.7](#r77)
- [R7.8](#r78)
- [R7.9](#r79)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md (R7.4 to R7.9)

<!-- field: applicability -->
#### Applicability

local
