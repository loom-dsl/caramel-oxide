---
id: st043-the-tree-is-audited
title: "The tree of a release is audited before a public copy is made of it"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep007-a-public-copy
- as_a: author of the Rust engine
- i_want: a list of all that the tree says about the program and takes from others
- so_that: the public copy reveals nothing that the program keeps private
- points: 5
- rank: 43
- depends_on:
  1. st038-a-published-release
- architecture:
  1. engine

<!-- field: problem -->
## Problem

On 2026-12-04 about 300 lines of 84 files name mesh-intelligence, Nokia, or Cohere: the README, the docs, the choosing program and its tests, and the comparison with the Go engine. `status/` is the program's tracker, and `.sdlc-manager` is vendored from a repository that has a public copy of its own. Loom 2.0 is vendored from loom-specification, and `trials/` has a trial over outside code.

On 2026-12-06, 97 files outside `.sprint-weaver` and `status/` name them, 183 lines of them in the code, its tests, the installer, and the README. The largest are the recorded REST fixture (70 lines) and the choosing program's list of repositories (37). The tests over the vendored words read `.sprint-weaver` and fail without it (#310), and sprint-weaver carries no licence yet (tpm's in020 R3.4). One test of ft003 reads a report under `status/`. The story's 5 points count the rewording issues of R2.1 with the audit.

<!-- field: goals -->
## Goals

- G1: The owner decides on a full list, once, and not name by name at the last moment.

<!-- req: R1 -->
## R1 - The audit

<!-- req: R1.1 -->
### R1.1

The audit goes over the tree of a release and not over the history, which the copy does not carry. It lists each private repository, person, customer, and path on a machine that a file names, and each link that a reader without access cannot open.

<!-- req: R1.2 -->
### R1.2

It lists each file that comes from elsewhere with its licence: `.sprint-weaver`, Loom 2.0, and what `trials/` holds. It says whether the licence allows a copy and which notice the copy has to carry.

<!-- req: R1.3 -->
### R1.3

For each kind of finding it recommends to reword it here or to leave the file out of the copy. `status/` is left out, as in air-apparent's copy (in020 R3.4). For `.sprint-weaver` it says what becomes of the tests that read it, while sprint-weaver has no licence, and it says the same of the test that reads `status/`.

<!-- req: R2 -->
## R2 - The decision

<!-- req: R2.1 -->
### R2.1

The audit is a document in docs/engineering, with the owner's decision on each kind. What is to be reworded becomes an issue here, and each is closed before st044-the-public-copy begins.

<!-- req: R2.2 -->
### R2.2

A check finds the names that the owner decided against, in the files that the copy holds, so a later change does not bring one back.

<!-- field: non_goals -->
## Non-goals

- Mending the private repository's history.
- The audit of loom-specification or of sprint-weaver.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The record names each kind of finding with its count, its recommendation, and the owner's decision, and each file from elsewhere with its licence.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- owner review of the record (R1.1, R1.2, R1.3, R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The check passes over the tree, and it fails over one with a private name put in.

<!-- field: traces -->
#### Traces

- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- a test of the check, with and without such a name (R2.2)

<!-- field: applicability -->
#### Applicability

local
