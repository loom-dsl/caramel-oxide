---
id: srd020-the-agent-step
title: "The agent step and the reply: one item out, one outcome back"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- component:
  1. agent_step
  1. reply_endpoint

<!-- field: problem -->
## Problem

A workflow reaches an agent with one step (docs/ARCHITECTURE.md, decision 15). The step sends the agent one item and waits. The agent works on it with its own machine and tools, and answers the runner with its terminal state and its output. The workflow's `switch` then picks the next agent, so no agent calls the next one. This SRD states that contract for st016-the-agent-step-spec, for both sides: the runner that sends and waits, and the author of an agent that takes an item and replies.

Two facts about the agent operator shape it, read in air-apparent at 7b66333cb and not run. The operator's intake gives each post a random id of its own and reads none from the sender, so the step's id has to travel inside the item, and an item posted twice runs the agent twice. The operator also runs a failed item again, twice by default, so one item can bring more than one reply, or none.

The contract is therefore built on one rule. A step id has one outcome, which is a reply or a timeout, and the runner records it once. Whatever runs again reads that outcome. Nothing here has been built or tested, and R6 lists what it assumes.

<!-- field: goals -->
## Goals

- G1: An implementer of the runner and an author of an agent can each state from this SRD what an item and a reply hold.
- G2: Both can state what happens to a repeated step, a second reply, a missing reply, and a reply with an unexpected state.
- G3: A restart of the runner sends an item a second time only in the one moment this SRD names.

<!-- req: R1 -->
## R1 - The step

<!-- req: R1.1 -->
### R1.1

A workflow calls an agent with `call: agent`. Its `with` holds `agent`, the agent's root; `channel`, the request channel it listens on; `input`; `states`, the list of every terminal state of the agent's machine; and `timeout`, the longest the step waits. It may hold `key` (R2.2). `agent`, `channel`, `states`, and `timeout` are constants, so they can be checked before a run, and all four are required.

<!-- req: R1.2 -->
### R1.2

The step names an agent and never an address. On a cluster the runner sends to the host the operator gives a listener, `<agent>-<channel>.<namespace>.svc`, in the runner's own namespace, at the path `/channels/<channel>`. On one host it sends to the stand-in of srd021. A document therefore runs unchanged in both places.

<!-- req: R1.3 -->
### R1.3

`input` is one expression, or a value without any. A load refuses an expression nested in a value, because an interpreter may hand it on unevaluated.

<!-- req: R1.4 -->
### R1.4

The step's result is an object with `state`, one of `states`, and `output`, the agent's output as it came. The language's `output` and `export` apply to it as to any task's result.

<!-- req: R1.5 -->
### R1.5

`timeout` is the step's only time limit. A load refuses the language's own `timeout` on an agent step and on a task that holds one, since a wait that is cut from outside would leave the step without an outcome. The workflow's own `timeout` stays, and ends the whole instance (srd019).

<!-- req: R2 -->
## R2 - The step's id

<!-- req: R2.1 -->
### R2.1

A step's id is the instance's id, then the JSON pointer of the step's task in the document, then its `key` where it has one. The three are joined by `#`. The runner writes the pointer into the step when it loads the document, because an interpreter does not tell a function which task called it. An author cannot set it. The id is opaque to the agent, which only copies it.

<!-- req: R2.2 -->
### R2.2

A step that may run more than once in one instance needs a `key`, an expression that gives a different string each time. A load refuses a step without one inside a `for`, and between a task and a later task of the same list whose `then` goes back to it. The author picks the key from the work, such as the number of a draft, and not from a clock or a random value, since a step that runs again after a restart has to find the same id.

<!-- req: R2.3 -->
### R2.3

A `retry` around a step does not make a new id. The step finds its outcome and gives the same one, a timeout too (R4.2). A workflow that wants an agent to try again says so with another step or another key.

<!-- req: R3 -->
## R3 - The item and the reply

<!-- req: R3.1 -->
### R3.1

The item is a JSON object with `id`, the step's id, and `input`. The runner posts it with the content type `application/json` and with the header `Loom-Root`, which names the runner's own root, `workflow-runner` unless `--root` gives another. When the application's channel key is configured, the runner signs the post as R-RUN-007 of Loom 2.0 states.

<!-- req: R3.2 -->
### R3.2

The reply is a JSON object with `id`, copied from the item, `state`, the name of the terminal state the agent's run ends in, and `output`, any JSON value. The agent posts it to the runner's reply endpoint, `POST /channels/<channel>`, through the agent's own reply channel. The agent's machine sends it as its last step before that terminal state.

<!-- req: R3.3 -->
### R3.3

An agent sends one reply for each run that reaches a terminal state, whichever state it is. It sends the reply again while the endpoint does not take it, within its machine's budget, because the runner may be starting again. A run that ends without a terminal state sends none (R-RUN-001), and neither does an agent that is killed.

