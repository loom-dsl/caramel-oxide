---
id: eng03-the-ows-rs-trial
title: "The ows-rs Trial: What Was Run, and Which Interpreter to Use"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: introduction -->
## Introduction

The program wants to run workflow documents of the Open Workflow Specification across Loom agents (docs/ARCHITECTURE.md, decision 13). Decision 14 puts the interpreter behind an interface of the program's own and names ows-rs as the first one, subject to a trial. This is the report of that trial, tpm's ep003-ows-rs-trial, which st009 to st012 ran on 2026-12-02 and 2026-12-03.

The trial worked. One workflow document, run by ows-rs with its source unchanged, created two Loom 2.0 agents on a kind cluster through the agent operator, moved a request from the first to the second, and deleted both. The function that waits for an agent held its wait for five minutes. Had it not, the trial would have stopped there, because the design rests on it.

We recommend that the program depends on ows-rs, unchanged and pinned, with checks of the runner's own in front of it. If it has to be replaced one day, we recommend an interpreter of our own and not a fork. The owner chose on 2026-12-03 to depend on ows-rs as recommended, on the condition that the code we compile is read first or is built only in a container (decision 14).

How to read the evidence:

- `facts::name` is a test in trials/ows-rs/tests/facts.rs, and the other test files are named the same way. `trials/ows-rs/trial.sh test` runs them all.
- `kind.sh runs deleted` is a run on the cluster. trials/ows-rs/README.md says how to repeat each.
- A claim that rests on reading alone says so.

ows-rs is github.com/dinosath/ows-rs at 3e62718bb250fe4b34f944f6337f385daf74bc5c throughout. The operator is air-apparent's at 7b66333cb, on Kubernetes 1.36.1.

<!-- section: the-recommendation -->
## The recommendation

**Depend on ows-rs.** There are three reasons.

1. Everything the design asks of an interpreter works from outside it. The runner gives ows-rs the functions, the store, the ids, the expressions, and the secrets, and no line of its source had to change. The table below names the test for each.
2. Each fault we found can be handled from outside. The runner refuses the document, or does the work itself, or the author writes the document in a way that avoids the fault. No fault needs a fork.
3. Leaving it later is cheap. It sits in one module, and the replacement has a size we can name.

| What the design asks | Shown by |
| --- | --- |
| An agent step is a registered function that waits as long as the agent works | 300.17 seconds, with five other instances meanwhile: `agent_step::a_wait_of_five_minutes_holds` |
| An instance resumes after its runner is killed | `one_host::a_run_killed_between_two_tasks_does_not_repeat_the_one_that_finished`, `kind.sh runs deleted` |
| An instance has the id the runner chose | `design::an_instance_can_have_the_id_the_runner_chose` |
| A timer of the runner's ends an instance, a resumed one too | `design::a_timer_of_the_runners_ends_a_resumed_run` |
| The runner's own `http` takes the place of the interpreter's | `design::a_function_of_the_runners_takes_the_place_of_http` |
| One process holds many instances | 1,000 at once: `design::a_thousand_instances_wait_for_an_agent_at_once` |
| Two instances on a cluster each get their own reply | `kind.sh runs concurrent` |

<!-- section: what-the-dependency-asks -->
## What the dependency asks of us

