---
id: st048-data-words-and-the-models-inputs
title: "The data words run, and the model step takes its timeout, its user turn, and its answer"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs an agent of writing-manager, loom-examples, or cohere-demo-private
- i_want: "the agents that ingest and read a corpus, and the coding agent's planner, to run on caramel-oxide"
- so_that: "their vectors, their reads, and their parsed plans are the same on either engine"
- points: 5
- rank: 48
- depends_on:
  1. st047-the-rest-client-and-compose-widened
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

Four builtins of agent-core are missing. `normalize_vector` is used by nine agents (D1). `list_resource` and `read_resource` are used by the four corpus-ingest agents (D2, D3). They select `read_resource` and do not use it, but caramel-oxide builds every selected tool. `parse_structured`, with its subset of JSON Schema, is used by seven (D4). srd024-the-tool-kinds leaves `read_resource` out, since a command took its place for sprint-weaver.

The model step lacks three fields. 16 agents set `llm_timeout` (M1). Seven take the user's turn from `user_prompt_from` and the answer with `answer_only` (M2).

This story is the list's story 3.

<!-- field: goals -->
## Goals

- G1: The data words and the model's inputs give the same output and the same request on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`normalize_vector` normalizes a vector given as a flat list or as a matrix of one row, and fails as air-apparent fails on a missing path (D1; agent-core's srd022 R7.12).

<!-- req: R1.2 -->
### R1.2

`list_resource` and `read_resource` list and read a corpus under its authority, and keep each path inside it, as `file_find` and `file_read` do (D2, D3; agent-core's srd031 R2 to R5).

<!-- req: R1.3 -->
### R1.3

`parse_structured` parses a text and checks it against its schema, with `additionalProperties`, `allOf`, `if` and `then`, `contains`, `const`, `enum`, `pattern`, the least and most length and items, `minimum`, `maximum`, and lists of types, and raises the signals that air-apparent raises (D4; agent-core's srd022 R7.4). It reads `$.output` and `$from(label).path`, and refuses compose's `$.` as air-apparent does, so P2 is compose's alone (srd024-the-tool-kinds R13.1).

<!-- req: R1.4 -->
### R1.4

`llm_timeout` bounds a call to the model, and takes precedence over `max_time` (M1; llm-config-format.md).

<!-- req: R1.5 -->
### R1.5

`user_prompt_from` and `answer_only` do what srd024-the-tool-kinds states after st045-the-applications-spec (M2).

<!-- req: R1.6 -->
### R1.6

srd024-the-tool-kinds states R1.1 to R1.4 with the documents that they come from, before the code. Its non-goal on the other builtins no longer leaves out these four.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

After this story 15 agents load and run. Ten join the five of st047: the corpus-ingest of loom-examples, of cohere-demo-private, of writing-manager, and of writing-manager's catalog; writing-manager's corpus-reader, structure-rag, tells-rag, tightening-rag, and voice-rag; and loom-examples' coding plan-profile.

<!-- req: R2.2 -->
### R2.2

The comparison runs machines without a model over fixtures: vectors as a flat list, as a matrix of one row, and with a missing path; a temporary corpus to list and read; and texts that pass and fail each keyword of the schema. A stub of Ollama's /api/chat records each request body, the user's turn from `user_prompt_from` among them, and sleeps past `llm_timeout`. The signals and the outputs are set side by side.

<!-- field: non_goals -->
## Non-goals

- The other builtins of agent-core.
- How well a model does the work. The stub answers with fixtures.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each word and field does what R1 says, for a success and for each failure.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD, and a path that leaves the corpus in each way (R1.1, R1.2, R1.3, R1.4, R1.5)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The 15 agents load on both engines, and the fixtures and the stub give the same signals, outputs, and request bodies.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 15 agents (R2.1)
- the offline comparison over the fixtures and a stub of Ollama on loopback, with no model (R2.2)

<!-- field: applicability -->
#### Applicability

local
