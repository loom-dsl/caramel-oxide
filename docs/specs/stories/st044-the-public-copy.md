---
id: st044-the-public-copy
title: "petar-djukic/caramel-oxide holds each release, and is public once the author is cleared"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep007-a-public-copy
- as_a: reader of the Loom papers
- i_want: the engine's source and its releases in a repository that I can open
- so_that: I can build the engine and check what it does
- points: 5
- rank: 44
- depends_on:
  1. st043-the-tree-is-audited
- architecture:
  1. engine

<!-- field: problem -->
## Problem

There is no repository petar-djukic/caramel-oxide. The copies of air-apparent, sprint-weaver, and kernel-of-truth have the same shape: one commit for a release, with its tag, its notes, and its files, and none of the private history (in020 R3.3). Nothing becomes public before the clearance that in020 R3.1 asks for. `cargo xtask release --publish` makes the GitHub release of mesh-intelligence/caramel-oxide alone (st038-a-published-release).

<!-- field: goals -->
## Goals

- G1: One command publishes a release to the copy, the first one and each later one.

<!-- req: R1 -->
## R1 - The copy

<!-- req: R1.1 -->
### R1.1

One command takes a released tag, leaves out what the owner decided in st043-the-tree-is-audited, and makes one commit of it on the copy's main, with the tag, the notes, and the program of the release. It refuses a tree on which the check of st043 R2.2 fails.

<!-- req: R1.2 -->
### R1.2

Its first run writes to petar-djukic/caramel-oxide while that is private. The owner makes the repository, or says yes to it at the time.

<!-- req: R1.3 -->
### R1.3

The copy's README says what the engine is, how it is built and tested, under which licence, and that the work happens elsewhere.

<!-- req: R2 -->
## R2 - Public

<!-- req: R2.1 -->
### R2.1

From a clone of the copy, with no credential for GitHub, the engine builds and its tests pass. What needs the Go engine or a private repository says that it was skipped. It says so in the copy alone: in this repository, a missing part still fails the gates (#310).

<!-- req: R2.2 -->
### R2.2

The copy becomes public once the clearance is recorded in tpm, on the owner's word at the time, and before air-apparent's public copy is archived.

<!-- field: non_goals -->
## Non-goals

- Issues and pull requests from the public, which the owner decides on when the copy is public.
- A package on crates.io.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A clone of the copy has one commit for each published release, at its tag, and builds and passes its tests with no credential.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- git log over the copy (R1.1, R1.2)
- cargo build and cargo test from a clone, in an environment with no credential (R1.3, R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The copy was private until the clearance was recorded and the owner said yes.

<!-- field: traces -->
#### Traces

- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the date of the clearance beside the repository's visibility (R2.2)

<!-- field: applicability -->
#### Applicability

local
