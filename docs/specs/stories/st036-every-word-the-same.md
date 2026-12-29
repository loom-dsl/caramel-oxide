---
id: st036-every-word-the-same
title: "Every word of a release does the same on both engines"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep005-words-with-a-model
- as_a: Product Owner of the Loom engines
- i_want: "the comparison to show every word of a release as the same, with what each turn sends to the model"
- so_that: "a repository that moves to caramel-oxide needs one engine"
- points: 4
- rank: 36
- depends_on:
  1. st033-the-file-tools
  1. st034-the-model-step
  1. st035-tests-for-words-with-a-model
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

`cargo xtask compare` runs a word with a model on agent-kernel in both turns, so its table says nothing about the nine. With them in the turns, the transitions, the report, and the exit are compared as for any word. That is not enough. The model is a script that answers whatever it is asked, so two engines can take the same path while they send it different messages, and a live model would then act differently.

How much the first comparison finds is not known, so the points are a guess, as they were for st027-every-model-free-word.

<!-- field: goals -->
## Goals

- G1: The table has no word that differs, was not run, or was not compared.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The comparison runs the nine words on the engine whose turn it is, and what they start too.

<!-- req: R1.2 -->
### R1.2

It keeps what each turn sent to the stand-in for the model, for both engines in the same way, and compares the messages, the manifest, the options, and whatever else the body holds. What is taken out first, as paths of temporary directories are, stands in the one list that the comparison has.

<!-- req: R1.3 -->
### R1.3

The gate is all words of the release the same, and none different, not run, or not compared. A difference is settled as st027-every-model-free-word R1.2 says.

<!-- req: R1.4 -->
### R1.4

eng04-two-engines-over-a-release has the final table, with the versions of both engines and of sdlc-manager. The same command over agent-kernel twice shows that the list of what is taken out hides no more than it has to.

<!-- req: R1.5 -->
### R1.5

The refusal of a word with a model leaves the program once the gate holds, and the README and the docs that name it say so.

<!-- req: R1.6 -->
### R1.6

One word runs once on caramel-oxide against a live model in a scratch repository, with a model that is agreed with the owner, and eng04 holds the run. No credential is in the record (ep005 R3.3).

<!-- field: non_goals -->
## Non-goals

- How well a model does the work of a word.
- The canary's build in tpm and the roll (ep005 R4).

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The table shows every word of the release as the same, the nine with a model among them.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- cargo xtask compare over the release, with its table in docs/engineering (R1.1, R1.2, R1.3, R1.4)
- tests of the comparison with two small engines that differ only in what they send (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

caramel-oxide runs a word with a model without a switch.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- a command test of a word with a model, and the fixture sweep (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A word ends in its final state against a live model.

<!-- field: traces -->
#### Traces

- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- one run by hand, recorded in eng04-two-engines-over-a-release (R1.6)

<!-- field: applicability -->
#### Applicability

local
