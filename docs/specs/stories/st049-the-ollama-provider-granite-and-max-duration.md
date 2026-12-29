---
id: st049-the-ollama-provider-granite-and-max-duration
title: "writing-manager's editors name their provider, parse with granite, and end at max_duration"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs writing-manager's editors
- i_want: "the editors to reach their model, read its replies, and stop on time on caramel-oxide"
- so_that: "a reply is read the same and a slow run ends the same on either engine"
- points: 2
- rank: 49
- depends_on:
  1. st046-the-loader-reads-the-applications
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

Six agents of writing-manager, the specialist-editor with its style, tells, and voice editors, voice-critic, and workflow-orchestrator, name `provider: ollama` in place of a dialect (M3). They read replies with the response profile granite (M4), and bound a run with `max_duration` (M5). caramel-oxide knows one response profile, qwen, built in. srd023-the-run leaves `max_duration` out.

This story is the list's story 4 without the rows that only the serving agents need: Cohere's dialect and profile and header parameters (st052), and the TLS limits, which are not built (eng08-the-gap-of-the-applications).

<!-- field: goals -->
## Goals

- G1: The editors' requests, the reading of their replies, and the end of a slow run are the same on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`provider: ollama` resolves to agent-core's chat-dialect.yaml for Ollama (M3; agent-core's srd058 R3.2 and srd017 R2.7).

<!-- req: R1.2 -->
### R1.2

The response profile granite is data, as srd024-the-tool-kinds R7.4 states it after st045-the-applications-spec: its text is qwen's without one sentence, and a reply is read as under qwen, with no step of a profile built (the owner's decision of 2026-12-06; M4; agent-core's srd017 R2.1, R2.4, and R2.8).

<!-- req: R1.3 -->
### R1.3

`max_duration` cancels the run when it elapses, the loop and the word that is running alike. The run ends with the status cancelled, and not with `BudgetExhausted`, as srd023-the-run R4.9 ends a run on SIGINT. A value that is no positive duration refuses the machine, where air-apparent runs without a bound (the owner's decision of 2026-12-06; M5; R-MACH-013; machine-format.md, max_duration).

<!-- req: R1.4 -->
### R1.4

srd023-the-run and srd024-the-tool-kinds state R1.1 to R1.3 with the documents that they come from, before the code. srd023's non-goal no longer leaves out `max_duration`.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

After this story, and st047 and st048 with it, all 21 agents of part one load and run. The six editors join the 15 of st048. They need the rows of those two stories as well.

<!-- req: R2.2 -->
### R2.2

The comparison runs the editors against stubs of a chat server. A stub of Ollama's shape tests `provider: ollama` and replies for granite with code fences and stray braces. A slow stub tests `max_duration`. The requests, the parsed replies, the signals, and the run's status are set side by side.

<!-- field: non_goals -->
## Non-goals

- The response profile cohere and Cohere's dialect, which are part two's (st052).
- A provider that no agent of part one names.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The provider, the profiles, and the budget do what R1 says.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each step of granite and for a run that `max_duration` ends (R1.1, R1.2, R1.3)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The 21 agents load on both engines, and the stubs see the same requests and give the same parsed replies and run statuses.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 21 agents (R2.1)
- the offline comparison against stubs of a chat server on loopback, with no model (R2.2)

<!-- field: applicability -->
#### Applicability

local
