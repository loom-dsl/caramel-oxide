---
id: st032-the-model-step-spec
title: "The model step and the file tools are specified"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep005-words-with-a-model
- as_a: implementer of caramel-oxide
- i_want: "the SRDs to say how a run with a model goes and what the four file tools do"
- so_that: "the engine can be built from them without the Go engine's source"
- points: 3
- rank: 32
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

srd023-the-run and srd024-the-tool-kinds state a run without a model, and their non-goals name what the nine words with a model need besides: `$tool`, the manifest, `invoke_llm`, and the budgets `max_tokens` and `max_consecutive_parse_errors`. Loom 2.0 holds a part of it. R-MACH-010 and R-TOOL-010 say which tools a model may choose in a state, R-MODEL-007 what a chat dialect is, and R-MACH-013 what a spent budget raises. It does not say which messages a conversation holds, how the manifest is written, how a reply is read, or what a refusal says to the model. Two engines that differ there ask a model different things.

`agent-kernel` shows all of it when it runs against a stand-in for Ollama. The stand-in keeps each request as it came, and answers with what a question needs.

srd006-file-tools describes the file tools of an earlier engine, which took its definitions from Rust types.

<!-- field: goals -->
## Goals

- G1: An implementer can say from the SRDs and Loom 2.0 alone what each turn sends to the model, and what the engine does with each reply.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The SRDs say what a turn sends: the messages with their roles and their order, the system prompt and what the engine adds to it, the manifest with its order and its form, and the options. They say what the conversation gets after each step, and what `reset_history` and `nudge_reread` do to it.

<!-- req: R1.2 -->
### R1.2

The SRDs say how a reply is read: the forms that `parse_response` accepts, what `response_profile` changes, when the run is done, and the text of each refusal. They say what happens to a reply without a text, to each status of the dialect, and to a provider that does not answer.

<!-- req: R1.3 -->
### R1.3

The SRDs say how `$tool` runs a tool with the arguments of a reply, which arguments are refused and with which text, and what `max_tokens`, `max_consecutive_parse_errors`, and `output_cap` do.

<!-- req: R1.4 -->
### R1.4

The SRDs state `file_read`, `file_write`, `file_edit`, and `file_find` as `agent-kernel` runs them, a path outside the workspace and each failure among them. srd006-file-tools is amended or retired, so that no two SRDs state one tool.

<!-- req: R1.5 -->
### R1.5

Each requirement cites the Loom 2.0 statement that holds it, or names the run of `agent-kernel` that showed it, with its version. What no statement holds goes on the list for mesh-intelligence/loom-specification, as srd023-the-run R8 has it.

<!-- req: R1.6 -->
### R1.6

AGENTS.md gives a session of ep005-words-with-a-model what it gives one of ep003-runs-sdlc-manager-words, and keeps the source and the tests of the Go engine closed to it.

<!-- field: non_goals -->
## Non-goals

- A dialect other than Ollama's, and native tool calls.
- What no word of the release uses, save where the engine has to refuse it.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRDs state the model step and the file tools, and each requirement names its source.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.1, R1.2, R1.3, R1.4)
- a review of each requirement for the statement or the run that it names (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

AGENTS.md says what a session of this epic may read and run.

<!-- field: traces -->
#### Traces

- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- owner review (R1.6)

<!-- field: applicability -->
#### Applicability

local
