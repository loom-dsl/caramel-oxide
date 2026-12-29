---
id: st005-the-fixture-sweep-spec
title: "The fixture sweep is specified and the specification's gaps are filed"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ft001-the-verdict
- as_a: implementer of caramel-oxide
- i_want: a test-suite document for the sweep over Loom 2.0's fixtures, and the gaps the sweep cannot read from the specification filed with loom-specification
- so_that: the checker is proven against the specification's own fixtures and no check's meaning is read out of the Go engine
- points: 2
- rank: 5
- depends_on:
  1. st004-the-verdict-spec
- architecture:
  1. check

<!-- field: problem -->
## Problem

51 of the 69 statically checkable statements carry fixtures, 45 binding the specification and 6 the processor, and 18 carry none. The fixture check names are defined only in agent-core's Go, which the clean room forbids reading (AGENTS.md). For the sweep to be specified here, each fixture's expected verdict has to be readable from mesh-intelligence/loom-specification itself; where it is not, that is a loom-specification issue, and the stall is recorded in the issue that hit it. ft001's non-goals already route the fixtureless statements the same way.

<!-- field: goals -->
## Goals

- G1: The sweep is defined by a test suite whose every expectation comes from loom-specification.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A test-suite document defines the sweep: the fixture set, how a positive and a negative fixture read, and the expected verdict of each fixture-carrying statement, citing where in loom-specification each expectation comes from.

<!-- req: R1.2 -->
### R1.2

Each expectation the specification does not state, and each fixtureless static statement, is filed as a loom-specification issue, linked from the test suite.

<!-- field: non_goals -->
## Non-goals

- Defining the results format, which loom-specification's st005 does.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The test suite names every fixture-carrying static statement with its expected verdicts, and every gap is an open loom-specification issue the test suite links.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- the corpus gate over the test suite (R1.1)
- a sweep of the test suite against the v2.0 statement list (R1.1)
- the linked issues resolve on loom-specification (R1.2)

<!-- field: applicability -->
#### Applicability

local