<!-- req: R3.4 -->
### R3.4

The endpoint takes a reply only from the agent the item went to. It compares the `Loom-Root` header with the step's `agent` and answers 403 to any other root. When the channel key is configured it also checks the signature, as R-RUN-007 asks of a listener.

<!-- req: R3.5 -->
### R3.5

The endpoint answers 202 once the reply is in the state file. It answers 400 to a body that is not a reply, 404 to an id no step has, and 503 while the state file cannot be written. A second reply for an id that has an outcome is answered 202 and logged, and changes nothing, so an agent that ran twice still ends well.

<!-- req: R4 -->
## R4 - One outcome for each id

<!-- req: R4.1 -->
### R4.1

Before the step posts its item it records the id. When the post is accepted, with any 2xx answer, it records that too, with the time. It then waits for the outcome. The instance's other steps and the other instances go on meanwhile.

<!-- req: R4.2 -->
### R4.2

A step whose id has an outcome gives that outcome and sends nothing. This holds after a restart, when an interrupted task runs again (srd019 R4.4), and inside a `retry`. The steps of a workflow that undoes earlier ones therefore take the same way they took before the restart.

<!-- req: R4.3 -->
### R4.3

A step whose item was accepted and that has no outcome waits for it and sends nothing. A reply that came while the step was not waiting is the outcome it finds.

<!-- req: R4.4 -->
### R4.4

A step whose id is recorded but whose item is not known to have been accepted sends the item. If the runner stopped after the intake took the post and before that was recorded, the agent gets the item a second time and runs twice. This is the one moment in which a restart sends an item twice. The first reply is the outcome.

<!-- req: R4.5 -->
### R4.5

An item that is not accepted is an error and no outcome. The step ends in the specification's error of type `communication`, with the status of the answer, or 500 when there was none. The workflow can catch it, and a `retry` sends the item again. A post whose answer was lost may have been accepted, and a retry of it is a second item, as in R4.4.

<!-- req: R4.6 -->
### R4.6

A step with no reply when `timeout` has passed, counted from the moment its item was accepted and through any restart, ends in the specification's error of type `timeout`, with status 408. That is its outcome. A reply that comes later is logged and changes nothing, and the agent's work stays done. A workflow that has to undo it does so in the `catch`.

<!-- req: R4.7 -->
### R4.7

An author sets `timeout` longer than the agent can take, with the operator's own retries counted. An attempt on the operator ends after ten minutes by default, and there are up to three.

<!-- req: R5 -->
## R5 - Terminal states are a closed set

<!-- req: R5.1 -->
### R5.1

A terminal state is a result and never an error, also one that means the agent failed at its work. How the agent's work ended is for the workflow's `switch` to act on, and errors are kept for work whose end is unknown.

<!-- req: R5.2 -->
### R5.2

`states` names every terminal state of the agent's machine. A reply with a state outside it is taken, and the step ends in the specification's error of type `validation`, with status 400, which is its outcome. The set the workflow was written for and the agent that answered do not agree, and no branch of the workflow was meant for that state.

<!-- req: R5.3 -->
### R5.3

The `switch` after a step has a case for each of `states`. Whether it does, and whether `states` are the machine's own, is a check before a run that loom-specification's st012-a-switch-covers-an-agents-endings adds to the language, since only a reader of both documents can make it. Until then the default case that srd019 R2.4 requires is where a forgotten state ends, and its author raises an error there.

<!-- req: R5.4 -->
### R5.4

An agent that answers a workflow gives every terminal state it replies from the `run_status` succeeded, also one the workflow reads as a failure. The status tells the operator whether the item was answered, and the state's name tells the workflow how. An agent's process that ends in a failed state exits non-zero (R-RUN-003), and the operator then runs the item again although the workflow has the reply and may have undone its steps. A failed status is for a run that sent no reply.

<!-- req: R5.5 -->
### R5.5

The reply channel's schema gives `state` as an enumeration of the same states. The agent's own processor then refuses, before a run, a machine that could send another one (R-TOOL-002, R-TOOL-003).

<!-- req: R6 -->
## R6 - What is assumed and not tested

<!-- req: R6.1 -->
### R6.1

A registered function is assumed to be able to wait as long as an agent works, minutes or more, while other instances go on (R4.1). Read in ows-rs at 3e62718, which sets no limit of its own; st010 would show it.

<!-- req: R6.2 -->
### R6.2

The runner is assumed to be able to write each step's pointer into its `with` before it hands the document over, and the interpreter to pass it on unchanged (R2.1). Read in ows-rs at 3e62718; st009 and st010 would show it.

<!-- req: R6.3 -->
### R6.3

An error the function raises is assumed to reach a `catch` with its type and status, so a workflow can tell 408 from the rest (R4.6). ows-rs gives its errors the type addresses of 1.1.0 and not of 1.0.3, so a `catch` should select by status. Read in ows-rs at 3e62718; st010 would show it.

