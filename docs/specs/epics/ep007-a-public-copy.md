---
id: ep007-a-public-copy
title: "caramel-oxide has a public copy under petar-djukic, once the author is cleared"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-06..2027-01-12
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.1/docs/specs/initiatives/in020-loom-dsl.md
- architecture:
  1. engine
- plan:
  1. "2026-12-08: st043-the-tree-is-audited"
  1. "2026-12-08: st044-the-public-copy"
  1. "2027-01-12: st054-the-linux-image"

<!-- field: problem -->
## Problem

The program's plan for going public has snapshots without history under petar-djukic, public only once the author is cleared (in020-loom-dsl R3.1 and R3.3 to R3.6). It names air-apparent, sprint-weaver, and kernel-of-truth. air-apparent is archived once its copy is public, and Loom's later work goes to caramel-oxide. Without a copy of caramel-oxide the public would see an archived engine and nothing after it.

The plan that this repository had, ep002-move-to-loom-dsl, is of 2026-11-25. It moves the repository to the organization loom-dsl, which went dark on 2026-11-28. The owner decided on 2026-12-04 that caramel-oxide goes public by the same route as the other three, and this epic takes the place of ep002.

Nothing was audited yet. The tree names the program's private repositories in its README, its docs, its tests, and the choosing program, and it has the records of the program's tracker under `status/`. It also holds Loom 2.0 itself, vendored from loom-specification under `crates/caramel-oxide/tests/loom-specification`, so the copy makes that text public with it. On 2026-12-06, 97 files outside `.sprint-weaver` and `status/` named mesh-intelligence, Nokia, or Cohere. The tests over the vendored words read `.sprint-weaver`, and sprint-weaver carries no licence yet (in020 R3.4); one test reads a report under `status/`.

On 2026-12-06 the owner put this epic in the sprint that ends on 2026-12-08, to be worked after the bake-off. What the audit and the copy need is a published release, and caramel-oxide/v0.20261206.0 is one, so the epic no longer waits on ep009-the-engine-is-released. The sprint ends at the private copy, verified from a clone. Going public waits on the clearance (in020 R3.1), and st003-results-in-the-shared-format waits on loom-specification's results format (#112).

On 2026-12-06 the owner also chose petar-djukic/ows-examples for the Open Workflow applications that the owner's articles point to (tpm's ep010-ows-examples). Those whose steps are Loom agents run them on caramel-oxide in a kind cluster, so the copy also publishes an image for Linux of each release, by 2027-01-12, when kettle-corps's chart is due (st054-the-linux-image).

<!-- field: goals -->
## Goals

- G1: A public repository, petar-djukic/caramel-oxide, holds each release of the engine, with nothing private in its text and none of the private history.
- G2: It builds and passes its tests for a reader who has no access to a private repository.
- G3: Each release says, in the format that all engines share, which Loom statements and examples pass on it.
- G4: Each release in the copy has an image for Linux, pulled by its version, that runs the engine's agents in a cluster.

<!-- req: R1 -->
## R1 - Before the copy

<!-- req: R1.1 -->
### R1.1

An audit of the tree at a release lists each private name, each planning reference, and all outside code with its licence. The owner decides for each kind whether it is reworded or left out of the copy (st043-the-tree-is-audited).

<!-- req: R1.2 -->
### R1.2

What the audit finds is mended by issues here, before the copy is made. The private repository stays the place of the work, and it keeps its name and its history.

<!-- req: R2 -->
## R2 - The copy

<!-- req: R2.1 -->
### R2.1

petar-djukic/caramel-oxide is made private. It holds one commit of this repository's main at a release, with the release's tag, notes, and program, and it is built and tested from there before anybody else sees it (st044-the-public-copy).

<!-- req: R2.2 -->
### R2.2

It becomes public only once in020 R3.1's clearance is recorded, and on the owner's word at the time. It is public before air-apparent's public copy is archived (in020 R3.6), so that there is an engine to go on with.

<!-- req: R2.3 -->
### R2.3

Each later release is published to the copy in the same way, as one commit more, by one command.

<!-- req: R2.4 -->
### R2.4

Each release in the copy has an image for Linux on amd64 and arm64, built in the copy from the release's tag and pushed to ghcr.io/petar-djukic/caramel-oxide at its version, private while the copy is (st054-the-linux-image).

<!-- req: R3 -->
## R3 - What a release says

<!-- req: R3.1 -->
### R3.1

Each release carries the conformance run's verdict on each Loom 2.0 statement and the examples that pass on it, in loom-specification's results format, once loom-specification has defined it (st003-results-in-the-shared-format).

<!-- field: non_goals -->
## Non-goals

- Moving the repository, or the work, out of mesh-intelligence.
- Publishing this repository's history.
- A package on crates.io, or for a package manager.
- A public copy of loom-specification, which is for the program's plan to decide.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The audit is recorded with the owner's decision on each kind of finding, and no finding is open when the copy is made.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- the audit's record in docs/engineering (R1.1)
- a search for the private names over the tree of the release (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The copy holds one commit for each published release and no private name. It was verified while it was private, and became public only after the clearance was recorded.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- field: tests -->
#### Tests

- git log over the copy: one commit for each release, at its tag (R2.1, R2.3)
- cargo build and cargo test from a clone of the copy, with no GitHub credential (R2.1)
- the clearance's date beside the date on which the copy became public (R2.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A release's results file validates against loom-specification's format.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- format validation of the results file (R3.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

The image of each release in the copy is pulled by its version and checks a Loom 2.0 fixture.

<!-- field: traces -->
#### Traces

- [R2.4](#r24)

<!-- field: tests -->
#### Tests

- docker run of the pulled image on amd64 and arm64 (R2.4)

<!-- field: applicability -->
#### Applicability

local
