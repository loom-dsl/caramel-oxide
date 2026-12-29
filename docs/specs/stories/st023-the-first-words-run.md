---
id: st023-the-first-words-run
title: "A word of exec tools runs from the command line as it does on agent-kernel"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: person who runs an sdlc-manager skill
- i_want: "`caramel-oxide` to take the command line that `agent-kernel` takes and print the same report"
- so_that: "a skill's command works with either program"
- points: 5
- rank: 23
- depends_on:
  1. st021-every-word-passes-the-check
  1. st022-the-engine-loop
- architecture:
  1. host
  1. cli

<!-- field: problem -->
## Problem

in004 R3.1 asks for a program named `caramel-oxide` that keeps agent-kernel's command line, report, and terminal states. `exec` is the first kind of tool to build: every model-free word but one uses it, and the programs it runs are `sh`, `jq`, `git`, `gh`, `bash`, and `rg`. Three words need nothing else: `backlog-guide`, `reports-init`, and `reports-validate`. Another 23 need only the corpus command besides (ep003 R1).

53 words start other words from a shell script, by the name `agent-kernel` on the `PATH`. So a run on caramel-oxide is a run on caramel-oxide all the way down only where that name leads to it.

<!-- field: goals -->
## Goals

- G1: A model-free word of exec tools gives the same report and the same exit status on either program.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The crate caramel-oxide-host performs an exec effect as a process, as srd024-the-tool-kinds says: the arguments from the declaration and the step's input, standard input, the working directory, the timeout, the limits on input and output, and the signal for the exit status (ft003 R1.1, R1.2).

<!-- req: R1.2 -->
### R1.2

The command takes the seven flags of srd023-the-run. `--validate-config` runs the checker and ends. `--version` prints the program's name and version on one line.

<!-- req: R1.3 -->
### R1.3

A profile that the checker refuses does not run. The findings go to standard error, and the exit status is the one the SRD gives.

<!-- req: R1.4 -->
### R1.4

A run can write its transition record to a file, for the comparison.

<!-- req: R1.5 -->
### R1.5

The README says how to run a word on caramel-oxide, and how to make the words that a word starts run on it too.

<!-- field: non_goals -->
## Non-goals

- Installing caramel-oxide under the name `agent-kernel` on anyone's machine. That is the roll (in004 R3.4).
- `--otel-log-file` and the other telemetry flags.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The three words run from the command line, in this repository, and their reports and exit statuses equal agent-kernel's.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- a test that runs backlog-guide, reports-init, and reports-validate on both programs, with a request that succeeds and one that is refused (R1.1, R1.2, R1.4)
- the README's commands, run as written (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

A process that outlives its timeout, writes more than its limit, or cannot start gives the signal the SRD names, and a refused profile starts no process.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- tests of the host with small shell scripts (R1.1)
- a test with an invalid profile whose tool would write a file (R1.3)

<!-- field: applicability -->
#### Applicability

local
