---
id: ft006-the-served-endpoint
title: "The served endpoint: an agent service answers requests on its declared REST servers"
status: to_be_agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep001-loom-2-engine
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

Loom 2.0 lets a rest-definition declare servers, each with an address that must be loopback unless the server carries `allow_public_listener`, and its endpoints (R-REST-002), and lets an agent service listen on pattern channels it serves at a stable address (R-APP-016, with R-APP-017 bounding its instances). ft004-the-declared-wire makes outgoing calls only, so nothing in ft001 to ft005 receives a request. In the sans-io core an incoming request is input of a new kind: the host accepts it, matches it to the declared endpoint, and delivers it to the machine as a signal, and the reply leaves as an effect the host writes back. Whether that fits decision 1's effect loop as it stands or needs a design decision of its own is this feature's first question. The benchmark suite times receiving and answering a request on a served endpoint (in020 R6.2), and this feature gives that measurement its subject.

<!-- field: goals -->
## Goals

- G1: A declared REST server answers requests through its agent service's machine, on loopback unless its declaration allows a public listener.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The host serves each endpoint a rest-definition's servers declare, at the declared address, and a server whose address is not loopback is refused unless it carries `allow_public_listener` (R-REST-002).

<!-- req: R1.2 -->
### R1.2

A request on a served endpoint reaches the agent service's machine as a signal, and the machine's reply returns as the response, with the core crate free of I/O (decisions 1 and 4).

<!-- req: R1.3 -->
### R1.3

A listening agent service serves the pattern channels it names at a stable address, within the instance bound the statements set (R-APP-016, R-APP-017).

<!-- req: R1.4 -->
### R1.4

This slice's differential portion is its served requests: the trace records each request received, method, path, and body, beside the response sent, in loom-specification's trace format, which the differential suite's adapter (in020 R5.3) reads to compare with air-apparent's; once the suite runs, each divergence it reports reaches this repository as an issue, decided by a statement or filed with loom-specification.

<!-- field: non_goals -->
## Non-goals

- TLS, authentication, and deployment on a public address; the tests serve on loopback.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it; this feature closes on its own acceptance criteria, not on the suite's run.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A request to a declared endpoint on loopback returns the machine's reply, a non-loopback server without `allow_public_listener` is refused, and a listening agent service answers on its stable address.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- integration tests against served endpoints on loopback (R1.1, R1.2)
- a refusal test for an undeclared public listener (R1.1)
- a listening agent service's test on its stable address (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The trace of a served run records each request beside its response, validates against loom-specification's trace schema, and a snapshot test fixes it.

<!-- field: traces -->
#### Traces

- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- trace schema validation and snapshot tests over a served run (R1.4)

<!-- field: applicability -->
#### Applicability

local
