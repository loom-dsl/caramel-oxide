---
id: ft004-the-declared-wire
title: "The declared wire: a REST tool from its declaration, a model behind a dialect"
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

<!-- field: problem -->
## Problem

Loom states that a REST tool is built from its declaration, endpoint, method, and schema, rather than written as code, and that a model is reached through a declared dialect. The split of this architecture puts the boundary where it belongs: the core builds the complete request description at load time, where the checker already validated it, and the host executes the description with reqwest and maps the response to the declared signals. The model is not a special case; the dialect adapter is the same effect path with a different mapping. The tests run against local stub servers and a recorded dialect exchange, so this feature needs no live provider and no credentials.

<!-- field: goals -->
## Goals

- G1: Extending an agent's reach over the wire is a YAML edit, proven against local stubs.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A REST tool declared as endpoint, method, and schema is constructed at load time as a request description the checker validated, with no code written for the tool.

<!-- req: R1.2 -->
### R1.2

The host executes the description against a local stub server and resumes with the response mapped to the declared signals, as Loom's REST statements require.

<!-- req: R1.3 -->
### R1.3

One model turn runs through the declared dialect against a recorded stub, through the same effect path as every other tool.

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is its requests: against local stubs, the trace records each REST request caramel-oxide dispatches, method, path, and body, beside the stubbed response it resumes with, in loom-specification's trace format, which the differential suite's adapter (in020 R5.3) reads to compare with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- Live providers, credentials, or rate limits; the stubs are the evidence.
- The WASM host's wire adapter, which follows the native one.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A machine reaches a stub server through a declared REST tool and a recorded dialect turn, with the request descriptions built at load time.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- declared REST tool against a local stub (R1.1, R1.2)
- one recorded dialect turn (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The trace of a run against local stubs records each request's method, path, and body beside its stubbed response, validates against loom-specification's trace schema, and a snapshot test fixes it.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- trace schema validation and snapshot tests over a stubbed run (R1.4)

<!-- field: applicability -->
#### Applicability

local
