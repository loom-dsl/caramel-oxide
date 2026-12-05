---
id: st045-the-applications-spec
title: "What the applications' agents need and no document states is specified"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: implementer of caramel-oxide
- i_want: "the SRDs to say what the applications' agents need where no document says it"
- so_that: "the engine can be built from them without the Go engine's source"
- points: 2
- rank: 45
- architecture:
  1. syntax
  1. model
  1. check
  1. engine
  1. host

<!-- field: problem -->
## Problem

The measure of 2026-12-04 found behaviour that the 28 agents need and that only a run of air-apparent shows. Loom 2.0 says nothing on `${}` expansion. No document states compose's `{{ json name }}` slot or its input `$.`, or `user_prompt_from`. `answer_only` is only named, in agent-core's srd058 R6.2. What each step of a parser profile does, only the run shows. Part two adds more: `tools:` with no value, what `max_request_bytes: 0` means, Cohere's text filter and `text_required`, `monitor_proxy` and `redirect`, and what `--validate-config` checks of a `machine_request`.

caramel-oxide's SRDs say otherwise in places. srd023-the-run R1.9 says that caramel-oxide does not expand `${}`, because no statement asks for it. Three statements, as they are written, refuse what air-apparent loads. R-MACH-001, R-MACH-011, and R-MACH-012 judge agent-core's templates alone, and these have no `name`, signals that they do not declare, and a `Done` without `run_status` (L3). R-TOOL-006 asks for a sequence where `tools:` has no value (L6). R-REST-002 puts `allow_public_listener` on the server, and rest-tool-format.md and the applications put it in `limits.network` (L8).

R2 is part two's, and one of the two points. It leaves with part two.

<!-- field: goals -->
## Goals

- G1: An implementer can say, from caramel-oxide's SRDs and Loom 2.0 alone, what each row of the list does where no document states it.

<!-- req: R1 -->
## R1 - What part one needs

<!-- req: R1.1 -->
### R1.1

srd023-the-run states `${}` expansion as air-apparent ran it offline (L1). Only a name that matches `[A-Za-z_][A-Za-z0-9_]*` is expanded. `${NAME}` gives the variable's value, and an unset name gives the empty text. `${NAME:-default}` gives the default when the variable is unset or empty. `${1:-x}`, `${x#y}`, and `$NAME` stay as they are written. Tool-declaration and rest-definition files are expanded, and a fragment's or a template's path. Machine and profile files are not. A finding points into the text as it is written. The last paragraph of R1.9 is replaced. The rules are written as a proposal, since the grammar is a decision of the language. The owner agrees to it, and it goes to mesh-intelligence/loom-specification as a proposal.

<!-- req: R1.2 -->
### R1.2

srd024-the-tool-kinds states compose's slot `{{ json name }}` and its input `$.`, the whole previous output, as air-apparent runs them (P1, P2). A slot that caramel-oxide cannot fill is refused, and not left in the text.

<!-- req: R1.3 -->
### R1.3

srd024-the-tool-kinds states `user_prompt_from`, a bare `$from(label)` that gives the user's turn, and `answer_only`, as air-apparent runs them (M2).

<!-- req: R1.4 -->
### R1.4

srd024-the-tool-kinds states what each step of the parser profile granite does to a reply, as air-apparent runs it: `strip_code_fences`, `extract_braces`, and the steps that it shares with qwen (M4). The profiles are agent-core's YAML files.

<!-- req: R1.5 -->
### R1.5

srd023-the-run says how caramel-oxide reads R-MACH-001, R-MACH-011, and R-MACH-012 for a template without `name`. They judge the composed machine, which R-MODEL-005 has checked as one written by hand, and not the template alone (L3). A final state that `exit` maps is not in the result (L4), where R-MODEL-005 says nothing. The owner agrees to the reading, and it goes on the list for loom-specification.

<!-- req: R1.6 -->
### R1.6

The non-goals of srd023-the-run and srd024-the-tool-kinds no longer leave out what part one builds: `max_duration`, auth `none`, the response profile granite, and the builtins `normalize_vector`, `list_resource`, `read_resource`, and `parse_structured`.

<!-- req: R2 -->
## R2 - What part two needs

<!-- req: R2.1 -->
### R2.1

A new SRD, srd025-an-agent-that-serves, holds what only the seven agents that serve web requests need. It is an SRD of its own, so that Loom 3.0's intake takes over its server and drops only the routes that an agent declares. The non-goals of srd023-the-run and srd024-the-tool-kinds that name servers, `mode: parallel`, Cohere's dialect, and the response profile cohere point to it.

<!-- req: R2.2 -->
### R2.2

It says how caramel-oxide reads R-TOOL-006 for `tools:` with no value, which air-apparent reads as an empty list (L6). It says how it reads R-REST-002 for `allow_public_listener` in `limits.network`, where the applications put it (L8). The owner agrees to both readings, and they go on the list for loom-specification.

<!-- req: R2.3 -->
### R2.3

It states, as air-apparent runs them, what `max_request_bytes: 0` means (C7), Cohere's text selector with its filter `$.message.content.type=text.text` and `text_required` (M6), each step of the parser profile cohere (M4), and the bindings `monitor_proxy` and `redirect` (S9).

<!-- req: R2.4 -->
### R2.4

It states what `--validate-config` checks of a `machine_request` (S6). air-apparent resolves the request's profile and its machine, and does not check the `init` of the request's words: `no_such_init` passed. Its request profiles select only the machine's literal actions (agent-core's srd030 R2.6), and caramel-oxide refuses a profile that selects more ("a model can choose tool ... in no state"). The SRD says what caramel-oxide checks there, so that it agrees with air-apparent on the agents' request profiles.

<!-- req: R3 -->
## R3 - The sources

<!-- req: R3.1 -->
### R3.1

Each requirement cites the Loom 2.0 statement that holds it, or names the run of air-apparent that showed it: the release, v0.20261203.0 or later, and the small profile or the cut copy of an agent that was run, offline. What no statement holds goes on the list for loom-specification, as srd023-the-run R8 has it.

<!-- req: R3.2 -->
### R3.2

AGENTS.md gives a session of ep008-the-applications-run what that epic's R1.4 says it may read and run, and the order of decision of its R1.3. The Go source and the tests of air-apparent stay closed to it.

<!-- req: R3.3 -->
### R3.3

The measure of 2026-12-04 is kept as docs/engineering/eng08-the-gap-of-the-applications.md, with its rows, its stories, and its method, so that the ids that the epic and its stories cite have a home.

<!-- field: non_goals -->
## Non-goals

- What air-apparent's documents state already. The story that builds a row writes it into the SRDs, with the document it comes from.
- A run against a model, a service, or a credential that is not a dummy.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRDs state what part one needs and no document states, each requirement names its source, and the owner agreed to the grammar of `${}` and to the reading of the template statements.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.1, R1.2, R1.3, R1.4, R1.5, R1.6)
- a review of each requirement for the statement or the run that it names (R3.1)
- owner review (R1.1, R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

srd025-an-agent-that-serves states what part two needs and no document states, each requirement names its source, and the owner agreed to the two readings.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R2.1, R2.3, R2.4)
- owner review (R2.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

AGENTS.md says what a session of the epic may read and run, and the list of the measure is in docs/engineering.

<!-- field: traces -->
#### Traces

- [R3.2](#r32)
- [R3.3](#r33)

<!-- field: tests -->
#### Tests

- owner review (R3.2)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R3.3)

<!-- field: applicability -->
#### Applicability

local
