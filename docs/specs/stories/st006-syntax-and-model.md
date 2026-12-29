---
id: st006-syntax-and-model
title: "A declaration set parses into the typed model with its spans"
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
- i_want: "the syntax and model components built: YAML into a spanned tree, the tree hand-mapped into typed Loom kinds"
- so_that: every later component reads typed kinds that keep their source
- points: 5
- rank: 6
- depends_on:
  1. st004-the-verdict-spec
- architecture:
  1. syntax
  1. model

<!-- field: problem -->
## Problem

Nothing in Rust reads a Loom declaration. Decision 2 settles the split: saphyr parses the YAML text into a spanned tree, and a hand-written mapping, not serde derive, turns the tree into the model's kinds, so every field keeps its span, rejection is exactly what Loom 2.0 states, and a refusal is a finding that cites its statement. Decisions 1 and 4 bound the work: these components live in the core crate, which carries no I/O dependency and builds for wasm32.

<!-- field: goals -->
## Goals

- G1: The core parses and maps a declaration set, and refuses a malformed one with located, statement-citing findings.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The syntax component parses YAML into a tree whose every node carries its source span.

<!-- req: R1.2 -->
### R1.2

The model component maps the tree into the typed Loom kinds by hand, keeping each field's span and refusing what 2.0 refuses with a finding that cites the statement and the span.

<!-- req: R1.3 -->
### R1.3

Both live in the core crate, which carries no I/O dependency and builds for wasm32-unknown-unknown.

<!-- field: non_goals -->
## Non-goals

- Checking the statements' static rules, which st007-the-checker brings.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The specification's valid examples map into the model, malformed inputs yield statement-citing findings with spans, and the core builds for wasm32.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- snapshot tests over parsed and mapped declaration sets (R1.1, R1.2)
- negative-input tests asserting statement id and span on each finding (R1.2)
- cargo build --target wasm32-unknown-unknown for the core (R1.3)

<!-- field: applicability -->
#### Applicability

local
