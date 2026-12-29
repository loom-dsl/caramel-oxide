---
id: ft002-the-scripted-run
title: "The scripted run: a checked machine runs against scripted tool results"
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
  1. engine

<!-- field: problem -->
## Problem

Loom 2.0's 11 runtime statements carry no evidence a second engine can share: each is proven only by a Go test in the Go engine's repository. The sans-io engine makes the evidence portable: `Engine::new` accepts only the `Checked<Machine>` the checker produced, `next_step()` returns a dispatch effect or the finished record, and `resume()` feeds a result back, so a host that reads tool results from a script replays a run with no I/O and no mocking machinery. The record of (state, tool, signal) transitions is the artifact everything else reads: the trace fixtures loom-specification has yet to define, the differential runner against air-apparent's engine (srd001-subsystem R2.2), and the engines' rows on the loom-dsl site.

<!-- field: goals -->
## Goals

- G1: A checked machine runs to its record from scripted tool results alone, identically on native and wasm32.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The engine's runtime surface is the effect exchange: `next_step()` and `resume()`, with the step budget checked between resumes, and the core crate holds no I/O or async-runtime dependency.

<!-- req: R1.2 -->
### R1.2

`caramel run --script <file>` runs a checked declaration against a script of tool results and writes the transition record, and the record is complete at every pause.

<!-- req: R1.3 -->
### R1.3

The same declaration and script produce the same record on native and wasm32, and a run the specification leaves undetermined is filed as a loom-specification issue rather than settled here.

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is its traces: for any scripted run, caramel-oxide writes the run's transition trace in loom-specification's trace format, which the differential suite's adapter (in020 R5.3) reads to compare with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- Real tools, which ft003-the-first-real-tool brings.
- The trace-fixture format, which loom-specification defines; this feature supplies its first consumer.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A scripted run produces the expected record, byte-identical between native and wasm32, and a run cut short leaves a complete record up to its last completed tool.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- scripted runs with snapshot records (R1.1, R1.2)
- native and wasm32 record comparison (R1.3)
- interrupted-run record check (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The trace of a scripted run, on a trace fixture and on a run no fixture covers, validates against loom-specification's trace schema, and a snapshot test fixes it.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- trace schema validation and snapshot tests over a fixture's run and an uncovered run (R1.4)

<!-- field: applicability -->
#### Applicability

local