<!-- req: R6.4 -->
### R6.4

The address of R1.2 is assumed to be right for both modes of an Agent, and the intake to take an item whose sender is no Agent. Read in the operator at 7b66333cb; st012 would show it.

<!-- req: R6.5 -->
### R6.5

The runner is assumed to be able to stand in an application manifest as the service that emits the agents' request channels and consumes their reply channels. Loom 2.0 asks each service for a source (R-APP-001), and the runner has no agent profile. If this does not hold, it is an issue for loom-specification; st012 would show it.

<!-- req: R6.6 -->
### R6.6

The operator is assumed to be able to give an agent's reply channel the runner's address. It resolves a peer only to an Agent of that root that listens on the channel, which a runner deployed in another way is not. Read in the operator at 7b66333cb; st012 would show it.

<!-- req: R6.7 -->
### R6.7

An agent of today is assumed to be able to copy the id, name its terminal state in its last step, and send a reply again when it was not taken (R3.2, R3.3). Read in Loom 2.0's statements, where a one-way send answers `Sent` or `Dropped` (R-MODEL-006); st012 would show the first two.

<!-- req: R6.8 -->
### R6.8

An agent whose states all succeed for the operator is assumed to be run once for an item, and one that ends in a failed state to be run again after its reply (R5.4). Read in the operator at 7b66333cb and in Loom 2.0's R-RUN-003; st012 would show it.

<!-- req: R6.9 -->
### R6.9

Items are assumed to be small. The intake refuses one over its limit, 1 MiB by default, with 413, and keeps each in a ConfigMap. A larger input would travel by reference, which no document here states. Read in the operator at 7b66333cb; no story of the trial shows it.

<!-- req: R6.10 -->
### R6.10

The one outcome for each id is this SRD's choice, and the `timeout` of R1.1, the step's own and not the language's, follows from it. The trial's step takes the language's timeout instead (st010 R1.4), so its report has to say whether the difference matters.

<!-- field: non_goals -->
## Non-goals

- The operator's side of the contract, which air-apparent's st062-what-a-runner-relies-on brings, and a change that would make the intake recognise an item it has seen.
- Agents that answer in the same HTTP call, on a request-reply channel. The step uses one-way channels only.
- The specification's `listen` and `emit` (decision 15).
- Stopping an agent whose step timed out.
- The proof before a run that a `switch` covers an agent's states, which is loom-specification's.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A document that calls an agent takes the branch of the terminal state that came back, for a short wait and for one of minutes, with the item and the reply as R3 gives them.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.4](#r14)
- [R3.1](#r31)
- [R3.2](#r32)
- [R4.1](#r41)
- [R5.1](#r51)

<!-- field: tests -->
#### Tests

- a test against a stub agent that records the item and replies later with each of its states, a failed one among them (R1.1, R1.2, R1.4, R3.1, R3.2, R5.1)
- a test that waits five minutes while a second instance starts and ends (R4.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A step that breaks the form is refused before the run.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.5](#r15)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- negative tests, one document for each refusal: a missing argument, a nested expression, a `timeout` around a step, and a step in a `for` and in a backward `then` without a `key` (R1.1, R1.3, R1.5, R2.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A runner that is killed at each point of a step and started again ends with the same result, and the stub got one item in every case but the one R4.4 names.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)

<!-- field: tests -->
#### Tests

- a test that stops the runner before the post, between the post and its record, during the wait, and after the reply, and compares the ids and the number of items (R2.1, R4.2, R4.3, R4.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

A missing reply, a refused item, a second reply, and a reply with an unexpected state each end as R3 to R5 state.

<!-- field: traces -->
#### Traces

- [R2.3](#r23)
- [R3.5](#r35)
- [R4.5](#r45)
- [R4.6](#r46)
- [R5.2](#r52)

<!-- field: tests -->
#### Tests

- a test whose stub never replies, with a `catch` on status 408 and a `retry` around it, and a late reply (R2.3, R4.6)
- a test whose stub refuses the item once and takes it on the retry (R4.5)
- a test with two different replies for one id, an unknown id, a malformed body, and a state file that cannot be written (R3.5)
- a test with a state outside `states` (R5.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

A reply from another root, or unsigned where a key is configured, is refused and leaves the step waiting.

<!-- field: traces -->
#### Traces

- [R3.4](#r34)

<!-- field: tests -->
#### Tests

- tests over a wrong root, a missing header, and a wrong signature (R3.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

An author of an agent and of its workflow can follow the contract from this SRD.

<!-- field: traces -->
#### Traces

- [R3.3](#r33)
- [R4.7](#r47)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)

<!-- field: tests -->
#### Tests

- the two agents of st012, whose machines and channel schemas are read against R3.3, R5.4, and R5.5 (R3.3, R5.4, R5.5)
- owner review (R4.7, R5.3)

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
