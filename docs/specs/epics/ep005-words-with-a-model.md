---
id: ep005-words-with-a-model
title: "caramel-oxide runs sdlc-manager's nine words with a model"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-08..2026-12-08
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.1/docs/specs/initiatives/in004-loom-2-rust.md
- relates_to:
  1. ep003-runs-sdlc-manager-words
  1. ep004-tpm-runs-on-caramel-oxide
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

The 83 model-free words of sdlc-manager/v0.20261204.0 do the same on `agent-kernel` and on caramel-oxide (eng04-two-engines-over-a-release). The other nine have a model: design, draft, implement, plan, specify, sprint-end, status-report, status-rollup, and tasks. caramel-oxide refuses them and names the engine that runs them. in004-loom-2-rust R3.2 asks that each does the same on both engines with the model's replies replayed.

While that is so, a repository that moves to caramel-oxide needs two engines. The owner decided on 2026-12-03 that the nine words are done in the sprint that ends on 2026-12-08, before the other repositories move (in004 R3.4). ep004-tpm-runs-on-caramel-oxide had kept this choice for the end of its canary.

**The engine has no model step.** Ten builtins are missing: `invoke_llm`, `parse_response`, `report_parse_error`, `reset_history`, `nudge_reread`, `done`, `file_read`, `file_write`, `file_edit`, and `file_find`. So are the conversation's history, the manifest of the tools the model may choose in a state, the dispatch of `$tool`, and the model's configuration with its chat dialect. All nine words use one dialect, Ollama's.

**The comparison leaves these words out.** `cargo xtask compare` runs a word with a model on `agent-kernel` in both turns. sprint-weaver's suite has a stand-in for Ollama that answers each turn with the next scripted call, and six of the nine words run with it offline: design, draft, specify, sprint-end, status-report, and status-rollup. implement, plan, and tasks have no such test.

**The same steps do not show the same prompt.** With scripted replies, two engines can take the same transitions and send the model different messages. A live model would then act differently on each.

<!-- field: goals -->
## Goals

- G1: Every word of a sprint-weaver release runs on caramel-oxide, so a repository that moves needs one engine.
- G2: The model gets the same request from both engines at every turn.

<!-- req: R1 -->
## R1 - The model step is specified first

<!-- req: R1.1 -->
### R1.1

srd023-the-run and srd024-the-tool-kinds say how a run with a model goes: the history, the manifest, `$tool`, the reading of a reply, the budgets `max_tokens` and `max_consecutive_parse_errors`, and each of the ten builtins. They cite the Loom 2.0 statement that holds a behaviour, R-MACH-010, R-TOOL-010, and R-MODEL-007 among them. Where none does, they name the run of `agent-kernel` that showed it. srd006-file-tools is of an earlier engine, and it is amended or retired where the file tools of sprint-weaver's words do otherwise.

<!-- req: R1.2 -->
### R1.2

AGENTS.md gives a session of this epic what it gives one of ep003-runs-sdlc-manager-words: it may read mesh-intelligence/sprint-weaver and run `agent-kernel`. The source and the tests of the Go engine stay closed to it.

<!-- req: R2 -->
## R2 - The engine runs a word with a model

<!-- req: R2.1 -->
### R2.1

`file_read`, `file_write`, `file_edit`, and `file_find` do what the declarations of the nine words ask, in the run's directory, with the refusals that `agent-kernel` gives.

<!-- req: R2.2 -->
### R2.2

A run asks the model through the llm-configuration and the chat dialect that the profile names, reads the reply, and runs the tool that the model chose, or refuses it. A reply that does not parse, a tool outside the manifest, a refused argument, a used-up budget, and a provider that does not answer each take the path that the machine declares.

<!-- req: R2.3 -->
### R2.3

caramel-oxide no longer refuses a word for its model. The refusal leaves last, once R3.2 holds.

<!-- req: R3 -->
## R3 - The gate

