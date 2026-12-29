---
id: st024-two-engines-compared
title: "One command says for each word whether the two engines do the same"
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
- i_want: "sdlc-manager's suite run on both engines, and a list of the words that are the same, that differ, and that were not run"
- so_that: "I decide on the switch from runs and not from reading"
- points: 3
- rank: 24
- depends_on:
  1. st023-the-first-words-run
- architecture:
  1. cli

<!-- field: problem -->
## Problem

in004 R3.2 asks that every model-free word gives the same transitions and the same report on both engines. Running the words against the real GitHub on two engines would write everything twice. sdlc-manager's suite avoids that: it makes its own repositories, has a stand-in for GitHub, and names every word of the release. In its installed mode, which the variable `SDLC_MANAGER_INSTALLED` turns on, it runs the `agent-kernel` that comes first on the `PATH`. That was read in its magefiles/kernel.go and not tried.

A suite that passes shows that its assertions hold, and not that two runs took the same path. `agent-kernel` writes each transition of a run into the file that `--otel-log-file` names, as events named `state.transition`, and caramel-oxide writes its own record. So the transitions can be compared too.

<!-- field: goals -->
## Goals

- G1: Each difference between the engines on an sdlc-manager word is found by one command.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`cargo xtask compare` takes a checkout of sdlc-manager and a home with its release installed. It puts a program named `agent-kernel` first on the `PATH`, which starts the engine under test and keeps the record of every run, child runs included. It runs the suite on agent-kernel and then on caramel-oxide. A word with a model, which has the builtin `invoke_llm` among the tools that its profile selects, runs on agent-kernel both times, and what it starts runs on the engine whose turn it is. That was until st036-every-word-the-same R1.1, since which such a word runs on the engine whose turn it is, too.

<!-- req: R1.2 -->
### R1.2

For each run it compares the transitions in order, the report, and the exit status. Paths of temporary directories, times, and run ids are taken out first, and the list of what is taken out is in one place.

<!-- req: R1.3 -->
### R1.3

The result is a table with a row for each word: the same, different with the first difference, not run with the reason, or not compared because it has a model. The last one is gone since st036-every-word-the-same. It counts a word as the same only when at least one of its runs was compared. A test of the suite that fails on agent-kernel too is listed apart.

<!-- req: R1.4 -->
### R1.4

The command needs no credential and reaches no host but the suite's stand-in. It is not a part of `cargo xtask ci`, because it needs the other checkout.

<!-- field: non_goals -->
## Non-goals

- A test suite of this repository's own for sdlc-manager's words.
- Changing sdlc-manager's suite. st028-every-word-starts-offline adds the tests for the words that no test starts offline, and an issue there mends the installed mode where it does not do what was read.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The command runs over the vendored release and gives a row for each word of the release, with the words of st023 the same.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- cargo xtask compare, with its table attached to the issue (R1.1, R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A difference is found when there is one.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- a test that compares two records that differ in one transition, in one line of the report, and in the exit status (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The command runs without a credential.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- a run with no GH_TOKEN and with gh logged out, as in a container (R1.4)

<!-- field: applicability -->
#### Applicability

local
