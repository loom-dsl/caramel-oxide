---
id: st054-the-linux-image
title: "Each release in the public copy has an image for Linux that runs the engine's agents in a cluster"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep007-a-public-copy
- as_a: reader of an article about the Open Workflow Specification
- i_want: caramel-oxide in an image that I can pull by its version
- so_that: an application of petar-djukic/ows-examples runs its Loom agents on a kind cluster
- points: 5
- rank: 54
- depends_on:
  1. st044-the-public-copy
- architecture:
  1. cli

<!-- field: problem -->
## Problem

caramel-oxide is built for macOS on arm64 alone (ARCHITECTURE decision 17), and the owner said on 2026-12-04 that Linux is not needed (ep009-the-engine-is-released R1.3). On 2026-12-06 the owner chose petar-djukic/ows-examples for the Open Workflow applications that the owner's articles point to (tpm's ep010-ows-examples). Its applications whose steps are Loom agents run on kettle-corps in a kind cluster, and their agents run on caramel-oxide there (ep010 R2.2), so they need an image. air-apparent's image, the only engine image so far, went with loom-dsl's packages on 2026-11-27, and air-apparent is archived once this repository's copy is public (tpm's in020 R3.6).

<!-- field: goals -->
## Goals

- G1: Each release that the public copy holds has an image of the engine for Linux, pulled by its version.

<!-- req: R1 -->
## R1 - The image

<!-- req: R1.1 -->
### R1.1

A design issue amends decision 17 before the build: the release stays a program for macOS on arm64, and an image for Linux on amd64 and arm64 is added for agents in a cluster. The engine's tests stay on macOS (ep009 R1.3), and on Linux the image's own check runs (R2.1).

<!-- req: R1.2 -->
### R1.2

A workflow in petar-djukic/caramel-oxide builds the image from the release's tag and pushes it to ghcr.io/petar-djukic/caramel-oxide at the release's version. The image is private while the copy is, and public with it.

<!-- req: R1.3 -->
### R1.3

The image holds the engine and nothing that a run does not need, and runs as a user that is not root.

<!-- req: R2 -->
## R2 - Its check

<!-- req: R2.1 -->
### R2.1

Before the image is pushed, it answers its version and checks one of Loom 2.0's fixtures with the verdict that the engine gives on macOS.

<!-- field: non_goals -->
## Non-goals

- The engine's test suite on Linux, which st039-caramel-oxide-on-linux planned and which is retired.
- The engine in sprint-weaver's image, which keeps the Go engine.
- A Helm chart, which ows-examples takes from kettle-corps's releases.
- Running Loom 3.0's agents, which in024-loom-3-0 R3 plans. The image carries what the engine runs at its release.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The image of a release is pulled by its version on Linux on amd64 and on arm64, answers its version, and checks a Loom 2.0 fixture with the verdict that the engine gives on macOS.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)
- [R1.3](#r13)
- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- docker run of the pulled image on each platform (R1.2, R2.1)
- docker inspect of the image's user (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

ARCHITECTURE decision 17 names the image beside the release for macOS.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)

<!-- field: tests -->
#### Tests

- owner review of the design issue (R1.1)

<!-- field: applicability -->
#### Applicability

local
