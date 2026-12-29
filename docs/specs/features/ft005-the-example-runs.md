---
id: ft005-the-example-runs
title: "The example runs: agent-architecture end to end on caramel-oxide"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep001-loom-2-engine
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

agent-architecture is the smallest of the Go engine's example applications, 72 files, living under declarative-agents `applications/` until ep010 moves the examples out. Running it is the capstone of the tracer line: the checker reads a declaration set someone else wrote, the engine runs it, and the host carries its tools, with the model behind the dialect adapter. A recorded run is the test evidence; a live run is the demo. The program has a stake in the date: in020 R4.1 moves the examples out of air-apparent early once caramel-oxide runs one of them, and each engine's results file lists the examples that pass (in020 R4.2), so this run changes both engines' published rows.

<!-- field: goals -->
## Goals

- G1: A real application written for the Go engine checks and runs on caramel-oxide, and the program hears about it.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

agent-architecture's declarations check clean, and a gap between what it uses and what the specification states is filed with loom-specification, not patched around.

<!-- req: R1.2 -->
### R1.2

The application runs end to end on caramel-oxide with its tools through the host, a recorded run as the evidence, and its scripted run's trace matches the expected trace loom-specification's conformance suite holds for it (in020 R5.1).

<!-- req: R1.3 -->
### R1.3

The release's results file lists the example, and the early examples move (in020 R4.1) is raised to the program when this lands.

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is the example's trace: caramel-oxide writes the trace of agent-architecture's scripted run in loom-specification's trace format and publishes it with the release, which the differential suite's adapter (in020 R5.3) reads to compare with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- The other examples, which follow in the loom-examples repository.
- Matching the Go engine's internals; the engines compare on transition records.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The example checks clean, a recorded run completes end to end, and the results file lists it.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- check over the example's declarations (R1.1)
- recorded end-to-end run (R1.2)
- results file entry (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The release carries the trace of agent-architecture's scripted run, and it validates against loom-specification's trace schema.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- trace schema validation of the release's example trace (R1.4)

<!-- field: applicability -->
#### Applicability

local
