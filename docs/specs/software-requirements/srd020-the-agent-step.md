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

Two facts about the agent operator shape it, and the program's trial ran into both. The operator's intake gives each post a random id of its own and reads none from the sender, so the step's id has to travel inside the item, and an item posted twice runs the agent twice (`kind.sh runs deleted`). The operator also runs a failed item again, twice by default, so one item can bring more than one reply, or none (`kind.sh runs limits`).

The contract is therefore built on one rule. A step id has one outcome, which is a reply or a timeout, and the runner records it once. Whatever runs again reads that outcome.

The runner is not built. Where a requirement rests on what ows-rs, the operator, or an agent does, it names the trial's test or run that showed it, as srd019 explains. docs/engineering/eng03-the-ows-rs-trial.md reports them. R6 lists what is still open, under the numbers by which the report names them.

<!-- field: goals -->
## Goals

- G1: An implementer of the runner and an author of an agent can each state from this SRD what an item and a reply hold.
- G2: Both can state what happens to a repeated step, a second reply, a missing reply, and a reply with an unexpected state.
- G3: A restart of the runner sends an item a second time only in the one moment this SRD names.

<!-- req: R1 -->
## R1 - The step

<!-- req: R1.1 -->
### R1.1

A workflow calls an agent with `call: agent`. Its `with` holds `agent`, the agent's root; `channel`, the request channel it listens on; `input`; `states`, the list of every terminal state the agent replies from (R5.2); and `timeout`, the longest the step waits. It may hold `key` (R2.2) and `port` (R1.2). `agent`, `channel`, `states`, `timeout`, and `port` are constants, so they can be checked before a run, and the first four are required.

<!-- req: R1.2 -->
### R1.2

The step names an agent and never an address. On a cluster the runner sends to the host the operator gives a listener, `<agent>-<channel>.<namespace>.svc`, in the runner's own namespace, at the path `/channels/<channel>`. The port is the one the agent's binding listens on, 8080 unless `port` gives another. The trial's runner reached its agents in task mode at these addresses (`kind.sh runs passing`). On one host it sends to the stand-in of srd021. A document therefore runs unchanged in both places.

<!-- req: R1.3 -->
### R1.3

`input` is one expression, or a value without any. A load refuses an expression nested in a value, because an interpreter may hand it on unevaluated. ows-rs evaluates the arguments one level deep (`facts::the_arguments_of_a_function_are_evaluated_one_level_deep`).

<!-- req: R1.4 -->
### R1.4

The step's result is an object with `state`, one of `states`, and `output`, the agent's output as it came. The language's `output` and `export` apply to it as to any task's result.

<!-- req: R1.5 -->
### R1.5

`timeout` is the step's only time limit. A load refuses the language's own `timeout` on an agent step and on a task that holds one, since a wait that is cut from outside would leave the step without an outcome. The trial's step took the language's `timeout`, and when it passed, the wait closed and nothing of the step was kept (`agent_step::a_step_with_no_reply_ends_in_a_timeout_its_catch_receives`). The workflow's own `timeout` stays, and ends the whole instance (srd019).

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

The reply is a JSON object with `id`, copied from the item, `state`, the name of the terminal state the agent's run ends in, and `output`, an object. A channel schema of Loom 2.0 has no form for any JSON value, which mesh-intelligence/loom-specification#82 asks for, so an agent whose output is one value gives it a name. The agent posts it to the runner's reply endpoint, `POST /channels/<channel>`, through the agent's own reply channel. The agent's machine sends it as its last step before that terminal state.

<!-- req: R3.3 -->
### R3.3

An agent sends one reply for each run that comes to a result, whichever it is. It sends the reply again while the endpoint does not take it, within its machine's budget, because the runner may be starting again. In `kind.sh runs missed` a reply fell due while the runners changed places. The post got no answer for 30 seconds, and the agent's machine then sent it again and the runner took it. An agent that sends once would lose it. A run whose budget ends before the reply is taken ends in a terminal state of its own, which says that no reply was sent. A run that ends without a terminal state sends none (R-RUN-001), and neither does an agent that is killed.

<!-- req: R3.4 -->
### R3.4

The endpoint takes a reply only from the agent the item went to. It compares the `Loom-Root` header with the step's `agent` and answers 403 to any other root. When the channel key is configured it also checks the signature, as R-RUN-007 asks of a listener. Agents send the header (`kind.sh runs passing`). The trial's runner logged it and took a reply from any root.

<!-- req: R3.5 -->
### R3.5

