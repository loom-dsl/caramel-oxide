---
id: st040-the-comparison-is-a-release-step
title: "sprint-weaver's release gate runs the candidate's words on caramel-oxide"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep009-the-engine-is-released
- as_a: maintainer of sprint-weaver
- i_want: the gate to say whether the words work on the engine that runs them
- so_that: no chat has to check the engine by hand before each release
- points: 3
- rank: 40
- depends_on:
  1. st038-a-published-release
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

Before each release from v0.20261203.3 on, a chat ran `cargo xtask compare` over the candidate and told the one that released. It worked because someone remembered it. The comparison leaves out the 22 targets that need the real GitHub, which last ran on both engines over v0.20261203.3. Seven of them fail on both engines for reasons in the suite (mesh-intelligence/sdlc-manager#457). `pass-end`, `thread-record`, and `thread-mark` push to the real GitHub and came later.

This story was to end the comparison once no member that takes new releases ran the Go engine for its words. That holds since 2026-12-04: every member but kernel-of-truth runs caramel-oxide (eng06-the-roll), and kernel-of-truth stays on an old release. So on 2026-12-05, when it went to ep009-the-engine-is-released, the comparison with the Go engine left the story, and the gate checks the words on caramel-oxide alone.

<!-- field: goals -->
## Goals

- G1: A release that would not work on the engine in use is refused before its tag.

<!-- req: R1 -->
## R1 - The gate

<!-- req: R1.1 -->
### R1.1

sprint-weaver's release gate runs the candidate's words on the release of caramel-oxide that the members run, and refuses on a failure, or on a word that did not run. The evidence on the release issue names caramel-oxide's release.

<!-- req: R1.2 -->
### R1.2

The targets that need the real GitHub run on caramel-oxide against the rig repository in the same gate, over the candidate. `pass-end`, `thread-record`, and `thread-mark` have one.

<!-- req: R1.3 -->
### R1.3

The step of sprint-weaver's docs/engineering/eng03-releasing-sdlc-manager.md in which a person compares the engines before each tag (mesh-intelligence/sdlc-manager#506) leaves eng03, and the gate's step takes its place.

<!-- field: non_goals -->
## Non-goals

- Comparing caramel-oxide with the Go engine, which ended when no member that takes new releases ran the Go engine. A change that needs a comparison makes it itself, as st037-native-tool-calls does.
- Mending the seven targets, which is mesh-intelligence/sdlc-manager#457 and comes first.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The gate passes over a release whose words work on caramel-oxide, and it refuses a checkout with one word changed so that it fails there.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- sprint-weaver's release gate over both (R1.1)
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

- mage integration:github in sprint-weaver on caramel-oxide

<!-- field: applicability -->
#### Applicability

local
