---
id: st038-a-published-release
title: "caramel-oxide has a release that a machine installs under the name agent-kernel"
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
- i_want: a release of caramel-oxide with an installer
- so_that: a repository moves by an install and not by a build from a checkout
- points: 5
- rank: 38
- architecture:
  1. cli

<!-- field: problem -->
## Problem

The trial runs a build of a commit that `cargo xtask canary` puts in place, and a program of the trial has the name `agent-kernel` and chooses the engine. Another machine cannot get either. sdlc-manager's install.sh refuses without `agent-kernel` and `spec-corpus` on the `PATH`, and its message names air-apparent's installer for both.

<!-- field: goals -->
## Goals

- G1: One command installs the engine that runs the words, and another goes back.

<!-- req: R1 -->
## R1 - The release

<!-- req: R1.1 -->
### R1.1

The release skill gates and tags caramel-oxide under the date scheme, and the GitHub release holds the program for macOS on arm64 with its checksum. st039 adds Linux. Each tag needs the owner's yes.

<!-- req: R1.2 -->
### R1.2

The program prints its release with `--version`, and a run's record names it.

<!-- req: R2 -->
## R2 - The installer

<!-- req: R2.1 -->
### R2.1

An installer puts the program on the `PATH` as `agent-kernel`, checks the checksum, writes nothing outside the home, and keeps an engine that is there as `air-apparent`.

<!-- req: R2.2 -->
### R2.2

It says how `spec-corpus` is installed, which stays air-apparent's, and refuses nothing for its absence.

<!-- req: R2.3 -->
### R2.3

One command goes back to the engine that was there before, for one repository or for all, and one says which engine answers.

<!-- req: R3 -->
## R3 - sdlc-manager's side

<!-- req: R3.1 -->
### R3.1

sdlc-manager's install.sh names caramel-oxide's installer for the engine and air-apparent's for `spec-corpus`, by an issue of that repository.

<!-- req: R3.2 -->
### R3.2

The program of the trial and `cargo xtask canary` go once the last member has moved (st042).

<!-- field: non_goals -->
## Non-goals

- A public release, or a package for a package manager.
- A Rust `spec-corpus`.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

In an empty home the installer gives an `agent-kernel` that runs the check word, and the way back restores the engine that was there.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- field: tests -->
#### Tests

- a test of the installer in a temporary home, with and without an engine there

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

sdlc-manager's installer, with no engine on the PATH, names both installers.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)

<!-- field: tests -->
#### Tests

- sdlc-manager's install tests

<!-- field: applicability -->
#### Applicability

local
