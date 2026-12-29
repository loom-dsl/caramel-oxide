---
id: st021-every-word-passes-the-check
title: "Every word of an sdlc-manager release passes the checker, or its finding holds"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: implementer of caramel-oxide
- i_want: "the checker to accept the declarations sdlc-manager ships, and to say why where it does not"
- so_that: "the engine can run only checked machines and still run every word"
- points: 3
- rank: 21
- architecture:
  1. model
  1. check
  1. cli

<!-- field: problem -->
## Problem

The engine accepts only a machine that the checker passed (decision 3), so a word that the checker refuses cannot run. On 2026-12-03 `caramel check` accepted 34 of the 84 profiles in .sdlc-manager/agents. It gave findings on 34, and for 16 it could not resolve a reference. `agent-kernel --validate-config` accepted all 84. The checker passes all of Loom 2.0.0's fixtures, so either the fixtures do not hold these cases or sdlc-manager breaks a statement that the Go engine does not enforce.

| cause | statements | where |
| --- | --- | --- |
| a profile's `packages`, and a reference that starts with a package's name | none: Loom 2.0 states packages for an application | 16 profiles |
| a machine template judged as a machine of its own | R-MACH-001 (no `name`), R-MACH-011 (a label that is a parameter) | 19 templates in .sdlc-manager/units |
| a REST definition judged before its fragment is expanded | R-REST-001 (no `version`) | 27 profiles |
| a tool fragment judged before its parameters are bound | R-TOOL-001, R-TOOL-007, and R-PROF-007 for the tool it makes | .sdlc-manager/units/people-word.yaml, 5 profiles |
| a type named in a unit that does not import it | R-TOOL-001 | .sdlc-manager/units/plan-write.yaml |

<!-- field: goals -->
## Goals

- G1: A finding of `caramel check` on an sdlc-manager word is a fault in that word.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

Each cause is settled by the text of the statement and is one of three: a fault in the checker, which is mended here; a fault in sdlc-manager, which is an issue there; or a question that Loom 2.0 leaves open, which is an issue in loom-specification with the reading the checker takes until it is answered.

<!-- req: R1.2 -->
### R1.2

A template, a fragment, or a definition that is meant to be composed or expanded is judged where it is used, with its parameters bound. Loading one on its own still finds what is wrong whatever its parameters are.

<!-- req: R1.3 -->
### R1.3

A reference through a package resolves against the core root, which the command line gives.

<!-- req: R1.4 -->
### R1.4

A test checks every profile under .sdlc-manager/agents. Each one passes, or the test lists the findings that stand, each with the issue it belongs to. When the repository takes a new sdlc-manager release, the same test runs over it.

<!-- req: R1.5 -->
### R1.5

The fixture sweep still passes.

<!-- field: non_goals -->
## Non-goals

- Accepting a declaration because `agent-kernel` accepts it, against a statement.
- Fixtures in loom-specification. An issue there can propose one.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The test over every profile passes, and each finding it lists, if there is one, names an open issue.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- cargo test --workspace, with the test over .sdlc-manager/agents (R1.1, R1.2, R1.3, R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The fixture sweep passes as before.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- cargo test -p caramel-oxide --test fixture_sweep (R1.5)

<!-- field: applicability -->
#### Applicability

local
