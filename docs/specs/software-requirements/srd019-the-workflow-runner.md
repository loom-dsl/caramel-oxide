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

The interpreter behind the runner is ows-rs, which the owner chose on 2026-12-03 after the program's trial of it (decision 14). Several requirements hold the runner to more than ows-rs does. Each says what the runner promises, whichever interpreter runs the document.

The runner is not built. Where a requirement rests on what ows-rs or the agent operator does, it names the trial's test or run that showed it. `facts::name` is a test in trials/ows-rs/tests/facts.rs, and the other test files are named the same way. `kind.sh runs deleted` is a run on a cluster, which trials/ows-rs/README.md describes. docs/engineering/eng03-the-ows-rs-trial.md reports them all, at ows-rs 3e62718 and the operator 7b66333cb. R6 lists what is still open. Its items keep the numbers by which the report names them, so a number that is missing there held.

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

`caramel workflow serve --state <file> --listen <address> <document>...` is the service, the same binary in the same cluster as the agents. On a cluster the operator starts it, with flags of its own (R1.7). It loads every document at its start and does not start when it refuses one. No two of them may have the same namespace and name. It stays up until it is stopped, and holds several instances at once, of one document or of several. There is no limit on their number. The trial held two on a cluster (`kind.sh runs concurrent`), and 1,000 in one process against a stub agent (`design::a_thousand_instances_wait_for_an_agent_at_once`). More were not tried.

<!-- req: R1.4 -->
### R1.4

The service's HTTP surface is three operations and a health route, with JSON bodies, all on the one address `--listen` names. `POST /workflows/<namespace>/<name>/instances` starts an instance with the body as its input, and answers 202 with `{"instance": "<id>"}` once the state file holds the instance, or 404 for an unknown document. `GET /instances/<id>` reads its result, and answers 200 with `instance`, `status`, and `output` or `error` (R1.6), or 404 for an unknown id. `POST /channels/<channel>` receives an agent's reply, as srd020 states.

<!-- req: R1.5 -->
### R1.5

`GET /api/lifecycle/health` answers 200 while the service can write its state file, and 503 otherwise. It is the path the agent operator probes on a service agent.

<!-- req: R1.6 -->
### R1.6

An instance's `status` is `running`, `completed`, or `failed`. A completed one has `output`, the workflow's output. A failed one has `error`, the specification's error object, with status 408 when the workflow's `timeout` ended it. The status and the output are the runner's own record and not the interpreter's. ows-rs leaves an instance that was cancelled, or that ran out of time, recorded as running (`facts::a_late_run_stays_recorded_as_running_and_resumes_without_its_timeout`), and keeps no output (`facts::a_finished_run_keeps_no_output_in_the_store`).

<!-- req: R1.7 -->
### R1.7

The operator starts the service with the flags it gives every engine in service mode, and the service takes them. `--profile <document>` is a document, and `--channel-listen <address>` stands for `--listen`. `--root` names the runner's root (srd020 R3.1). It takes `--directory`, `--application`, `--bindings`, and the telemetry flags, and does nothing with them. The operator passes no command, so the runner's image has `caramel workflow serve` as its entry point. What the operator has no flag for comes from the Agent's `env`: `CARAMEL_WORKFLOW_STATE` for `--state`, `CARAMEL_WORKFLOW_KEEP` for `--keep`, `CARAMEL_WORKFLOW_ALLOW_HOST` for `--allow-host` (srd021 R1.4), and `CARAMEL_WORKFLOW_DOCUMENTS` for more documents, the last two with commas between the values. A flag wins over its variable. The operator makes one Service for the reply channel, and callers and agents both use it. The trial's runner was deployed this way (`kind.sh runs`, trials/ows-rs/kind/runner.yaml).

<!-- req: R2 -->
## R2 - The language

<!-- req: R2.1 -->
### R2.1

The runner accepts documents whose `document.dsl` is exactly `1.0.3`. Any other version is refused, a later one too, until an issue here raises the version. ows-rs takes every version that starts with `1.` (`design::another_version_and_a_misspelt_field_are_taken`), so this check is the runner's own.

