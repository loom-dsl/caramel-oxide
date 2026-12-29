---
id: st030-tpm-starts-the-rust-engine
title: "A word started in tpm runs on caramel-oxide, and one command undoes it"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep004-tpm-runs-on-caramel-oxide
- as_a: owner of the machine the program's work is done on
- i_want: "tpm's words on caramel-oxide and every other repository's words as they are"
- so_that: "a fault in the new engine meets one repository, and I can take it back at once"
- points: 3
- rank: 30
- depends_on:
  1. st027-every-model-free-word
- architecture:
  1. cli

<!-- field: problem -->
## Problem

A skill runs `agent-kernel --profile …`, and the scripts inside the words run `agent-kernel` too. The name is found on the `PATH`, where `~/.local/bin/agent-kernel` is the Go engine. So the engine is chosen for the whole machine and not for a repository.

Work in tpm happens in its main checkout and in its worktrees, which lie beside it or under .claude/worktrees. A word also starts others in temporary directories, where no repository can be read. So the choice is made once, at the first start, and the children have to inherit it.

A change of the `PATH` in each session was set aside. It reaches neither a session that is already open nor a terminal, and it keeps no log. A program that chooses, with the name `agent-kernel`, reaches all of them. It is used for the canary alone and goes away with the roll.

<!-- field: goals -->
## Goals

- G1: The engine is chosen by the repository a word is started in, and each choice is on record.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

A small program takes the name `agent-kernel` on the owner's machine and starts an engine with the same arguments, the same standard streams, and the same exit status. In a directory whose Git remote `origin` is mesh-intelligence/tpm the engine is caramel-oxide. Anywhere else it is the Go engine.

<!-- req: R1.2 -->
### R1.2

What a word starts runs on the word's engine, whatever directory it is started in.

<!-- req: R1.3 -->
### R1.3

Each start is one line of a log on the machine: the time, the engine and its version, the profile, the directory, the exit status, and how long it took. The log holds no request, no output, and no environment.

<!-- req: R1.4 -->
### R1.4

One command of this repository turns the canary on with a build of a named commit of main, one turns it off and puts back what was there, and one says which engine answers in this directory and sums up the log. It refuses a build from a changed tree. `caramel-oxide --version` names the commit.

<!-- req: R1.5 -->
### R1.5

A person who needs the other engine for one start in tpm gets it by naming it, and the log says so. A word with a model is refused by caramel-oxide with a message that names this way.

<!-- req: R1.6 -->
### R1.6

The comparison of st024-two-engines-compared compares with the Go engine itself also while the canary is on. An install of an air-apparent release that puts the Go engine back under its name is noticed by the command that says which engine answers.

<!-- req: R1.7 -->
### R1.7

The canary is turned on for the first time after st029 is done and the owner says so.

<!-- field: non_goals -->
## Non-goals

- An installer for other machines, and a published release.
- A choice of the engine by word, or one that falls back by itself. A fault has to show.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The engine follows the repository, and the children follow the word.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- a test with two stand-in engines that starts a word in a checkout of tpm, in a worktree of it, and in another repository, with a child in a temporary directory, and reads the log (R1.1, R1.2, R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The canary can be turned on and off, and it always says where it stands.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- a test that turns it on, off, and on again in a home of its own, and finds each file as it was (R1.4, R1.6)
- a start of a word with a model in that home, and one with the other engine named (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The owner said when it was turned on.

<!-- field: traces -->
#### Traces

- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- owner review (R1.7)

<!-- field: applicability -->
#### Applicability

local
