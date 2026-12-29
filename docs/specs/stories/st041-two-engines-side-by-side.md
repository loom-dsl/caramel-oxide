---
id: st041-two-engines-side-by-side
title: "In a repository whose application needs air-apparent's engine, each command says which engine it means"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep006-every-repository-on-caramel-oxide
- as_a: owner of an application on air-apparent's engine
- i_want: my application on the engine it pins, and the words on caramel-oxide
- so_that: the repository's words can move and its application need not
- points: 3
- rank: 41
- depends_on:
  1. st042-the-repositories-move
- architecture:
  1. cli

<!-- field: problem -->
## Problem

writing-manager, cohere-demo-private, and examples run applications on air-apparent's engine, and both engines' program would be named `agent-kernel`. eng05-two-engines-in-one-repository finds that most of these applications build or pin their engine already, and that only commands typed by a person and a few declared checks take the one on the `PATH`. It recommends that the `PATH` is for the words and that an application names its engine, `air-apparent`. The owner made that choice on 2026-12-04.

<!-- field: goals -->
## Goals

- G1: No command in the three repositories starts another engine than it means.

<!-- req: R1 -->
## R1 - The names

<!-- req: R1.1 -->
### R1.1

In the three repositories each command, check, slide, and README line that starts an application with the engine on the `PATH` names `air-apparent`. On 2026-12-04 only examples has such lines: writing-manager and cohere-demo-private build their engine at a path of its own.

<!-- req: R1.2 -->
### R1.2

issue-orchestrator is started as `air-apparent`, it starts its own child, work-issue, by that name too, and it starts the words of its target as `agent-kernel`, so each target's words run on the engine of that target. A target such as petar-djukic/go-unix-utils stays on the Go engine.

<!-- req: R2 -->
## R2 - The record

<!-- req: R2.1 -->
### R2.1

The choice is a decision in docs/ARCHITECTURE.md once the owner has made it, and eng05 says which it was.

<!-- field: non_goals -->
## Non-goals

- Moving an application to caramel-oxide.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

With caramel-oxide as `agent-kernel` and the Go engine as `air-apparent`, the checks of the three repositories pass.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- mage test in writing-manager, cohere-demo-private, and examples
- st077's acceptance tests in examples, started as `air-apparent` (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The architecture holds the decision.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- the repository check

<!-- field: applicability -->
#### Applicability

local
