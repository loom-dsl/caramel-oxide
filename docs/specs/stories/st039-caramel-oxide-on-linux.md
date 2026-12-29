---
id: st039-caramel-oxide-on-linux
title: "caramel-oxide is built, tested, and compared on Linux"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep006-every-repository-on-caramel-oxide
- as_a: Product Owner of the Loom engines
- i_want: the words compared on Linux as they were on macOS
- so_that: sdlc-manager's image and a cluster can run them on caramel-oxide
- points: 5
- rank: 39
- depends_on:
  1. st038-a-published-release
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

The owner said on 2026-12-04 that the program does not need Linux, so this story is not built. sdlc-manager's image keeps the Go engine. What follows is the story as it was planned.

Every run of caramel-oxide that is recorded was on macOS (eng04-two-engines-over-a-release). sdlc-manager's image is Debian, for amd64 and arm64, and it holds the Go engine. How a program is started, ended at its time limit, and cleaned up with its children differs between the two systems, and the words start many.

<!-- field: goals -->
## Goals

- G1: The result on Linux is the one on macOS, or each difference is known and settled.

<!-- req: R1 -->
## R1 - The build

<!-- req: R1.1 -->
### R1.1

The release has the program for Linux on amd64 and arm64, which runs on the base image that sdlc-manager's image names.

<!-- req: R1.2 -->
### R1.2

`cargo xtask ci` passes in a Linux container.

<!-- req: R2 -->
## R2 - The comparison

<!-- req: R2.1 -->
### R2.1

`cargo xtask compare` runs in a Linux container with both engines over an sdlc-manager release, and eng04 holds the table. A difference is settled as st027-every-model-free-word R1.2 says.

<!-- req: R2.2 -->
### R2.2

sdlc-manager's image holds caramel-oxide as `agent-kernel`, by an issue of that repository, and its image test passes.

<!-- field: non_goals -->
## Non-goals

- Windows.
- Running an agent on Kubernetes on caramel-oxide, which Loom 3.0 plans.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each word of the release is the same on both engines in the container, on both processors.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- cargo xtask ci and cargo xtask compare in the container

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A word runs from sdlc-manager's image on caramel-oxide.

<!-- field: traces -->
#### Traces

- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- sdlc-manager's image test

<!-- field: applicability -->
#### Applicability

local
