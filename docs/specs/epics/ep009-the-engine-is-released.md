---
id: ep009-the-engine-is-released
title: "caramel-oxide is installed from a release, and sprint-weaver's releases are checked on it"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-08..2026-12-22
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.1/docs/specs/initiatives/in004-loom-2-rust.md
- depends_on:
  1. ep006-every-repository-on-caramel-oxide
- architecture:
  1. host
  1. cli
- plan:
  1. "2026-12-15: st037-native-tool-calls"
  1. "2026-12-15: st038-a-published-release"
  1. "2026-12-22: st040-the-comparison-is-a-release-step"

<!-- field: problem -->
## Problem

Every member of the program but kernel-of-truth has run its words on caramel-oxide since 2026-12-04 (ep006-every-repository-on-caramel-oxide, eng06-the-roll). The owner moved them all in one day, so three things that ep006 had planned for before the move came after it. ep006 ended with the move on 2026-12-05, and the owner put the three in this epic.

**Nobody can install caramel-oxide.** The members run a build of a named commit, put in place by a command of this repository and chosen by a program made for the trial. sprint-weaver's installer wants `agent-kernel` and `spec-corpus` on the `PATH`, and it names air-apparent's installer for both.

**The words with a model wait on native tool calls.** air-apparent's next engine release has them (mesh-intelligence/air-apparent#1080), with entries in the Ollama dialect and in a model's binding. caramel-oxide's main reads them since #273, but the build that the members run is older, and the nine words with a model have not been compared over a sprint-weaver release that holds them. Until they are, sprint-weaver does not take that agent-core (mesh-intelligence/sdlc-manager#524).

**The check of a release is made by hand.** A chat ran the comparison before each sdlc-manager release. The targets that need the real GitHub last ran over v0.20261203.3, and the words that push a thread's record are newer than that. No member that takes new releases runs the Go engine any more, so what a release needs is a check on caramel-oxide, and no longer a comparison with the Go engine.

<!-- field: goals -->
## Goals

- G1: Each member's caramel-oxide is installed from a published release and started as `agent-kernel`.
- G2: The words with a model run on caramel-oxide when sprint-weaver takes the agent-core with native tool calls.
- G3: No sprint-weaver release goes out whose words do not work on the engine that runs them.

<!-- req: R1 -->
## R1 - The engine is ready

<!-- req: R1.1 -->
### R1.1

caramel-oxide loads and runs a word whose binding uses native tool calls, as agent-kernel does, before sprint-weaver takes an engine release that has them (st037-native-tool-calls).

<!-- req: R1.2 -->
### R1.2

caramel-oxide has a published release, with an installer. `agent-kernel` starts it in each repository that has moved, and the Go engine in the others. The release says where `spec-corpus` comes from, which stays air-apparent's (st038-a-published-release).

<!-- req: R1.3 -->
### R1.3

caramel-oxide is built, tested, and compared on macOS alone. The owner said on 2026-12-04 that Linux is not needed, so st039-caramel-oxide-on-linux is retired. sprint-weaver's image, which is a Linux one, keeps the Go engine. An image for Linux comes back on 2026-12-06 for agents in a cluster, with petar-djukic/ows-examples (st054-the-linux-image in ep007-a-public-copy), and the tests stay on macOS.

<!-- req: R2 -->
## R2 - The check goes with each release

<!-- req: R2.1 -->
### R2.1

The candidate's words, with the targets that need the real GitHub, run on caramel-oxide as a step of sprint-weaver's release gate, and a failure stops the tag (st040-the-comparison-is-a-release-step).

<!-- req: R3 -->
## R3 - The plan

<!-- req: R3.1 -->
### R3.1

The work is 13 points. st037 comes before sprint-weaver takes an engine release with native tool calls. st038 makes the engine's installation a matter of a release, and st040 follows it, so that the gate names the engine's release.

<!-- field: non_goals -->
## Non-goals

- The move of the repositories, which ep006-every-repository-on-caramel-oxide made.
- kernel-of-truth, which changes by Nokia's releases alone, and petar-djukic/go-unix-utils, which is a program of its own.
- Comparing the speed of the engines, which is ep006-three-engines-compared of mesh-intelligence/tpm and waits for R1.2 and R1.3.
- Publishing the repository, which ep007-a-public-copy plans.
- Linux, and with it the engine in sprint-weaver's image.
- Loom 3.0.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The words of a sprint-weaver release that holds the engine's native tool calls do the same on both engines.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)

<!-- field: tests -->
#### Tests

- cargo xtask compare over the release (R1.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

On a machine with neither engine, the installer gives `agent-kernel` and says where `spec-corpus` comes from, and one word runs, on macOS.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- the installer in an empty home on macOS (R1.2, R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The release gate of sprint-weaver refuses a release with a word that fails on caramel-oxide.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- the gate over a checkout with one word changed so that it fails (R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

sprint-weaver took no agent-core with native tool calls before st037 was done, and the evidence of the first release after st040 names caramel-oxide's release.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- the release issues of sprint-weaver (R3.1)

<!-- field: applicability -->
#### Applicability

local