- **The runner checks each document before ows-rs sees it.** ows-rs accepts a misspelt field and runs the document without it, and it goes on when no case of a `switch` matches (`design::another_version_and_a_misspelt_field_are_taken`, `design::a_switch_in_which_no_case_matches_goes_on_to_the_next_task`). srd019 R2 has these checks already.
- **The runner brings its own expressions.** The ones in ows-rs are a part of jq, and `..` gives a wrong answer without an error (`facts::the_expressions_are_a_part_of_jq`). jaq, an implementation of jq in Rust, takes their place through an interface ows-rs offers (`design::jaq_can_take_the_place_of_the_expressions`). Without this, the program would document a dialect of jq.
- **The runner keeps the record.** ows-rs leaves a cancelled or late run recorded as running, and it stores no output (`facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input`, `facts::a_finished_run_keeps_no_output_in_the_store`). srd019 R1.6 and R3 already make the status and the output the runner's own.
- **The program is its maintainer in practice.** The project has one author, 32 commits, no release, no known user, and no commit since 2026-10-28, all read on GitHub on 2026-12-03. A fault we find is ours to work around. We move the pin only after the trial's tests pass at the new commit.
- **Outside code gets the runner's rights.** The runner may create any Agent in its namespace, which is the right to run any image there. The trial built and ran ows-rs only in a container without credentials. As a crate of this repository's workspace it would be built by `cargo xtask ci` on a machine that holds them. Before that, someone has to read the 9,400 lines of ows-rs that would be compiled, or the gate has to build in a container too. ows-rs also brings about 130 packages of other authors. ows-rs forbids unsafe code in its workspace and has no build script of its own. Both are read.
- **Its packages have to be kept current by us.** On 2026-12-03 the OSV database had advisories for 11 packages of the trial's lock file, which holds the versions ows-rs was published with. Newer versions that ows-rs accepts mend eight of them, and the trial's tests pass on those versions. Three are left: the SQLite of ows-rs's own store, which the runner would replace with a store on a newer one, and `chrono` and `unsafe-libyaml`, which nobody maintains. We looked this up and tried it once by hand, and the trial's lock file is unchanged. `cargo xtask ci` skips its check of advisories where `cargo-audit` is not installed, as on the machine of the trial.
- **The dependency is by git.** ows-rs is not on crates.io, where `ows` and `ows-core` are other projects. It takes its document model from a second git repository, the specification's Rust SDK at a commit. A crate that depends on it cannot be published on crates.io. The program's crates are not published there today.

<!-- section: what-would-change-the-answer -->
## What would change the answer

Any of these should lead to our own interpreter, behind the same interface:

- a wrong result inside ows-rs that the runner can neither refuse nor replace from outside
- a need for a checkpoint inside a top-level task, which ows-rs cannot give
- a security fault in it that its author does not mend
- a decision that the runner's crate is published on crates.io, or that no outside code of one author may hold the runner's rights
- a later version of the language, when ows-rs does not follow it

The second is the likeliest. srd020 keeps it away, because a step that runs again finds its outcome and sends nothing (R4.2).

<!-- section: the-other-two-choices -->
## What the other two would cost

The sizes are lines of Rust without tests, comments, and blank lines, counted at the pinned commit. Each estimate says so. Nobody built a prototype of either choice.

| | Depend | Fork | Write our own |
| --- | --- | --- | --- |
| Code the program owns | the runner's module for ows-rs; the trial's whole runner is 848 lines with its service and its function `agent` | that, and all 9,987 lines of ows-rs, of which the runner uses about a third | that, and 2,000 to 2,500 lines, an estimate |
| What it gives | it works today | checkpoints inside a task, a record that is right, errors with the addresses of 1.0.3 | the same, and a load that refuses what it does not know |
| What it costs | the checks above, and living with checkpoints at the top level | every later change of ows-rs is merged by hand or given up | the language's own traps have to be got right a second time, and its tests written |
| What it depends on | one author | nobody, after the first change | jaq, and nobody else |

**A fork is the worst of the three.** What we would change lies in ows-rs's compile.rs, engine.rs, ir.rs, runtime.rs, and tasks.rs, 3,416 lines together, where each fault sits in how the parts meet. The other two thirds would come along unused: gRPC, OpenAPI, three stores, an event bus, a scheduler, and an expression language we replace. Nobody else uses the project, so a fork would share its work with no one. The licence, MIT, allows it.

