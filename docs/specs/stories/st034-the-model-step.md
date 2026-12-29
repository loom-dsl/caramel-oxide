---
id: st034-the-model-step
title: "A run asks the model, reads its reply, and runs the tool it chose"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep005-words-with-a-model
- as_a: person who runs a word with a model
- i_want: "caramel-oxide to take the word through its conversation"
- so_that: "the word does its work without the Go engine"
- points: 5
- rank: 34
- depends_on:
  1. st032-the-model-step-spec
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

The model step is the part of the engine that is missing. Its parts are the conversation, the manifest, the request to the provider, the reading of the reply, `$tool`, and two budgets. The declarations of the nine words use the builtins `invoke_llm`, `parse_response`, `report_parse_error`, `reset_history`, `nudge_reread`, and `done` for it.

caramel-oxide has an HTTP client for GitHub (srd024-the-tool-kinds R5), and the model's provider is another server with other limits. This story is the largest of the epic and its second risk (ep005 R5.2).

<!-- field: goals -->
## Goals

- G1: Each of the nine words runs to its end on caramel-oxide when a stand-in answers for the model.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A run loads the llm-configuration and the dialect that its profile names, and refuses before its first step what it cannot build: a dialect that is not there, a `manifest_state` that the machine lacks, and a tool that no state of the machine admits (R-TOOL-010).

<!-- req: R1.2 -->
### R1.2

Each turn sends the request that srd023-the-run and srd024-the-tool-kinds state. The core builds it whole, and the host only sends it.

<!-- req: R1.3 -->
### R1.3

The engine reads a reply and runs the tool that the model chose with the arguments it gave. It refuses a reply that does not parse, a tool outside the manifest, and a refused argument, each with the text that the SRD states and by the path that the machine declares.

<!-- req: R1.4 -->
### R1.4

`max_consecutive_parse_errors` and `max_tokens` end a run as the SRD states. `run complete` on standard error counts the tokens.

<!-- req: R1.5 -->
### R1.5

A provider that does not answer, answers with a failure, or answers without a text ends the step as the SRD states. No credential and no text of a conversation is in the run's record (srd023-the-run R7.2).

<!-- req: R1.6 -->
### R1.6

The core runs a scripted conversation on wasm32 with the same record as natively.

<!-- req: R1.7 -->
### R1.7

The program still refuses a word with a model, unless a test or the comparison lets it through. The refusal goes away in st036-every-word-the-same (ep005 R2.3).

<!-- field: non_goals -->
## Non-goals

- A dialect other than Ollama's, native tool calls, streaming, and a second attempt after a failed call, unless the SRD found that agent-kernel makes one for these words.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A word runs through its conversation, and each failing turn takes the path that its machine declares.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- core tests with a script for each requirement of the SRD, the same on wasm32 (R1.2, R1.3, R1.4, R1.6)
- host tests against a local server for each way that a provider can fail (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

What cannot be built is refused before the first step, and the program refuses a word with a model as before.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- command tests for each refusal (R1.1, R1.7)

<!-- field: applicability -->
#### Applicability

local
