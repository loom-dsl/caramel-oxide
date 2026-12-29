---
id: ft003-the-first-real-tool
title: "The first real tool: an exec tool runs a process through the native host"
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

Up to ft002 nothing has a side effect. This feature brings the first I/O adapter: caramel-oxide-host, the tokio crate that performs the engine's effects for real. An exec tool declared in YAML runs as a process, its outcomes map to the declared signals as Loom's exec statements require, and the declared timeout is the host's to apply, resumed into the engine as the timeout signal. The engine does not change: the host is the first consumer of the same effect exchange the scripted host already drives, which is what keeps the core's conformance claims untouched by I/O.

<!-- field: goals -->
## Goals

- G1: A machine whose tools are exec tools runs end to end with real processes, and only the host knows.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

caramel-oxide-host performs a dispatch effect for an exec tool as a real process and resumes the engine with the outcome mapped to the declared signal.

<!-- req: R1.2 -->
### R1.2

The host applies the declared timeout to the call it drives and resumes with the timeout signal, and a run stopped from outside keeps its record to the last completed tool.

<!-- req: R1.3 -->
### R1.3

`caramel run` drives a checked machine of exec tools end to end with the native host.

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is its exec effects: under scripted inputs, the trace records each exec effect caramel-oxide dispatches with its payload and the signal it resumes with, in loom-specification's trace format, which the differential suite's adapter (in020 R5.3) reads to compare with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- Network tools, which ft004-the-declared-wire brings.
- Any I/O dependency entering the core crate.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

An exec machine runs end to end with its declared outcome mapping, a hanging tool resumes as the timeout signal, and the core's dependency list is unchanged.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- end-to-end exec run (R1.1, R1.3)
- timeout and interruption runs (R1.2)
- core dependency check in the gate (R1.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The trace of a scripted run with exec tools records each dispatched effect, its payload, and the resuming signal, validates against loom-specification's trace schema, and a snapshot test fixes it.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- trace schema validation and snapshot tests over a scripted exec run (R1.4)

<!-- field: applicability -->
#### Applicability

local
