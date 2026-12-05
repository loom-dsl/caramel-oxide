---
id: st051-requests-run-machines
title: "A request runs a machine, and a loop runs its elements in parallel"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs a serving agent of loom-examples or cohere-demo-private
- i_want: "each request to run its machine, and a parallel loop to join, on caramel-oxide as on air-apparent"
- so_that: "a caller gets the same answer, and the join the same order, from either engine"
- points: 5
- rank: 51
- depends_on:
  1. st050-serve-and-await
- architecture:
  1. check
  1. engine
  1. host

<!-- field: problem -->
## Problem

Five agents answer a request by running a machine: the chatbot and the rag-server of loom-examples, and the chatbot, the exporter, and the rag-server of cohere-demo-private (S6). Each request is a run of its own, with its budget, its seed, and its answer mapped from its end.

There are 17 loops with `mode: parallel`: eight in each observer, and one in the request machine of cohere-demo-private's chatbot (S7). srd023-the-run leaves `mode: parallel` out.

This story is the list's story 6.

<!-- field: goals -->
## Goals

- G1: A request gets the same answer, and a parallel loop the same join, on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A `machine_request` binding resolves the request's profile and machine and selects the machine's literal actions. For each request it publishes the seed with the mapped fields at its top level, runs the machine, maps the answer by the terminal state and then by the signal, and times out the whole run (S6; agent-core's srd030 R2.5 to R2.8, R3.6 to R3.8, R4.6 to R4.9, R5.3, and R5.6; R-MACH-005).

<!-- req: R1.2 -->
### R1.2

At load the request's profile and machine are checked as srd025-an-agent-that-serves says after st045-the-applications-spec (S6).

<!-- req: R1.3 -->
### R1.3

A `for_each` with `mode: parallel` runs its elements on at most `max_concurrency` workers. It joins them in the order of its input and honours `fail_fast` (S7; agent-core's srd006 R5.2 and srd069; machine-format.md, for_each; R-MACH-016 and R-MACH-017). srd023-the-run's non-goal no longer leaves out `mode: parallel`.

<!-- req: R1.4 -->
### R1.4

srd025-an-agent-that-serves states R1.1 and R1.3 with the documents that they come from, before the code.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

This story adds no agent to either list. 26 load and 21 run, as after st050. The observers still need the client of st053, and every serving agent needs the views of st053 to run.

<!-- req: R2.2 -->
### R2.2

The comparison posts the same request bodies to both engines' `machine_request` routes, with stubs in place of the services, and sets side by side the HTTP status, the body, and the run's status, a timeout and an input that does not fit among them. It covers the routes of loom-examples' rag-server and cohere-demo-private's exporter, whose request machines use part one's words alone. The other three follow in st052. A parallel loop, cut from an observer's machine, runs against stubs with uneven delays, and the comparison sets side by side the order of the join and the most requests that the stub saw at once.

<!-- field: non_goals -->
## Non-goals

- `mode: parallel` for anything but `for_each`.
- The words of the request machines, which are st052's.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A request runs its machine, and a parallel loop joins, as R1 says.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD, a timeout and a failed element among them (R1.1, R1.2, R1.3)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Both engines give the same answers to the same requests, and the same join in the same order with no more workers than declared.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 26 agents (R2.1)
- the offline comparison of the two routes and the parallel loop, against stubs on loopback (R2.2)

<!-- field: applicability -->
#### Applicability

local
