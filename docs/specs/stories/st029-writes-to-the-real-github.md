---
id: st029-writes-to-the-real-github
title: "The words that write do so against the real GitHub on caramel-oxide"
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
- i_want: "caramel-oxide to file, take, merge, and release in a repository that exists to be written to"
- so_that: "the first real write is not in a repository with my work in it"
- points: 5
- rank: 29
- depends_on:
  1. st027-every-model-free-word
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

The comparison of ep003 gives no credential to either engine, so it left out the 22 targets of sprint-weaver's suite that need the real GitHub (eng04-two-engines-over-a-release names them). They run the whole path, from filing an issue to the tag of a release, against mesh-intelligence/sdlc-manager-rig. What a stand-in cannot show is the real API's headers, its redirects, its errors, its pages, its rate limits, and a TLS connection that carries a credential. caramel-oxide has made no such connection but for reading (st027 R1.4).

Two of the 22 targets, `specifyProfile` and `specifyFixesARefusal`, and some others may start a word with a model. The suite says which, and those starts stay on `agent-kernel`.

The gate's advisory stage checks the crates for known faults, and it skips with a notice when `cargo-audit` is not installed. It is not installed on the owner's machine, so it has not run there.

<!-- field: goals -->
## Goals

- G1: Each kind of write that the daily path makes has been made once by caramel-oxide, where a mistake costs nothing.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The targets run one engine after the other against the rig repository, over the installed release of sprint-weaver. Each model-free word that a target starts is on the engine whose turn it is, down to the last child, and a log of the starts shows it.

<!-- req: R1.2 -->
### R1.2

A target passes on caramel-oxide when it passes on `agent-kernel`. A target that fails on `agent-kernel` too is listed apart, with the reason. A difference is settled as ep003 settled one (st027 R1.2).

<!-- req: R1.3 -->
### R1.3

The credential reaches the engine as it does in daily use, from the environment. It is in no log, no record, and no issue, and the run ends with a search of what it wrote for the credential's text.

<!-- req: R1.4 -->
### R1.4

The targets write to the rig repository and to no other. A request with a path value of `.` or `..` is not among them.

<!-- req: R1.5 -->
### R1.5

`cargo-audit` is installed on the owner's machine, the advisory stage of `cargo xtask ci` runs there, and what it reports is settled before a credential is given to the program.

<!-- field: non_goals -->
## Non-goals

- A comparison of the transitions. The suite's own assertions decide here, and ep003's comparison holds the rest.
- New tests for GitHub in this repository.
- A word with a model.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each target that needs the real GitHub passes on caramel-oxide, or is listed with the reason that it fails on both engines.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- the targets on agent-kernel and then on caramel-oxide, with their table and the log of the starts attached to the issue (R1.1, R1.2, R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The program that gets the credential has no known fault that was not looked at, and it leaves the credential nowhere.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- a search of the logs and the records of the run for the credential's text (R1.3)
- cargo xtask ci with cargo-audit installed (R1.5)

<!-- field: applicability -->
#### Applicability

local
