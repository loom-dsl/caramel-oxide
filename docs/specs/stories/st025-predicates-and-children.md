---
id: st025-predicates-and-children
title: "A word can branch on a value, compose one, and run another word"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: person who runs an sdlc-manager skill
- i_want: "`value_predicate`, `compose`, and `self_invoke` to work as they do on agent-kernel"
- so_that: "the words that decide and the words that start others run"
- points: 3
- rank: 25
- depends_on:
  1. st023-the-first-words-run
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

`value_predicate` compares two values and gives one of two signals. `compose` builds a value from parts. Both do no I/O. `self_invoke` runs another profile as a child and turns how it ended into a signal. 14 model-free words start a child with it. Others do so from a shell script, which is exec's work. `agent-kernel` starts the program that `--child-agent-binary` names, and `agent-kernel` from the `PATH` without it.

<!-- field: goals -->
## Goals

- G1: A branch, a composed value, and a child run are the same on either engine.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`value_predicate` follows srd024-the-tool-kinds: the operators the words use, the type of the operands, a selector that finds nothing, and the two signals. The core crate decides it, with no effect for the host.

<!-- req: R1.2 -->
### R1.2

`compose` gives the value the SRD states, and the core crate builds it too.

<!-- req: R1.3 -->
### R1.3

`self_invoke` starts the child as a process of its own, with a request built from the declaration's `seed`. The child's report and its final state come back as the step's output and signal. Without `--child-agent-binary` the child runs on the same program as the parent.

<!-- req: R1.4 -->
### R1.4

A child that cannot start, that fails, or that runs past its timeout gives the signal that the SRD names.

<!-- field: non_goals -->
## Non-goals

- A child in the parent's own process.
- The machine-hosting tools on a network transport (R-MODEL-006).

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each operator that a word uses is tested, with a missing value and with a number given as a string.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- unit tests in the core crate, with the cases taken from the declarations of the release (R1.1, R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A parent and its child run on caramel-oxide, and each way a child can end reaches the parent's machine.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- tests with a small parent and a child that succeeds, fails, cannot start, and runs too long (R1.3, R1.4)
- cargo xtask compare shows the words that need these tools as the same (R1.1, R1.2, R1.3)

<!-- field: applicability -->
#### Applicability

local
