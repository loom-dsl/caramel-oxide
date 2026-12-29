---
id: st020-the-run-spec
title: "The run of a word is specified: its command, its loop, its report, and its tools"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep003-runs-sdlc-manager-words
- as_a: implementer of caramel-oxide
- i_want: "two SRDs that say what a run of an sdlc-manager word does, from the command line to the exit status"
- so_that: "I build the engine and the host from them and need not read the Go engine"
- points: 5
- rank: 20
- architecture:
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

Loom 2.0 states how a machine runs (R-RUN-001 to R-RUN-004), what an exec tool is (R-TOOL-009), and what a REST client is (R-REST-001). It does not state the command that starts a run, the report, or three of the builtins that sdlc-manager's words use. Those are known only from the declarations vendored in .sdlc-manager/agent-core/tools, which describe each builtin, and from what `agent-kernel` does.

These are from runs of agent-kernel v0.20261127.0 on 2026-12-03:

- The report is the last step's output on standard output. The log goes to standard error, with the lines `terminal state: <status>` and `final machine state: <name>` at its end. sdlc-manager reads the last one.
- The exit status is 0 for a run that succeeded, 2 for a machine that ended in a failed state, and 1 for a profile that cannot be loaded.
- `agent-core-tools:<path>` names a file under the core root's `tools`.

sdlc-manager and its tests pass seven flags: `--profile`, `--core-root`, `--directory`, `--request`, `--child-agent-binary`, `--validate-config`, and `--version`. in004 R3.1 names the first four.

AGENTS.md lets an implementing session read loom-specification and this repository and nothing else. The gate of this epic is sdlc-manager's test suite, so a session has to read that too, and has to run `agent-kernel` to see what it does.

<!-- field: goals -->
## Goals

- G1: An implementer can say, from the two SRDs and Loom 2.0 alone, what `caramel-oxide` prints and how it ends for any model-free word and request.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

srd023-the-run states the command and the loop. The command covers the seven flags, the request file, the environment it reads, standard output, standard error, and the exit status. The loop covers the transition, labels and the selectors that read an earlier step, such as `$from(request).project`, `for_each`, `report_output`, budgets, and what a run records. It names the transition record that a run can write and the comparison reads.

<!-- req: R1.2 -->
### R1.2

srd024-the-tool-kinds states the kinds of tool that a model-free word uses: `exec`, `value_predicate`, `compose`, `self_invoke`, and `rest_client_invoke`. For each it says which fields of the declaration it reads, the effect the engine hands to the host, the output, and the signal for each outcome. `exec` covers `argv`, `stdin_source`, `outcomes`, `precondition`, `dir`, and the limits on input and output.

<!-- req: R1.3 -->
### R1.3

Each requirement cites the Loom 2.0 statement it restates nothing of, or names the run of `agent-kernel` that showed the behaviour, with the version and the command. A behaviour that no statement holds is in a list for loom-specification, and one issue there carries the list.

<!-- req: R1.4 -->
### R1.4

docs/ARCHITECTURE.md says how the program gets the name `caramel-oxide` that in004 R3.1 asks for. It is the same program as `caramel` under a second name, and under that name it takes agent-kernel's flags. The engine and host components name the SRDs.

<!-- req: R1.5 -->
### R1.5

AGENTS.md's clean-room section says that a session of ep003 may read sdlc-manager's repository and run `agent-kernel`, and that the Go engine's source and tests stay closed to it.

<!-- req: R1.6 -->
### R1.6

The epic's table of older SRDs is confirmed or corrected, and each SRD that is replaced says by which one.

<!-- field: non_goals -->
## Non-goals

- Rust code.
- The builtins of the words with a model.
- `read_resource` and the builtins of `corpus-critic`, which a command replaces (ep003 R1).
- The parts of Loom 2.0 that no model-free word uses, such as undo after a failure, `AwaitApproval`, and resuming a run. ft002 to ft004 keep them.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The two SRDs are in docs/specs/software-requirements, the architecture and AGENTS.md hold their changes, and the corpus gate reports no finding.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sdlc-manager/agents/check/profile.yaml (R1.1, R1.2, R1.4, R1.5, R1.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Every requirement cites a statement or a run, and the issue in loom-specification lists each behaviour that has no statement.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- owner review, with three runs of agent-kernel repeated from the SRDs (R1.3)

<!-- field: applicability -->
#### Applicability

local
