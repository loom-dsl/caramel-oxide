---
id: eng02-the-sans-io-engine
title: "The Sans-io Engine: Effects, Crates, and Findings"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: introduction -->
## Introduction

docs/ARCHITECTURE.md fixes the engine's shape in six components and six decisions; this guideline carries the detail those paragraphs have no room for. The settled rules: the core crate performs no I/O and returns effects the host performs (decision 1), YAML is parsed by a library into a spanned tree and mapped into the typed model by hand (decision 2), only a `Checked<Machine>` enters the engine (decision 3), the crate split enforces the I/O boundary (decision 4), the core carries no graph crate (decision 5), and findings are data that cite statement ids (decision 6). The sections below say how those rules meet the practical questions: asynchronous tools, concurrency, timeouts, cancellation, and the WASM target.

<!-- section: the-effect-loop -->
## The effect loop

The engine's runtime surface is two calls. `next_step()` returns either `Effect::Dispatch`, carrying a correlation id and the complete request description built from the declaration at load time, or the finished run's record. `resume(id, signal, payload)` feeds one result back and advances the transition table. The engine is never blocked, it is simply not called; budgets are checked between resumes, and the record is complete at every pause, so cancellation is the host declining to call again. Asynchronous I/O is the host's property: natively a tokio task awaits reqwest or a process and resumes the engine on completion, on a WASM host the platform's own fetch or wasi-http does, and in a test the next scripted result does. When parallel states arrive in the language, the engine hands out several outstanding effects and the host holds them in one FuturesUnordered, resuming in completion order; the join policy is evaluated inside the engine, where it is testable from a script. Declared timeouts are a host concern, applied to the future it drives and resumed as the timeout signal, because a timer is I/O like any other.

<!-- section: the-crates -->
## The crates

caramel-oxide is the core: syntax, model, check, and engine, depending on saphyr-parser, serde with serde_json, and thiserror, and nothing that touches an executor, a socket, or a filesystem, so the crate builds for wasm32 unmodified. caramel-oxide-host holds the adapters, exec, REST, the model dialect, the clock, and the scripted host, on tokio and reqwest. caramel-oxide-cli is `caramel`, clap argument parsing and finding rendering with miette. The boundary is enforced by Cargo: a dependency that would break the wasm32 build has no manifest to enter through, and the gate builds the core for wasm32 to hold the line.

<!-- section: parsing-and-findings -->
## Parsing and findings

saphyr-parser, the saphyr family's event parser, reads YAML text, and the syntax component builds from its events a tree in which every node carries its span, keeping the duplicate keys and aliases the saphyr loader would resolve away; the model layer walks the tree by hand into the typed kinds, recording each field's source. serde never parses a Loom document: a derived deserializer erases positions, words its own errors, and coerces where the processor statements prescribe rejection, and the invalid fixtures need stable, located findings that cite the statement refused. A finding is (statement id, span, node path, message), in that order of authority (decision 6, as amended by caramel-oxide#100); the CLI renders it, the fixture harness counts it against expected verdicts, the results file aggregates the same data per release, and the differential suite's adapter compares it with air-apparent's by node path, so the checker is one implementation serving all four.

<!-- section: graphs -->
## Graphs

The checker's graph questions, reachability of terminals, orphan states, cycles in the profile closure, are one BFS, one reverse pass, and one DFS over graphs of tens of nodes, written against the model's own state names and spans so findings point at sources directly. petgraph is adopted in the component that first needs strongly-connected components or dominator analysis, and not before, because a NodeIndex translation layer costs more than algorithms this size.

<!-- field: references -->
## References

- docs/ARCHITECTURE.md decision 1 (the sans-io core), decision 2 (library-parsed YAML, hand-written mapping), decision 3 (the Checked type gate), decision 4 (the crate split), decision 5 (no graph crate in the core), and decision 6 (findings are data)
- docs/specs/features/ft001-the-verdict.md to ft006-the-served-endpoint.md (the tracer use cases that build this)
- mesh-intelligence/loom-specification v2.0 (the statements and fixtures the checker answers to)
- rustls and quinn-proto (the sans-io precedent in Rust)
- saphyr-parser, tokio, reqwest, clap, miette, insta, proptest (the off-the-shelf picks, pinned in Cargo.toml as each crate lands)