The endpoint answers 202 once the reply is in the state file. It answers 400 to a body that is not a reply, 404 to an id no step has, and 503 while the state file cannot be written. A second reply for an id that has an outcome is answered 202 and logged, and changes nothing, so an agent that ran twice still ends well (`agent_step::the_first_reply_is_the_steps_and_a_later_one_changes_nothing`, `kind.sh runs missed`).

<!-- req: R3.6 -->
### R3.6

The application's manifest names the runner as a service, which emits the agents' request channels and consumes their reply channel. An agent's listener refuses an item from a root the manifest does not name as an emitter. The intake has answered 202 by then, so the runner is not told, and the step ends at its time limit (`kind.sh runs limits`). The runner closes a cycle with each agent, so its entry has a `budget` (R-APP-005). It is no agent and has no profile, while R-APP-001 asks each service for a source. Until mesh-intelligence/loom-specification#82 gives a better form, its entry has `planned: true` and a source that does not exist, which agent-kernel takes (trials/ows-rs/agents/application.yaml).

<!-- req: R3.7 -->
### R3.7

On a cluster the runner is an Agent in service mode, in the agents' namespace. Its root is the one of R3.1, and it has a binding that listens on the reply channel. Each agent names that root as the peer of its reply channel. The operator turns a peer into an address only for an Agent of that root which listens on the channel, so a runner deployed in another way gets no reply. An agent whose peer is no such Agent is `Degraded` with the reason `UnresolvedBinding`, and `Ready` all the same (`kind.sh runs limits`).

<!-- req: R4 -->
## R4 - One outcome for each id

<!-- req: R4.1 -->
### R4.1

Before the step posts its item it records the id. When the post is accepted, with any 2xx answer, it records that too, with the time. It then waits for the outcome. The instance's other steps and the other instances go on meanwhile. On ows-rs a function can wait like this for minutes, since it sets a function no limit of its own (`agent_step::a_wait_of_five_minutes_holds`).

<!-- req: R4.2 -->
### R4.2

A step whose id has an outcome gives that outcome and sends nothing. This holds after a restart, when an interrupted task runs again (srd019 R4.4), and inside a `retry`. The steps of a workflow that undoes earlier ones therefore take the same way they took before the restart.

<!-- req: R4.3 -->
### R4.3

A step whose item was accepted and that has no outcome waits for it and sends nothing. A reply that came while the step was not waiting is the outcome it finds. The trial shows what this saves. Its runner keeps no such record, so after a restart it sent the item again and the printer worked twice, although the first Job's reply came to the new runner by itself (`kind.sh runs deleted`).

<!-- req: R4.4 -->
### R4.4

A step whose id is recorded but whose item is not known to have been accepted sends the item. If the runner stopped after the intake took the post and before that was recorded, the agent gets the item a second time and runs twice. This is the one moment in which a restart sends an item twice. The first reply is the outcome.

<!-- req: R4.5 -->
### R4.5

An item that is not accepted is an error and no outcome. The step ends in the specification's error of type `communication`, with the status of the answer, or 500 when there was none. The workflow can catch it (`agent_step::an_item_the_intake_does_not_take_is_an_error_with_its_status`), and a `retry` sends the item again. A post whose answer was lost may have been accepted, and a retry of it is a second item, as in R4.4.

<!-- req: R4.6 -->
### R4.6

A step with no reply when `timeout` has passed, counted from the moment its item was accepted and through any restart, ends in the specification's error of type `timeout`, with status 408. That is its outcome. A reply that comes later is logged and changes nothing, and the agent's work stays done. A workflow that has to undo it does so in the `catch`. Nothing else ends such a step: when an item has used up its attempts, the operator says so on the Agent as long as it keeps the failed Job, and tells the sender nothing (`kind.sh runs limits`).

<!-- req: R4.7 -->
### R4.7

An author sets `timeout` longer than the agent can take, with the operator's own retries counted. How long that is depends on the installation. An attempt ends after ten minutes by default and there are up to three, and whoever installs the operator can set both. Its rig on kind, which the trial used, gives an attempt 30 minutes.

<!-- req: R4.8 -->
### R4.8

A `catch` selects the errors of R4.5, R4.6, and R5.2 by their status and not by their type. An error a function raises reaches the `catch` that names its status (`design::an_error_the_function_raises_reaches_the_catch_that_names_its_status`). Its type has the address of release 1.1.0 of the specification in ows-rs, also in a document of 1.0.3, so a `catch` written to the type of 1.0.3 does not match (`agent_step::a_step_with_no_reply_ends_in_a_timeout_its_catch_receives`).

