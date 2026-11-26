---
id: program-architecture
title: caramel-oxide Architecture
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

caramel-oxide is the program's Rust engine for Loom 2.0 and later, settled in this shape on 2026-11-25. It is a pipeline of six components, and their dependency order is also the build order: syntax turns YAML text into a spanned tree, model maps the tree into the typed Loom kinds, check decides the processor's verdict, engine runs the dispatch loop, host performs the I/O the engine asked for, and cli wraps the pipeline for a terminal. Each tracer feature under ep001-loom-2-engine cuts vertically through this pipeline, thin end to end, and each is wider than the one before.

The rule the whole architecture hangs on: the core performs no I/O. The engine never calls a tool; it returns an effect, "dispatch this tool with this input", and goes quiet until the host resumes it with the signal. The host owns every socket, process, timer, and await; the core is a state machine between pokes. This is the pattern rustls and quinn-proto use for TLS and QUIC, applied to the agent loop. A scripted run is a host that reads tool results from a file; the differential runner against air-apparent's engine is a host that feeds both engines the same results; the loom-dsl site's live checker is the same core compiled to wasm32 with no host at all.

The second rule is the type gate: check consumes a parsed document set and returns `Checked<Machine>`, the only type `Engine::new` accepts, so running an unchecked machine does not compile. Findings are data before they are text: each one cites the statement id it enforces and the source span it points at, and rendering them is the CLI's job, which keeps the checker usable as the conformance harness and the site's checker without dragging a terminal along.