<!-- req: R3.1 -->
### R3.1

Each of the nine words runs offline in a test of sprint-weaver with the stand-in for the model. The tests for implement, plan, and tasks are added. The scripts together hold each of the failing turns of R2.2. The tests are in a release of sprint-weaver, because the comparison runs the suite of a release, and the owner approves that release.

<!-- req: R3.2 -->
### R3.2

`cargo xtask compare` runs the nine words on each engine in its turn. It compares the transitions, the report, the exit, and what each turn sends to the model: the messages, the manifest, and the options. The gate is all words of the release the same, none different, and none not run. A difference is settled as ep003-runs-sdlc-manager-words settled one. The record names the release of `agent-kernel` that it was compared with.

<!-- req: R3.3 -->
### R3.3

One word runs once on caramel-oxide against a live model, in a scratch repository. The model is not the default of the bindings, a local qwen, which did badly in an earlier measure. The run shows that the dialect works over a real connection, and it decides nothing else.

<!-- req: R4 -->
## R4 - The canary and the roll

<!-- req: R4.1 -->
### R4.1

The canary in tpm stays on the build it has until its record is written (ep004 R3.1, AC3), so its count of issues stands. Then tpm takes the build of this epic, and all its words start on caramel-oxide.

<!-- req: R4.2 -->
### R4.2

The roll to the other repositories (in004 R3.4) starts after R3.2 and after the canary's record.

<!-- req: R5 -->
## R5 - The plan

<!-- req: R5.1 -->
### R5.1

The work is 17 points in five stories, all in the sprint that ends on 2026-12-08. The first specifies the model step and the file tools (3 points). The second builds the four file tools (2 points). In the third a run asks the model, reads its reply, and runs the tool it chose (5 points). The fourth is work in sprint-weaver, which runs implement, plan, and tasks offline with scripted replies, the failing turns among them (3 points). In the fifth the comparison takes in the nine words and what is sent to the model, and they are the same on both engines (4 points).

The first and the fourth story start at once, side by side. The second and the third follow the first, side by side too. The fifth closes the gate.

<!-- req: R5.2 -->
### R5.2

The first risk is the release of sprint-weaver that R3.1 needs, so the fourth story starts on the first day. The second is the size of the third. If the week runs short, the six words that have a test already are brought to the same first, and implement, plan, and tasks follow. The roll waits for all nine. The comparison of what is sent to the model is never cut.

<!-- field: non_goals -->
## Non-goals

- The roll itself and a published release of caramel-oxide, which are in004 R3.4.
- A dialect other than the one that the nine words use.
- Native tool calls, unless a release of sprint-weaver that the comparison runs uses them.
- How well a model does the work of a word. The comparison asks only that both engines ask it the same and do the same with its reply.
- A change of sprint-weaver's words only so that caramel-oxide accepts them.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The specification of the model step is merged, and AGENTS.md says what a session of this epic may read.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R5.1](#r51)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.1, R5.1)
- owner review (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The comparison over a sprint-weaver release reports all of its words as the same on both engines, the nine with a model among them, and none as different, not run, or not compared.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R3.1](#r31)
- [R3.2](#r32)
- [R5.2](#r52)

<!-- field: tests -->
#### Tests

- the comparison over sprint-weaver's suite (R2.1, R2.2, R2.3, R3.1, R3.2, R5.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A word with a model ends in its final state against a live model, and the record in docs/engineering holds the run.

<!-- field: traces -->
#### Traces

- [R3.3](#r33)

<!-- field: tests -->
#### Tests

- one run of a word against a live model, by hand (R3.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

After the canary's record a word with a model that is started in tpm runs on caramel-oxide down to the last child, and no other repository has moved before that.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)

<!-- field: tests -->
#### Tests

- a start of a word with a model in tpm, and the log of the engines' starts (R4.1, R4.2)

<!-- field: applicability -->
#### Applicability

local