<!-- req: R2.2 -->
### R2.2

The document is checked against the specification's published JSON Schema of that version before the interpreter sees it. The schema closes the objects below the root of the document, so a misspelt field in one of them is refused and not dropped, as ows-rs does with it (the same test). It does not close the root itself, at 1.0.3 and at 1.1.0, so a misspelt `timeout` there passes, and the runner refuses a key at the root that the specification does not name. The schema lets three more things through that the runner refuses itself: a `then` that is none of `continue`, `exit`, and `end` and names no task of its own list, two tasks of one list with one name, and a `switch` with two default cases. These were run against both versions of the schema on 2026-12-04, with its look-ahead patterns left out (loom-specification's eng01-loom-3-0-survey). The trial's four documents, which ows-rs ran, are valid against that schema. This was checked once by hand.

<!-- req: R2.3 -->
### R2.3

Of the language's tasks the runner accepts `call`, `do`, `for`, `raise`, `set`, `switch`, `try`, and `wait`. A `call` names `agent` (srd020) or `http` (srd021). It refuses every other task and call, and `schedule`, extensions, catalogs, and secrets. `listen` and `emit` are refused because the agent step replaces them (decision 15). `fork` is refused until a story needs it. `run` is refused in all its forms. A workflow that `run` starts would have an id and a record of its own, so a parent that runs again after a restart would start a second one. Where one workflow needs another, an agent's tool starts it (srd022).

<!-- req: R2.4 -->
### R2.4

A `switch` must have a default case, the one with no `when`. When no case matches, a `switch` follows its own `then`, which is the next task unless it says otherwise, so a forgotten case would look like work that went well. The specification's text does not say so, and its conformance kit does (ctk/features/switch.feature, "Switch task with implicit default case", read at v1.0.3 and v1.1.0 on 2026-12-04). ows-rs does the same (`design::a_switch_in_which_no_case_matches_goes_on_to_the_next_task`). An author who expects no other case raises an error in the default.

<!-- req: R2.5 -->
### R2.5

An expression that reads `$workflow.input` or `$workflow.startedAt` is refused, because they do not hold across a restart (R4.4). In a resumed instance ows-rs gives a null for the first (`facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input`) and the time of the resume for the second (`design::a_resumed_run_has_a_new_start_time`). An author exports what later tasks need into `$context` in the first task.

<!-- req: R2.6 -->
### R2.6

A refusal names the document, the JSON pointer of the node, and the reason, and a load reports every refusal it finds.

<!-- req: R2.7 -->
### R2.7

Expressions are jq, as the language asks of every runtime. A document whose `evaluate` names another language is refused. The runner gives the interpreter its own evaluator, which is jaq, an implementation of jq in Rust. The evaluator in ows-rs knows a part of jq, and it takes `..` as `.` without an error (`facts::the_expressions_are_a_part_of_jq`). ows-rs accepts another one from its embedder (`design::jaq_can_take_the_place_of_the_expressions`).

<!-- req: R3 -->
## R3 - An instance's state

<!-- req: R3.1 -->
### R3.1

The runner keeps its state in one SQLite file, the one `--state` names. In a cluster it is on a volume that outlives the pod. The file holds for each instance its id, the text of its document, its input, its status, its output or error, its start time, the interpreter's last checkpoint, and the record of its agent steps (srd020).

<!-- req: R3.2 -->
### R3.2

The runner makes the instance's id, a random UUID, before it starts the instance. The same id names the instance to a caller, in the state file, to the interpreter, and to the document as `$workflow.id`. ows-rs takes the id from its embedder (R5.3).

<!-- req: R3.3 -->
### R3.3

An instance is in the state file before its first task runs and before the service answers 202. Its output or error is there before anyone is told that it ended.

<!-- req: R3.4 -->
### R3.4

