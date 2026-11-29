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

The second rule is the type gate: check consumes a parsed document set and returns `Checked<DocumentSet>` or its findings, never both; the engine accepts only a `Checked<Machine>`, which only a checked set yields, so running an unchecked machine does not compile. Findings are data before they are text: each one cites the statement id it enforces and the source span it points at, and rendering them is the CLI's job, which keeps the checker usable as the conformance harness and the site's checker without dragging a terminal along.

The whole subsystem is one component of the program: caramel_oxide in [mesh-intelligence/tpm's architecture](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/ARCHITECTURE.md#caramel_oxide), owned by subsystem [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/software-requirements/srd070-loom-engine.md), whose one implementation target is this repository at its root. The spindle-era corpus beside these documents, the interface declarations under docs/interfaces/ and the SRDs, use cases, and test suites, Markdown since GH-141, records the spindle-era design sdlc-manager's check gates; it stays as the record until the features rewrite the specifications one slice at a time, and this document is the architecture that rewrite targets.

```mermaid
graph TD
    subgraph core["caramel-oxide (core crate: no I/O, builds for wasm32)"]
        SY[syntax] --> MO[model]
        MO --> CH[check]
        CH -->|"Checked&lt;DocumentSet&gt;"| EN[engine]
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

syntax hands model a spanned tree; model hands check a typed document set in which every field remembers where it came from. Loading is an exchange, not I/O: the core takes each document as its path and its text, resolves its references lexically, and returns the files it still needs read and the directories it still needs listed; its caller, the CLI natively, the fixture harness in tests, or a wasm32 host, hands back the text, the listing, or the fact that it could not, until nothing is outstanding (srd018-the-verdict R1.4). check consumes the loaded set and returns either `Checked<...>` of it or its findings, never both, and a set with any finding or any unresolved reference yields no Checked value (srd018-the-verdict R5.3).

A finding is data with four fields, in this order of authority: the statement id it enforces, one of Loom 2.0.0's 69 static statements; the span it points at, the file and the start and end line and column, counted from 1, columns in Unicode scalar values, the end just after the node; the node path, the keynames and 0-based indices from the document's root to the node it concerns, naming the source a composed or expanded structure was written in; and the message, which is for a reader and never identifies a finding (decision 6, srd018-the-verdict R2). A run yields every finding of the set, an identical one once. The machine-readable form is JSON Lines, one object per finding with the fields `statement`, `file`, `start` and `end` (each holding `line` and `column`), `node` (strings for keynames, integers for indices), and `message`, in that order; findings come sorted by file, span, statement id, node path, and message, byte-identical across runs and hosts, and the wasm32 build returns the same records as data (srd018-the-verdict R3.2, R3.3). The CLI renders findings for a terminal, the conformance harness counts them against the fixtures' expected verdicts, and the differential suite's adapter compares them by statement id, span, and node path; none adds information the finding does not carry. Declared in the core crate when it lands; the YAML interface declarations under docs/interfaces/ describe the spindle-era set until the rewrite.

<!-- interface: Effects -->
### Effects

The engine's whole runtime surface is two calls: `next_step()`, which returns either a dispatch effect carrying a correlation id and the complete request description the declaration produced at load time, or the finished run's record; and `resume(id, signal, payload)`, which feeds a result back. The host decides how to perform an effect, with tokio natively, with fetch or wasi-http on a WASM host, or from a script in a test, and the engine cannot tell the difference. Several effects may be outstanding at once when parallel states arrive; the correlation id is already there to carry it.

<!-- interface: The results file -->
### The results file

Each release publishes the engine's verdict on every active Loom 2.0 statement and the examples that run on it, in loom-specification's results format (its st005; this repository's st003). The conformance harness produces it from the same findings the checker emits and the same records the engine writes; it is an output of the pipeline, not a separate measurement.

<!-- interface: The command line -->
### The command line

`caramel check [--format text|json] [--library <name>=<path>]... <paths>` prints located findings, as text through miette or as JSON Lines, to standard output, and every error to standard error. It exits 0 when the set loaded completely and yielded no finding, 1 when it yielded a finding, and 2 on a usage error or an I/O error, an unresolved reference among them; the run still writes the findings it reached, and 2 takes precedence over 1 (srd018-the-verdict R3.4, R4). `caramel run` drives the engine with the native host; `caramel run --script <file>` drives it with the scripted host and writes the transition record. The CLI parses arguments and renders output; every decision belongs to the components behind it.

<!-- field: components -->
## Components

<!-- component: syntax -->
### syntax

YAML text in, a spanned document tree out, built from the events of saphyr-parser, the saphyr family's event parser. This is the only component that reads YAML syntax, and it adds nothing of Loom: its job is to preserve every position so later components can point at sources. Duplicate keys, anchors, and whatever else the Loom statements constrain at the document level surface here as located events the model layer judges.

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

The processor: every static Loom 2.0 statement as a pure function over the model, returning findings that cite the statement id. The graph questions, reachability of terminals, orphan states, cycles in the profile closure, are small searches written against the model's own names and spans; no graph crate until an analysis of strongly-connected-component grade earns one. check consumes a document set and returns `Checked<DocumentSet>` or its findings, never both; the `Checked<Machine>` the engine accepts is projected from a checked set. The fixture harness and the results file writer sit on this component.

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

saphyr-parser, the saphyr family's event parser, reads YAML text, and the syntax component builds a spanned tree from its events, keeping every duplicate key and alias; the mapping from tree to typed model is written by hand. Nobody should hand-write a YAML lexer, and nobody who owes located, statement-citing rejections should derive their deserializer.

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

check consumes parsed documents and returns `Checked<DocumentSet>`, and a `Checked<Machine>`, the only type the engine's constructors accept, is projected from a checked set and built nowhere else, so "validate before run" is a compile error rather than a convention. The set is the checked unit because a machine's verdict depends on its whole closure, its profile, tools, types, templates, and application (caramel-oxide#109). This carries the spindle-era ValidatedMachine decision forward unchanged in intent.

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

A finding is (statement id, span, node path, message), produced by check and the model's refusals, consumed by the CLI's renderer, the fixture harness, the results file writer, and the differential suite's adapter. No component below the CLI formats text for a terminal.

Amended 2026-11-26 (caramel-oxide#100). The decision first made a finding (statement id, span, message). The node path, the path within the document to the node the finding concerns, joins it as a fourth field, because ft001-the-verdict R1.4's differential adapter compares caramel-oxide's findings with air-apparent's node by node, and a span alone does not name the node in a form two engines share. srd018-the-verdict R2.4 states the node path's form.

<!-- field: benefits -->
#### Benefits

- The conformance harness and the site's checker reuse the checker without a terminal
- The results file is an aggregation of findings, not a second measurement
- The differential adapter reads the node path from the finding itself, with nothing to join

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- String errors rendered where they occur: unusable for the harness and untestable against fixtures
- A second record beside the finding carrying the node path: two records per fault to keep in step, and every consumer joining them back together

<!-- field: technology_choices -->
## Technology choices

| component | technology | purpose |
| --- | --- | --- |
| language | Rust (edition 2024, toolchain pinned by rust-toolchain.toml) | exhaustive sum types for signals and verdicts, ownership against aliasing bugs, no runtime imposed on consumers |
| YAML parsing | saphyr-parser, the saphyr family's event parser, in the core | the maintained pure-Rust YAML family with source spans; the syntax component builds its tree from the parser's events because the saphyr loader expands aliases and keeps one value per key, which would erase the duplicate keys and aliases the component must surface (decision 2); serde_yaml is archived and its forks are worse |
| the vendored specification | loom-specification's v2.0/ at loom-specification/v2.0.0, vendored by `cargo xtask vendor-spec` under crates/caramel-oxide/tests/loom-specification/, with each file's SHA-256 in its pin.yaml, computed with sha2 in xtask | the frozen specification the tests read, byte for byte, with no checkout beside the repository, so CI and the merge gate's trial worktree see the same bytes; ci's spec-pin stage holds the copy to its pin, and a later release is taken by re-vendoring in its own issue |
| the vendored pin | serde_yaml, in xtask only | cargo xtask vendor-spec writes the vendored specification's pin.yaml and ci's spec-pin stage reads it; serde_yaml is archived, so it stays confined to xtask and never parses a Loom document. xtask reads no corpus document: sdlc-manager's check gates docs/ (GH-141) |
| emitted artifacts | serde with serde_json | the transition record and the results file; serde never parses Loom documents |
| error types | thiserror in the crates, anyhow in binaries | typed variants callers route on, a context chain where a human reads it |
| diagnostics rendering | miette, in the CLI only, with its fancy-no-syscall feature | pretty spanned output from findings that are already data |
| async runtime | tokio, in caramel-oxide-host only | the executor behind native effect performance; the core names none (decision 1) |
| HTTP | reqwest, in caramel-oxide-host only | REST tools and the model dialect natively; a WASM host brings its own |
| CLI | clap (derive API) | argument parsing in caramel-oxide-cli |
| tests | insta for record snapshots, proptest for checker invariants, assert_cmd for the CLI's process tests | the specification's fixtures stay the normative evidence |
| wasm32 smoke test | wasmtime, a host tool, as Cargo's target runner for wasm32-wasip1 | runs the core's checker inside a 32-bit wasm build in cargo xtask ci's wasm32-smoke stage; it is a prerequisite on every machine that runs the gate (README, Build and test), and the stage fails rather than skips without it; wasm-bindgen-test under Node was rejected for its crates and toolchain |
| build system | cargo, with composite gates in the xtask workspace crate | plain cargo builds and tests; xtask chains gates and audits the docs tree |
| version control | git | replay and the differential runner rely on serialized records |

<!-- field: project_structure -->
## Project structure

Everything is in this repository, mesh-intelligence/caramel-oxide. It is a cargo workspace: Cargo.toml lists the members, today xtask, crates/caramel-oxide (the core), crates/caramel-oxide-cli (`caramel`), and crates/caramel-oxide-wasm-smoke, a test crate that runs the core's checker built for wasm32-wasip1; the host crate joins under crates/ as ft002 lands. .cargo/config.toml holds the alias that makes `cargo xtask` resolve to the xtask crate and names wasmtime as the wasm32-wasip1 runner, and rust-toolchain.toml pins the toolchain, 1.97.1 with rustfmt and clippy and the wasm32-unknown-unknown and wasm32-wasip1 targets, so lints and builds fire identically everywhere. Crate versions are pinned in Cargo.toml as each crate lands; docs/external-pins.yaml pins the corpus format's parent release and is not a crate registry.

The core crate's modules follow the components: src/syntax/, src/model/, src/check/, and src/engine/, with src/lib.rs holding module declarations, crate-level lints, and re-exports and no logic. The host crate holds one module per adapter, exec, rest, dialect, clock, and the scripted host beside them under test support. Integration tests go under each crate's tests/, named for the feature they prove.

xtask/ is the build automation, the test-release, ci, advisories, vendor-spec, and spec-pin tasks, a workspace binary outside the engine's component graph. docs/ holds the corpus: these Markdown foundation documents, the epics, the features recording the tracer use cases, and beside them the spindle-era corpus, its SRDs, use cases and test suites in Markdown since GH-141 and its interface declarations in YAML, which sdlc-manager's check gates, the interface declarations aside, until the features replace it slice by slice. .sdlc-manager/ vendors the program's sdlc-manager release, which agent-kernel runs.

<!-- field: implementation_status -->
## Implementation status

As of 2026-11-27 the first slice, ft001-the-verdict, is built: syntax, model, and check in the core, the Checked gate, `caramel check` in the cli crate, and the fixture sweep passing all 203 of Loom 2.0.0's fixtures across its 51 fixture-carrying statements; the results file waits on loom-specification's results format (caramel-oxide#112). The engine and the host are not implemented. sdlc-manager's check passes over the corpus, 19 SRDs, 14 use cases, and 15 test suites (GH-141). The architecture above is the settled target, and features ft001-the-verdict to ft006-the-served-endpoint record the tracer use cases that build it, in build order, under ep001-loom-2-engine: the verdict, the scripted run, the first real tool, the declared wire, the example runs, and the served endpoint. Each feature gets its specifications before its Rust, and the implementation is produced from those specifications alone, reading mesh-intelligence/loom-specification and this repository only; the clean-room rule is in AGENTS.md.

<!-- field: related_documents -->
## Related documents

- docs/VISION.md
- docs/SPECIFICATIONS.md
- docs/road-map.yaml
- docs/specs/software-requirements/srd001-subsystem.md
- docs/specs/software-requirements/srd018-the-verdict.md
- docs/specs/epics/ep001-loom-2-engine.md
- docs/specs/features/README.md
- docs/engineering/README.md
- docs/engineering/eng02-the-sans-io-engine.md
- docs/constitutions/design.md
- docs/constitutions/rust-style.yaml
- docs/ARCHITECTURE.md
