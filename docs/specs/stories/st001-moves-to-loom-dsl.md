---
id: st001-moves-to-loom-dsl
title: "caramel-oxide moves to loom-dsl, private"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep002-move-to-loom-dsl
- as_a: maintainer of the Rust engine
- i_want: the repository transferred to loom-dsl, private, with its docs and manifests naming the new homes
- so_that: the engine sits beside the language it implements
- points: 2
- rank: 1
- architecture:
  1. engine

<!-- field: problem -->
## Problem

Retired on 2026-12-04, with ep002-move-to-loom-dsl: loom-dsl went dark on 2026-11-28, and this repository stays in mesh-intelligence.

The README, VISION, ep001, and srd001 name mesh-intelligence/loom-specification and mesh-intelligence/declarative-agents.

<!-- field: goals -->
## Goals

- G1: caramel-oxide is in loom-dsl and builds there.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The repository is transferred to loom-dsl, private, and its local checkout moves to `~/GITHUB/loom-dsl/caramel-oxide`.

<!-- req: R1.2 -->
### R1.2

Its docs and Cargo manifests name loom-dsl/loom-specification and loom-dsl/air-apparent, and tpm's srd070 entry names the new home through a tpm issue.

<!-- field: non_goals -->
## Non-goals

- Making it public, which st002 does.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The repository is in loom-dsl, private, builds and tests, and names neither old home.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- cargo build and cargo test (R1.1)
- git grep for the old homes (R1.2)

<!-- field: applicability -->
#### Applicability

local
