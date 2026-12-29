---
id: st051-requests-run-machines
title: "A loop runs its elements in parallel, as on air-apparent"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs a request machine of cohere-demo-private's chatbot
- i_want: "a parallel loop to join on caramel-oxide as on air-apparent"
- so_that: "the machine gets the same elements in the same order from either engine"
- points: 2
- rank: 51
- depends_on:
  1. st045-the-applications-spec
- architecture:
  1. check
  1. engine
  1. host

<!-- field: problem -->
## Problem

There are 17 loops with `mode: parallel`: eight in each observer, and one in the request machine of cohere-demo-private's chatbot (S7). Loom states how `for_each` runs (R-MACH-016 and R-MACH-017) and keeps it in 3.0. srd023-the-run leaves `mode: parallel` out.

Until 2026-12-05 this story also built the `machine_request` binding, a route that runs a machine for each request (S6). Loom 3.0 drops an agent's routes, so the binding is not built, and the request machines are compared through a profile made for the test (eng08-the-gap-of-the-applications, caramel-oxide#323). The observers stay on air-apparent, so the loop that this story compares is the chatbot's.

<!-- field: goals -->
## Goals

- G1: A parallel loop gives the same join on both engines, with no more workers than it declares.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A `for_each` with `mode: parallel` runs its elements on at most `max_concurrency` workers. It joins them in the order of its input and honours `fail_fast` (S7; agent-core's srd006 R5.2 and srd069; machine-format.md, for_each; R-MACH-016 and R-MACH-017).

<!-- req: R1.2 -->
### R1.2

srd023-the-run states R1.1 with the documents that it comes from, and its non-goal no longer leaves out `mode: parallel`, before the code.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

The comparison runs the request machine of cohere-demo-private's chatbot through a profile made for the test, with stubs with uneven delays in place of its services, and sets side by side the order of the join and the most requests that a stub saw at once. A loop with a failing element, with and without `fail_fast`, is among the cases.

<!-- field: non_goals -->
## Non-goals

- `mode: parallel` for anything but `for_each`.
- The `machine_request` binding and the observers, which are not built (eng08).
- The words of the request machines, which are st052's.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A parallel loop joins as R1 says.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD, a failed element among them (R1.1)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Both engines give the same join in the same order, with no more workers than declared.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- the offline comparison of the parallel loop, against stubs on loopback (R2.1)

<!-- field: applicability -->
#### Applicability

local
