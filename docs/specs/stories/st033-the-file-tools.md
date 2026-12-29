---
id: st033-the-file-tools
title: "The four file tools work in the run's directory"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep005-words-with-a-model
- as_a: person who runs a word with a model
- i_want: "the model to read, write, change, and search files as it does on agent-kernel"
- so_that: "a body or a document that the model writes is the same on either engine"
- points: 2
- rank: 33
- depends_on:
  1. st032-the-model-step-spec
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

All nine words give the model the tools `read`, `write`, `edit`, and `find`, which are the builtins `file_read`, `file_write`, `file_edit`, and `file_find` of agent-core. caramel-oxide has none of them. `list_files`, the fifth file tool of the words, is an exec tool and runs already.

The output of each tool goes to the model as it is, so its words count: a line number, a header, a truncation, and a refusal.

<!-- field: goals -->
## Goals

- G1: A file tool gives the model the same text on both engines and leaves the same file.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The four tools do what srd024-the-tool-kinds states: the arguments they take, the output, the signal of each outcome, and what they write to the disk.

<!-- req: R1.2 -->
### R1.2

The core crate makes an effect for the host, and the host alone touches the disk (docs/ARCHITECTURE.md). The core decides the texts.

<!-- req: R1.3 -->
### R1.3

No tool reads or writes outside the run's directory, neither by `..`, nor by an absolute path, nor through a link.

<!-- req: R1.4 -->
### R1.4

The same calls give the same output and the same files on both engines, over a set of cases that this repository keeps.

<!-- field: non_goals -->
## Non-goals

- Undo and receipts, which no word runs.
- The other file tools of agent-core.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each tool does what its requirements say, for a success and for each failure.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD (R1.1, R1.2)
- host tests with a path that leaves the directory in each way (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Both engines give the same outputs and files.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- a test that runs the same calls on agent-kernel, where it is installed, and compares (R1.4)

<!-- field: applicability -->
#### Applicability

local
