---
id: st003-results-in-the-shared-format
title: "Each caramel-oxide release publishes its results in loom-specification's format"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep007-a-public-copy
- as_a: implementer of caramel-oxide
- i_want: each release to carry caramel-oxide's verdict on every 2.0 statement and the examples that pass on it, in loom-specification's format
- so_that: a reader sees where caramel-oxide stands beside air-apparent, statement by statement and example by example
- points: 3
- rank: 3
- architecture:
  1. engine

<!-- field: problem -->
## Problem

ep001's conformance harness runs the 2.0 fixtures and reports each statement's verdict (its R3.1), and its releases publish what the differential suite compares with air-apparent's (R3.2). loom-specification defines the results format (its st005), and air-apparent publishes in it (its st030). No release of loom-specification has the format yet, so this story waits for one (mesh-intelligence/caramel-oxide#112). in020 R4.1 moves the examples out of air-apparent once caramel-oxide runs one of them, if that comes before the planned move, so the first example caramel-oxide runs matters to the plan.

<!-- field: goals -->
## Goals

- G1: Every release says, in the shared format, which statements and examples pass on it.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

Each release carries, as a release asset, a results file in loom-specification's format with the harness's verdict on each 2.0 statement.

<!-- req: R1.2 -->
### R1.2

The file lists the examples whose expected traces in loom-specification's conformance suite the release matches (in020 R5.1), from the examples repository or, before the examples move, from air-apparent's `applications/` folder, and the release that first runs one says so in its notes.

<!-- req: R1.3 -->
### R1.3

A release fails when the results file is missing or does not validate against the format.

<!-- field: non_goals -->
## Non-goals

- Implementing the statements, which ep001 plans.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A release's results file validates against loom-specification's format, names every 2.0 statement, and lists the examples whose expected traces it matched.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- format validation of the results asset (R1.1, R1.3)
- statement count against the specification (R1.1)
- examples list against the expected traces (R1.2)

<!-- field: applicability -->
#### Applicability

local
