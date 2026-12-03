---
id: srd019-the-workflow-runner
title: "The workflow runner: one document, as a command and as a service"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- component: runner

<!-- field: problem -->
## Problem

caramel-oxide's second role is to run a document of the Open Workflow Specification across agents (docs/ARCHITECTURE.md, decision 13). This SRD states it for st015-the-workflow-runner-spec: how the runner is started, which workflow language it accepts, where an instance's state is kept, and what happens to an instance when the runner stops. An instance is one run of a document.

The language's meaning is the specification's, at its release 1.0.3, and is not restated here. This SRD states only what the runner adds or refuses. The agent step and its reply are srd020's, an agent's creation and deletion srd021's, and a workflow as an agent's tool srd022's.

The interpreter behind the runner is ows-rs, subject to the trial of tpm's ep003-ows-rs-trial (decision 14). Several requirements hold the runner to more than ows-rs does. Each says what the runner promises, whichever interpreter runs the document. Nothing here has been built or tested, and R6 lists what it assumes.

<!-- field: goals -->
## Goals

- G1: An implementer can state from this SRD what the runner does with a document, as a command and as a service, and with an instance it finds unfinished.
- G2: An author of a workflow can tell which parts of the language the runner accepts and which steps may run twice.
- G3: What the runner promises does not depend on the interpreter behind it.

<!-- req: R1 -->
## R1 - Two ways to run one binary

<!-- req: R1.1 -->
### R1.1

`caramel workflow run [--input <file>] [--state <file>] <document> [<input>]` is the command for one host. It loads the document, runs one instance of it to its end, and stops. The input is one JSON value: the argument after the document, or the content of the file `--input` names, or standard input with `--input -`. It is the empty object when none is given, and giving two is a usage error. With `--state` the instance's state outlives the command (R3.1). Without it the state is in a temporary file that the command removes.

<!-- req: R1.2 -->
### R1.2

The command writes one JSON value to standard output and nothing else: the instance's output, or its error as the specification's error object. Everything else goes to standard error. It exits 0 when the instance completed, 1 when it ended in an error, and 3 when the workflow's own `timeout` ended it. It exits 2 when no instance ran or went on: a usage error, a document it refuses (R2), or a state file it cannot read or write.

<!-- req: R1.3 -->
### R1.3

`caramel workflow serve --state <file> --listen <address> <document>...` is the service, the same binary in the same cluster as the agents. It loads every document at its start and does not start when it refuses one. No two of them may have the same namespace and name. It stays up until it is stopped, and holds several instances at once, of one document or of several.

<!-- req: R1.4 -->
### R1.4

The service's HTTP surface is three operations and a health route, with JSON bodies, all on the one address `--listen` names. `POST /workflows/<namespace>/<name>/instances` starts an instance with the body as its input, and answers 202 with `{"instance": "<id>"}` once the state file holds the instance, or 404 for an unknown document. `GET /instances/<id>` reads its result, and answers 200 with `instance`, `status`, and `output` or `error` (R1.6), or 404 for an unknown id. `POST /channels/<channel>` receives an agent's reply, as srd020 states.

<!-- req: R1.5 -->
### R1.5

`GET /api/lifecycle/health` answers 200 while the service can write its state file, and 503 otherwise. It is the path the agent operator probes on a service agent.

<!-- req: R1.6 -->
### R1.6

An instance's `status` is `running`, `completed`, or `failed`. A completed one has `output`, the workflow's output. A failed one has `error`, the specification's error object, with status 408 when the workflow's `timeout` ended it. The status is the runner's own record and not the interpreter's.

<!-- req: R2 -->
## R2 - The language

<!-- req: R2.1 -->
### R2.1

The runner accepts documents whose `document.dsl` is exactly `1.0.3`. Any other version is refused, a later one too, until an issue here raises the version.

<!-- req: R2.2 -->
### R2.2

The document is checked against the specification's published JSON Schema of that version before the interpreter sees it. The schema closes its objects, so a misspelt field is refused and not dropped.

<!-- req: R2.3 -->
### R2.3

Of the language's tasks the runner accepts `call`, `do`, `for`, `raise`, `set`, `switch`, `try`, and `wait`. A `call` names `agent` (srd020) or `http` (srd021). It refuses every other task and call, and `schedule`, extensions, catalogs, and secrets. `listen` and `emit` are refused because the agent step replaces them (decision 15). `fork` is refused until a story needs it. `run` is refused in all its forms. A workflow that `run` starts would have an id and a record of its own, so a parent that runs again after a restart would start a second one. Where one workflow needs another, an agent's tool starts it (srd022).

<!-- req: R2.4 -->
### R2.4

