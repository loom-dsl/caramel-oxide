---
id: ep006-every-repository-on-caramel-oxide
title: "Every repository of the program runs sdlc-manager's words on caramel-oxide"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-08..2026-12-22
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.1/docs/specs/initiatives/in004-loom-2-rust.md
- depends_on:
  1. ep004-tpm-runs-on-caramel-oxide
  1. ep005-words-with-a-model
- architecture:
  1. host
  1. cli
- plan:
  1. "2026-12-08: st042-the-repositories-move"
  1. "2026-12-08: st041-two-engines-side-by-side"
  1. "2026-12-15: st037-native-tool-calls"
  1. "2026-12-15: st038-a-published-release"
  1. "2026-12-22: st040-the-comparison-is-a-release-step"

<!-- field: problem -->
## Problem

tpm works on caramel-oxide since 2026-12-04, and the trial ends about 2026-12-08 with its record (mesh-intelligence/caramel-oxide#244). All 93 words of sdlc-manager/v0.20261204.1 do the same on both engines. The other repositories still run the Go engine, and in004-loom-2-rust R3.4 asks that they move. The owner said on 2026-12-04 that they all move that day. These things are to be done, and the last two of them before the move.

**Nobody can install caramel-oxide.** The trial runs a build of a named commit, put in place by a command of this repository and chosen by a program made for the trial. sprint-weaver's installer wants `agent-kernel` and `spec-corpus` on the `PATH`, and it names air-apparent's installer for both.

**The next engine release of air-apparent would stop it.** It has native tool calls (mesh-intelligence/air-apparent#1080), with entries in the Ollama dialect and in a model's binding that caramel-oxide refuses even when they are off. All nine words with a model would stop as soon as sprint-weaver takes that release (mesh-intelligence/caramel-oxide#273).

**The comparison is made by hand.** A chat ran it before each sdlc-manager release. The targets that need the real GitHub last ran over v0.20261203.3, and the words that push a thread's record are newer than that.

**All repositories find one `agent-kernel`.** They are checkouts on one machine, and two of them, kernel-of-truth and petar-djukic/go-unix-utils, stay on old sdlc-manager releases. caramel-oxide refuses 24 of the 74 words of the one and 31 of the 82 of the other. So the program that chooses the engine by repository stays for them (eng05).

**Three repositories need both engines.** writing-manager, cohere-demo-private, and examples have applications that use parts of Loom 2.0 that caramel-oxide does not have. eng05-two-engines-in-one-repository describes the choices and recommends one.

<!-- field: goals -->
## Goals

- G1: Each member of the program but kernel-of-truth runs its words on caramel-oxide, installed from a published release and started as `agent-kernel`.
- G2: Moving a repository and going back take one command each, and no other repository changes its engine with it.
- G3: No sprint-weaver release goes out whose words do not do the same on the engine that runs them.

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

caramel-oxide is built, tested, and compared on macOS alone. The owner said on 2026-12-04 that Linux is not needed, so st039-caramel-oxide-on-linux is retired. sprint-weaver's image, which is a Linux one, keeps the Go engine.

<!-- req: R2 -->
## R2 - The comparison goes with each release

<!-- req: R2.1 -->
### R2.1

The comparison of the words, with the targets that need the real GitHub, is a step of sprint-weaver's release gate, and a difference stops the tag (st040-the-comparison-is-a-release-step).

<!-- req: R3 -->
## R3 - The move

<!-- req: R3.1 -->
### R3.1

In a repository whose application needs air-apparent's engine, both engines are there, and each command says which one it means, in the way that the owner chose from eng05-two-engines-in-one-repository: `agent-kernel` is for the words, and the Go engine is `air-apparent` (st041-two-engines-side-by-side).

<!-- req: R3.2 -->
### R3.2

The members move on 2026-12-04, one group after the other in the order of eng05. Before a member moves, each of its words has loaded on caramel-oxide, and each has the way back (st042-the-repositories-move).

<!-- req: R3.3 -->
### R3.3

A member whose words name a model provider other than Ollama stays until caramel-oxide has the provider's dialect. Before the move each member's bindings are read for it (st042).

<!-- req: R4 -->
## R4 - The plan

<!-- req: R4.1 -->
### R4.1

The work is 21 points. The move comes first, with the names and the list of the choosing program, since all members run a release whose words were compared on both engines. The trial's record goes on over all of them. st037 comes before sprint-weaver takes an engine release with native tool calls, and st038 and st040 make the engine's installation and the comparison a matter of a release.

<!-- field: non_goals -->
## Non-goals

- Running the applications of writing-manager, cohere-demo-private, and examples on caramel-oxide.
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

The release gate of sprint-weaver refuses a release with a word that differs.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- the gate over a checkout with one word changed so that it differs (R2.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

Each member that moves has done its daily work on caramel-oxide, and the record names each member, the day it moved, and each fault. In the three with applications, the application's own checks pass on the engine it pins.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)

<!-- field: tests -->
#### Tests

- the record in docs/engineering (R3.2, R3.3)
- the checks of writing-manager, cohere-demo-private, and examples after their move (R3.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

Every member has moved by 2026-12-15, the day that in004-loom-2-rust R3 names.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)

<!-- field: tests -->
#### Tests

- the record of st042 against that day (R4.1)

<!-- field: applicability -->
#### Applicability

local