A write that fails ends the instance with an error of the specification's type `runtime`, and no later task of it runs. If the error cannot be written either, the service answers `failed` for the instance as long as it runs, and a later start resumes the instance from the last state that was written. The service's health route answers 503 until a write succeeds. ows-rs goes on when a checkpoint is not written, and only the runner's store sees the failure (`facts::a_run_goes_on_when_its_checkpoints_are_not_written`), so the runner ends the instance as in R4.6. The trial showed each half and did not join them.

<!-- req: R3.5 -->
### R3.5

One runner uses a state file at a time. It holds a lock on the file. Another one that starts waits for the lock, resumes nothing and answers no request while it waits, since a replaced pod may still be ending. The lock goes with the process that held it. The trial's runner locked a file beside its store, and on kind the new pod had the store half a second after the old one was asked to end (`service::one_service_at_a_time_has_the_store`, `kind.sh runs deleted`). An update of the runner's Agent does not complete today, because the operator keeps the old pod until the new one is ready, and the new one waits for the lock (`kind.sh runs limits`, mesh-intelligence/air-apparent#1038). Until that is mended, the old pod is deleted by hand.

<!-- req: R3.6 -->
### R3.6

The service removes an instance that ended more than seven days ago. `--keep <days>` sets another number.

<!-- req: R4 -->
## R4 - Resuming

<!-- req: R4.1 -->
### R4.1

When the service starts, it resumes every instance in its state file whose status is `running`. It does so after it has begun to take replies, so no reply is lost. An instance that ended, also by its timeout, is never resumed. The service answers for each instance under the id it gave before the restart. On kind, a runner whose pod was deleted during a step did so (`kind.sh runs deleted`).

<!-- req: R4.2 -->
### R4.2

When the command is given a state file that holds an unfinished instance of the same document, it resumes that instance and starts no new one. An input is then a usage error, so none is silently dropped.

<!-- req: R4.3 -->
### R4.3

An instance is resumed with the text of the document it started with, also when the service was given a newer one. New instances use the newer one.

<!-- req: R4.4 -->
### R4.4

A resumed instance goes on at the first top-level task that had not finished, with that task's input and with `$context` as they were. A task inside a top-level task is not a point to resume at. When a `try` at the top level is interrupted, all its steps run again in order. This is what the checkpoints of ows-rs give (`facts::a_checkpoint_falls_only_after_a_task_of_the_top_level`, `one_host::a_run_killed_between_two_tasks_does_not_repeat_the_one_that_finished`, `one_host::a_run_killed_inside_a_task_repeats_that_task_and_no_other`).

<!-- req: R4.5 -->
### R4.5

What runs again is safe in these cases. An agent step that already has an outcome gives that outcome and sends nothing (srd020). The create and delete calls of srd021 may be repeated. Any other `http` call is sent again, and a `wait` starts over. An author puts an `http` call that must not be repeated in a top-level task of its own, which narrows the window and does not close it.

<!-- req: R4.6 -->
### R4.6

A workflow's `timeout` counts from the instance's first start, restarts included. The runner applies it with a timer of its own, also to a resumed instance. It ends the instance by dropping its run, after which no later task of it runs, and writes the end itself (`design::a_timer_of_the_runners_ends_a_resumed_run`). The interpreter gets the document without the workflow's `timeout`. ows-rs does not apply it to a resumed instance as a whole, and gives it to each task that has none of its own (`facts::a_late_run_stays_recorded_as_running_and_resumes_without_its_timeout`), where a `catch` could take it for the task's.

<!-- req: R5 -->
## R5 - The interpreter's boundary

<!-- req: R5.1 -->
### R5.1

The runner drives the interpreter only through the interface docs/ARCHITECTURE.md states (decision 14). One module implements it for ows-rs, which is a dependency of the runner's crate alone, unchanged and pinned at a commit.

<!-- req: R5.2 -->
### R5.2

The interpreter gets no network, process, or file access of its own. A document reaches the outside only through the functions the runner registers. ows-rs refuses a call of its own until its policy allows the network (`facts::http_is_refused_until_the_policy_allows_network_scheme_and_host`), and the runner leaves that policy closed. A function the runner registers is not under it (`design::a_function_of_the_runners_takes_the_place_of_http`).

<!-- req: R5.3 -->
### R5.3

The module for ows-rs keeps one runtime for all instances, since one that is dropped is never freed (`facts::a_dropped_runtime_is_never_freed`). It sets the runtime's id generator to the instance's id before it starts an instance, and starts one at a time, so the handle, the stored record, and `$workflow.id` have the runner's id (`design::an_instance_can_have_the_id_the_runner_chose`). It empties the runtime's list of the tasks that ran, which otherwise grows as long as the service is up (`facts::the_log_of_task_names_grows_until_it_is_taken`).

<!-- req: R6 -->
## R6 - What the trial left open

<!-- req: R6.6 -->
### R6.6

Open. The paths of R1.4 with a document's namespace and name were not run, nor was a service with more than one document, which the operator's flags do not give (R1.7). The trial's service had one document. Its callers on kind got a 202 and then read the result by polling, and that suited them (`kind.sh runs passing`).

<!-- req: R6.9 -->
### R6.9

Open. A lock on a file on a network volume is assumed to go when its pod dies, and to keep a second pod out while the first is ending (R3.5). The trial had a volume of kind's one node.

<!-- req: R6.10 -->
### R6.10

Open. Seven days is a guess at how long a caller may come back for a result (R3.6). The trial did not try it.

<!-- req: R6.11 -->
### R6.11

Open. jaq is assumed to give what jq gives for each expression a document uses (R2.7). The trial tried a recursive descent, `?`, `as`, a slice, `reduce`, `any`, and a regular expression. Its adapter takes a string that is one expression, and no text with an expression inside it.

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

`caramel workflow run` runs a document to its end on one host with its expressions evaluated as jq does, prints its output or its error alone, and exits by R1.2 for an instance that completed, failed, ran out of time, or never ran.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R2.7](#r27)
- [R5.2](#r52)

<!-- field: tests -->
#### Tests

- CLI tests over a passing document, one that raises, one whose `timeout` passes, and a refused one, asserting standard output and the exit code (R1.1, R1.2)
- a CLI test with the input as an argument, from a file, from standard input, given twice, and absent (R1.1)
- a test whose document calls a function the runner does not register (R5.2)
- a test over a document with a recursive descent, a slice, `reduce`, and a regular expression, and text with an expression inside it, compared with what jq 1.6 gives (R2.7)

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
- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- an HTTP test that starts two instances with different inputs, reads both until they end, and compares the outputs (R1.3, R1.4, R1.6)
- HTTP tests over an unknown document, an unknown instance, and the health route (R1.4, R1.5)
- a start with two documents of one namespace and name (R1.3)
- a start with the operator's flags and the four variables, and one on kind as an Agent in service mode (R1.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A document of another version, with an unknown field, also at its root, with a `then` that names no task, with one name for two tasks of a list, with a refused task, with a `switch` that has no default or two, with a refused expression, or with another expression language is refused with the place of each fault, and nothing of it runs.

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

- negative tests, one document for each refusal, asserting the pointer and the reason (R2.1 to R2.5, R2.7)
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
- a test whose workflow `timeout` passes while the runner is down, and one where it passes in a step whose `catch` names status 408, asserting the instance ended (R4.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

No type of ows-rs appears outside its one module, and that module keeps one runtime for all instances.

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.3](#r53)

<!-- field: tests -->
#### Tests

- a search of the runner's crate for the name of the ows crates, and cargo tree over the workspace (R5.1)
- a test that starts many instances at once, asserting each one's id and that the list of tasks is empty when they have ended (R5.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

What the trial left open is listed.

<!-- field: traces -->
#### Traces

- [R6.6](#r66)
- [R6.9](#r69)
- [R6.10](#r610)
- [R6.11](#r611)

<!-- field: tests -->
#### Tests

- owner review, and a read against docs/engineering/eng03-the-ows-rs-trial.md (R6.6 to R6.11)

<!-- field: applicability -->
#### Applicability

local