A `switch` must have a default case, the one with no `when`. The specification does not say what happens when no case matches, and an interpreter that goes on to the next task would hide a forgotten case. An author who expects no other case raises an error in the default.

<!-- req: R2.5 -->
### R2.5

An expression that reads `$workflow.input` or `$workflow.startedAt` is refused, because they do not hold across a restart (R4.4). An author exports what later tasks need into `$context` in the first task.

<!-- req: R2.6 -->
### R2.6

A refusal names the document, the JSON pointer of the node, and the reason, and a load reports every refusal it finds.

<!-- req: R3 -->
## R3 - An instance's state

<!-- req: R3.1 -->
### R3.1

The runner keeps its state in one SQLite file, the one `--state` names. In a cluster it is on a volume that outlives the pod. The file holds for each instance its id, the text of its document, its input, its status, its output or error, its start time, the interpreter's last checkpoint, and the record of its agent steps (srd020).

<!-- req: R3.2 -->
### R3.2

The runner makes the instance's id, a random UUID, before it starts the instance. The same id names the instance to a caller, in the state file, to the interpreter, and to the document as `$workflow.id`.

<!-- req: R3.3 -->
### R3.3

An instance is in the state file before its first task runs and before the service answers 202. Its output or error is there before anyone is told that it ended.

<!-- req: R3.4 -->
### R3.4

A write that fails ends the instance with an error of the specification's type `runtime`, and no later task of it runs. If the error cannot be written either, the service answers `failed` for the instance as long as it runs, and a later start resumes the instance from the last state that was written. The service's health route answers 503 until a write succeeds.

<!-- req: R3.5 -->
### R3.5

One runner uses a state file at a time. It holds a lock on the file. Another one that starts waits for the lock, resumes nothing and answers no request while it waits, since a replaced pod may still be ending. The lock goes with the process that held it.

<!-- req: R3.6 -->
### R3.6

The service removes an instance that ended more than seven days ago. `--keep <days>` sets another number.

<!-- req: R4 -->
## R4 - Resuming

<!-- req: R4.1 -->
### R4.1

When the service starts, it resumes every instance in its state file whose status is `running`. It does so after it has begun to take replies, so no reply is lost. An instance that ended, also by its timeout, is never resumed. The service answers for each instance under the id it gave before the restart.

<!-- req: R4.2 -->
### R4.2

When the command is given a state file that holds an unfinished instance of the same document, it resumes that instance and starts no new one. An input is then a usage error, so none is silently dropped.

<!-- req: R4.3 -->
### R4.3

An instance is resumed with the text of the document it started with, also when the service was given a newer one. New instances use the newer one.

<!-- req: R4.4 -->
### R4.4

A resumed instance goes on at the first top-level task that had not finished, with that task's input and with `$context` as they were. A task inside a top-level task is not a point to resume at. When a `try` at the top level is interrupted, all its steps run again in order.

<!-- req: R4.5 -->
### R4.5

What runs again is safe in these cases. An agent step that already has an outcome gives that outcome and sends nothing (srd020). The create and delete calls of srd021 may be repeated. Any other `http` call is sent again, and a `wait` starts over. An author puts an `http` call that must not be repeated in a top-level task of its own, which narrows the window and does not close it.

<!-- req: R4.6 -->
### R4.6

A workflow's `timeout` counts from the instance's first start, restarts included. The runner applies it, also while an instance is being resumed.

<!-- req: R5 -->
## R5 - The interpreter's boundary

<!-- req: R5.1 -->
### R5.1

The runner drives the interpreter only through the interface docs/ARCHITECTURE.md states (decision 14). One module implements it for ows-rs, which is a dependency of the runner's crate alone, unchanged and pinned at a commit.

<!-- req: R5.2 -->
### R5.2

The interpreter gets no network, process, or file access of its own. A document reaches the outside only through the functions the runner registers.

<!-- req: R6 -->
## R6 - What is assumed and not tested

<!-- req: R6.1 -->
### R6.1

ows-rs makes its instance ids itself. A runtime for each instance, whose id generator always answers with the instance's id, is assumed to make `$workflow.id` and its stored record carry the runner's id (R3.2). Read in ows-rs at 3e62718; st009 would show it.

<!-- req: R6.2 -->
### R6.2

Its store is an interface the runner can implement, so checkpoints land in the runner's file (R3.1). It only logs a failed write, so the runner is assumed to see the failure in its own code and to cancel the instance (R3.4). Read in ows-rs at 3e62718; st009 would show it.

<!-- req: R6.3 -->
### R6.3

Its checkpoint holds the next top-level task, that task's input, and the context, and is assumed to be enough to resume from (R4.4). On resume its `$workflow.input` is null and its start time is new, which is why R2.5 refuses both. Read in ows-rs at 3e62718; st009 would show it.

