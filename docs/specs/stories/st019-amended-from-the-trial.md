---
id: st019-amended-from-the-trial
title: "The architecture and the four SRDs are amended from the trial's report"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/bc9ace8a952d6fb5a9936ebe05319d99aa6fdab7/docs/specs/epics/ep004-workflows-around-agents.md
- as_a: implementer of caramel-oxide
- i_want: "the documents of st014 to st018 to say what the trial showed and no longer what was only read"
- so_that: "nobody builds on an assumption that the trial refuted"
- points: 2
- rank: 19
- depends_on:
  1. st014-the-architecture-names-the-runner
  1. st015-the-workflow-runner-spec
  1. st016-the-agent-step-spec
  1. st017-the-agent-lifecycle-spec
  1. st018-the-workflow-tool-spec
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.33.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

st014 to st018 are written from reading alone, and each document lists what it assumes that nothing has tested. The trial that tpm's ep003-ows-rs-trial plans runs ows-rs and two agents on a cluster, and ends in a report, docs/engineering/eng03-the-ows-rs-trial.md.

This story waits for that report. mesh-intelligence/caramel-oxide#156 drafts the trial's stories, and the last of them, st013-the-trial-report, brings it. The link is not in this story's context because st013 is not on main yet.

<!-- field: goals -->
## Goals

- G1: No document of st014 to st018 holds an assumption that the trial settled.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

Each item of each document's list is compared with the report. An item that held is removed and its requirement names the run that shows it. An item that did not hold changes its requirement. An item the trial did not reach stays, marked as open (ep004 R6.1).

<!-- req: R1.2 -->
### R1.2

If the report recommends another interpreter than ows-rs, docs/ARCHITECTURE.md's decision on the interpreter is amended, and the requirements that rest on ows-rs's behaviour are rewritten (ep004 R6.1).

<!-- req: R1.3 -->
### R1.3

What the report asks of the operator's document and of loom-specification is filed as issues in their repositories (ep004 R6.1).

<!-- field: non_goals -->
## Non-goals

- Running anything again. A question the report leaves open stays open in the document.
- Building the runner.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Each document's list of untested assumptions is empty or says what is still open.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- a read of each list against docs/engineering/eng03-the-ows-rs-trial.md (R1.1, R1.2)
- the corpus gate over the amended documents (R1.1, R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Each change the report asks of another repository has its issue.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- a read of the report's lists against the issues filed (R1.3)

<!-- field: applicability -->
#### Applicability

local
