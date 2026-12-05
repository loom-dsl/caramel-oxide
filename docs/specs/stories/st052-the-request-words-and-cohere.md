---
id: st052-the-request-words-and-cohere
title: "The request machines' words run, and they ask Cohere as on air-apparent"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who runs the chatbots of loom-examples and cohere-demo-private
- i_want: "the request machines to select, render, and order their data, and to ask Cohere, on caramel-oxide as on air-apparent"
- so_that: "a chat request gets the same answer from either engine"
- points: 5
- rank: 52
- depends_on:
  1. st051-requests-run-machines
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

The request machines of the two chatbots and of cohere-demo-private's rag-server use six pure words over selected JSON: `select_subset`, `partition`, `render_each`, `project`, `flat_map`, and `reorder_by_index` (D5 to D10). They also use `pipeline`, which runs a closed set of stage words in order (D11).

The request, audit, and summarize machines of cohere-demo-private's chatbot ask Cohere. Its dialect takes a bearer credential through the resolver, selects the text with a filter, needs a text, and selects the usage (M6). Its replies are read with the response profile cohere (M4). Its request machine sends a header parameter, `x-analyst-clearance` (C8).

This story is a part of the list's story 7, with the rows that moved from its story 4: C8, M6, and M4's share for cohere.

<!-- field: goals -->
## Goals

- G1: The request machines give the same outputs, and send the same requests to Cohere, on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`select_subset`, `partition`, `render_each`, `project`, `flat_map`, and `reorder_by_index` do what agent-core's srd022 states for each, R7.1 to R7.3 and R7.7 to R7.11 (D5 to D10).

<!-- req: R1.2 -->
### R1.2

`pipeline` runs its stages in order, from a closed set of stage words, compose, `render_each`, and `parse_structured` among them (D11; agent-core's srd049 R2.1 and R2.2).

<!-- req: R1.3 -->
### R1.3

Cohere's chat dialect and the response profile cohere do what srd025-an-agent-that-serves states after st045-the-applications-spec (M6, M4; agent-core's srd058 R1.5, R2.1, and R3.5, srd048 R4.6, R5.1, and R5.3, and srd017 R2.1, R2.4, and R2.8). The credential goes from the resolver to the header and nowhere else, and it is not in the run's record (srd023-the-run R7.2).

<!-- req: R1.4 -->
### R1.4

An operation's `params.headers` are sent as its declaration says (C8; agent-core's srd028 R15.2).

<!-- req: R1.5 -->
### R1.5

srd025-an-agent-that-serves states R1.1, R1.2, and R1.4 with the documents that they come from, before the code.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

This story adds no agent to either list. 26 load and 21 run, as after st051, since every serving agent needs the views of st053 to run.

<!-- req: R2.2 -->
### R2.2

The comparison runs machines without a model over fixtures for the six words and `pipeline`. A stub of Cohere's v2 chat replies with text blocks, with blocks that are no text, and with no text at all. It tests `text_required` and the `Authorization` header that a dummy key gives. A recording stub checks the header parameter. Then it posts the same request bodies to the routes of the two chatbots and of cohere-demo-private's rag-server, as st051 does for the other two.

<!-- field: non_goals -->
## Non-goals

- Another stage word in `pipeline`.
- A real Cohere key, or a call to Cohere.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The words, the dialect, the profile, and the header parameters do what R1 says, and no record holds the credential.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- core and host tests with a case for each requirement of the SRD (R1.1, R1.2, R1.3, R1.4)
- a search of the run's record for the dummy key (R1.3)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Both engines give the same outputs over the fixtures, send Cohere's stub the same requests, and answer the three routes the same.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the offline comparison over the fixtures, a stub of Cohere, and the three routes, on loopback with a dummy key (R2.1, R2.2)

<!-- field: applicability -->
#### Applicability

local