<!-- req: R5 -->
## R5 - Terminal states are a closed set

<!-- req: R5.1 -->
### R5.1

A terminal state is a result and never an error, also one that means the agent failed at its work. How the agent's work ended is for the workflow's `switch` to act on, and errors are kept for work whose end is unknown.

<!-- req: R5.2 -->
### R5.2

`states` names every terminal state the agent replies from, which are those with the `run_status` succeeded (R5.4). A state for a run that sent no reply is not among them, since the workflow sees that run as a missing reply (R4.6). A reply with a state outside it is taken, and the step ends in the specification's error of type `validation`, with status 400, which is its outcome. The set the workflow was written for and the agent that answered do not agree, and no branch of the workflow was meant for that state.

<!-- req: R5.3 -->
### R5.3

The `switch` after a step has a case for each of `states`. Whether it does, and whether `states` are the ones the machine replies from, is a check before a run that loom-specification's st012-a-switch-covers-an-agents-endings adds to the language, since only a reader of both documents can make it. Until then the default case that srd019 R2.4 requires is where a forgotten state ends, and its author raises an error there.

<!-- req: R5.4 -->
### R5.4

An agent that answers a workflow gives every terminal state it replies from the `run_status` succeeded, also one the workflow reads as a failure. The status tells the operator whether the item was answered, and the state's name tells the workflow how. An agent's process that ends in a failed state exits non-zero (R-RUN-003), and the operator then runs the item again although the workflow has the reply and may have undone its steps. A failed status is for a run that sent no reply. The trial's two agents are written this way (trials/ows-rs/agents), and each had one Job for an item (`kind.sh runs passing`).

<!-- req: R5.5 -->
### R5.5

The reply channel's schema gives `state` as an enumeration of the same states. The agent's own processor then refuses, before a run, a machine that could send another one (R-TOOL-002, R-TOOL-003).

<!-- req: R6 -->
## R6 - What the trial left open

<!-- req: R6.2 -->
### R6.2

Open. The runner is assumed to be able to write each step's pointer into its `with` before it hands the document over (R2.1). In the trial the document named its steps itself. It shows that ows-rs passes such a constant on unchanged (`kind.sh runs passing`), and that a function is not told its task (`facts::the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task`).

<!-- req: R6.4 -->
### R6.4

Open. The address of R1.2 is assumed to be right for an agent in service mode too. The trial's agents were in task mode. No agent in service mode was a step.

<!-- req: R6.8 -->
### R6.8

Open. An agent that ends in a failed state is assumed to be run again after its reply (R5.4), which is why its states succeed. The trial saw the attempts of a Job whose agent refused its item, three of them (`kind.sh runs limits`), and no failed state after a reply.

<!-- req: R6.9 -->
### R6.9

Open. Items are assumed to be small. The intake refuses one over its limit, 1 MiB by default, with 413, and keeps each in a ConfigMap. A larger input would travel by reference, which no document here states. Read in the operator at 7b66333cb.

<!-- req: R6.11 -->
### R6.11

Open. A step in a loop, with the `key` that tells its turns apart (R2.2), was not run.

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

- a test against a stub agent that records the item and replies later with each of its states, one that the workflow reads as a failure among them, on the default port and on another (R1.1, R1.2, R1.4, R3.1, R3.2, R5.1)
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
- [R4.8](#r48)
- [R5.2](#r52)

<!-- field: tests -->
#### Tests

- a test whose stub never replies, with a `catch` on status 408 and a `retry` around it, and a late reply (R2.3, R4.6, R4.8)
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
- [R3.6](#r36)
- [R3.7](#r37)
- [R4.7](#r47)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)

<!-- field: tests -->
#### Tests

- the trial's two agents (trials/ows-rs/agents), whose machines and channel schemas are read against R3.3, R5.4, and R5.5 (R3.3, R5.4, R5.5)
- the trial's manifest and the Agent of its runner, read against R3.6 and R3.7, and a run on kind with the runner's own (R3.6, R3.7)
- owner review (R4.7, R5.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

What the trial left open is listed.

<!-- field: traces -->
#### Traces

- [R6.2](#r62)
- [R6.4](#r64)
- [R6.8](#r68)
- [R6.9](#r69)
- [R6.11](#r611)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md (R6.2 to R6.11)

<!-- field: applicability -->
#### Applicability

local
