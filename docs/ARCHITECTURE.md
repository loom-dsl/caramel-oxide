---
id: program-architecture
title: caramel-oxide Architecture
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: overview -->
## Overview

caramel-oxide is the program's Rust engine for Loom 2.0 and later. It has one role, the agent's engine, which checks one agent's Loom machine and runs it with its tools.

The agent's engine was settled in this shape on 2026-11-25. It is a pipeline of six components, and their dependency order is also the build order: syntax turns YAML text into a spanned tree, model maps the tree into the typed Loom kinds, check decides the processor's verdict, engine runs the dispatch loop, host performs the I/O the engine asked for, and cli wraps the pipeline for a terminal. Each tracer feature under ep001-loom-2-engine cuts vertically through this pipeline, thin end to end, and each is wider than the one before.

The rule the whole architecture hangs on: the core performs no I/O. The engine never calls a tool; it returns an effect, "dispatch this tool with this input", and goes quiet until the host resumes it with the signal. The host owns every socket, process, timer, and await; the core is a state machine between pokes. This is the pattern rustls and quinn-proto use for TLS and QUIC, applied to the agent loop. A scripted run is a host that reads tool results from a file; the differential runner against air-apparent's engine is a host that feeds both engines the same results; the loom-dsl site's live checker is the same core compiled to wasm32 with no host at all.

The second rule is the type gate: check consumes a parsed document set and returns `Checked<DocumentSet>` or its findings, never both; the engine accepts only a `Checked<Machine>`, which only a checked set yields, so running an unchecked machine does not compile. Findings are data before they are text: each one cites the statement id it enforces and the source span it points at, and rendering them is the CLI's job, which keeps the checker usable as the conformance harness and the site's checker without dragging a terminal along.

