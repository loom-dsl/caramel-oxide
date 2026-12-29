---
id: st028-every-word-starts-offline
title: "Every model-free word starts in a test of sdlc-manager that runs offline"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: maintainer of sdlc-manager
- i_want: "each model-free word started by a test that needs no credential and no network"
- so_that: "the word can be compared on both engines before it changes engines, and a change that breaks it is found here and not in a program's tracker"
- points: 5
- rank: 28
- architecture:
  1. cli

<!-- field: problem -->
## Problem

The comparison of st024-two-engines-compared sees a word only when a test of sdlc-manager's suite starts it. It runs the suite with no credential and with no network but the suite's own stand-in for GitHub, so that nothing is written twice and no secret is near a record. Over sdlc-manager/v0.20261203.1, 25 of the 75 model-free words were started by no such test (the list is on mesh-intelligence/caramel-oxide#202):

| started only by | words |
| --- | --- |
| integration targets that need the real GitHub (17) | approve, assign, comment, goals-plan, goals-push, issue-link, labels, onboard, peer-read, plan-backlog, plan-push, reconcile, recur, reports-init, setup, status-issues, unassign |
| tests that need the Go engine's source, to convert a corpus or to audit one that cites it (8) | admit, architecture-status, backlog-author, backlog-reviewer, draft-check, epic-issues, issue-list, reviewer |

The release after it added four words: plate, idea-add, idea-end, and idea-list.

The work is in mesh-intelligence/sdlc-manager, whose suite has the stand-in. The story is here because this epic's gate needs it.

<!-- field: goals -->
## Goals

- G1: No model-free word of sdlc-manager depends on the real GitHub, or on the Go engine's source, to be tested.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

Each model-free word of sdlc-manager's main is started by at least one test that passes with no credential and no network but the suite's stand-in, in the suite's normal mode and in its installed mode.

<!-- req: R1.2 -->
### R1.2

The tests of a word hold one run that ends in its Done state, or in Passed for `corpus-audit` and `corpus-critic`, with what it wrote to the stand-in or to the disk, and one run that the word refuses.

<!-- req: R1.3 -->
### R1.3

A test that needs a Markdown corpus lays down one that the suite holds. It converts none with the Go engine's source.

<!-- req: R1.4 -->
### R1.4

The test of reports-init comes first, because st023-the-first-words-run runs that word and st024 compares it.

<!-- req: R1.5 -->
### R1.5

A release of sdlc-manager has the tests, and this repository takes it. The work is in mesh-intelligence/sdlc-manager: #429, #433, #435, #437, and #441 are in sdlc-manager/v0.20261203.3, and #446, the runs that are refused, is in sdlc-manager/v0.20261203.4, which this repository took in mesh-intelligence/caramel-oxide#242. The evidence is in eng04-two-engines-over-a-release and in the comments of mesh-intelligence/caramel-oxide#151.

<!-- field: non_goals -->
## Non-goals

- The words with a model.
- Changing what a word does so that its test passes. A fault that a test finds is an issue of its own.
- Replacing the integration targets that use the real GitHub.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The comparison, with agent-kernel as both engines, lists no model-free word of the release as not run.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- cargo xtask compare over the release that has the tests (R1.1, R1.3, R1.4, R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Each word's tests show a finished run and a refused one.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- sdlc-manager's suite in the installed mode, with GH_TOKEN unset (R1.2)

<!-- field: applicability -->
#### Applicability

local
