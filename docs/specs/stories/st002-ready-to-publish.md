---
id: st002-ready-to-publish
title: "caramel-oxide is ready to publish and goes public after loom-dsl"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep002-move-to-loom-dsl
- as_a: author of the Rust engine
- i_want: the repository audited for publication, its licence in place, and made public only after I am cleared and loom-dsl is public
- so_that: publishing the engine reveals nothing the program keeps private
- points: 3
- rank: 2
- depends_on:
  1. st001-moves-to-loom-dsl
- architecture:
  1. engine

<!-- field: problem -->
## Problem

Retired on 2026-12-04, with ep002-move-to-loom-dsl. st043-the-tree-is-audited and st044-the-public-copy take its place.

The history carries issue numbers and planning text from the program. Nothing here becomes public before the author records the clearance in020 R3.1 asks for, in the week between the author's employments when Mesh Intelligence Corporation is restarted.

<!-- field: goals -->
## Goals

- G1: caramel-oxide is public with nothing private in its history or text.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

An audit of the history and text lists every private name and planning reference, and the author decides how the history is published.

<!-- req: R1.2 -->
### R1.2

The repository carries its licence, MIT, with SPDX lines and Cargo metadata matching it, and goes public after the clearance and after loom-dsl does.

<!-- field: non_goals -->
## Non-goals

- Making loom-dsl public, which loom-specification plans.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The audit is recorded with the author's decision, and the public repository names no private repository.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- audit record (R1.1)
- private-name grep over the public history (R1.2)
- repository visibility (R1.2)

<!-- field: applicability -->
#### Applicability

local