**Our own interpreter is the fallback and is smaller than it looks.** srd019 accepts eight of the language's twelve tasks (`call`, `do`, `for`, `raise`, `set`, `switch`, `try`, `wait`) and two calls, both functions of the runner's. In ows-rs the same work for all twelve tasks is the 3,416 lines above and 517 for reading a document. With eight tasks, jaq for the expressions, and no event bus, we estimate 2,000 to 2,500 lines besides tests. The hard part is the order of `input`, `output`, `export`, `if`, and `then` around a task, and of `retry` inside a `try`. ows-rs had that order right in the documents we ran. The trial's documents and tests would serve as the first tests of a replacement.

We do not recommend starting there. The trial found no fault that needs a replacement today, and the engine of caramel-oxide is not built yet.

<!-- section: what-was-run -->
## What was run

The runner of the trial is trials/ows-rs, a crate outside this repository's workspace. It has a command for one host and a service, and it embeds ows-rs as a library.

```mermaid
sequenceDiagram
    participant C as Caller
    participant R as Runner (ows-rs inside)
    participant K as Kubernetes API
    participant O as Operator's intake
    participant D as Drafter (a Job)
    participant P as Printer (a Job)
    C->>R: POST /instances
    R-->>C: 202 and the instance's id
    R->>K: create both Agents, read them until Ready
    R->>O: the draft's item, with the step's id
    O-->>R: 202
    O->>D: starts a Job with the item
    D->>R: reply: the id, "Drafted", the text
    R->>O: the print's item
    O->>P: starts a Job with the item
    P->>R: reply: the id, "Printed", the output
    R->>K: delete both Agents
    C->>R: GET /instances/id
    R-->>C: completed, and the output
```

| Run | What it showed |
| --- | --- |
| `trial.sh test` | 56 tests of the runner and of ows-rs pass, in a container without network or credentials |
| `trial.sh long-wait` | a wait of 300.17 seconds inside the registered function |
| `trial.sh verify` | ows-rs is the published commit with no file changed, and a planted credential stops the container |
| `kind.sh lifecycle` | a document alone creates an Agent, waits until it is Ready, and deletes it, also after a `catch` |
| `kind.sh runs passing` | the request went through both agents in about five seconds, two of them the printer's work |
| `kind.sh runs failing` | the printer jammed, the first agent withdrew its draft, and both agents were deleted |
| `kind.sh runs concurrent` | two requests were in flight at once, and each ended with its own text |
| `kind.sh runs deleted`, `missed` | the runner's pod was deleted during the second step, below |
| `kind.sh runs limits` | what the operator does not do for a runner, below |

ep003 R4.3 puts the undo into the `catch`, and the trial's document does not. Its `catch` turns the failure into data, and a `switch` after it goes to the undo, a task of the top level. The reason is the checkpoint: one `try` around both steps would draft and print again after a restart.

**The operator deployed the runner as an Agent** in service mode, and no Deployment of our own was needed (trials/ows-rs/kind/runner.yaml). It had to be one. An agent names the peer it replies to by its root, and the operator turns that into an address only for an Agent of that root which listens on the channel. In `kind.sh runs limits`, an agent whose peer is no Agent was `Degraded` with `UnresolvedBinding`.

The trial did not reach these, and they stay open:

- a stand-in for the operator on one host
- a runner on a network volume
- a workflow as an agent's tool
- an agent in service mode as a step
- a step inside a loop
- a document that takes longer than an hour on a cluster that refuses old tokens

<!-- section: a-restart -->
## A restart in the middle of a step

`kind.sh runs deleted` deletes the runner's pod while the printer works on a print of 20 seconds. The evidence is the run's restart.txt and timeline.txt.

1. The new runner resumed the instance half a second after the old one was asked to end. It went on at the print and did not draft again.
2. It sent the print's item again, with the same id. The intake keeps no track of ids, so the operator made a second Job, and the printer's tool ran twice. **The drafter ran once and the printer twice.**
3. The first Job finished its print and sent its reply to the new runner, which took it for the step. The instance ended under the id the caller had.
4. The document then deleted its agents, and with them the second Job, in the middle of its print.

