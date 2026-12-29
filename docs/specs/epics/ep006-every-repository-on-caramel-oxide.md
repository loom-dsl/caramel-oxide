---
id: ep006-every-repository-on-caramel-oxide
title: "Every repository of the program runs sdlc-manager's words on caramel-oxide"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-08..2026-12-22
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.1/docs/specs/initiatives/in004-loom-2-rust.md
- depends_on:
  1. ep004-tpm-runs-on-caramel-oxide
  1. ep005-words-with-a-model
- architecture:
  1. host
  1. cli
- plan:
  1. "2026-12-08: st042-the-repositories-move"
  1. "2026-12-08: st041-two-engines-side-by-side"

<!-- field: problem -->
## Problem

tpm works on caramel-oxide since 2026-12-04, and the trial ends about 2026-12-08 with its record (mesh-intelligence/caramel-oxide#244). All 93 words of sdlc-manager/v0.20261204.1 do the same on both engines. The other repositories still run the Go engine, and in004-loom-2-rust R3.4 asks that they move. The owner said on 2026-12-04 that they all move that day. These two things were to be done before the move.

**All repositories find one `agent-kernel`.** They are checkouts on one machine, and two of them, kernel-of-truth and petar-djukic/go-unix-utils, stay on old sdlc-manager releases. caramel-oxide refuses 24 of the 74 words of the one and 31 of the 82 of the other. So the program that chooses the engine by repository stays for them (eng05).

**Three repositories need both engines.** writing-manager, cohere-demo-private, and examples have applications that use parts of Loom 2.0 that caramel-oxide does not have. eng05-two-engines-in-one-repository describes the choices and recommends one.

The engine's release, native tool calls, and the check in sprint-weaver's release gate were planned here too. The members moved before them, and on 2026-12-05 they went to ep009-the-engine-is-released, when this epic ended with the move.

<!-- field: goals -->
## Goals

- G1: Each member of the program but kernel-of-truth runs its words on caramel-oxide, started as `agent-kernel`.
- G2: Moving a repository and going back take one command each, and no other repository changes its engine with it.

<!-- req: R1 -->
## R1 - The move

<!-- req: R1.1 -->
### R1.1

In a repository whose application needs air-apparent's engine, both engines are there, and each command says which one it means, in the way that the owner chose from eng05-two-engines-in-one-repository: `agent-kernel` is for the words, and the Go engine is `air-apparent` (st041-two-engines-side-by-side).

<!-- req: R1.2 -->
### R1.2

The members move on 2026-12-04, one group after the other in the order of eng05. Before a member moves, each of its words has loaded on caramel-oxide, and each has the way back (st042-the-repositories-move).

<!-- req: R1.3 -->
### R1.3

A member whose words name a model provider other than Ollama stays until caramel-oxide has the provider's dialect. Before the move each member's bindings are read for it (st042).

<!-- req: R2 -->
## R2 - The plan

<!-- req: R2.1 -->
### R2.1

The work is 6 points. The move comes first, with the names and the list of the choosing program, since all members run a release whose words were compared on both engines. The trial's record goes on over all of them.

<!-- field: non_goals -->
## Non-goals

- Running the applications of writing-manager, cohere-demo-private, and examples on caramel-oxide.
- kernel-of-truth, which changes by Nokia's releases alone, and petar-djukic/go-unix-utils, which is a program of its own.
- Comparing the speed of the engines, which is ep006-three-engines-compared of mesh-intelligence/tpm and waits for R1.2 and R1.3 of ep009-the-engine-is-released.
- The engine's release, native tool calls, and the check in sprint-weaver's release gate, which ep009-the-engine-is-released plans.
- Publishing the repository, which ep007-a-public-copy plans.
- Linux, and with it the engine in sprint-weaver's image.
- Loom 3.0.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each member that moves has done its daily work on caramel-oxide, and the record names each member, the day it moved, and each fault. In the three with applications, the application's own checks pass on the engine it pins.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- the record in docs/engineering (R1.2, R1.3)
- the checks of writing-manager, cohere-demo-private, and examples after their move (R1.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Every member has moved by 2026-12-15, the day that in004-loom-2-rust R3 names.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- the record of st042 against that day (R2.1)

<!-- field: applicability -->
#### Applicability

local