The workflow runner, which runs a document of the Open Workflow Specification across agents, is not part of caramel-oxide. The owner moved it on 2026-12-04 to kettle-corps, a repository of its own (mesh-intelligence/tpm#367), and kettle-corps takes its specifications and the trial of ows-rs from this repository at commit b9598b1. An agent meets a workflow at its intake, and the engine's built-in reply, through which a run started for an item answers its sender, stays here (loom-specification's R-RUN-008).

The whole subsystem is one component of the program: caramel_oxide in [mesh-intelligence/tpm's architecture](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/ARCHITECTURE.md#caramel_oxide), owned by subsystem [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/software-requirements/srd070-loom-engine.md), whose one implementation target is this repository at its root. The spindle-era corpus that stood beside these documents, its interface declarations, SRDs, use cases, and test suites, left the repository on 2026-12-05 (caramel-oxide#307): the features and srd018-the-verdict, srd023-the-run, and srd024-the-tool-kinds replaced it, ep003-runs-sdlc-manager-words records what replaced each SRD, and git keeps its text at b9598b1.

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

A finding is data with four fields, in this order of authority: the statement id it enforces, one of Loom 2.0.0's 69 static statements; the span it points at, the file and the start and end line and column, counted from 1, columns in Unicode scalar values, the end just after the node; the node path, the keynames and 0-based indices from the document's root to the node it concerns, naming the source a composed or expanded structure was written in; and the message, which is for a reader and never identifies a finding (decision 6, srd018-the-verdict R2). A run yields every finding of the set, an identical one once. The machine-readable form is JSON Lines, one object per finding with the fields `statement`, `file`, `start` and `end` (each holding `line` and `column`), `node` (strings for keynames, integers for indices), and `message`, in that order; findings come sorted by file, span, statement id, node path, and message, byte-identical across runs and hosts, and the wasm32 build returns the same records as data (srd018-the-verdict R3.2, R3.3). The CLI renders findings for a terminal, the conformance harness counts them against the fixtures' expected verdicts, and the differential suite's adapter compares them by statement id, span, and node path; none adds information the finding does not carry. The core crate's check component declares it.

<!-- interface: Effects -->
### Effects

The engine's whole runtime surface is two calls: `next_step()`, which returns either a dispatch effect carrying a correlation id and the complete request description the declaration produced at load time, or the finished run's record; and `resume(id, signal, payload)`, which feeds a result back. An effect is the program of an exec tool, a child, a REST request, the work of a file tool on the workspace, or a question to a model, whose request the core builds whole. The host decides how to perform an effect, with tokio natively, with fetch or wasi-http on a WASM host, or from a script in a test, and the engine cannot tell the difference. Several effects may be outstanding at once when parallel states arrive; the correlation id is already there to carry it.

<!-- interface: The results file -->
### The results file

Each release publishes the engine's verdict on every active Loom 2.0 statement and the examples that run on it, in loom-specification's results format (its st005; this repository's st003). The conformance harness produces it from the same findings the checker emits and the same records the engine writes; it is an output of the pipeline, not a separate measurement.

<!-- interface: The command line -->
### The command line

`caramel check [--format text|json] [--library <name>=<path>]... [--core-root <dir>] <paths>` prints located findings, as text through miette or as JSON Lines, to standard output, and every error to standard error. `--core-root` names the directory of the standard library, where paths under `/opt/agent-core/` and in the package `agent-core-tools` lie (srd018-the-verdict R1.3). It exits 0 when the set loaded completely and yielded no finding, 1 when it yielded a finding, and 2 on a usage error or an I/O error, an unresolved reference among them; the run still writes the findings it reached, and 2 takes precedence over 1 (srd018-the-verdict R3.4, R4). `caramel run` without a script drives the engine with the native host, and is not built yet; `caramel-oxide` below does that. `caramel run --script <file> [--request <file>] [--library <name>=<path>]... [--core-root <dir>] <profile>` drives it with results from a file and writes the run's record to standard output, as JSON Lines (srd023-the-run R7), and everything else to standard error. A script is JSON Lines too, one object for each step that a host would perform, in order: `tool`, the step's tool, which has to be the one the run waits for; `exit`, the status its program exits with, or `signal`, the signal the step raises, whatever its kind; and `output`, a text, or any other JSON value, which stands for its compact text. `{"tool": "look", "exit": 0, "output": {"weight": 3}}` is one result. A step that the core decides by itself has none. The command exits 0 for a run whose status is `succeeded`, 1 for one with any other status, and 2 when no run came to its end: a usage error or an I/O error, a profile that is refused, or a script of another run, whose record up to there is still written. The CLI parses arguments and renders output; every decision belongs to the components behind it.

The program has a second name, `caramel-oxide`, for the command line that sprint-weaver's skills and scripts use today with `agent-kernel` (tpm's in004-loom-2-rust R3.1). It is one program in two binaries over the same code, and the binary decides only how the arguments are read. The name under which it is started decides nothing, so a link named `agent-kernel` to the binary `caramel-oxide` is that binary. `caramel` has the subcommands above. `caramel-oxide` has none and takes agent-kernel's flags: `caramel-oxide --profile <file> --core-root <dir> --directory <dir> --request <file>` runs one word, prints its summary to standard output, and exits 0, 1, or 2 (srd023-the-run R1, R2). A machine where `agent-kernel` on the `PATH` is this program runs every word on it, the words that a script starts among them.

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

The typed Loom kinds, machine, profile, tools, types, and application, and the hand-written mapping from the spanned tree into them. No serde-derive: serde erases positions, words its own errors, and coerces where the processor statements prescribe rejection, so the mapping is explicit and every field records where it came from. What the mapping refuses, it refuses with a located finding. The model also composes a machine's templates and expands a unit's fragments, with their parameters bound, into documents of the same kinds, whose fields name the source they were written in (srd018-the-verdict R1.7).

<!-- field: capabilities -->
#### Capabilities

- map: the spanned tree into typed documents, recording each field's source
- refuse: a document the kinds cannot represent, with a located finding
- assemble: a machine with its templates and a unit with its fragments, every parameter bound

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/model/ (when the crate lands)

<!-- component: check -->
### check

The processor: every static Loom 2.0 statement as a pure function over the model, returning findings that cite the statement id. Before any check runs, check builds one index of the set, `Index`: each machine's states with the transitions that leave them and the signals they route, the closures of its profiles, and its types. Each check takes the index and reads it, and none searches the transitions again. The graph questions, reachability of terminals, orphan states, cycles in the profile closure, are small searches over the index, written against the model's own names and spans; no graph crate until an analysis of strongly-connected-component grade earns one (decision 5). check consumes a document set and returns `Checked<DocumentSet>` or its findings, never both; the `Checked<Machine>` the engine accepts is projected from a checked set, by way of the `Checked<Agent>` of a profile, which also holds its tools and rest-definitions (srd018-the-verdict R5.3). The fixture harness and the results file writer sit on this component.

<!-- field: capabilities -->
#### Capabilities

- index: one index of the set, built before the checks, which each check takes
- check: every static statement, as a pure function citing its statement id
- gate: produce the Checked types the engine's constructors require
- report: run the specification's fixtures and write the results file

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide/src/check/ (when the crate lands)

<!-- component: engine -->
### engine

The sans-io dispatch loop. It is built from a `Checked<Agent>`, which is the checked machine with the tools and types of the same verdict, tracks the current state and the last signal, builds each dispatch effect from the declaration, and records every (state, tool, signal) transition. It performs no I/O and names no async runtime: `next_step()` and `resume()` are its whole surface, and budgets are checked between resumes. A run's record is complete at every pause, so a host may stop by not calling again, or end the run as cancelled with `cancel()`, which gives it the report of srd023-the-run R4.9. The record is the input the trace fixtures, the differential runner, and any later classification read. srd023-the-run states the loop, how a step reads an earlier one, and the record, and srd024-the-tool-kinds the effect of each kind of tool and the two kinds the core decides by itself, `value_predicate` and `compose`. Of the builtins of a conversation with a model only `invoke_llm` has an effect: the conversation is in the run, and the core reads each reply and runs the tool that it chose (srd023-the-run R9, srd024-the-tool-kinds R7 to R9). Each kind of tool is one entry of the runner's table of kinds, which builds the kind's effect and decides its step, so a new kind, such as the serving tools of ep008-the-applications-run, adds an entry and not a branch of the loop. The engine has one writer of Go's value formats, one quoter, one check of a tool's configuration fields, and one error for a tool's configuration, and every kind uses them.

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

The adapters that perform effects: exec tools as real processes, REST tools and the model dialect over HTTP, the file tools on the files of the workspace, the clock for declared timeouts. Native, this is tokio and reqwest; in tests, a script of tool results; on a WASM host, the platform's own capabilities. The host owns every await, applies declared timeouts to the futures it drives, and resumes the engine with the mapped signal; it decides nothing the declaration did not state. srd024-the-tool-kinds states what it does for a process, a child run, an HTTP request, a question to a model, and a file, and how each can end.

<!-- field: capabilities -->
#### Capabilities

- perform: exec, REST, model-dialect, and file effects through real I/O
- script: replay a run from recorded tool results, byte-identical native and wasm32
- time: apply declared timeouts and resume with the timeout signal

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-host/

<!-- component: cli -->
### cli

`caramel`, the terminal wrapper: check, run, and run --script, and under the name `caramel-oxide` the command line of agent-kernel (srd023-the-run). It parses arguments with clap, wires the pipeline, and renders findings and records; it holds no logic the core components do not already have.

<!-- field: capabilities -->
#### Capabilities

- wrap: the pipeline for a terminal, rendering what the components decided

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-cli/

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

caramel-oxide (core), caramel-oxide-host, and caramel-oxide-cli are separate crates, and the core's manifest simply has no tokio, reqwest, or filesystem dependency, so the boundary is enforced by Cargo rather than review. The lints are the workspace's: Cargo.toml's `[workspace.lints]` sets them once, with unsafe code forbidden, and every crate takes them, so no crate keeps a copy of its own.

<!-- field: benefits -->
#### Benefits

- A dependency that would break the wasm32 build cannot enter the core unnoticed
- Every crate is held to the same lints, and none can allow unsafe code
- The host and CLI evolve without touching the crate the conformance claim rests on

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- One crate with feature flags: flags invite accidental coupling and every consumer carries the flag matrix

<!-- decision: 5 -->
### 5 - No graph crate in the core, and one index of a set

Before any check runs, the checker builds one index of a document set: each machine's states with the transitions that leave them and the signals they route, the closures of its profiles, and its types. Every check reads that index instead of searching the transitions again, so loading and checking a set grows about in proportion to its states and transitions (srd018-the-verdict R7). A check stays a pure function that cites its statement (decision 6). Reachability, orphan states, and closure cycles are a BFS, a reverse pass, and a DFS over the index, written against the model's own state names and spans. petgraph would charge a NodeIndex translation layer for questions this small, and the translation layer would be bigger than the searches.

Amended 2026-12-05 (caramel-oxide#308). The decision first rested on graphs of tens of nodes. A generated chain of 5,000 states then took about 9 s to load, against about 364 ms for 1,000, because the checks searched every transition again for each transition (caramel-oxide#298). The index built once removes those scans, and the questions stay small searches over the model's names and spans.

<!-- field: benefits -->
#### Benefits

- Findings cite state names and spans directly, with no index translation
- The core's dependency list stays short enough to audit by reading
- Loading grows with the size of a set, and a check added later reads the same index

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- petgraph now: adopted in the component that first needs strongly-connected components or dominators, and not before
- Each check searching the transitions for itself: the load grows with the square of a machine's size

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

<!-- decision: 16 -->
### 16 - The name agent-kernel is for the words, and an application names the Go engine

On a machine of the program `agent-kernel` starts a word of sprint-weaver, on caramel-oxide in each repository that has moved and on the Go engine in the others. A small program has the name and chooses by the repository (eng05-two-engines-in-one-repository). The Go engine has a name of its own there, `air-apparent`. An application that needs it and takes the one on the `PATH` starts it by that name, and one that builds its own engine changes nothing. The owner chose this on 2026-12-04 (mesh-intelligence/caramel-oxide#284).

This decision follows decision 6, and the numbers 7 to 15 are not used here. Older documents cite decisions 7 to 12 of a retired architecture (caramel-oxide#138), and decisions 13 to 15 described the workflow runner, which left with it for kettle-corps (mesh-intelligence/tpm#367). A new decision under one of those numbers would give their citations a wrong meaning.

<!-- field: benefits -->
#### Benefits

- A command says which engine it means, and the same command means the same engine in every folder
- A repository's words move to caramel-oxide and back with no change in its applications

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- The choosing program starts the applications too: it would have to tell a word from an application by the path of its profile
- The repositories with applications stay on the Go engine whole: the words would run on two engines without end, and each release of sprint-weaver would have to work on both

<!-- decision: 17 -->
### 17 - caramel-oxide is installed from a release, and the choosing program is part of it

caramel-oxide is released as the artifact `caramel-oxide`, tagged `caramel-oxide/v0.YYYYMMDD.N` under the program's date scheme by the release skill, and each tag needs the owner's yes (st038-a-published-release R1.1). The skill runs the gate that tpm's control/policy.yaml declares for the artifact (technology choices) at the commit, and tags it. `cargo xtask release --publish` then makes the GitHub release of the tag. It holds four files, for macOS on arm64 alone (ep009-the-engine-is-released R1.3): `caramel-oxide`, the engine; `caramel-oxide-chooser`, the choosing program of decision 16; `SHA256SUMS`, with the SHA-256 of each of the two; and `install.sh`, the installer. Its text says how to install, and that `spec-corpus` comes from air-apparent's installer. The build takes the release's version from the tag, 0.YYYYMMDD.N. `caramel-oxide --version`, a run's record, and the choosing program's log name it, and a build that was given no release says so and names its commit, as a build does today (st038-a-published-release R1.2).

The installer is a shell script, install.sh at the root of this repository and in each release, as sprint-weaver's and air-apparent's are, so that a machine without Rust installs the engine. `sh install.sh [tag] [--prefix dir] [--url base]` takes the latest release, or the one that the tag names, through gh, or from a mirror that `--url` names. It checks both programs against SHA256SUMS before it writes anything, and stops when one does not match. It writes under the prefix alone, `~/.local` unless `--prefix` names another, and so nothing outside the home: the install's directory `share/caramel-oxide`, which holds the engine, the choosing program, the name of the release that is installed, the list, and the log; and the names in `bin`. Its download lies in the install's directory too, and goes when it ends.

What it puts in `bin` depends on what it finds there (st038-a-published-release R2.1). Where it finds no engine and no earlier install, `agent-kernel` is caramel-oxide itself, and it puts neither the choosing program nor `air-apparent` in place. Where it finds the Go engine as `agent-kernel`, it moves that engine to `air-apparent` and puts the choosing program there as `agent-kernel` and as `caramel-oxide-chooser`. Where it finds the Go engine as `air-apparent`, or the choosing program of an earlier install, it leaves `air-apparent` as it was and puts the choosing program in place under both names. Where it finds a canary that `cargo xtask canary on` put in place, it moves the Go engine that the canary put aside out of the canary's directory to `air-apparent`, in place of the canary's link, and puts the choosing program in place under both names.

Each name in `bin` is a file of its own and never a link, so that an installer that writes over one of them changes no other. An installer of air-apparent that writes the Go engine over `agent-kernel` puts every repository back on the Go engine, and the next install of caramel-oxide finds that engine there and moves it to `air-apparent` again. Over an earlier install or a canary, the installer keeps the list and the log (st038-a-published-release R2.3). Over a canary it moves both out of `share/caramel-oxide-canary`, and takes the rest of that directory away: the build of a commit and the canary's state.

The choosing program starts caramel-oxide from the install's directory for a word over a repository on the list, and `air-apparent` from `bin` for any other. Where there is no `air-apparent`, it starts no engine for a repository that is not on the list, and its message names both ways out: put the repository on the list, or install the Go engine with air-apparent's installer (st038-a-published-release R2.3). The installer says at its end whether `spec-corpus` is on the `PATH` and, where it is not, that air-apparent's installer gives it. It refuses nothing for its absence (st038-a-published-release R2.2).

`cargo xtask canary` goes once the choosing program is in the release (st038-a-published-release R3.2). The commands that a person still needs are the choosing program's own, under its own name, and they behave as the canary's did. `caramel-oxide-chooser move <checkout>...` loads each word of a checkout on the installed caramel-oxide and puts the repository on the list when all of them load. `caramel-oxide-chooser back <checkout or owner/name>...`, or `back --all`, takes it off. `caramel-oxide-chooser status [--directory dir] [--since time]` names the release and the list, says which engine answers in a directory and why, and sums up the log. Under the name `agent-kernel` the program has no arguments of its own and passes all of them to the engine that it chooses, as before. The canary's `on` and `off` have no successor: an install puts the choosing program in place, and `back --all` is the way back (eng05-two-engines-in-one-repository).

<!-- field: benefits -->
#### Benefits

- One command installs the engine on a Mac without Rust, and one moves a repository to it or back (st038-a-published-release G1)
- The two programs of a release come from one commit, and each names the release
- Every repository keeps the engine it had through an install of caramel-oxide

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- `cargo install`, or an installer written in Rust: the machine would need Rust, or would run a program before it could check it
- Links in `bin` that lead into the install's directory, as the canary made them: an installer that writes a file over a link writes into the engine that it leads to
- The commands of the list in `agent-kernel`, behind an argument of their own: they would take a name from the engine's command line
- The choosing program on every machine: where no Go engine is there, it would start caramel-oxide for every word and only add a step

<!-- field: technology_choices -->
## Technology choices

| component | technology | purpose |
| --- | --- | --- |
| language | Rust (edition 2024, toolchain pinned by rust-toolchain.toml) | exhaustive sum types for signals and verdicts, ownership against aliasing bugs, no runtime imposed on consumers |
| YAML parsing | saphyr-parser, the saphyr family's event parser, in the core | the maintained pure-Rust YAML family with source spans; the syntax component builds its tree from the parser's events because the saphyr loader expands aliases and keeps one value per key, which would erase the duplicate keys and aliases the component must surface (decision 2); serde_yaml is archived and its forks are worse |
| the vendored specification | loom-specification's v2.0/ at loom-specification/v2.0.0, vendored by `cargo xtask vendor-spec` under crates/caramel-oxide/tests/loom-specification/, with each file's SHA-256 in its pin.yaml, computed with sha2 in xtask | the frozen specification the tests read, byte for byte, with no checkout beside the repository, so CI and the merge gate's trial worktree see the same bytes; ci's spec-pin stage holds the copy to its pin, and a later release is taken by re-vendoring in its own issue |
| the vendored pin | xtask's own code, without serde_yaml | cargo xtask vendor-spec writes the vendored specification's pin.yaml and ci's spec-pin stage reads it, without serde_yaml, which is archived, so that the crate leaves the workspace's lock. xtask reads no corpus document: sprint-weaver's check gates docs/ (GH-141) |
| regular expressions | regex, in the core | the `pattern` of a schema that `parse_structured` holds a value to (srd024-the-tool-kinds R13.2). The crate is inspired by RE2 and is not Go's: its classes of digits, of word characters, and of space, and its word border, are of Unicode where Go's are of ASCII, so the engine gives those four their ASCII meaning before a pattern is built, and a test holds the applications' patterns to air-apparent's answers |
| emitted artifacts | serde with serde_json | the transition record and the results file; serde never parses Loom documents |
| error types | thiserror in the crates, anyhow in binaries | typed variants callers route on, a context chain where a human reads it |
| diagnostics rendering | miette, in the CLI only, with its fancy-no-syscall feature | pretty spanned output from findings that are already data |
| async runtime | tokio, in caramel-oxide-host only | the executor behind native effect performance; its signal module takes SIGINT and SIGTERM for a run of the host; the core names none (decision 1) |
| interrupts | tokio-util's CancellationToken, in caramel-oxide-host only | the command's interrupt reaches an effect in flight, which ends its processes before the command goes on; the crate holds nothing else of tokio-util |
| process groups | rustix, in caramel-oxide-host only | ends an exec tool with every process it started, at the time limit and at an interrupt; neither the standard library nor tokio can signal a process group, and rustix can without unsafe code in this repository |
| HTTP | reqwest, in caramel-oxide-host only | REST tools and the model dialect natively; a WASM host brings its own. The host takes it without its default features and with `rustls` alone: TLS in Rust, over the cryptography of aws-lc-rs, with the certificates the system trusts and no library of the system, so that a build needs a C compiler and nothing else. hyper under it has about half of its tree, and the code that chooses a proxy, makes a tunnel, and opens TLS would be ours; ureq has a third, and blocks a thread that no interrupt reaches. The network policy, the redirects, the credential, the proxies, and every limit are the host's own code (srd024-the-tool-kinds R5), because a checked declaration decides them: the client follows no redirect, sends nothing twice, looks for no proxy, decompresses nothing, and keeps no connection. It adds `Accept: */*` to a request without an `Accept`, which means the same (RFC 9110, section 12.5.1) |
| gzip | flate2, over miniz_oxide, in caramel-oxide-host only | undoes the compression of an answer as it comes, so that the limit on the answer holds for what comes out of it (srd024-the-tool-kinds R5.11), which the client's own decompression does not let the host do |
| CLI | clap (derive API) | argument parsing in caramel-oxide-cli |
| tests | insta for record snapshots, proptest for checker invariants, assert_cmd for the CLI's process tests, and cap, with its `stats` feature and in the core's tests only, as the allocator that counts | the specification's fixtures stay the normative evidence; a test makes the folders it needs and assumes nothing of where the build folder lies. The growth tests of srd018-the-verdict R7 count the bytes a load allocates in all and keeps at once, not its time: no crate here may hold the unsafe code an allocator needs (decision 4), so a test makes cap's allocator, which has no dependency of its own, its global allocator by a plain static |
| lints | rustc's and clippy's, set once in Cargo.toml's `[workspace.lints]` | every crate takes them, with unsafe code forbidden (decision 4); the gate runs clippy's pedantic lints with warnings as errors |
| advisories | cargo-audit, a host tool | cargo xtask ci's advisories stage checks the dependency tree against the RustSec database, and fails rather than skips without the tool, as wasm32-smoke fails without wasmtime |
| wasm32 smoke test | wasmtime, a host tool, as Cargo's target runner for wasm32-wasip1 | runs the core's checker inside a 32-bit wasm build in cargo xtask ci's wasm32-smoke stage; it is a prerequisite on every machine that runs the gate (README, Build and test), and the stage fails rather than skips without it; wasm-bindgen-test under Node was rejected for its crates and toolchain |
| signals around an engine | signal-hook, in xtask and the choosing program only | cargo xtask compare and the choosing program each put a program before an engine, which passes signals on to it; the standard library has no handler for a signal, and a handler without this crate needs unsafe code |
| the release | `cargo xtask release`, with sha2, and gh for `--publish` | builds the engine and the choosing program for aarch64-apple-darwin, with the version of a tag `caramel-oxide/v*` at HEAD, or none, and writes SHA256SUMS beside them under target/. With `--publish`, at the tag and in an unchanged checkout, it makes the GitHub release of the tag with the four files of decision 17 |
| the release gate | `cargo xtask ci` and `cargo xtask release`, which tpm's control/policy.yaml declares for the artifact caramel-oxide | the release skill runs both at the commit that it tags, in the environment local, and tags none when one fails (st038-a-published-release R1.1) |
| the installer | POSIX sh, with gh or curl, and shasum | install.sh runs on a Mac as it comes, with no Rust (decision 17); its tests run it in a temporary home, over release files that they build and serve from a file:// mirror |
| build system | cargo, with composite gates in the xtask workspace crate | plain cargo builds and tests; xtask chains gates, and sprint-weaver's check gates the docs tree (GH-141) |
| version control | git | replay and the differential runner rely on serialized records |

<!-- field: project_structure -->
## Project structure

Everything is in this repository, mesh-intelligence/caramel-oxide. It is a cargo workspace: Cargo.toml lists the members, today xtask, chooser, crates/caramel-oxide (the core), crates/caramel-oxide-host (the host), crates/caramel-oxide-cli (the binaries `caramel` and `caramel-oxide`), crates/caramel-oxide-wasm-smoke, a test crate that runs the core's checker built for wasm32-wasip1, and crates/caramel-oxide-test-support, which the tests of the other crates share and nothing else depends on; .cargo/config.toml holds the alias that makes `cargo xtask` resolve to the xtask crate and names wasmtime as the wasm32-wasip1 runner, and rust-toolchain.toml pins the toolchain, 1.97.1 with rustfmt and clippy and the wasm32-unknown-unknown and wasm32-wasip1 targets, so lints and builds fire identically everywhere. Crate versions are pinned in Cargo.toml as each crate lands; docs/external-pins.yaml pins the corpus format's parent release and is not a crate registry.

The core crate's modules follow the components: src/syntax/, src/model/, src/check/, and src/engine/, with src/lib.rs holding module declarations and re-exports and no logic. The host crate holds one module per adapter, exec, child, file, and rest, which asks a model too, and the module `run`, which takes a run from its first effect to its end. The cli crate is a library with one function for each of its two binaries. The scripted host is the module `script` of the cli crate, and the core's tests have one of their own. Integration tests go under each crate's tests/, named for the feature they prove.

xtask/ is the build automation, the ci, advisories, vendor-spec, spec-pin, compare, and release tasks, a workspace binary outside the engine's component graph. chooser/ is outside it too: the crate `caramel-oxide-chooser`, the choosing program of decisions 16 and 17, which was the canary's crate canary/ until `cargo xtask canary` went (st038-a-published-release R3.2). Under the name `agent-kernel` it starts caramel-oxide for a word of a repository on its list and the Go engine, `air-apparent`, for any other (st030-tpm-starts-the-rust-engine, st042-the-repositories-move). Under its own name it moves a repository onto the list and back, and says where it stands. install.sh at the root is the installer of decision 17: it puts a release in place under the home, keeps an engine that is there as `air-apparent`, and keeps the list (README, Install). docs/ holds the corpus: these Markdown foundation documents, the epics, the features recording the tracer use cases, the SRDs that state them, the fixture sweep's test suite, the stories, and the constitutions, which sprint-weaver's check gates. .sprint-weaver/ vendors the program's sprint-weaver release, which agent-kernel runs.

<!-- field: implementation_status -->
## Implementation status

As of 2026-12-04 the first slice, ft001-the-verdict, is built: syntax, model, and check in the core, the Checked gate, `caramel check` in the cli crate, and the fixture sweep passing all 203 of Loom 2.0.0's fixtures across its 51 fixture-carrying statements; the results file waits on loom-specification's results format (caramel-oxide#112). The engine of ft002-the-scripted-run is built: the loop, its budgets, `for_each`, the record, and `caramel run --script`, with the effects of an exec tool, of a child, and of a REST tool. The host performs each kind of effect: of ft003-the-first-real-tool an exec tool and a child, which runs in a process of its own, and of ft004-the-declared-wire a REST tool and the model behind its dialect, which is built for the dialect of Ollama (srd024-the-tool-kinds R1, R4, R5, R7). The four file tools that a word with a model uses are built too: the core makes their texts, and the host holds each path to the workspace (srd024-the-tool-kinds R10). So every kind of tool that a word uses is built, and the binary `caramel-oxide` runs every word (srd023-the-run R1, R2). 95 of the 96 words of sdlc-manager/v0.20261205.2 did the same on it as on agent-kernel v0.20261203.0, the nine with a model among them, and the other differed by the time alone, and docs/engineering/eng04-two-engines-over-a-release.md is the record. The words that write did so against the real GitHub too, with the exceptions that it names. The words of every member of the program but kernel-of-truth run on caramel-oxide since 2026-12-04, and docs/engineering/eng06-the-roll.md is the record. tpm moved first, as the trial: from 2026-12-04, 00:27 UTC, to 2026-12-05, 02:35 UTC, its daily work took 26 issues and a release of its corpus through on caramel-oxide with no fault of the engine, and docs/engineering/eng07-tpms-daily-work.md is the record. The first release, caramel-oxide/v0.20261206.0, was tagged and published on 2026-12-06 with the installer and the choosing program of decision 17, and `cargo xtask canary` is gone (st038-a-published-release, caramel-oxide#334). The members run it from its installer since that day: the choosing program is `agent-kernel`, the 18 repositories on its list run on caramel-oxide, and kernel-of-truth runs on the Go engine, `air-apparent` (ep009-the-engine-is-released). sprint-weaver's check passes over the corpus (GH-141). What the engine and the host have to do for a word is specified by srd023-the-run and srd024-the-tool-kinds. ep003-runs-sdlc-manager-words built it for a word without a model, and ep005-words-with-a-model for one with a model. The architecture above is the settled target, and features ft001-the-verdict to ft006-the-served-endpoint record the tracer use cases that build it, in build order, under ep001-loom-2-engine: the verdict, the scripted run, the first real tool, the declared wire, the example runs, and the served endpoint. Each feature gets its specifications before its Rust, and the implementation is produced from those specifications alone, reading mesh-intelligence/loom-specification and this repository only; the clean-room rule is in AGENTS.md.

<!-- field: related_documents -->
## Related documents

- docs/VISION.md
- docs/SPECIFICATIONS.md
- docs/road-map.yaml
- docs/specs/software-requirements/srd001-subsystem.md
- docs/specs/software-requirements/srd018-the-verdict.md
- docs/specs/software-requirements/srd023-the-run.md
- docs/specs/software-requirements/srd024-the-tool-kinds.md
- docs/specs/epics/ep001-loom-2-engine.md
- docs/specs/features/README.md
- docs/engineering/README.md
- docs/engineering/eng02-the-sans-io-engine.md
- docs/engineering/eng04-two-engines-over-a-release.md
- docs/engineering/eng05-two-engines-in-one-repository.md
- docs/engineering/eng06-the-roll.md
- docs/engineering/eng07-tpms-daily-work.md
- docs/engineering/eng08-the-gap-of-the-applications.md
- docs/constitutions/design.md
- docs/constitutions/rust-style.yaml
- docs/ARCHITECTURE.md
