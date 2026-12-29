---
id: st007-the-checker
title: "Every fixtured static statement passes the sweep"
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
- i_want: "the check component built: each static statement a pure function over the model, swept by the fixture harness"
- so_that: caramel-oxide's verdict on the static statements is the specification's own
- points: 5
- rank: 7
- depends_on:
  1. st005-the-fixture-sweep-spec
  1. st006-syntax-and-model
- architecture:
  1. check

<!-- field: problem -->
## Problem

With the model in hand (st006) and the sweep specified (st005), the checks themselves land. Each static check is a pure function from the model to findings, citing its statement id (decision 6). The harness runs the fixture set the test suite defines: positive fixtures are accepted, negative fixtures refused with that statement's finding. A clean set comes out as the typed witness the engine will require (decision 3), which is how the slice hands off to ft002.

<!-- field: goals -->
## Goals

- G1: The fixture sweep matches every expected verdict the test suite states.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

Each statically checkable statement the test suite covers is a pure function in the check component whose findings cite that statement's id.

<!-- req: R1.2 -->
### R1.2

The fixture harness sweeps the test suite's fixture set: every positive fixture is accepted and every negative fixture refused with the expected statement's finding.

<!-- req: R1.3 -->
### R1.3

A declaration set with no findings yields the checked, typed value the engine's constructor will require.

<!-- field: non_goals -->
## Non-goals

- Rendering findings or writing the results file, which st008 brings.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The sweep reports every fixture with its expected verdict matched, and a clean set yields the checked value.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- the fixture sweep against the test suite's expectations (R1.1, R1.2)
- a unit test constructing the checked value from a clean set (R1.3)

<!-- field: applicability -->
#### Applicability

local
