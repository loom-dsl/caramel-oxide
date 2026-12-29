---
id: st046-the-loader-reads-the-applications
title: "The loader expands `${}`, composes templates without a name, and finds packages, as air-apparent does"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs an agent of writing-manager, loom-examples, or cohere-demo-private
- i_want: "caramel-oxide to read the agent's files as air-apparent reads them"
- so_that: "the agent is not refused for the form of its files"
- points: 5
- rank: 46
- depends_on:
  1. st045-the-applications-spec
- architecture:
  1. syntax
  1. model
  1. check
  1. cli

<!-- field: problem -->
## Problem

25 of the 28 agents use `${NAME}` or `${NAME:-default}`: in base URLs, hosts, ports, addresses, models, paths, timeouts, credentials' references, a CA file, and a fragment's or an exec tool's arguments (L1). caramel-oxide does not expand them, and most of its first refusals come from that. Thirteen are R-REST-002's, since a `${HOST:-127.0.0.1}` is no loopback address before it is expanded. writing-manager's `ports: [11434, ${...}]` is not even YAML until then.

Six agents of writing-manager say `kind: machine-profile` (L2), and writing-manager#171 changes them to `kind: machine`. Nine include agent-core's templates embed-query, embed-document, and rerank, which have no `name` (L3), and keep a final state that `exit` maps (L4). Five name a package other than agent-core-tools, which air-apparent finds through packages.yaml (L5).

This story is the list's story 1.

<!-- field: goals -->
## Goals

- G1: No agent of the 28 is refused for expansion, a document's kind, a template, or a package.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The loader expands `${}` as srd023-the-run states it after st045-the-applications-spec (L1). It is a pass over the text before the parse, in tool-declaration and rest-definition files and in a fragment's or a template's path, and nowhere else. A finding points into the text as it is written.

<!-- req: R1.2 -->
### R1.2

The loader does not read `kind: machine-profile`. writing-manager declares `kind: machine` in its place, which air-apparent loads too (L2, a clean form, writing-manager#171; eng08-the-gap-of-the-applications).

<!-- req: R1.3 -->
### R1.3

A template without `name` is checked only as far as it can be when it is included. The checks that judge a machine alone judge the composed machine, and a final state that `exit` maps is not in the result, as srd023-the-run states after st045 (L3, L4; agent-core's srd064 R1.2, R2.3, and R4.3, and srd054 R1.1).

<!-- req: R1.4 -->
### R1.4

`<package>:<path>` names a file of a package other than agent-core-tools through the nearest packages.yaml, as srd023-the-run R13 states it. A reference inside a package resolves among that package's dependencies (L5; the applications' srd014 R3.1 in air-apparent). `--core-root` still names agent-core-tools, and no flag is added.

<!-- req: R1.5 -->
### R1.5

srd023-the-run states R1.4 with the documents that it comes from, before the code (R13).

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

After this story three agents load and run: loom-examples' issue-orchestrator and work-issue, as before, and cohere-demo-private's export-profile, which needs expansion alone. The others get past rows L1 to L5 and stop at a later row.

<!-- req: R2.2 -->
### R2.2

The comparison takes the verdicts of both engines over the 28 agents, and over cut copies of them in a temporary directory: a template's state removed, an unknown package, and a broken flow sequence. Each runs with the variables unset and with made-up values. Then it sets the composed machine, its states and transitions by name, against `air-apparent --dump-config`. A fixture with `${1:-x}`, `${x#y}`, `$NAME`, and an unset name checks the grammar.

<!-- field: non_goals -->
## Non-goals

- Expansion in a machine, a profile, or a request.
- A flag for the packages' index.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The loader does what R1 says, for each row and each refusal.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- core tests with a case for each rule of expansion, a template without a name, and a package's reference (R1.1, R1.3, R1.4)
- a core test that refuses `kind: machine-profile` (R1.2)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Both engines give the same verdict on the three agents and on each cut copy, the same composed machine, and the same expanded text. No refusal of the 28 on caramel-oxide comes from rows L1 to L5.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 28 agents and the cut copies, where air-apparent and the three applications are checked out (R2.1, R2.2)

<!-- field: applicability -->
#### Applicability

local
