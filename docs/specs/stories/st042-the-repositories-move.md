---
id: st042-the-repositories-move
title: "The members of the program move to caramel-oxide one group after the other"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep006-every-repository-on-caramel-oxide
- as_a: Product Owner of the Loom engines
- i_want: each member's words on caramel-oxide
- so_that: the program has one engine for its words
- points: 3
- rank: 42
- depends_on:
  1. st037-native-tool-calls
  1. st038-a-published-release
  1. st039-caramel-oxide-on-linux
  1. st040-the-comparison-is-a-release-step
  1. st041-two-engines-side-by-side
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

The trial showed one repository on one machine. Eighteen are registered. tpm is on caramel-oxide already, and kernel-of-truth does not move. eng05-two-engines-in-one-repository recommends an order in five groups, from the repository where a fault costs least to the ones where it costs most. The owner has not chosen it yet, and says when the first one moves.

<!-- field: goals -->
## Goals

- G1: Every member but kernel-of-truth does its daily work on caramel-oxide, and nothing was lost on the way.

<!-- req: R1 -->
## R1 - Before the move

<!-- req: R1.1 -->
### R1.1

Each member's bindings for the words with a model are read. One that names a provider other than Ollama stays until caramel-oxide has that dialect, and the record says so.

<!-- req: R1.2 -->
### R1.2

The members take an sdlc-manager release whose installer names caramel-oxide.

<!-- req: R2 -->
## R2 - The move

<!-- req: R2.1 -->
### R2.1

The groups move in the order that the owner chose. A group moves once the one before has worked for a day, with at least one merge and no start repeated on the Go engine.

<!-- req: R2.2 -->
### R2.2

A fault is settled as st031-tpms-daily-work R1.3 and R1.4 say. One that writes something wrong or loses work takes the member back first, and the owner is told at once.

<!-- req: R2.3 -->
### R2.3

A document in docs/engineering is the record: each member, its day, the engine's release, and each fault with how it was settled.

<!-- req: R3 -->
## R3 - After the last one

<!-- req: R3.1 -->
### R3.1

The list of the choosing program holds every member but kernel-of-truth, and tpm's documents name caramel-oxide as the engine of the words. The choosing program stays for kernel-of-truth and petar-djukic/go-unix-utils (eng05), and their words answer with the Go engine after the last move.

<!-- field: non_goals -->
## Non-goals

- The applications of the three repositories that keep both engines.
- petar-djukic/go-unix-utils.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The record shows each member but kernel-of-truth on caramel-oxide, with a merge made on it.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- field: tests -->
#### Tests

- the record in docs/engineering, against each member's log

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

tpm's documents name caramel-oxide, and a word of kernel-of-truth and one of go-unix-utils still start the Go engine.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- the choosing program's answer in each checkout of the program, after the last move

<!-- field: applicability -->
#### Applicability

local
