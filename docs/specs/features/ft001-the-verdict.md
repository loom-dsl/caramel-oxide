---
id: ft001-the-verdict
title: "The verdict: caramel check reads a declaration set and says what Loom says"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep001-loom-2-engine
- architecture:
  1. syntax
  1. model
  1. check
  1. cli

<!-- field: problem -->
## Problem

Nothing in Rust reads a Loom declaration today. Loom 2.0 holds 84 active statements, and the 46 that bind the specification plus the 23 that bind the processor are the statically checkable ones; 51 of them carry fixtures with expected verdicts. This feature is the first vertical slice of the pipeline: syntax parses YAML into a spanned tree with saphyr, model maps it into the typed kinds by hand so every field keeps its source, and check runs every static statement as a pure function whose findings cite the statement id and the span. The same findings feed three consumers: the CLI's rendering, the fixture harness, and the results file in loom-specification's format (ep002 st003). The check core builds for wasm32, which is what the loom-dsl site's live checker consumes (loom-specification st006).

<!-- field: goals -->
## Goals

- G1: A declaration set gets a located, statement-citing verdict from one command, and the specification's static fixtures agree with it.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`caramel check <paths>` loads a declaration set and prints each finding with its statement id, source span, and message, exiting nonzero on any finding.

<!-- req: R1.2 -->
### R1.2

Every active specification and processor statement that carries fixtures passes them: positive fixtures are accepted and negative fixtures are refused with that statement's finding.

<!-- req: R1.3 -->
### R1.3

The core crate builds for wasm32 with the checker usable from it, and the conformance run writes the results file in loom-specification's format.

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is its findings: for any declaration set, the specification's fixtures and generated sets alike, `caramel check` writes its findings in a machine-readable form, each with its statement id, source span, and the path within the document to the node it concerns, which the differential suite's adapter (in020 R5.3) reads to compare them with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- Running a machine, which ft002-the-scripted-run brings.
- Verdicts for statements whose checks loom-specification has not yet defined apart from the Go engine's tests; those are filed there as gaps.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The fixture sweep matches every expected verdict, the wasm32 build of the core passes, and the results file validates against loom-specification's format.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- fixture sweep against v2.0 fixtures (R1.1, R1.2)
- cargo build --target wasm32-unknown-unknown for the core (R1.3)
- results file validation (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

On the specification's fixtures and on a declaration set no fixture covers, `caramel check` writes machine-readable findings carrying each finding's statement id, source span, and node path, and a snapshot test fixes their form.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- snapshot tests of the machine-readable findings over the fixtures and a generated declaration set (R1.4)

<!-- field: applicability -->
#### Applicability

local
