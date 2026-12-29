---
id: st027-every-model-free-word
title: "Every model-free word of a release does the same on both engines"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: Product Owner of the Loom engines
- i_want: "the comparison to show no model-free word that differs and none that was not run"
- so_that: "the program can put caramel-oxide under its daily work next"
- points: 5
- rank: 27
- depends_on:
  1. st024-two-engines-compared
  1. st025-predicates-and-children
  1. st026-the-rest-client
  1. st028-every-word-starts-offline
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

This story closes the gate of in004 R3.2 for the words without a model. The stories before it build each kind of tool against its own tests. The comparison then shows what those tests missed, in words with up to 95 transitions. How much that is cannot be known before the first run, so the points are a guess.

53 words reach `corpus-read`, and five reach `corpus-critic`. They can run on caramel-oxide only with a release of sdlc-manager whose two corpus words run the command of ep003 R1.

<!-- field: goals -->
## Goals

- G1: No known difference between the engines is left open for a model-free word.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

This repository takes an sdlc-manager release whose corpus words run the command, and the comparison runs over that release.

<!-- req: R1.2 -->
### R1.2

Each difference is settled in one of three ways. caramel-oxide is mended; or a Loom statement says agent-kernel is wrong, and an issue in air-apparent or loom-specification says so; or the difference is one that no reader of the report can see, and the comparison's list names it with the reason.

<!-- req: R1.3 -->
### R1.3

The final table, with the versions of both engines and of sdlc-manager, is in docs/engineering, and it shows all the model-free words of the release as the same.

<!-- req: R1.4 -->
### R1.4

Two words also run on both engines outside the suite, in a checkout of a repository of the program, against the real GitHub and reading only: `check` and `issue-list`. Their reports are the same.

<!-- req: R1.5 -->
### R1.5

tpm's in004-loom-2-rust R3.1 and R3.2 can be marked as delivered for the words without a model, and the sprint review says so.

<!-- field: non_goals -->
## Non-goals

- The words with a model.
- Running the program's daily path on caramel-oxide (in004 R3.3).
- Speed. The comparison may record the time of each run, and nothing is decided by it.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The table shows every model-free word as the same, and none as different or not run.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- cargo xtask compare over the release, with its table in docs/engineering (R1.1, R1.2, R1.3, R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

`check` and `issue-list` give the same report on both engines in a real checkout.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- both words, run by hand on each engine in this repository, with the reports compared (R1.4)

<!-- field: applicability -->
#### Applicability

local
