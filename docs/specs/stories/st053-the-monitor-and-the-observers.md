---
id: st053-the-monitor-and-the-observers
title: "A serving agent shows its run, and the observers watch it, as on air-apparent"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: ep008-the-applications-run
- as_a: person who watches the agents of loom-examples and cohere-demo-private
- i_want: "the monitor's views, the static pages, and the observers to work on caramel-oxide as on air-apparent"
- so_that: "a person or an observer sees the same run from either engine"
- points: 5
- rank: 53
- depends_on:
  1. st051-requests-run-machines
- architecture:
  1. engine
  1. host

<!-- field: problem -->
## Problem

**Retired on 2026-12-05** (caramel-oxide#323). Loom 3.0 drops an agent's routes and views (R-REST-002), and an observer, which only watches, becomes an ordinary program and no agent (loom-specification's eng04-loom-3-0-review, question 3). The observers and the other serving agents stay on air-apparent until their applications move to 3.0, so this story's rows, S8, S9, C5, C6, and C7, are not built (eng08-the-gap-of-the-applications). What follows is the story as it was written.

Each of the seven serving agents answers the views of `read_state` and `stream_events`, and the observers an OpenAPI document too (S8). The chatbots and the observers serve static files, proxy to a monitor, and redirect (S9). The observers take their files from a bundle that air-apparent compiles into its program.

The observers watch the other agents with `rest_client_get` (C5), through clients whose base URL is built for each call from a selected value (C6). Their limits name a CA file, `max_request_bytes: 0`, and a bearer token from a `file:` reference (C7).

This story is the rest of the list's story 7, with the rows that moved from its stories 2 and 4: C5, C6, and C7. It is the last of part two.

<!-- field: goals -->
## Goals

- G1: The monitor's views, the static routes, and the observers' requests are the same on both engines.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`read_state` answers the views `current_state`, `declared_machines`, `declared_tools`, `machine_spec`, `metrics`, `events`, `tools`, and `command_state`. `stream_events` streams the run's events, and `static_metadata` gives the OpenAPI document (S8; agent-core's srd033 R2 to R9, and srd029 R8).

<!-- req: R1.2 -->
### R1.2

`static_assets` serves a root, or a bundle, with the fallback of a single-page application and ui-config.json (S9; agent-core's srd029 R5.9 and R5.10). `monitor_proxy` and `redirect` do what srd025-an-agent-that-serves states after st045-the-applications-spec. This story says where caramel-oxide takes the bundle's files from, since it does not build agent-core, and the owner agrees to it.

<!-- req: R1.3 -->
### R1.3

`rest_client_get` is `rest_client_invoke` with the method GET (C5; agent-core's srd028 R3.1). A client without `base_url` builds the URL for each call from `base_url_source`, `base_url_scheme`, `base_url_host_selector`, and `base_url_port_selector`, under the network policy (C6; agent-core's srd028 R14.1, R14.6, and R14.7).

<!-- req: R1.4 -->
### R1.4

The limits `tls.ca_file` and `max_request_bytes: 0`, and a bearer `token_ref: file:`, do what agent-core's srd028 R15.1 and R15.2 state, and what srd025-an-agent-that-serves states for the 0 (C7).

<!-- req: R1.5 -->
### R1.5

srd025-an-agent-that-serves states R1.1 to R1.4 with the documents that they come from, before the code.

<!-- req: R2 -->
## R2 - What it adds

<!-- req: R2.1 -->
### R2.1

After this story, and st052 with it, all 28 agents load and run. The two observers join the 26 that load. All seven serving agents join the 21 that run.

<!-- req: R2.2 -->
### R2.2

The comparison gets each view of `read_state` and the OpenAPI document from both running servers, and sets side by side the keys of the JSON and the form of an event of `stream_events`. It serves a temporary static root, and proxies and redirects to a stub. A stub TLS server, signed by a CA that openssl made for the test, tests `ca_file` and a `file:` token. The observers' clients run against stubs whose address a selected value names, and their parallel loops against stubs with uneven delays, which give the order of the join and the most requests at once.

<!-- field: non_goals -->
## Non-goals

- The look of the pages that the bundle holds.
- A certificate that is not made for the test.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The views, the static routes, the client, and its limits do what R1 says, and the owner agreed to where the bundle comes from.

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
- owner review (R1.2)
- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

All 28 agents load on both engines, and the views, the static routes, and the observers give the same keys, events, answers, and joins on both.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- the load comparison over the 28 agents (R2.1)
- the offline comparison of the views, the static routes, and the observers, on loopback with a test CA and a dummy token (R2.2)

<!-- field: applicability -->
#### Applicability

local
