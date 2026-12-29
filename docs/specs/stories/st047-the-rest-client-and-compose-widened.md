---
id: st047-the-rest-client-and-compose-widened
title: "The REST client and compose take what the applications send"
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
- i_want: "a REST step and a composed text to be the same on caramel-oxide as on air-apparent"
- so_that: "a service gets the same request from either engine"
- points: 4
- rank: 47
- depends_on:
  1. st046-the-loader-reads-the-applications
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

caramel-oxide's REST client is the one that sprint-weaver's words need. The applications ask for more. 18 agents, and the request machines, declare auth `none` (C1). 15 take an operation's body from the previous result through a `$.path` mapping, in 53 of 102 uses, and some operations have no body source at all (C2). Six use `minimum` and `maximum` in a body's schema (C3). The four corpus-ingest agents declare a `compensation` for chroma's add_records (C4).

Seven agents fill compose's slot `{{ json name }}` and read `$.`, the whole previous output (P1, P2). Today caramel-oxide would leave the slot in the text without a word.

This story is the list's story 2, without `rest_client_get` and the base-URL selectors, which only the observers use, and the observers stay on air-apparent (eng08-the-gap-of-the-applications).

<!-- field: goals -->
## Goals

- G1: A REST step and a composed text give the same bytes on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

auth `type: none` sends no `Authorization` header (C1; agent-core's srd058 R1.5).

<!-- req: R1.2 -->
### R1.2

`body_source: previous_result` takes the body from the previous step through the operation's `$.path` mapping, and an operation without `body_source` sends what its declaration says (C2; agent-core's srd028 R12.1 and R13.4).

<!-- req: R1.3 -->
### R1.3

A body's schema may use `minimum` and `maximum`, and a value outside them ends the step before anything is sent, as srd024-the-tool-kinds R5.4 states. air-apparent accepts the keywords and holds no value to them, and the owner decided on 2026-12-06 that caramel-oxide does (C3; rest-tool-format.md, body_schema).

<!-- req: R1.4 -->
### R1.4

An operation's `compensation` is accepted and never run, since no machine declares rollback (C4; agent-core's srd028 R10).

<!-- req: R1.5 -->
### R1.5

compose fills `{{ json name }}` and reads `$.` as srd024-the-tool-kinds states after st045-the-applications-spec (P1, P2).

<!-- req: R1.6 -->
### R1.6

srd024-the-tool-kinds states R1.1 to R1.4 with the documents that they come from, before the code, and its non-goal on auth no longer leaves out `none`.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

After this story five agents load and run. loom-examples' rag-server request-profile and arxiv-ingest join the three of st046.

<!-- req: R2.2 -->
### R2.2

The comparison runs a machine without a model in both engines: an exec seed, then the REST word or compose, then done, against a stub that records each request. It sets side by side the method, the path, the query, the headers, with no `Authorization` under auth `none`, the body's bytes, the signal, and the step's output, the text of `{{ json }}` among them.

<!-- field: non_goals -->
## Non-goals

- A compensation that runs.
- Header parameters, which are part two's (st052), and `rest_client_get`, a base URL chosen for each call, and the TLS limits, which are not built (eng08).

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The client and compose do what R1 says, for a success and for each refusal.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD (R1.1, R1.2, R1.3, R1.4, R1.5)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The five agents load on both engines, and the stub records the same requests from both, with the same signals and outputs.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the five agents (R2.1)
- the offline comparison against a recording stub on loopback, with no network (R2.2)

<!-- field: applicability -->
#### Applicability

local
