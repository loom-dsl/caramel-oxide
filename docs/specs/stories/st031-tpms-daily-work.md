---
id: st031-tpms-daily-work
title: "Ten issues and a corpus release of tpm go through on caramel-oxide"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep004-tpm-runs-on-caramel-oxide
- as_a: Product Owner of the Loom engines
- i_want: "tpm's normal work done on caramel-oxide, and a record of how it went"
- so_that: "I decide on the other repositories from work and not from tests"
- points: 3
- rank: 31
- depends_on:
  1. st029-writes-to-the-real-github
  1. st030-tpm-starts-the-rust-engine
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

in004-loom-2-rust R3.3 asks that tpm runs its daily path on caramel-oxide: specify, pop, implement, merge, and check. The work that fills this path is there already. On 2026-12-03 alone the sessions on the owner's machine started a word in tpm about 170 times. So no work is made up for the canary, and the sessions in tpm need not know of it.

What is missing is somebody who looks at the log, finds out why a start failed, and tells a refusal that is right from a fault of the engine. A word that refuses exits with a status other than 0 on both engines.

<!-- field: goals -->
## Goals

- G1: A fault of caramel-oxide in daily work is found on the day it happens, and it is mended here.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The canary is done when ten issues of tpm went from `issue-file` over `pop` and `merge` to closed, and one corpus release was gated and tagged, with every start on caramel-oxide and none of them repeated on `agent-kernel`.

<!-- req: R1.2 -->
### R1.2

Each working day the log's failed starts are looked at. For a word that only reads, the same request on `agent-kernel` shows whether the engine is at fault. A word that writes is not repeated for the comparison.

<!-- req: R1.3 -->
### R1.3

A fault is an issue of this repository, and it is settled as st027-every-model-free-word R1.2 says. A test shows it before the mend. The machine gets the new build, and the count of R1.1 starts again.

<!-- req: R1.4 -->
### R1.4

A fault that writes something wrong, or that loses work, turns the canary off first. The owner is told at once, and says when it goes on again.

<!-- req: R1.5 -->
### R1.5

A document in docs/engineering is the record: the period, the builds, the issues and the release, the starts of each word and how long they took beside the Go engine's, each fault with how it was settled, and the starts of a word with a model. It ends with what the roll has to know (ep004-tpm-runs-on-caramel-oxide R4.2).

<!-- field: non_goals -->
## Non-goals

- Work that is made up to reach the count.
- The profiles of specify and implement with a model of their own. The assistant does the model's part, as it does today.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The log shows the ten issues and the release, with no start on the other engine in between.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- the summary of the log over the period, attached to the issue (R1.1, R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Every fault has an issue that is closed, or a reason in the record why it is not.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.5)
- owner review (R1.3, R1.4, R1.5)

<!-- field: applicability -->
#### Applicability

local
