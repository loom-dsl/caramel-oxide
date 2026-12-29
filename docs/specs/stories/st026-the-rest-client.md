---
id: st026-the-rest-client
title: "A word reads and writes GitHub through its REST definition"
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
- i_want: "`rest_client_invoke` to send the request that the definition states and to give the signal of the answer"
- so_that: "the words that file, close, and merge run on caramel-oxide"
- points: 5
- rank: 26
- depends_on:
  1. st023-the-first-words-run
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

27 model-free words call GitHub through one REST unit, .sdlc-manager/units/github.yaml. Its 26 operations read and write issues, labels, milestones, comments, and reactions. The unit states the base URL, the bearer credential from `GH_TOKEN`, the hosts and ports that may be reached, how a redirect is followed, and which status gives which signal. A moved repository answers with a redirect, so that rule matters (sdlc-manager#323). These words write to a tracker, so a wrong request does harm.

<!-- field: goals -->
## Goals

- G1: The request on the wire and the signal of each answer are the same on either engine, and no request leaves for a host the definition does not name.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The core crate builds the whole request from the definition, the operation, and the step's input when it makes the effect. The host only sends it (ft004 R1.1, R1.2).

<!-- req: R1.2 -->
### R1.2

The host follows srd024-the-tool-kinds and the definition on the credential, the network policy, the redirects, the limits on size and time, and the retries. A request outside the policy is refused before a connection is opened.

<!-- req: R1.3 -->
### R1.3

Each status gives the signal that the definition maps it to, with the output the SRD states. No answer, an answer that is no JSON, and an answer that is too large each give theirs.

<!-- req: R1.4 -->
### R1.4

A credential is in no report, no log, and no transition record.

<!-- field: non_goals -->
## Non-goals

- The model's dialect (ft004 R1.3), which the next sprint takes.
- REST servers (R-REST-002).
- A call of `gh`, which is exec's work.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Against a local stand-in, each of the 26 operations sends the method, path, query, headers, and body that agent-kernel sends.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)

<!-- field: tests -->
#### Tests

- a test that sends each operation from both programs to a server that records it, and compares the two (R1.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The policy, the redirects, and each kind of answer do what the SRD says, and the credential appears nowhere.

<!-- field: traces -->
#### Traces

- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- tests against a local server: a redirect on the same host and to another, each mapped status, no answer, and an answer that is too large (R1.2, R1.3)
- a test that searches the report, the log, and the record for the token (R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The words that call GitHub are the same on both engines.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- cargo xtask compare over the suite's stand-in for GitHub (R1.1, R1.3)

<!-- field: applicability -->
#### Applicability

local
