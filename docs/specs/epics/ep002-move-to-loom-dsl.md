---
id: ep002-move-to-loom-dsl
title: "caramel-oxide moves to loom-dsl and goes public with it"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: technical program manager
- horizon: 2027-W02..2027-W52
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/initiatives/in020-loom-dsl.md
- architecture:
  1. engine

<!-- field: problem -->
## Problem

Retired on 2026-12-04. loom-dsl went dark on 2026-11-28, and this repository stays in mesh-intelligence. ep007-a-public-copy takes the place of R1.2 and R1.3, and nothing takes the place of R1.1.

caramel-oxide, the program's Rust Loom engine, sits in mesh-intelligence, and its README, VISION, ep001, and srd001 name loom-specification and declarative-agents there. In the program's first sprint of 2027, 2027-W02 to 2027-W04 it moves to loom-dsl, private, with loom-specification and air-apparent, and it goes public after loom-dsl does, once the author is cleared. The loom-dsl site shows each engine's verdict on the statements and the examples it runs from a results file in loom-specification's format (in020 R4.2, R4.3).

<!-- field: goals -->
## Goals

- G1: caramel-oxide is in loom-dsl, private, and reads the specification from loom-specification's new home.
- G2: caramel-oxide goes public after loom-dsl, with nothing private in its history and its licence in place.
- G3: Each caramel-oxide release publishes its results in loom-specification's format.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The repository moves to loom-dsl, private, its docs and manifests name the new homes, and its checkout and tpm's srd070 entry follow.

<!-- req: R1.2 -->
### R1.2

The history and text are audited for publication, the licence is in place, and it goes public after the clearance and after loom-dsl.

<!-- req: R1.3 -->
### R1.3

Each release carries the harness's verdict on each 2.0 statement and the examples that run on it, in loom-specification's results format.

<!-- field: non_goals -->
## Non-goals

- Implementing Loom 2.0, which ep001 plans.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The repository is in loom-dsl, private, it builds and tests, and every link to it from the program resolves.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)

<!-- field: tests -->
#### Tests

- cargo build and cargo test (R1.1)
- repository location and visibility (R1.1)
- link check (R1.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The audit is recorded and the repository is public only after the clearance and after loom-dsl.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- audit record (R1.2)
- repository visibility (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A release's results file validates against loom-specification's format and lists the examples that ran on it.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- format validation of the results asset (R1.3)

<!-- field: applicability -->
#### Applicability

local
