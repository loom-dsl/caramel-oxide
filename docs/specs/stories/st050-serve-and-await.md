---
id: st050-serve-and-await
title: "An agent launches its server, awaits its events, and stops it, as on air-apparent"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs a serving agent of loom-examples or cohere-demo-private
- i_want: "the agent's server to answer, queue, and shut down on caramel-oxide as on air-apparent"
- so_that: "a caller sees the same answers from either engine"
- points: 5
- rank: 50
- depends_on:
  1. st045-the-applications-spec
  1. st046-the-loader-reads-the-applications
- architecture:
  1. model
  1. check
  1. engine
  1. host

<!-- field: problem -->
## Problem

**Retired on 2026-12-05** (caramel-oxide#323). Loom 3.0 drops the server that an agent declares and launches (R-REST-002, R-APP-016), and its intake is a different thing, which is built when kettle-corps asks agents. The seven agents that serve web requests stay on air-apparent until their applications move to 3.0 (eng08-the-gap-of-the-applications, "What Loom 3.0 keeps of serving"). Of this story's rows, L6 and L7 became clean forms in the applications, S10 needs nothing, and S1 to S5 and L8 are not built. What follows is the story as it was written.

Seven agents serve web requests: the chatbot, the observer, and the rag-server of loom-examples, and the chatbot, the exporter, the observer, and the rag-server of cohere-demo-private. They launch a server (S1), stop it (S2), and await its events (S3). The server has a queue, a shutdown, `lifecycle_exit`, and the bindings `health` and `emit_signal` (S4). The agents end with `exit_agent` (S5). srd024-the-tool-kinds leaves servers out.

Before that the loader refuses them. loom-examples' chatbot and rag-server declare `tools:` with no value (L6). Both chatbots reach a type through the importing closure, where caramel-oxide looks in each unit's own imports (L7). Four agents bind a server's address to a fragment's parameter, and the applications put `allow_public_listener` in `limits.network` (L8). Two machines carry `metric_labels`, and the request machines of cohere-demo-private's chatbot carry states' `tags` (S10).

loom-examples' rag-server request-profile and cohere-demo-private's export-profile declare a server and never launch it. They load already, in part one.

This story is the list's story 5, the first of part two.

<!-- field: goals -->
## Goals

- G1: A serving agent answers, queues, drains, and exits the same on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`rest_server_launch`, `rest_server_stop`, and `rest_await_event` share one listener, its routes, its queue, and its shutdown (S1 to S3; agent-core's srd029 R2, R4, R7, R11, and srd027 R10.1 to R10.5).

<!-- req: R1.2 -->
### R1.2

A server's `queue` has a name, a capacity, an overflow, and a timeout. Its `shutdown` has a timeout, a `drain_policy`, `stop_listeners`, and `unblock_await_signal`. `lifecycle_exit`, `health`, and `emit_signal` do what agent-core's srd029 R5, R7, and R11 state (S4).

<!-- req: R1.3 -->
### R1.3

`exit_agent` ends the agent as agent-core's srd026 R7.1 to R7.10 state (S5).

<!-- req: R1.4 -->
### R1.4

The loader reads `tools:` with no value as an empty list (L6), finds a type through the importing closure (L7; agent-core's srd051 R1.5 and R7.8), and applies the address rule after expansion, with `allow_public_listener` where srd025-an-agent-that-serves says (L8).

<!-- req: R1.5 -->
### R1.5

A machine's `metric_labels` are checked at load and kept for `machine_spec`. `view_tags` and the states' `tags` are kept (S10; agent-core's srd032 R3.2, and srd033 R3.1 and R8).

<!-- req: R1.6 -->
### R1.6

The host owns the listener and every socket, and the core decides what each request does (docs/ARCHITECTURE.md). srd025-an-agent-that-serves states R1.1 to R1.5 with the documents that they come from, before the code.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

With part one done, 26 agents load after this story. Five join the 21: the chatbot and the rag-server of loom-examples, and the chatbot, the exporter, and the rag-server of cohere-demo-private. Their `machine_request`, monitor, and static bindings are accepted at load and not yet served. 21 agents run, as before.

<!-- req: R2.2 -->
### R2.2

The comparison launches each serving agent on both engines on loopback, with its machine's other words stubbed. It sets side by side the HTTP status and body for `health` and `emit_signal`, the overflow of a queue at its capacity and one more, a stop and a drain, the exit status, and the signals in their order.

<!-- field: non_goals -->
## Non-goals

- A listener that is not on loopback in a comparison.
- The `machine_request`, monitor, and static bindings, which st051 and st053 serve.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The server's words, its queue, its shutdown, and the loader's rows do what R1 says.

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

- core and host tests with a case for each requirement of the SRD, against a local client (R1.1, R1.2, R1.3, R1.4, R1.5)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The 26 agents load on both engines, and each serving agent gives the same answers, signals, and exit on both.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 26 agents (R2.1)
- the offline comparison of the serving agents on loopback, with no network (R2.2)

<!-- field: applicability -->
#### Applicability

local
