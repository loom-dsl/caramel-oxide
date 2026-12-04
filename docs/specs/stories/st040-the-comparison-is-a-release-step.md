---
id: st040-the-comparison-is-a-release-step
title: "The comparison of the two engines is a step of sdlc-manager's release gate"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep006-every-repository-on-caramel-oxide
- as_a: maintainer of sdlc-manager
- i_want: the gate to say whether the words do the same on the engine that runs them
- so_that: no chat has to run the comparison before each release
- points: 5
- rank: 40
- depends_on:
  1. st038-a-published-release
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

Before each release from v0.20261203.3 on, a chat ran `cargo xtask compare` over the candidate and told the one that released. It worked because someone remembered it. The comparison leaves out the 22 targets that need the real GitHub, which last ran on both engines over v0.20261203.3. Seven of them fail on both engines for reasons in the suite (mesh-intelligence/sdlc-manager#457). `pass-end`, `thread-record`, and `thread-mark` push to the real GitHub and came later.

<!-- field: goals -->
## Goals

- G1: A release that would not work on the engine in use is refused before its tag.

<!-- req: R1 -->
## R1 - The gate

<!-- req: R1.1 -->
### R1.1

sdlc-manager's release gate runs the comparison of the candidate on the two released engines and refuses on a difference, or on a word that did not run. The evidence on the release issue names both engines' releases.

<!-- req: R1.2 -->
### R1.2

The targets that need the real GitHub run on caramel-oxide against the rig repository in the same gate, over the candidate. `pass-end`, `thread-record`, and `thread-mark` have one.

<!-- req: R1.3 -->
### R1.3

Until the gate does this, a person makes the comparison before each tag, as sdlc-manager's docs/engineering/eng03-releasing-sdlc-manager.md tells them (mesh-intelligence/sdlc-manager#506). That step leaves eng03 with this story.

<!-- req: R2 -->
## R2 - The end of it

<!-- req: R2.1 -->
### R2.1

Once no member that takes new releases runs the Go engine for its words, the gate runs on caramel-oxide alone, and the comparison goes. kernel-of-truth stays on an old release and does not hold this up.

<!-- field: non_goals -->
## Non-goals

- Comparing the engines on anything but sdlc-manager's words.
- Mending the seven targets, which is mesh-intelligence/sdlc-manager#457 and comes first.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The gate passes over a release that is the same on both, and it refuses a checkout with one word changed so that it differs.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)
- [R2.1](#r21)

<!-- field: tests -->
#### Tests

- sdlc-manager's release gate over both (R1.1, R2.1)
- a read of eng03 (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The targets pass against the rig on caramel-oxide, the three that push a record among them.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- mage integration:github in sdlc-manager on caramel-oxide

<!-- field: applicability -->
#### Applicability

local
