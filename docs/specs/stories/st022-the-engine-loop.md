---
id: st022-the-engine-loop
title: "The engine runs a checked machine as an effect exchange and records each transition"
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
- i_want: "the loop that takes a signal, finds the one transition, hands out the effect, and records the step"
- so_that: "every kind of tool is one more effect for a host to perform, and the loop never changes"
- points: 5
- rank: 22
- depends_on:
  1. st020-the-run-spec
- architecture:
  1. engine

<!-- field: problem -->
## Problem

Nothing in this repository runs a machine. Decision 1 and docs/engineering/eng02-the-sans-io-engine.md settle the shape: `next_step()` returns an effect or the finished run, `resume()` takes the result, and the core crate does no I/O. sdlc-manager's machines give the loop its first real load. The release has 84 machines and 19 templates, with up to 95 transitions in one machine. They use labels on steps, selectors that read an earlier step's output by its label, `for_each` over a list, and `summary` on a transition.

<!-- field: goals -->
## Goals

- G1: The same machine and the same results give the same record, on any host.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

`Engine::new` takes only a `Checked<Machine>`. `next_step()` and `resume()` are the whole runtime surface, and the core crate builds for wasm32 (ft002 R1.1).

<!-- req: R1.2 -->
### R1.2

The loop follows srd023-the-run: one transition for a state and a signal, the effect with its input built from the request and the earlier steps, the recorded step, the next state, `for_each`, and the end in a terminal state with its status. A signal with no transition and a spent budget end the run as the SRD says.

<!-- req: R1.3 -->
### R1.3

The run's record holds each transition in order: the state, the signal, the tool, the label, and the next state. It is complete at every pause and can be written as JSON Lines.

<!-- req: R1.4 -->
### R1.4

A host that reads results from a list drives the engine in tests, with no process and no network. `caramel run --script` (ft002 R1.2) is that host on the command line.

<!-- field: non_goals -->
## Non-goals

- Performing an effect. The host does that, from st023-the-first-words-run on.
- Parallel states, undo, checkpoints, and approval.
- loom-specification's trace format (ft002 R1.4), which it has not defined yet.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Machines of sdlc-manager run to each of their terminal states from scripted results, with the record the SRD asks for.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- field: tests -->
#### Tests

- tests over the machines of backlog-template, pop, and merge with scripted results, one for each terminal state (R1.2, R1.4)
- a test of `for_each` over no item, one item, and several (R1.2)
- a snapshot of the record for one run of each (R1.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The engine is the same on wasm32.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.3](#r13)

<!-- field: tests -->
#### Tests

- cargo xtask ci, whose smoke test runs one scripted machine on wasm32 and compares the record (R1.1, R1.3)

<!-- field: applicability -->
#### Applicability

local
