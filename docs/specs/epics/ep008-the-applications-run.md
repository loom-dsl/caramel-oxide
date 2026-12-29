---
id: ep008-the-applications-run
title: "The agents of writing-manager, loom-examples, and cohere-demo-private run on caramel-oxide as on air-apparent, but for what Loom 3.0 drops"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-12-08..2026-12-15
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261205.0/docs/specs/initiatives/in004-loom-2-rust.md
- relates_to:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261205.0/docs/specs/epics/ep006-three-engines-compared.md#r42
  1. ep005-words-with-a-model
- architecture:
  1. syntax
  1. model
  1. check
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

writing-manager, loom-examples, and cohere-demo-private are the program's three applications. They have 28 agents that air-apparent, the Go engine for Loom 2.0, loads. caramel-oxide loads two of them, loom-examples' issue-orchestrator and work-issue. A measure of 2026-12-04 lists what it lacks for the others: 45 rows, 34.5 points. Each row names a thing, the agents that need it, the documents that state it, its size, and what it depends on. docs/engineering/eng08-the-gap-of-the-applications.md keeps the list, and this epic names its work by the rows' ids, L1 to S10.

The owner decided on 2026-12-04 that caramel-oxide gets what all three applications need, and that this comes before the bake-off of the engines (tpm's ep006-three-engines-compared). It is due on Wednesday 2026-12-09.

**Each row has a verdict.** air-apparent grew by additions, and a copy of it would bring its accidents into caramel-oxide. On 2026-12-05 the owner chose that each row gets a verdict before anything is built (caramel-oxide#323): build it, change the application to a clean form that both engines load, or leave it unbuilt. eng08 gives each row's verdict and its reason. 21 of the list's 34.5 points are built.

**The work has two parts.** 21 of the agents serve no web requests. Seven do: the chatbot, the observer, and the rag-server of loom-examples, and the chatbot, the exporter, the observer, and the rag-server of cohere-demo-private. Part one is what the 21 need, 15 points of the list. Part two is what the machines of the seven do for each request, 6 points: the words of the request machines, Cohere's model, and parallel loops.

**The seven stay on air-apparent until Loom 3.0.** In Loom 3.0 an agent serves no routes of its own (R-REST-002, dropped by the owner's decision of 2026-12-04), and kettle-corps, the workflow runner, reaches it at its intake (mesh-intelligence/loom-specification's eng02-loom-3-0-language, R-RUN-008 and R-APP-016). That intake is not the server that the seven declare in 2.0. An agent takes its item on the address that it is started with, and sends its reply to the runner (eng08, "What Loom 3.0 keeps of serving"). So the seven's servers, routes, and views, and the observers' client, are not built, and the seven stay on air-apparent until their applications move to 3.0. Their request machines are built, so that the move changes only their front. The intake is built when kettle-corps asks agents.

**tpm's documents.** When this epic was written it went against three of tpm's documents: its ARCHITECTURE decision 11, srd070-loom-engine R3.3, and in004-loom-2-rust's non-goal that the applications leave air-apparent only with Loom 3.0. tpm#377 amended the three on 2026-12-05, after corpus/v0.20261205.0, the tag that the parent link names. in004 R6.2 says that caramel-oxide's server is built in the shape of Loom 3.0's intake, and tpm amends it to this epic's verdicts in an issue of its own.

**Not all of it is written down.** The rows cite air-apparent's documents: the SRDs of its agent-core, cited here as agent-core's srdNNN, the SRDs of its applications, and its format documents, such as rest-tool-format.md. Some behaviour no document states, and only a run of air-apparent shows it: the grammar of `${}` expansion, compose's `{{ json name }}` slot and its input `$.`, `user_prompt_from`, and Cohere's text filter, among others. Loom 2.0 says nothing on expansion, and srd023-the-run R1.9 says that caramel-oxide does not expand. srd023 and srd024-the-tool-kinds also leave out `mode: parallel`, `max_duration`, auth other than bearer, the response profiles beside qwen, and the other builtins of agent-core.

<!-- field: goals -->
## Goals

- G1: The 21 agents that serve no web requests load and run on caramel-oxide as they do on air-apparent.
- G2: The machines that the seven agents that serve web requests run for each request do the same on caramel-oxide as on air-apparent, and the seven stay on air-apparent until their applications move to Loom 3.0.
- G3: caramel-oxide's SRDs state all that the agents need, so the engine is built from them and not from the Go engine.

<!-- req: R1 -->
## R1 - How the work is done

<!-- req: R1.1 -->
### R1.1

The specification comes first (st045). It writes each behaviour that the agents need and no document states into srd023-the-run and srd024-the-tool-kinds, for the rows that eng08 says are built. Each is written as a run of air-apparent showed it offline, and the requirement names that run. The grammar of `${}` is a decision of the language, so its observed rules are written as a proposal. The owner agrees to it, and it goes to mesh-intelligence/loom-specification.

<!-- req: R1.2 -->
### R1.2

Each story writes its rows into the SRDs before its code. Where one of air-apparent's documents states a row, the SRD names that document and its requirement.

<!-- req: R1.3 -->
### R1.3

Each row is built only as its verdict in eng08 says. A clean form changes the application, by an issue in its own repository, to a form that air-apparent loads too, and caramel-oxide reads only that form. What decides a question is, in this order: a Loom 2.0 statement that covers it; then caramel-oxide's SRDs; then what air-apparent does when it is run. A behaviour that only a run shows goes on the list for loom-specification, as srd023-the-run R8 has it. A statement can refuse, as it is written, what air-apparent loads for an application, as R-MACH-001, R-MACH-011, and R-MACH-012 do for a template without `name` (row L3). Then the SRD says how caramel-oxide reads the statement, the owner agrees to the reading, and it goes on the list too.

<!-- req: R1.4 -->
### R1.4

The engine's builders never read air-apparent's Go source or its tests. AGENTS.md gives a session of this epic what it gives one of ep005-words-with-a-model, and three things more. It may read writing-manager, loom-examples, and cohere-demo-private. It may read air-apparent's documents, and its YAML outside its tests, among them the standard library under agent-core/tools and the parser profiles. It may run `air-apparent` and read what it prints and writes. It opens no Go file of air-apparent and no older declarative-agents checkout.

<!-- req: R1.5 -->
### R1.5

Every comparison runs on loopback, with no model and no network. A stub is a small HTTP server on the same machine that records each request and answers with a fixture. A credential is a dummy, a temporary file or a variable with a made-up value, and no credential is in a document, a fixture, or a record. The record of the comparisons is in docs/engineering, as eng04-two-engines-over-a-release is. It names the release of air-apparent, v0.20261203.0 or later, and the commits of the three applications.

<!-- req: R1.6 -->
### R1.6

Part one comes first, and part two follows. The work is due on 2026-12-09, before the bake-off. If the time runs short, the bake-off gets smaller, as the owner decided, and what is left goes into the sprint that ends on 2026-12-15.

<!-- req: R2 -->
## R2 - Part one: the 21 agents that serve no web requests

<!-- req: R2.1 -->
### R2.1

The loader expands `${NAME}` and `${NAME:-default}` before it parses a file, in tool-declaration and rest-definition files and in fragment and template paths, and nowhere else (L1). writing-manager declares `kind: machine` in place of `kind: machine-profile`, and caramel-oxide does not read the old alias (L2, a clean form). It composes agent-core's templates that have no `name`, checks the composed machine, and leaves out of the result a final state that `exit` maps (L3, L4). It resolves `<package>:<path>` through the nearest packages.yaml (L5). st046 builds it.

<!-- req: R2.2 -->
### R2.2

The REST client takes auth `none` (C1), a body from the previous result through a `$.path` mapping and an operation with no body source (C2), the body-schema keywords `minimum` and `maximum` (C3), and an operation's `compensation`, which it accepts and never runs (C4). compose fills the slot `{{ json name }}` and reads `$.`, the whole previous output (P1, P2). st047 builds it.

<!-- req: R2.3 -->
### R2.3

The engine has the builtins `normalize_vector`, `list_resource`, `read_resource`, and `parse_structured` with its subset of JSON Schema (D1 to D4). `invoke_llm` takes `llm_timeout`, `user_prompt_from`, and `answer_only` (M1, M2). st048 builds them.

<!-- req: R2.4 -->
### R2.4

A model's configuration may name `provider: ollama` in place of a dialect (M3). The parser profiles are read from agent-core's YAML files, granite among them (M4, its share for granite). The budget `max_duration` cancels a run when it elapses (M5). st049 builds them.

<!-- req: R2.5 -->
### R2.5

The 21 agents load and run as on air-apparent. Six are of loom-examples: corpus-ingest, arxiv-ingest, the rag-server's request-profile, the coding agent's plan-profile, issue-orchestrator, and work-issue. Thirteen are of writing-manager: corpus-ingest, the catalog's corpus-ingest and corpus-reader, the specialist-editor with its style, tells, and voice editors, structure-rag, tells-rag, tightening-rag, voice-rag, voice-critic, and workflow-orchestrator. Two are of cohere-demo-private: corpus-ingest and the exporter's export-profile. An agent loads when `caramel-oxide --validate-config` accepts it, as `air-apparent --validate-config` does. It runs when each word and binding that it uses does the same on both engines offline.

<!-- req: R2.6 -->
### R2.6

Part one is 15 points of the list, in four stories after st045: st046 (5 points), st047 (4), st048 (5), and st049 (2). A story's points are whole, so st046 rounds 4.5 up and st047 3.5. st046 comes first, since 25 of the 28 agents need L1. st047 and st049 can then go side by side. st048 follows st047, because `parse_structured` reads compose's `$.` (D4 on P2).

<!-- req: R3 -->
## R3 - Part two: what the seven agents that serve web requests do for each request

<!-- req: R3.1 -->
### R3.1

The server that an agent declares and launches, with its queue, its shutdown, and its bindings, `exit_agent`, the address rule, and the `machine_request` binding are not built (S1 to S6, L8). Neither are the views, the static files, the proxy, and the redirect (S8, S9), nor the observers' client (C5 to C7). Loom 3.0 drops them, or only the observers use them, as eng08 says of each. caramel-oxide keeps the keys of a machine that it does not know, so the request machines' tags load (S10). st050 and st053 are retired.

<!-- req: R3.2 -->
### R3.2

A `for_each` runs with `mode: parallel` and `max_concurrency`, and joins in the order of its input (S7). st051 builds it.

<!-- req: R3.3 -->
### R3.3

The request machines' words run: `select_subset`, `partition`, `render_each`, `project`, `flat_map`, `reorder_by_index`, and `pipeline` (D5 to D11). An operation sends its header parameters (C8). Cohere's chat dialect works, with its credential through the resolver, its text selector with a filter, `text_required`, and its usage selectors (M6), and so does the parser profile cohere (M4, its share for cohere). The chatbots' types units import the types that they name (L7, a clean form in loom-examples and cohere-demo-private). st052 builds them.

<!-- req: R3.4 -->
### R3.4

The request machines are compared through a profile made for the test, which starts each with a seed in place of a request, since the binding that runs them for each request is not built (S6).

<!-- req: R3.5 -->
### R3.5

The seven agents stay on air-apparent: the chatbot, the observer, and the rag-server of loom-examples, and the chatbot, the exporter, the observer, and the rag-server of cohere-demo-private. Their request machines load and run on caramel-oxide as on air-apparent.

<!-- req: R3.6 -->
### R3.6

Part two is 6 points of the list, in two stories: st051 (2 points) and st052 (5). A story's points are whole, so st051 rounds 1.5 up and st052 4.5. Part two starts after part one's gate.

<!-- field: non_goals -->
## Non-goals

- Suspending a run, undo, checkpoints, and a compensation that runs. No machine of the 28, nor of their request machines, declares rollback.
- OpenTelemetry. Nothing that an agent declares needs it to load, and `invariants` are kept and not checked.
- A new flag of the command line. `--profile` and `--core-root` cover all 28.
- The agents of the three applications that air-apparent refuses as well.
- A live model, a live service, or a real credential in any comparison.
- A change of an application's declarations that air-apparent would refuse. A clean form that both engines load goes to the application (R1.3).
- The server, the routes, the views, and the client that only the seven agents that serve web requests use, as eng08 says of each, and the intake of Loom 3.0 (srd023-the-run R10), which is built when kettle-corps asks agents.
- The speed of the engine, which the bake-off measures.
- The form that these agents take in Loom 3.0.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The SRDs state what the agents need and no document states, each with its source, and AGENTS.md says what a session of this epic may read and run.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sprint-weaver/agents/check/profile.yaml (R1.1, R1.2)
- a review of each requirement for the statement, the document, or the run that it names (R1.2, R1.3)
- owner review (R1.1, R1.3, R1.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

`caramel-oxide --validate-config` agrees with `air-apparent --validate-config` on each of the 21 agents, and on the cut copies of st046, with the variables unset and with made-up values.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- field: tests -->
#### Tests

- the load comparison of part one (R2.1, R2.2, R2.3, R2.4, R2.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The offline comparison of each story of part one, against loopback stubs that record each request, with no model, no network, and dummy credentials only, finds no difference between the engines, and part one is done by 2026-12-09 or in the sprint that ends on 2026-12-15.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)
- [R1.6](#r16)
- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)

<!-- field: tests -->
#### Tests

- the offline comparison of part one (R1.5, R2.1, R2.2, R2.3, R2.4, R2.5)
- the dates of the stories' merges (R1.6, R2.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

`caramel-oxide --validate-config` agrees with `air-apparent --validate-config` on each request machine of the seven agents, through a profile made for the test, with the variables unset and with made-up values.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- field: tests -->
#### Tests

- the load comparison of part two (R3.1, R3.2, R3.3, R3.4, R3.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

The offline comparison of each story of part two, against loopback stubs that record each request, with no model, no network, and dummy credentials only, gives the same requests to the stubs, the same outputs, signals, and run statuses on both engines, and a parallel loop the same join with no more workers than it declares.

<!-- field: traces -->
#### Traces

- [R1.5](#r15)
- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)

<!-- field: tests -->
#### Tests

- the offline comparison of part two (R1.5, R3.1, R3.2, R3.3, R3.4, R3.5)
- the dates of the stories' merges (R3.6)

<!-- field: applicability -->
#### Applicability

local