The whole subsystem is one component of the program: caramel_oxide in [mesh-intelligence/tpm's architecture](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/ARCHITECTURE.md#caramel_oxide), owned by subsystem [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/software-requirements/srd070-loom-engine.md), whose one implementation target is this repository at its root. The YAML corpus beside these documents, docs/ARCHITECTURE.yaml, the interface declarations under docs/interfaces/, and the YAML SRDs, use cases, and test suites, records the spindle-era design `cargo xtask audit` still checks; it stays as the record until the features rewrite the specifications one slice at a time, and this document is the architecture that rewrite targets.

```mermaid
graph TD
    subgraph core["caramel-oxide (core crate: no I/O, builds for wasm32)"]
        SY[syntax] --> MO[model]
        MO --> CH[check]
        CH -->|"Checked&lt;Machine&gt;"| EN[engine]
    end
    subgraph hostc["caramel-oxide-host (tokio)"]
        HO[exec, rest, model dialect, clock]
    end
    CLI[caramel-oxide-cli] --> CH
    CLI --> EN
    EN -->|"Effect::Dispatch"| HO
    HO -->|"resume(signal)"| EN
```

<!-- field: interfaces -->
## Interfaces

<!-- interface: Documents and Findings -->
### Documents and Findings

syntax hands model a spanned tree; model hands check a typed document set in which every field remembers where it came from; check returns `Checked<...>` or a list of findings. A finding is data: the statement id it enforces, the span it points at, and the message, in that order of authority. The CLI renders findings for a terminal and the conformance harness counts them against the fixtures' expected verdicts; neither adds information the finding does not carry. Declared in the core crate when it lands; the YAML interface declarations under docs/interfaces/ describe the spindle-era set until the rewrite.

<!-- interface: Effects -->
### Effects

The engine's whole runtime surface is two calls: `next_step()`, which returns either a dispatch effect carrying a correlation id and the complete request description the declaration produced at load time, or the finished run's record; and `resume(id, signal, payload)`, which feeds a result back. The host decides how to perform an effect, with tokio natively, with fetch or wasi-http on a WASM host, or from a script in a test, and the engine cannot tell the difference. Several effects may be outstanding at once when parallel states arrive; the correlation id is already there to carry it.

<!-- interface: The results file -->
### The results file

Each release publishes the engine's verdict on every active Loom 2.0 statement and the examples that run on it, in loom-specification's results format (its st005; this repository's st003). The conformance harness produces it from the same findings the checker emits and the same records the engine writes; it is an output of the pipeline, not a separate measurement.

<!-- interface: The command line -->
### The command line

`caramel check <paths>` prints located findings and exits nonzero on any; `caramel run` drives the engine with the native host; `caramel run --script <file>` drives it with the scripted host and writes the transition record. The CLI parses arguments and renders output; every decision belongs to the components behind it.

<!-- field: components -->
## Components

<!-- component: syntax -->
### syntax

YAML text in, a spanned document tree out, built on saphyr. This is the only component that reads YAML syntax, and it adds nothing of Loom: its job is to preserve every position so later components can point at sources. Duplicate keys, anchors, and whatever else the Loom statements constrain at the document level surface here as located events the model layer judges.

<!-- field: capabilities -->
#### Capabilities

- parse: YAML text into a tree in which every node carries its source span

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/syntax/ (when the crate lands)

<!-- component: model -->
### model

The typed Loom kinds, machine, profile, tools, types, and application, and the hand-written mapping from the spanned tree into them. No serde-derive: serde erases positions, words its own errors, and coerces where the processor statements prescribe rejection, so the mapping is explicit and every field records where it came from. What the mapping refuses, it refuses with a located finding.

<!-- field: capabilities -->
#### Capabilities

- map: the spanned tree into typed documents, recording each field's source
- refuse: a document the kinds cannot represent, with a located finding

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/model/ (when the crate lands)

<!-- component: check -->
### check

The processor: every static Loom 2.0 statement as a pure function over the model, returning findings that cite the statement id. The graph questions, reachability of terminals, orphan states, cycles in the profile closure, are small searches written against the model's own names and spans; no graph crate until an analysis of strongly-connected-component grade earns one. check consumes a document set and returns `Checked<Machine>`, the engine's only accepted input. The fixture harness and the results file writer sit on this component.

<!-- field: capabilities -->
#### Capabilities

- check: every static statement, as a pure function citing its statement id
- gate: produce the Checked types the engine's constructors require
- report: run the specification's fixtures and write the results file

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/check/ (when the crate lands)

<!-- component: engine -->
### engine

The sans-io dispatch loop. It holds a `Checked<Machine>`, tracks the current state and the last signal, builds each dispatch effect from the declaration, and records every (state, tool, signal) transition. It performs no I/O and names no async runtime: `next_step()` and `resume()` are its whole surface, and budgets are checked between resumes. A run's record is complete at every pause, so cancellation is the host not calling again, and the record is the input the trace fixtures, the differential runner, and any later classification read.

<!-- field: capabilities -->
#### Capabilities

- run: the dispatch loop as an effect exchange, no I/O in the loop
- record: every transition, replayable and serializable at any pause
- bound: step budgets between resumes

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/engine/ (when the crate lands)

<!-- component: host -->
### host

The adapters that perform effects: exec tools as real processes, REST tools and the model dialect over HTTP, the clock for declared timeouts. Native, this is tokio and reqwest; in tests, a script of tool results; on a WASM host, the platform's own capabilities. The host owns every await, applies declared timeouts to the futures it drives, and resumes the engine with the mapped signal; it decides nothing the declaration did not state.

<!-- field: capabilities -->
#### Capabilities

- perform: exec, REST, and model-dialect effects through real I/O
- script: replay a run from recorded tool results, byte-identical native and wasm32
- time: apply declared timeouts and resume with the timeout signal

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-host/ (when the crate lands)

<!-- component: cli -->
### cli

`caramel`, the terminal wrapper: check, run, and run --script. It parses arguments with clap, wires the pipeline, and renders findings and records; it holds no logic the core components do not already have.

<!-- field: capabilities -->
#### Capabilities

- wrap: the pipeline for a terminal, rendering what the components decided

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-cli/ (when the crate lands)

<!-- field: design_decisions -->
## Design decisions

<!-- decision: 1 -->
### 1 - A sans-io core

The core crate performs no I/O: the engine returns effects and is resumed with signals, and every socket, process, and timer lives in the host crate. The alternative, an async `execute` method on a Tool trait inside the core, would put the await point exactly where `resume()` sits now and charge for it everywhere else.

<!-- field: benefits -->
#### Benefits

- A scripted run is a host that reads a file, so trace fixtures need no mocking machinery
- The differential runner feeds both engines identical tool results and compares records
- The core compiles to wasm32 with no executor, which is what the site's live checker needs
- Parallel states later are outstanding effects with correlation ids, not threads in the core

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- An async Tool trait in the core: drags an executor into every build including wasm32, makes every test carry a runtime, and buys nothing the effect exchange does not already give

<!-- decision: 2 -->
### 2 - Library-parsed YAML, hand-written mapping

saphyr parses YAML text into a spanned tree; the mapping from tree to typed model is written by hand. Nobody should hand-write a YAML lexer, and nobody who owes located, statement-citing rejections should derive their deserializer.

<!-- field: benefits -->
#### Benefits

- Every finding points at a line and column because every model field kept its span
- Rejection behaviour matches the processor statements, not a deserializer's coercions
- The invalid fixtures get stable findings that cite statement ids

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- serde-derive on the model: erases positions, words its own errors, and coerces where the statements prescribe rejection; serde stays for what the engine emits
- A hand-written YAML parser: YAML's grammar is not where this project's claim lives

<!-- decision: 3 -->
### 3 - The Checked type gate

check consumes parsed documents and returns `Checked<Machine>`, the only type the engine's constructors accept, so "validate before run" is a compile error rather than a convention. This carries the spindle-era ValidatedMachine decision forward unchanged in intent.

<!-- field: benefits -->
#### Benefits

- Dispatching an unchecked machine does not compile
- The gate names the one place every load-time guarantee is established

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- A validated flag checked at run time: moves a class of load-time errors back to run time

<!-- decision: 4 -->
### 4 - The crate split enforces the I/O boundary

caramel-oxide (core), caramel-oxide-host, and caramel-oxide-cli are separate crates, and the core's manifest simply has no tokio, reqwest, or filesystem dependency, so the boundary is enforced by Cargo rather than review.

<!-- field: benefits -->
#### Benefits

- A dependency that would break the wasm32 build cannot enter the core unnoticed
- The host and CLI evolve without touching the crate the conformance claim rests on

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- One crate with feature flags: flags invite accidental coupling and every consumer carries the flag matrix

<!-- decision: 5 -->
### 5 - No graph crate in the core

Reachability, orphan states, and closure cycles are a BFS, a reverse pass, and a DFS over graphs of tens of nodes, written against the model's own state names and spans. petgraph would charge a NodeIndex translation layer for algorithms this size, and the translation layer would be bigger than the algorithms.

<!-- field: benefits -->
#### Benefits

- Findings cite state names and spans directly, with no index translation
- The core's dependency list stays short enough to audit by reading

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- petgraph now: adopted in the component that first needs strongly-connected components or dominators, and not before

<!-- decision: 6 -->
### 6 - Findings are data

A finding is (statement id, span, message), produced by check and the model's refusals, consumed by the CLI's renderer, the fixture harness, and the results file writer. No component below the CLI formats text for a terminal.

<!-- field: benefits -->
#### Benefits

- The conformance harness and the site's checker reuse the checker without a terminal
- The results file is an aggregation of findings, not a second measurement

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- String errors rendered where they occur: unusable for the harness and untestable against fixtures

<!-- field: technology_choices -->
## Technology choices

| component | technology | purpose |
| --- | --- | --- |
| language | Rust (edition 2024, toolchain pinned by rust-toolchain.toml) | exhaustive sum types for signals and verdicts, ownership against aliasing bugs, no runtime imposed on consumers |
| YAML parsing | saphyr | the maintained pure-Rust YAML family with source spans; serde_yaml is archived and its forks are worse |
| emitted artifacts | serde with serde_json | the transition record and the results file; serde never parses Loom documents |
| error types | thiserror in the crates, anyhow in binaries | typed variants callers route on, a context chain where a human reads it |
| diagnostics rendering | miette, in the CLI only | pretty spanned output from findings that are already data |
| async runtime | tokio, in caramel-oxide-host only | the executor behind native effect performance; the core names none (decision 1) |
| HTTP | reqwest, in caramel-oxide-host only | REST tools and the model dialect natively; a WASM host brings its own |
| CLI | clap (derive API) | argument parsing in caramel-oxide-cli |
| tests | insta for record snapshots, proptest for checker invariants | the specification's fixtures stay the normative evidence |
| build system | cargo, with composite gates in the xtask workspace crate | plain cargo builds and tests; xtask chains gates and audits the docs tree |
| version control | git | replay and the differential runner rely on serialized records |

<!-- field: project_structure -->
## Project structure

Everything is in this repository, mesh-intelligence/caramel-oxide. It is a cargo workspace: Cargo.toml lists the members, today only xtask, and the core, host, and cli crates join under crates/ as the features land, in that order. .cargo/config.toml holds the alias that makes `cargo xtask` resolve to the xtask crate, and rust-toolchain.toml pins the toolchain, 1.97.1 with rustfmt and clippy, so lints fire identically everywhere. Crate versions are pinned in Cargo.toml as each crate lands; docs/external-pins.yaml pins the corpus format's parent release and is not a crate registry.

The core crate's modules follow the components: src/syntax/, src/model/, src/check/, and src/engine/, with src/lib.rs holding module declarations, crate-level lints, and re-exports and no logic. The host crate holds one module per adapter, exec, rest, dialect, clock, and the scripted host beside them under test support. Integration tests go under each crate's tests/, named for the feature they prove.

xtask/ is the build automation, the audit, test-release, and ci tasks, a workspace binary outside the engine's component graph. docs/ holds the corpus: these Markdown foundation documents, the epics, the features recording the tracer use cases, and beside them the spindle-era YAML corpus, the YAML SRDs, use cases, test suites, interface declarations, and ARCHITECTURE.yaml, which `cargo xtask audit` checks until the features replace it slice by slice. .scrum-master/ vendors the program's scrum-master release.

<!-- field: implementation_status -->
## Implementation status

As of 2026-11-25 none of the engine is implemented: what builds is the xtask crate, and `cargo xtask audit` passes over the spindle-era YAML corpus, 17 SRDs, 14 use cases, 14 test suites, and 9 interfaces. The architecture above is the settled target, and features ft001-the-verdict to ft006-the-served-endpoint record the tracer use cases that build it, in build order, under ep001-loom-2-engine: the verdict, the scripted run, the first real tool, the declared wire, the example runs, and the served endpoint. Each feature gets its specifications before its Rust, and the implementation is produced from those specifications alone, reading mesh-intelligence/loom-specification and this repository only; the clean-room rule is in AGENTS.md.

<!-- field: related_documents -->
## Related documents

- docs/VISION.md
- docs/SPECIFICATIONS.md
- docs/road-map.md
- docs/specs/software-requirements/srd001-subsystem.md
- docs/specs/epics/ep001-loom-2-engine.md
- docs/specs/features/README.md
- docs/engineering/README.md
- docs/engineering/eng02-the-sans-io-engine.md
- docs/constitutions/design.md
- docs/constitutions/rust-style.yaml
- docs/ARCHITECTURE.yaml
