---
id: st008-the-command-and-the-results
title: "caramel check says the verdict and writes the results file"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ft001-the-verdict
- as_a: user of caramel-oxide
- i_want: "the cli component built: `caramel check \u003cpaths\u003e` printing each finding and the conformance run writing the results file"
- so_that: the slice ends in a command anyone can run and a verdict other repositories can read
- points: 3
- rank: 8
- depends_on:
  1. st007-the-checker
- architecture:
  1. cli

<!-- field: problem -->
## Problem

The pipeline exists but nothing invokes it. The cli component (clap for the interface, miette for rendering, both outside the core per the technology choices) loads the paths, runs the checker, prints each finding with its statement id, span, and message, and exits nonzero on any finding. The conformance run writes the results file in the format loom-specification's st005 defines, which ep002's st003 then publishes with each release; until that format is agreed the file tracks its draft, and the dependency is carried here rather than hidden. The core's checker is also callable from the wasm32 build, which the loom-dsl site's live checker consumes (loom-specification st006).

<!-- field: goals -->
## Goals

- G1: One command gives the verdict ft001 promises, and the conformance run leaves a file another repository can read.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`caramel check <paths>` prints each finding with its statement id, source span, and message, and exits nonzero on any finding and zero on none.

<!-- req: R1.2 -->
### R1.2

The conformance run writes the results file in loom-specification's results format.

<!-- req: R1.3 -->
### R1.3

The checker is callable from the core's wasm32 build.

<!-- field: non_goals -->
## Non-goals

- Publishing the results file with each release, which st003-results-in-the-shared-format brings.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The command exits as specified on a passing and on a failing set, the results file validates against loom-specification's format, and a wasm32 call of the checker returns findings.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- CLI tests over a passing and a failing declaration set (R1.1)
- validation of the results file against loom-specification's schema (R1.2)
- a wasm32 smoke test calling the checker (R1.3)

<!-- field: applicability -->
#### Applicability

local
