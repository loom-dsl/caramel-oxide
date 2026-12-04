---
id: st037-native-tool-calls
title: "caramel-oxide reads native tool calls, before sdlc-manager takes an engine release that has them"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep006-every-repository-on-caramel-oxide
- as_a: owner of an sdlc-manager repository
- i_want: the words with a model to run on caramel-oxide when they come with native tool calls
- so_that: the coding agent's engine release does not stop them
- points: 5
- rank: 37
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

Since mesh-intelligence/air-apparent#1080 the Ollama dialect of agent-core has a `tools` entry in its body and a `native_tools` block, and a model's binding may set `native_tools`. caramel-oxide refuses an entry it does not know, so it refuses the dialect, and with it all nine words with a model. The work is filed as mesh-intelligence/caramel-oxide#273.

The behaviour is stated by st089-the-engine-reads-native-tool-calls in mesh-intelligence/examples and by srd058-provider-libraries in mesh-intelligence/air-apparent. A session here reads those and runs `agent-kernel`, and it does not read the Go engine's source (ep005-words-with-a-model R1.2).

<!-- field: goals -->
## Goals

- G1: A word does the same on both engines with native tool calls on, and with them off.

<!-- req: R1 -->
## R1 - The specification

<!-- req: R1.1 -->
### R1.1

srd023-the-run and srd024-the-tool-kinds say how tools are sent, how a native call is read, and how the call and its result stay in the history. They no longer list native tool calls as left out.

<!-- req: R2 -->
## R2 - The engine

<!-- req: R2.1 -->
### R2.1

The dialect and a binding with the new entries load. With `native_tools` absent or off, the request is the one sent before, byte for byte.

<!-- req: R2.2 -->
### R2.2

With it on, each tool of the state's manifest is sent with its description and its parameters' schema, and a native call becomes the tool call that the text would give.

<!-- req: R2.3 -->
### R2.3

A reply with a native call and text is read as the call. Of two calls the first is run, and the model is told so. A reply with neither is a parse failure.

<!-- field: non_goals -->
## Non-goals

- Native tool calls in a dialect other than Ollama's.
- Streaming, and running the calls of one reply side by side.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A stand-in for the provider gives a native call, a call in text, both, two calls, and an empty reply, and each is read as R2.1 to R2.3 state.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- field: tests -->
#### Tests

- a command test of a word with a model against the stand-in

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Over an sdlc-manager checkout that vendors the new agent-core, the nine words with a model are the same on both engines.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- cargo xtask compare --word for each of the nine

<!-- field: applicability -->
#### Applicability

local
