---
id: st035-tests-for-words-with-a-model
title: "Each word with a model runs offline in a test of sdlc-manager"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep005-words-with-a-model
- as_a: maintainer of sprint-weaver
- i_want: "each word with a model started by a test with a scripted model"
- so_that: "the word can be compared on both engines, and a change that breaks its conversation is found here"
- points: 3
- rank: 35
- architecture:
  1. cli

<!-- field: problem -->
## Problem

The comparison sees a word only when a test of sprint-weaver's suite starts it with no credential and no network but the suite's stand-ins. The suite has a stand-in for Ollama, which answers each turn with the next call of a script. Six words with a model run with it: design, draft, specify, sprint-end, status-report, and status-rollup. implement, plan, and tasks have no such test.

The scripts that exist go mostly the straight way. A reply that does not parse, or a tool that the state does not give, is where two engines are most likely to differ, because each text that the model gets then is the engine's own.

The work is in mesh-intelligence/sprint-weaver. The story is here because this epic's gate needs it, and it starts at once, side by side with st032-the-model-step-spec, because the comparison runs the suite of a release (ep005 R5.2).

<!-- field: goals -->
## Goals

- G1: Each word with a model has a run that does its work and one that meets a failing turn, in a test that any engine can run.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

implement, plan, and tasks are each started by at least one test that passes with no credential and no network but the suite's stand-ins, in the suite's normal mode and in its installed mode, on the `agent-kernel` that comes first on the `PATH`. The test uses a stand-in for the model that the suite has.

<!-- req: R1.2 -->
### R1.2

The tests of each of the nine words hold a run that ends in its final state of success, with what it wrote to the stand-ins or to the disk.

<!-- req: R1.3 -->
### R1.3

The scripts of the nine words together hold each failing turn: a reply that does not parse, a tool outside the manifest, a refused argument, a used-up budget of parse errors, an edit that fails, and a provider that does not answer. The machine of the word routes each one, and the test says where the run ended.

<!-- req: R1.4 -->
### R1.4

The suite's guard that each word is started offline holds the words with a model too, so that a new one cannot come without its test.

<!-- req: R1.5 -->
### R1.5

A release of sprint-weaver has the tests, with the owner's yes, and this repository takes it.

<!-- field: non_goals -->
## Non-goals

- Changing what a word does only so that a test or an engine accepts it. A fault that a test finds is an issue of its own.
- A test against a live model.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The suite starts each of the nine words offline, in both modes.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- sprint-weaver's suite, in its normal mode and with `SDLC_MANAGER_INSTALLED` (R1.1, R1.2, R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Each failing turn is in a script.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- the tests' names for each failing turn, listed on the story's issue (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

This repository has the release with the tests.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml, after the upgrade (R1.5)

<!-- field: applicability -->
#### Applicability

local