<!-- req: R6.4 -->
### R6.4

It does not apply the workflow's timeout to a resumed run, and a timer of the runner's own is assumed to be able to end one (R4.6). Read in ows-rs at 3e62718; st009 would show it.

<!-- req: R6.5 -->
### R6.5

ows-rs accepts any `dsl` that starts with `1.` and drops unknown fields, so R2.1 and R2.2 are the runner's own checks. The published schema of 1.0.3 is assumed to accept each document that ows-rs runs. Read in both; st009 would show it.

<!-- req: R6.6 -->
### R6.6

The HTTP surface is assumed to suit its callers: its paths, its bodies, the 202 before the instance runs, and reading a result by polling (R1.4). It is this SRD's proposal; st012 would show it.

<!-- req: R6.7 -->
### R6.7

One process is assumed to hold several instances, and to need no limit on their number, since none was measured (R1.3). st012 would show the first and not the second.

<!-- req: R6.8 -->
### R6.8

The operator is assumed to be able to deploy the service, with its probe satisfied by the health route (R1.5). It starts an Agent's image with flags of its own, which this command line does not have, so whether the service is an Agent or a Deployment is the trial's to say. Read in air-apparent's operator at 7b66333cb; st012 would show it.

<!-- req: R6.9 -->
### R6.9

A lock on a file on a cluster volume is assumed to go when its pod dies, and to keep a second pod out while the first is ending (R3.5). st012 would show it.

<!-- req: R6.10 -->
### R6.10

Seven days is a guess at how long a caller may come back for a result (R3.6). No story of the trial would show it.

<!-- field: non_goals -->
## Non-goals

- More of an HTTP surface than R1.4: no list of instances, no cancel, no upload of a document, no waiting read, no authentication of callers, and no access from outside the cluster.
- Schedules, and more than one runner over one state file.
- The meaning of the workflow language, which the Open Workflow Specification states.
- A checkpoint inside a top-level task, which ows-rs does not offer.
- A change to ows-rs.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

`caramel workflow run` runs a document to its end on one host, prints its output or its error alone, and exits by R1.2 for an instance that completed, failed, ran out of time, or never ran.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R5.2](#r52)

<!-- field: tests -->
#### Tests

- CLI tests over a passing document, one that raises, one whose `timeout` passes, and a refused one, asserting standard output and the exit code (R1.1, R1.2)
- a CLI test with the input as an argument, from a file, from standard input, given twice, and absent (R1.1)
- a test whose document calls a function the runner does not register (R5.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

`caramel workflow serve` takes two starts at once, answers each with an id, and gives back each instance's own output.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- an HTTP test that starts two instances with different inputs, reads both until they end, and compares the outputs (R1.3, R1.4, R1.6)
- HTTP tests over an unknown document, an unknown instance, and the health route (R1.4, R1.5)
- a start with two documents of one namespace and name (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A document of another version, with an unknown field, with a refused task, with a `switch` that has no default, or with a refused expression is refused with the place of each fault, and nothing of it runs.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)

<!-- field: tests -->
#### Tests

- negative tests, one document for each refusal, asserting the pointer and the reason (R2.1 to R2.5)
- a test over a document with several faults, asserting each is reported (R2.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

An instance's state is in the file before it is needed, under one id, and a write that fails ends the instance.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)

<!-- field: tests -->
#### Tests

- a test that reads the state file at the 202 and at the end, and compares the id with the document's `$workflow.id` (R3.1, R3.2, R3.3)
- a test with a full disk, asserting the instance's error and the health route (R3.4)
- a test that starts a second runner on the same file and then stops the first (R3.5)
- a test with a moved clock (R3.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

A runner that is killed in the middle of a task resumes each unfinished instance when it starts again, and no finished one.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)
- [R4.6](#r46)

<!-- field: tests -->
#### Tests

- a test that kills the service in a top-level `try`, starts it again with a newer document, and compares the order of the steps that ran and the result under the old id (R4.1, R4.3, R4.4, R4.5)
- a CLI test that kills the command and runs it again on its state file, with and without an input (R4.2)
- a test whose workflow `timeout` passes while the runner is down (R4.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

No type of ows-rs appears outside its one module.

<!-- field: traces -->
#### Traces

- [R5.1](#r51)

<!-- field: tests -->
#### Tests

- a search of the runner's crate for the name of the ows crates, and cargo tree over the workspace (R5.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

What nothing has tested is listed, with the story that would show it.

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)
- [R6.6](#r66)
- [R6.7](#r67)
- [R6.8](#r68)
- [R6.9](#r69)
- [R6.10](#r610)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md when st019 runs (R6.1 to R6.10)

<!-- field: applicability -->
#### Applicability

local
