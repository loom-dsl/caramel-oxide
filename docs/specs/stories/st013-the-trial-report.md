---
id: st013-the-trial-report
title: "A report says whether the program depends on ows-rs, forks it, or writes its own interpreter"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep003-ows-rs-trial.md
- as_a: technical program manager
- i_want: "a report of the trial in docs/engineering, with a recommendation and the evidence behind it"
- so_that: "the owner decides on the interpreter, and tpm's ep004-workflows-around-agents amends its documents, from what was run"
- points: 2
- rank: 13
- depends_on:
  1. st012-two-agents-on-kind
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The trial is a means to one decision: whether the program depends on ows-rs, forks it, or writes its own interpreter in caramel-oxide. The documents of ep004 are written while the trial runs, from reading alone, and they need a list of what the trial found otherwise.

<!-- field: goals -->
## Goals

- G1: The owner can decide on the interpreter from one document, and each claim in it names the run that shows it.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

docs/engineering/eng03-the-ows-rs-trial.md recommends one of the three choices, gives what the other two would cost, and names the test or the run behind each claim. A claim that rests on reading alone says so (ep003 R5.1).

<!-- req: R1.2 -->
### R1.2

It lists what the operator and agent-kernel had to change, with the air-apparent issue of each, what the trial worked around and where, and what a restart in the middle of a step did (ep003 R5.1).

<!-- req: R1.3 -->
### R1.3

It lists each amendment ep004's documents need, by document and item, and says which of the facts in st009 to st012 turned out otherwise than they were read (ep003 R5.1).

<!-- req: R1.4 -->
### R1.4

It lists each change the trial wants in ows-rs, for the owner. No issue, pull request, comment, or fork is made on ows-rs or on any repository outside the program (ep003 R5.2).

<!-- field: non_goals -->
## Non-goals

- The decision, which is the owner's.
- The amendments themselves, which are ep004's work.
- A change to docs/ARCHITECTURE.md beyond naming the report among its related documents.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The report is written, and the owner has reviewed it.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- owner review (R1.1, R1.2, R1.3)
- the repository's check profile over the report (R1.1)
- a search of ows-rs's issues, pull requests, and forks for the program's accounts finds none (R1.4)

<!-- field: applicability -->
#### Applicability

local