In `kind.sh runs missed` the print was short, and its reply fell due while the runners changed places. That post got no answer for 30 seconds, most likely because it went to the pod that had just gone. The agent's machine then sent it again and got its 202. The second Job's reply had ended the step by then, so the late one changed nothing.

Two things follow for srd020:

- The second Job was not needed. The first one's reply reached the new runner on its own. A runner that had recorded "accepted" for the item, and then waited, would have had one Job. That is srd020 R4.3.
- An agent has to send its reply again when nobody answers. The reply would otherwise have been lost for a runner that only waits (srd020 R3.3).

<!-- section: the-operator-and-agent-kernel -->
## The operator and agent-kernel

**Neither had to change.** The trial ran on the operator and the engine as they were at 7b66333cb. One issue came of it:

- [mesh-intelligence/air-apparent#1038](https://github.com/mesh-intelligence/air-apparent/issues/1038): an update of a service Agent that holds a claim never completes. The operator starts the new pod before it ends the old one, and the new one waits for the lock on the store. Deleting the pod works (`kind.sh runs limits`).

air-apparent's st062-what-a-runner-relies-on lists six facts as read and not run. All six held:

| st062's fact | Seen in |
| --- | --- |
| The chart gives nobody the right to create or delete an Agent | the trial grants it itself, for `create`, `get`, and `delete` in one namespace: kind/account.yaml, `kind.sh lifecycle` |
| A task Agent is Ready when its intake takes items, before anything of it has run | `kind.sh lifecycle`: reason `IntakeServing`, with no pod and no Job |
| An item posted twice becomes two Jobs | `kind.sh runs deleted` |
| A Job that fails is run again, twice by default | `kind.sh runs limits`: three attempts |
| A reply to a root that has no Agent is an unresolved binding, and the sender stays Ready | `kind.sh runs limits` |
| A second Agent of a root that listens on the same channel gets no Service | `kind.sh runs limits`: `ReconcileFailed` |

That document should also say the following. Each is what the operator did, and whether it promises it is for its owner to say.

- The intake answers 202 to an item whose sender the agent then refuses with 403. The sender is never told (`kind.sh runs limits`).
- When a Job has used up its attempts, the Agent is `Degraded` with `JobsExhausted` for about a minute and stays Ready. The sender is told nothing (`kind.sh runs limits`).
- Deleting an Agent ends its Jobs, one that has just replied too (`kind.sh runs deleted`).
- An Agent takes one package of kind `agent` and no more. The runner's package holds a copy of the manifest for that reason. This came up when the trial was built, and no run repeats it.
- A service that is no Loom agent can be deployed as an Agent when it takes the engine's flags, serves the health path, and has an image whose entry point needs no command (`kind.sh runs`).

If the intake knew an item's id and took the same one once, a restart would cost no second Job, whatever the runner does. We ask for nothing here, because srd020 R4 closes all but a small window from the runner's side.

Loom 2.0 was enough for the two agents. Two things in it fit a workflow badly, and st019 decides whether they become issues in loom-specification:

- The runner is no agent and has no profile, but R-APP-001 asks each service for a source. The trial's manifest declares it `planned: true`, with a source that does not exist (trials/ows-rs/agents/application.yaml). agent-kernel accepts this. It says something untrue.
- A channel's schema cannot say "any JSON value", so an agent's output is an object.

<!-- section: worked-around -->
## What was worked around, and where

ows-rs is unchanged, so each of these is in the trial's own code or in its documents.

| What ows-rs does | What the trial does | Where | Shown by |
| --- | --- | --- | --- |
| Gives the caller one id and records another | learns the recorded id from the store; a chosen id is better | src/store.rs, src/runner.rs | `facts::the_handle_and_the_record_have_different_ids` |
| Leaves a late or cancelled run recorded as running | writes the end itself | `close` in src/runner.rs | `facts::a_late_run_stays_recorded_as_running_and_resumes_without_its_timeout` |
| Keeps no output | stores it as an event of the trial's own | src/runner.rs | `facts::a_finished_run_keeps_no_output_in_the_store` |
| Has no guard against two runners on one store | locks a file beside the store | `hold` in src/runner.rs | `service::one_service_at_a_time_has_the_store` |
| Never frees a runtime, and keeps a growing list of task names | one runtime for all, and empties the list | src/runner.rs | `facts::a_dropped_runtime_is_never_freed`, `facts::the_log_of_task_names_grows_until_it_is_taken` |
| Its HTTP client takes no certificate authority | a cargo feature of the client, and `SSL_CERT_FILE` in the pod | Cargo.toml, kind/runner.yaml | `lifecycle::the_apis_certificate_is_checked_and_the_token_is_asked_for` |
| Does not tell a function which task called it | the document names the step | documents/two-agents.yaml | `facts::the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task` |
| Evaluates arguments one level deep | `input` is one expression | the documents | `facts::the_arguments_of_a_function_are_evaluated_one_level_deep` |
| Raises errors with the type addresses of 1.1.0 | each `catch` selects by status | the documents | `agent_step::a_step_with_no_reply_ends_in_a_timeout_its_catch_receives` |
| Ends a task well when its retries are used up | each such `catch` raises | the documents | `facts::a_retry_whose_count_is_spent_ends_well_unless_the_catch_raises` |
| Writes a checkpoint at the top level only | each agent step and the undo is a task of the top level | documents/two-agents.yaml | `facts::a_checkpoint_falls_only_after_a_task_of_the_top_level` |
| Loses `$workflow.input` on a resume | the documents read `$context` | the documents | `facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input` |

The document of the two agents is 222 lines long, and more of them create, await, and delete the agents than send them work. That is the language and not ows-rs.

<!-- section: read-and-run -->
## Facts that turned out otherwise than read

st009 to st012 list what was read before it was run. Most of it held, and trials/ows-rs/NOTES.md has each one. These did not hold as written:

| As read | As run |
| --- | --- |
| A resumed run has no workflow timeout (st009) | The run as a whole has none. Each task without a timeout of its own gets the workflow's, so a resumed run of n tasks may take n times the limit. |
| A run that its timeout ended can stay recorded as running (st009) | Only when the limit falls in a later task than the first. |
| The HTTP client trusts the compiled-in authorities and takes no other (st011) | A cargo feature of the same client adds the host's. Neither a proxy nor a change was needed. |
| The service account's token is read once, when a run starts (st011) | It is read again when a run resumes. kind's tokens are also accepted for a year, so a run of more than an hour goes on there. |
| A retry needs a count (st011) | It does. A retry whose count is used up also ends the task well, with the task's input as its output. |
| The operator asks for at least one package (st012) | It also refuses a second one of kind `agent`. |
| A replacement pod starts while the old one ends, so two runners can hold one store (st012) | With a lock they cannot. The same lock makes an update of the Agent hang, which nobody had read. |
| An instance needs a runtime of its own to have a chosen id (srd019 R6.1) | One runtime does it for all, and a runtime for each would never be freed. |

<!-- section: amendments -->
## Amendments for ep004's documents

The next five sections list them by document and item, and st019-amended-from-the-trial makes them. What the operator's own document, air-apparent's st062, should say is in the section on the operator above. "Held" means that the item leaves the document's list and its requirement names the test or the run. "Open" means that the trial did not reach it.

<!-- section: amendments-architecture -->
## Amendments to docs/ARCHITECTURE.md

| Item | Finding | Amendment |
| --- | --- | --- |
| ows-rs unchanged behind the interface | Held: `trial.sh verify`, and the table of the recommendation | Remove |
| An id the runner chose, with a runtime for each instance | Held otherwise: one runtime | Say one runtime, whose id generator the runner sets before each start. Starts are made one at a time |
| The checkpoints are enough to resume | Held: `kind.sh runs deleted` | Remove |
| A function holds its wait | Held: 300.17 seconds | Remove |
| One document on a cluster and on one host with the stand-in | Open: no stand-in was built | Keep, and name the story that builds it |
| One process holds several instances | Held: `kind.sh runs concurrent`, and 1,000 in `design::a_thousand_instances_wait_for_an_agent_at_once` | Remove |
| The operator deploys the runner, as an Agent or a Deployment | Held: as an Agent, and it has to be one | Say so, and that its image takes the engine's flags |
| The fallback is not sized | Sized: 2,000 to 2,500 lines, an estimate | Put the number into decision 14 |
| Decision 14 | "subject to the trial" | Replace by the owner's decision, with the conditions of the recommendation |
| Technology choices: tokio and reqwest "in caramel-oxide-host only" | The runner's crate needs both. ows-rs does not compile without its HTTP client, even where the runner replaces it | Name caramel-oxide-workflow in both rows |
| Technology choices: serde_yaml in xtask only | ows-rs reads a workflow document with serde_yaml | Say that it parses no Loom document, and that ows-rs brings it |
| Technology choices: expressions | Not named | Add jaq, in caramel-oxide-workflow only |

<!-- section: amendments-srd019 -->
## Amendments to srd019-the-workflow-runner

| Item | Finding | Amendment |
| --- | --- | --- |
| R6.1 the runner's id | Held otherwise: `design::an_instance_can_have_the_id_the_runner_chose` | One runtime with the runner's id generator |
| R6.2 the store, and a failed write | Held in two halves. The runner's store sees each failed write (`facts::a_run_goes_on_when_its_checkpoints_are_not_written`), and a run can be ended from outside (R6.4). No test joins them | Remove; R3.4 gets its test when it is built |
| R6.3 the checkpoint is enough, with no input and a new start time | Held: `one_host::a_run_killed_between_two_tasks_does_not_repeat_the_one_that_finished`, `facts::a_cancelled_run_stays_recorded_as_running_and_resumes_without_its_input`, and `design::a_resumed_run_has_a_new_start_time` | Remove. R2.5 is needed for both |
| R6.4 a timer ends a resumed run | Held: `design::a_timer_of_the_runners_ends_a_resumed_run`. The run is ended by dropping it, and the record still says running | Remove, and say that the runner writes the end |
| R6.5 the runner's own checks | Held: `design::another_version_and_a_misspelt_field_are_taken`. The trial's four documents are valid against the schema published with 1.0.3, checked once by hand | Remove |
| R6.6 the HTTP surface | 202 and then polling suited the callers on kind. The trial has one document, so the paths with a namespace and a name were not run | Keep for the paths only |
| R6.7 several instances | Held for two on a cluster and 1,000 in a test | Remove, and name the number tried |
| R6.8 the operator deploys the service | Held, as an Agent. It passes `--profile`, `--channel-listen`, `--root`, `--directory`, `--application`, `--bindings`, and telemetry flags, and no command | R1.3 needs a form that takes these flags, with the document as the profile. What the operator has no flag for comes from variables |
| R6.9 the lock | Held on kind's volume: `kind.sh runs deleted`. An update of the Agent hangs on it (air-apparent#1038) | Keep for network volumes. Name the issue |
| R6.10 seven days | Not tried, as the item says | Keep |
| R2.3 what is accepted | ows-rs's expressions are a part of jq | Say that expressions are jq, and that jaq evaluates them |
| R2.4 a default case | Needed: `design::a_switch_in_which_no_case_matches_goes_on_to_the_next_task` | None |
| R5.2 no network of its own | Held: ows-rs refuses a call until its policy allows it (`facts::http_is_refused_until_the_policy_allows_network_scheme_and_host`), and a function of the runner's is not under that policy | None |

<!-- section: amendments-srd020 -->
## Amendments to srd020-the-agent-step

| Item | Finding | Amendment |
| --- | --- | --- |
| R6.1 the long wait | Held: 300.17 seconds | Remove |
| R6.2 the pointer in `with` | Held in part: ows-rs passes a constant on unchanged, as the trial's `step` in `kind.sh runs`. The trial's runner does not write into a document, so nothing shows that half | Keep for the runner's writing |
| R6.3 an error the function raises reaches the `catch` | Held, by status: `design::an_error_the_function_raises_reaches_the_catch_that_names_its_status`. The type has the address of 1.1.0 (`agent_step::a_step_with_no_reply_ends_in_a_timeout_its_catch_receives`) | Remove. Say that a `catch` selects by status |
| R6.4 the address, and a sender that is no Agent | The address held for an agent in task mode. The intake takes an item from any sender, and the agent refuses a root its manifest does not name | Keep for service mode |
| R6.5 the runner in the manifest | Held, as a planned service with a budget | Say how, and see loom-specification above |
| R6.6 the reply channel's address | Held when the runner is an Agent. `kind.sh runs limits` shows it fail otherwise | Remove, and make "the runner is an Agent" a requirement |
| R6.7 an agent copies the id, names its state, and sends again | Held, all three: `kind.sh runs`, and `missed` for the last | Remove. Say that a post can hang for 30 seconds before it is sent again |
| R6.8 how often an agent runs | Held for an agent that replies: one Job and one attempt. A Job whose agent refused its item had three attempts (`kind.sh runs limits`). A failed state after a reply was not run | Keep the last part |
| R6.9 items are small | Open | Keep |
| R6.10 the step's own timeout, or the language's | The difference matters. With the language's timeout and replies kept in memory, a restart made a second Job that R4.3 would have avoided | Keep R1.5 and R4, and name the run |
| R3.2 `output` is any JSON value | A channel of Loom 2.0 cannot declare one | `output` is an object |
| R3.4 `Loom-Root` | Agents send it: the runner's log in `kind.sh runs passing` names `drafter` and `printer` | None. The trial did not refuse by it |
| R4.7 the length of `timeout` | The operator's rig on kind gives an attempt 90 minutes, and the operator's default is ten (read) | Say that the limit is the installation's |

<!-- section: amendments-srd021 -->
## Amendments to srd021-an-agents-lifecycle

| Item | Finding | Amendment |
| --- | --- | --- |
| R7.1 a registered `http` | Held: `design::a_function_of_the_runners_takes_the_place_of_http`. TLS alone does not need it | Remove, and give the reasons that are left: a fresh token at each call, no token in a document, nested expressions, and labels. A whole response of ows-rs's own call also writes the token to the store (`facts::the_whole_response_of_an_http_call_holds_its_bearer_token`) |
| R7.2 nested expressions | Held: the same test | Remove |
| R7.3 retries | Held: `facts::a_retry_whose_count_is_spent_ends_well_unless_the_catch_raises` | Remove |
| R7.4 the conditions | Held for `Ready`, `ReconcileFailed`, and `UnresolvedBinding` with `Ready` true. `PackageUnavailable` was seen only as false | Keep for `PackageUnavailable`. Consider `JobsExhausted` in R2.5 |
| R7.5 labels, and the Jobs of a deleted Agent | The Jobs ended with their Agent (`kind.sh runs deleted`). No label was tried | Keep for the label |
| R7.6 shared agents | Sharing held: `kind.sh runs concurrent`. No label was tried | Keep for the labels |
| R7.7 the runner deletes what is left | Open | Keep |
| R7.8 the stand-in | Open | Keep |
| R4.4 no agents for each instance | Confirmed: `kind.sh runs limits` | None |
| R6.1 the runner's rights | Enough: `kind.sh lifecycle`, which also asks the API that the account may do nothing else it tried | None |

<!-- section: amendments-srd022 -->
## Amendments to srd022-a-workflow-as-a-tool

| Item | Finding | Amendment |
| --- | --- | --- |
| R4.4 two instances, one started by the other's agent | Held for two that run at once. The nesting was not run | Keep for the nesting |
| R4.1 to R4.3, R4.5, R4.6 | Open, as R4.6 says | Keep |

<!-- section: wanted-in-ows-rs -->
## What we would want changed in ows-rs

This list is for the owner. Nobody of the program has opened an issue, a pull request, a comment, or a fork there. On 2026-12-03 the project had one pull request, its author's own, no comments, and no forks.

The runner works around all of these. The first group could harm another user of ows-rs without a sign.

Wrong without an error:

- `..` in an expression is taken as `.` (`facts::the_expressions_are_a_part_of_jq`)
- An unknown field is dropped, and any version that starts with `1.` is accepted (`design::another_version_and_a_misspelt_field_are_taken`)
- An authentication named under `use.authentications` is ignored, and the call is sent without it (`facts::an_authentication_the_document_names_is_not_used`)
- `output: response` writes the request's bearer token into the workflow's data and from there into the store (`facts::the_whole_response_of_an_http_call_holds_its_bearer_token`)
- A failed checkpoint is a line in the log, and the run goes on (`facts::a_run_goes_on_when_its_checkpoints_are_not_written`)
- A retry whose count is used up ends the task well, and its limit of time is never read (`facts::a_retry_whose_count_is_spent_ends_well_unless_the_catch_raises`)
- The policy's limits on the time of a task and of a run are never applied (`facts::the_policys_time_limits_are_not_applied_and_a_function_is_not_told_its_task`)

Resuming:

- A cancelled run, and one that ran out of time, stays recorded as running
- A resumed run has no `$workflow.input`, a new `$workflow.startedAt`, and no timeout for the whole run
- A checkpoint falls at the top level only
- The handle's id is not the record's
- A finished run keeps no output

Embedding:

- A dropped runtime is never freed (`facts::a_dropped_runtime_is_never_freed`)
- The list of task names grows until it is taken (`facts::the_log_of_task_names_grows_until_it_is_taken`)
- The HTTP client takes no certificate authority from the embedder
- The crate does not compile without its feature `http` (tried once by hand, on 2026-12-03)
- A function is not told its task's name, and its arguments are evaluated one level deep

Conformance:

- Standard errors have the type addresses of 1.1.0 in a document of 1.0.3
- `$workflow.startedAt` is a number of seconds, where 1.0.3 has an object with `iso8601` and `epoch` (`design::a_resumed_run_has_a_new_start_time`)
- The expressions lack most of what jq 1.6 has

<!-- field: references -->
## References

- tpm's ep003-ows-rs-trial and ep004-workflows-around-agents, at corpus/v0.20261203.0 (what the trial was to show, and whose documents it amends)
- docs/specs/stories/st009-the-runner-on-one-host.md to st013-the-trial-report.md (the trial's stories)
- docs/specs/stories/st019-amended-from-the-trial.md (the story that makes the amendments)
- docs/ARCHITECTURE.md decisions 13, 14, and 15, and docs/specs/software-requirements/srd019 to srd022 (the documents to amend)
- trials/ows-rs/README.md (how to repeat each test and run) and trials/ows-rs/NOTES.md (each fact, as read and as run)
- github.com/dinosath/ows-rs at 3e62718bb250fe4b34f944f6337f385daf74bc5c (MIT)
- The Open Workflow Specification, DSL 1.0.3, with its JSON Schema at the tag v1.0.3
- mesh-intelligence/air-apparent at 7b66333cb (the operator and agent-kernel), its st062-what-a-runner-relies-on, and its issue 1038
