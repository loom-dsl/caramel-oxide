---
id: ep004-tpm-runs-on-caramel-oxide
title: "tpm's daily work runs on caramel-oxide"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-W49..2026-W51
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/initiatives/in004-loom-2-rust.md
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

ep003-runs-sdlc-manager-words reached its gate on 2026-12-03. All 80 model-free words of sdlc-manager/v0.20261203.3 do the same on `agent-kernel` and on caramel-oxide (eng04-two-engines-over-a-release). The next step of the initiative is the canary: tpm runs its daily path on caramel-oxide (in004-loom-2-rust R3.3). Three things stand before it.

**caramel-oxide has not written to the real GitHub.** The comparison has no credential and no network, so the words that write ran against the suite's stand-in alone. 22 targets of sprint-weaver's suite need the real GitHub. They run against mesh-intelligence/sdlc-manager-rig, a repository of the program made for it, and they have run on `agent-kernel` only.

**Nothing on the owner's machine starts caramel-oxide.** A skill names the program `agent-kernel`, and so do the scripts inside the words. Which engine runs a word is therefore the one that comes first on the `PATH`. Today that is the Go engine for every repository.

**Nobody knows how it does in daily use.** The suite holds the cases that somebody thought of.

**The canary needs no word with a model.** Over the five days to 2026-12-03, the sessions on the owner's machine started a word about 1,100 times, about half of them in tpm. One of these starts was of a word with a model. In a skill such as specify or implement the assistant does the model's part, and the words it runs are model-free: `issue-file`, `issue-lint`, `pop`, `merge`, `check`, and `comment`. The count reads the commands in which a session named the profile, so the true number is higher.

<!-- field: goals -->
## Goals

- G1: tpm's daily work runs on caramel-oxide, and the person at the keyboard notices no difference.
- G2: Going back to `agent-kernel` takes one command, at any time.
- G3: The owner decides on the roll to the other repositories from a record of real work.

<!-- req: R1 -->
## R1 - Writes to the real GitHub come first in the rig

<!-- req: R1.1 -->
### R1.1

Every target of sprint-weaver's suite that needs the real GitHub passes on caramel-oxide as it passes on `agent-kernel`, against the rig repository and no other (st029-writes-to-the-real-github).

<!-- req: R1.2 -->
### R1.2

The dependencies that carry the owner's GitHub credential are checked for known faults before any daily use: the gate's advisory stage runs and is not skipped (st029).

<!-- req: R2 -->
## R2 - tpm's words start on caramel-oxide

<!-- req: R2.1 -->
### R2.1

On the owner's machine a word started in tpm, in its checkout or in a worktree of it, runs on caramel-oxide down to the last child. A word started in any other repository runs on `agent-kernel` as before (st030-tpm-starts-the-rust-engine).

<!-- req: R2.2 -->
### R2.2

One command turns the canary on, one turns it off, and one says which engine answers and what was run. The owner says when it is first turned on (st030).

<!-- req: R3 -->
## R3 - The canary

<!-- req: R3.1 -->
### R3.1

tpm's normal work runs on caramel-oxide until ten issues went from `issue-file` to `merge` and one release of the corpus was gated and tagged, with no start repeated on `agent-kernel` (st031-tpms-daily-work).

<!-- req: R3.2 -->
### R3.2

A start that goes wrong is settled as ep003 settled a difference: caramel-oxide is mended, a Loom statement says that it is right, or the place is listed. The count of R3.1 starts again after a mend (st031).

<!-- req: R4 -->
## R4 - The plan

<!-- req: R4.1 -->
### R4.1

The stories are 11 points: st029 and st030 can be built side by side, and st031 follows both. st031 needs little building and some days of normal work. If time runs short, the canary starts later and nothing is cut, because each part guards the next one.

<!-- req: R4.2 -->
### R4.2

The owner chose on 2026-12-03 that the nine words with a model come first (in004 R3.2, ep005-words-with-a-model), and the roll to every repository after them, with the name `agent-kernel` for the binary (in004 R3.4). The record of the canary gives how often a word with a model was started in the meantime, and it ends with what the roll has to know.

<!-- field: non_goals -->
## Non-goals

- The other repositories, and the name `agent-kernel` for the binary, which are the roll of in004 R3.4.
- A published release of caramel-oxide, which comes before the roll. The canary is one machine, and it runs a build of a named commit of main.
- Linux, which the owner said on 2026-12-04 is not needed.
- The words with a model, which ep005-words-with-a-model takes. Until then the program refuses one and names the engine that runs it.
- Speed. It is measured for the record and decides nothing.
- Any change of sprint-weaver's words for the canary.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The words that write do so on caramel-oxide against the real GitHub, in the rig, with the result that `agent-kernel` gives.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- the targets of sprint-weaver's suite that need the real GitHub, on both engines (R1.1)
- cargo xtask ci, whose advisory stage runs (R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

tpm's words run on caramel-oxide on the owner's machine, the other repositories' words do not, and one command undoes it.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- a test that starts a word in tpm, in a worktree of it, and in another repository, and reads which engine ran it and its children (R2.1)
- the canary turned off and on again on the owner's machine (R2.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The record of the canary is in docs/engineering: the issues and the release that went through, the number of starts of each word, each fault and how it was settled, and what the roll has to know.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R4.1](#r41)
- [R4.2](#r42)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R3.1, R3.2, R4.1)
- owner review (R3.1, R4.2)

<!-- field: applicability -->
#### Applicability

local
