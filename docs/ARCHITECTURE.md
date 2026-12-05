---
id: program-architecture
title: caramel-oxide Architecture
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

caramel-oxide is the program's Rust engine for Loom 2.0 and later. It is one binary with two roles (decision 13). The first is the agent's engine, which checks one agent's Loom machine and runs it with its tools. The second is the workflow runner, which runs a document of the Open Workflow Specification across agents. A workflow is around the agents and not under them: each agent keeps its own machine, and neither role knows the other's documents.

The agent's engine was settled in this shape on 2026-11-25. It is a pipeline of six components, and their dependency order is also the build order: syntax turns YAML text into a spanned tree, model maps the tree into the typed Loom kinds, check decides the processor's verdict, engine runs the dispatch loop, host performs the I/O the engine asked for, and cli wraps the pipeline for a terminal. Each tracer feature under ep001-loom-2-engine cuts vertically through this pipeline, thin end to end, and each is wider than the one before.

The rule the whole architecture hangs on: the core performs no I/O. The engine never calls a tool; it returns an effect, "dispatch this tool with this input", and goes quiet until the host resumes it with the signal. The host owns every socket, process, timer, and await; the core is a state machine between pokes. This is the pattern rustls and quinn-proto use for TLS and QUIC, applied to the agent loop. A scripted run is a host that reads tool results from a file; the differential runner against air-apparent's engine is a host that feeds both engines the same results; the loom-dsl site's live checker is the same core compiled to wasm32 with no host at all.

The second rule is the type gate: check consumes a parsed document set and returns `Checked<DocumentSet>` or its findings, never both; the engine accepts only a `Checked<Machine>`, which only a checked set yields, so running an unchecked machine does not compile. Findings are data before they are text: each one cites the statement id it enforces and the source span it points at, and rendering them is the CLI's job, which keeps the checker usable as the conformance harness and the site's checker without dragging a terminal along.

The workflow runner sits outside that pipeline, in a crate of its own. A workflow's step sends an agent one item. The agent works on it with its machine and its tools, and answers the runner with its terminal state and its output. The workflow's `switch` then picks the next agent, so no agent calls the next one. Three components do this: the runner holds the instances and their state, the agent step sends an item and waits, and the reply endpoint takes the answers. The language itself is interpreted behind an interface of the program's own, by ows-rs first (decision 14). The program settled this layering in [its architecture's decision 11](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md) and in [eng02, workflows around agents](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/engineering/eng02-caramel-oxide-under-sdlc-manager-and-loom-3.md).

The runner is started in one of two ways, with the same components in both. On one host it is a command that runs one instance of a document to its end. On Kubernetes it is a service in the same cluster as the agents. It stays up, holds several instances at once, and serves the endpoint the agents answer to. The operator deploys it as an Agent in service mode, since an agent's reply has an address only when an Agent listens there (srd020 R3.7). The agent operator keeps the agents running, the runner among them, and learns nothing of workflows. On one host a stand-in inside the runner takes the operator's place and starts agents as child processes.

The whole subsystem is one component of the program: caramel_oxide in [mesh-intelligence/tpm's architecture](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/ARCHITECTURE.md#caramel_oxide), owned by subsystem [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.17.0/docs/specs/software-requirements/srd070-loom-engine.md), whose one implementation target is this repository at its root. The spindle-era corpus beside these documents, the interface declarations under docs/interfaces/ and the SRDs, use cases, and test suites, Markdown since GH-141, records the spindle-era design sprint-weaver's check gates; it stays as the record until the features rewrite the specifications one slice at a time, and this document is the architecture that rewrite targets.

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

```mermaid
graph TD
    CA["a caller: the command line, or a request to the service"] -->|"start, read the result"| RU
    subgraph wf["caramel-oxide-workflow (tokio)"]
        RU[runner] -->|"load, start, resume"| IN["the interpreter's interface"]
        IN --> OW[ows-rs]
        OW -->|"call: agent"| AS[agent_step]
        RE[reply_endpoint] -->|"the reply, by its id"| AS
        RU --> ST[("the state file")]
        AS --> ST
        RE --> ST
    end
    OW -->|"call: http, an Agent's definition"| OP["the Kubernetes API and the agent operator, or the stand-in on one host"]
    AS -->|"an item: id, input"| AG["an agent: its own engine, machine, and tools"]
    OP -->|"keeps running"| AG
    AG -->|"a reply: id, state, output"| RE
```

<!-- field: interfaces -->
## Interfaces

<!-- interface: Documents and Findings -->
### Documents and Findings

syntax hands model a spanned tree; model hands check a typed document set in which every field remembers where it came from. Loading is an exchange, not I/O: the core takes each document as its path and its text, resolves its references lexically, and returns the files it still needs read and the directories it still needs listed; its caller, the CLI natively, the fixture harness in tests, or a wasm32 host, hands back the text, the listing, or the fact that it could not, until nothing is outstanding (srd018-the-verdict R1.4). check consumes the loaded set and returns either `Checked<...>` of it or its findings, never both, and a set with any finding or any unresolved reference yields no Checked value (srd018-the-verdict R5.3).

A finding is data with four fields, in this order of authority: the statement id it enforces, one of Loom 2.0.0's 69 static statements; the span it points at, the file and the start and end line and column, counted from 1, columns in Unicode scalar values, the end just after the node; the node path, the keynames and 0-based indices from the document's root to the node it concerns, naming the source a composed or expanded structure was written in; and the message, which is for a reader and never identifies a finding (decision 6, srd018-the-verdict R2). A run yields every finding of the set, an identical one once. The machine-readable form is JSON Lines, one object per finding with the fields `statement`, `file`, `start` and `end` (each holding `line` and `column`), `node` (strings for keynames, integers for indices), and `message`, in that order; findings come sorted by file, span, statement id, node path, and message, byte-identical across runs and hosts, and the wasm32 build returns the same records as data (srd018-the-verdict R3.2, R3.3). The CLI renders findings for a terminal, the conformance harness counts them against the fixtures' expected verdicts, and the differential suite's adapter compares them by statement id, span, and node path; none adds information the finding does not carry. Declared in the core crate when it lands; the YAML interface declarations under docs/interfaces/ describe the spindle-era set until the rewrite.

<!-- interface: Effects -->
### Effects

The engine's whole runtime surface is two calls: `next_step()`, which returns either a dispatch effect carrying a correlation id and the complete request description the declaration produced at load time, or the finished run's record; and `resume(id, signal, payload)`, which feeds a result back. An effect is the program of an exec tool, a child, a REST request, the work of a file tool on the workspace, or a question to a model, whose request the core builds whole. The host decides how to perform an effect, with tokio natively, with fetch or wasi-http on a WASM host, or from a script in a test, and the engine cannot tell the difference. Several effects may be outstanding at once when parallel states arrive; the correlation id is already there to carry it.

<!-- interface: The results file -->
### The results file

Each release publishes the engine's verdict on every active Loom 2.0 statement and the examples that run on it, in loom-specification's results format (its st005; this repository's st003). The conformance harness produces it from the same findings the checker emits and the same records the engine writes; it is an output of the pipeline, not a separate measurement.

<!-- interface: The interpreter -->
### The interpreter

The runner reaches the workflow language through one interface, which its own crate declares. The interpreter does four things: it loads a document, or refuses it with a reason; it starts an instance with its input under an id the runner chose; it resumes an instance under the id it had; and it ends an instance where it is, when the runner's timer or a failed write asks for that. The runner gives it three: the functions a document's `call` can reach, each by its name; the evaluator of the document's expressions; and a place to write and read an instance's checkpoint. Values cross the interface as JSON, a failure as the specification's error object, and a checkpoint as bytes the runner keeps and does not read. No type of ows-rs crosses it, and only the one module that implements it for ows-rs names the crate (decision 14).

<!-- interface: The item and the reply -->
### The item and the reply

The agent step and an agent meet in two JSON objects. The item holds `id`, which the step derives from the workflow's instance and the step, and `input`. The reply holds the same `id`, the agent's terminal `state`, and its `output`, an object. The id travels inside the item, because the operator's intake gives each post an id of its own. They are all that the workflow and an agent know of each other.

<!-- interface: The command line -->
### The command line

`caramel check [--format text|json] [--library <name>=<path>]... [--core-root <dir>] <paths>` prints located findings, as text through miette or as JSON Lines, to standard output, and every error to standard error. `--core-root` names the directory of the standard library, where paths under `/opt/agent-core/` and in the package `agent-core-tools` lie (srd018-the-verdict R1.3). It exits 0 when the set loaded completely and yielded no finding, 1 when it yielded a finding, and 2 on a usage error or an I/O error, an unresolved reference among them; the run still writes the findings it reached, and 2 takes precedence over 1 (srd018-the-verdict R3.4, R4). `caramel run` without a script drives the engine with the native host, and is not built yet; `caramel-oxide` below does that. `caramel run --script <file> [--request <file>] [--library <name>=<path>]... [--core-root <dir>] <profile>` drives it with results from a file and writes the run's record to standard output, as JSON Lines (srd023-the-run R7), and everything else to standard error. A script is JSON Lines too, one object for each step that a host would perform, in order: `tool`, the step's tool, which has to be the one the run waits for; `exit`, the status its program exits with, or `signal`, the signal the step raises, whatever its kind; and `output`, a text, or any other JSON value, which stands for its compact text. `{"tool": "look", "exit": 0, "output": {"weight": 3}}` is one result. A step that the core decides by itself has none. The command exits 0 for a run whose status is `succeeded`, 1 for one with any other status, and 2 when no run came to its end: a usage error or an I/O error, a profile that is refused, or a script of another run, whose record up to there is still written. `caramel workflow run <document>` runs one instance of a workflow to its end, and `caramel workflow serve <document>...` is the service. The CLI parses arguments and renders output; every decision belongs to the components behind it.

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

The processor: every static Loom 2.0 statement as a pure function over the model, returning findings that cite the statement id. The graph questions, reachability of terminals, orphan states, cycles in the profile closure, are small searches written against the model's own names and spans; no graph crate until an analysis of strongly-connected-component grade earns one. check consumes a document set and returns `Checked<DocumentSet>` or its findings, never both; the `Checked<Machine>` the engine accepts is projected from a checked set, by way of the `Checked<Agent>` of a profile, which also holds its tools and rest-definitions (srd018-the-verdict R5.3). The fixture harness and the results file writer sit on this component.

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

The sans-io dispatch loop. It is built from a `Checked<Agent>`, which is the checked machine with the tools and types of the same verdict, tracks the current state and the last signal, builds each dispatch effect from the declaration, and records every (state, tool, signal) transition. It performs no I/O and names no async runtime: `next_step()` and `resume()` are its whole surface, and budgets are checked between resumes. A run's record is complete at every pause, so a host may stop by not calling again, or end the run as cancelled with `cancel()`, which gives it the report of srd023-the-run R4.9. The record is the input the trace fixtures, the differential runner, and any later classification read. srd023-the-run states the loop, how a step reads an earlier one, and the record, and srd024-the-tool-kinds the effect of each kind of tool and the two kinds the core decides by itself, `value_predicate` and `compose`. Of the builtins of a conversation with a model only `invoke_llm` has an effect: the conversation is in the run, and the core reads each reply and runs the tool that it chose (srd023-the-run R9, srd024-the-tool-kinds R7 to R9).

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

<!-- component: runner -->
### runner

The workflow runner. It takes a workflow document and an input, and gives back the instance's output or its error. It checks the document against the version and the parts of the language it accepts, names each instance, keeps every instance's state and output in its state file, and resumes the unfinished ones when it starts. It holds the interpreter's adapter, the `http` function through which a document reaches the Kubernetes API, and the stand-in that answers the same calls on one host. It is a command and a service over the same code. It never reads an agent's machine, its states' meaning, or its tools, and it never calls the agent's engine: an agent is a process or a pod that someone else's item reaches.

<!-- field: capabilities -->
#### Capabilities

- run: one instance to its end, as a command
- serve: start an instance, read its result, and receive replies, with several instances at once
- resume: the instances that did not finish, when it starts
- stand in: answer the operator's calls on one host with child processes

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-workflow/ (when the crate lands)

<!-- component: agent_step -->
### agent_step

The function `agent` that a workflow's `call` reaches. It takes an agent's root and channel, an input, the terminal states the workflow expects, and a time limit. It derives the step's id, sends the item once, waits for the reply that carries the id, and gives back the terminal state and the output. It records what it sent and what came back, so a step that runs again after a restart does not send a second item where it can know the first was taken. It never chooses the next agent, never reads the output, and never creates or deletes an agent.

<!-- field: capabilities -->
#### Capabilities

- send: one item, with an id derived from the instance and the step
- wait: for the reply with that id, up to the step's time limit
- record: one outcome for each id

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-workflow/src/agent_step/ (when the crate lands)

<!-- component: reply_endpoint -->
### reply_endpoint

The HTTP endpoint agents answer to. It takes a reply, checks its sender as a Loom listener does (R-RUN-007) and its form, writes it to the state file, and wakes the step that waits for its id. The first reply for an id counts, and a later one changes nothing. It never starts an instance, and a reply for an unknown id starts nothing.

<!-- field: capabilities -->
#### Capabilities

- admit: a reply from a declared sender, and refuse any other
- match: a reply to its step by its id, across all instances

<!-- field: ownership -->
#### Ownership

- crates/caramel-oxide-workflow/src/reply_endpoint/ (when the crate lands)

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

<!-- decision: 13 -->
### 13 - One binary, two roles

The binary `caramel` runs an agent's machine, and it runs a workflow document across agents. The workflow is around the agents: it orders one request's work across them, and an agent does its own work with its own Loom machine and command-line tools. The owner settled this on 2026-12-03, and the program's architecture states it (decision 11 of tpm's ARCHITECTURE, ep004-workflows-around-agents). The agent's engine, its dispatcher and its command-line tools are built whatever the trial of ows-rs finds, and nothing in the engine knows that workflows exist. The runner is a crate of its own beside the host and the cli, so the core stays free of I/O and keeps its wasm32 build (decisions 1 and 4).

The numbers 7 to 12 are not used here. Older SRDs still cite decisions 7 to 12 of a retired architecture (caramel-oxide#138), and a new decision under one of those numbers would give their citations a wrong meaning.

<!-- field: benefits -->
#### Benefits

- An agent's checked transition table, with every signal handled, holds under a workflow as it does alone
- Work on the engine does not wait for the choice of an interpreter
- One binary serves both roles, on a laptop and on a cluster. The operator starts an image with flags and no command, so each role has an image of its own there, which differs in its entry point only (srd019 R1.7)

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- A machine that becomes workflow tasks: it gives up the machine and its load-time proof, and the owner withdrew it on 2026-12-03
- A second binary for the runner: two releases to keep in step, for roles that are deployed together
- A controller that turns each task of a workflow into a Kubernetes object: it needs a large controller that evaluates expressions, and the program knows none that anyone keeps alive (tpm's eng02)

<!-- decision: 14 -->
### 14 - The interpreter sits behind the program's own interface, and ows-rs is the first one

The runner loads, starts, and resumes workflows through an interface it declares itself (the interpreter, above). Behind it stands ows-rs, unchanged and pinned at a commit. The owner chose it on 2026-12-03, as the trial's report recommends (docs/engineering/eng03-the-ows-rs-trial.md), and srd019 to srd022 are written for it.

The trial ran one workflow document on ows-rs at commit 3e62718 with no file of it changed. The document created two Loom 2.0 agents on a cluster through the operator, moved a request from the first to the second, undid the first one's work when the second failed, and deleted both. An agent step held its wait for five minutes, an instance resumed after its runner was deleted, and 1,000 instances waited in one process. Each fault that was found in ows-rs can be refused or worked around in the runner.

The choice comes with work for the program. The runner checks a document before ows-rs sees it, evaluates the expressions itself, and keeps the record of each instance (srd019 R2, R3). ows-rs has one author and no release, so the program maintains it in practice: it moves the pin only when the trial's tests pass at the new commit, and keeps the packages ows-rs brings current. The choice also has a condition: ows-rs joins this repository's workspace only after someone has read the 9,400 lines of it that would be compiled, or after the gate builds it in a container without credentials, because that code gets the runner's rights. The story that adds the crate says which of the two it does. And ows-rs is not on crates.io, so the runner's crate cannot be published there.

The fallback is the program's own interpreter in this repository, and not a fork. It would implement the same interface for the eight tasks and two calls that srd019 accepts, with jaq for the expressions. The report estimates 2,000 to 2,500 lines of Rust without tests. Nobody has built a prototype. The agent step, the reply endpoint, and the state file would not change. The report names what should lead there: a wrong result that the runner can neither refuse nor replace, a need for a checkpoint inside a top-level task, a security fault that stays, a rule against outside code with the runner's rights, or a later version of the language that ows-rs does not follow.

<!-- field: benefits -->
#### Benefits

- A change of interpreter touches one module
- What the runner promises, such as the language it accepts, its state, and its instance ids, is the program's and not the crate's

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- ows-rs used directly across the runner: it is one author's work with no outside user known to the program, and its types would spread through code that has to outlive it
- A fork of ows-rs: the program would own 9,987 lines and use about a third of them, and nobody else would share the work
- The program's own interpreter first: the trial found no fault that asks for it today

<!-- decision: 15 -->
### 15 - An agent step is one registered function

A workflow reaches an agent with `call: agent`, a function the runner registers with the interpreter. The function sends the item and waits for the reply, however long the agent works. The trial held such a wait for 300 seconds while other instances went on (`agent_step::a_wait_of_five_minutes_holds` in trials/ows-rs). A workflow therefore uses neither `listen` nor `emit`, and the interpreter needs no change. The program reads a workflow of such steps with `switch`, `try` and `catch` as a saga with an orchestrator, a term the specification never uses.

<!-- field: benefits -->
#### Benefits

- The wait, its limit, and its record are the program's code, so they hold across a restart whatever the interpreter keeps
- The workflow's `switch` reads the agent's terminal state as the step's result

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- `emit` to the agent and `listen` for its answer: ows-rs loses a wait on an event in a restart, and the two tasks would have to be matched by hand
- An agent that sends its output to the next agent: the order of the work would live in the agents, and no one place could undo a step

<!-- decision: 16 -->
### 16 - The name agent-kernel is for the words, and an application names the Go engine

On a machine of the program `agent-kernel` starts a word of sprint-weaver, on caramel-oxide in each repository that has moved and on the Go engine in the others. A small program has the name and chooses by the repository (eng05-two-engines-in-one-repository). The Go engine has a name of its own there, `air-apparent`. An application that needs it and takes the one on the `PATH` starts it by that name, and one that builds its own engine changes nothing. The owner chose this on 2026-12-04 (mesh-intelligence/caramel-oxide#284).

<!-- field: benefits -->
#### Benefits

- A command says which engine it means, and the same command means the same engine in every folder
- A repository's words move to caramel-oxide and back with no change in its applications

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- The choosing program starts the applications too: it would have to tell a word from an application by the path of its profile
- The repositories with applications stay on the Go engine whole: the words would run on two engines without end, and each release of sprint-weaver would have to work on both

<!-- field: technology_choices -->
## Technology choices

| component | technology | purpose |
| --- | --- | --- |
| language | Rust (edition 2024, toolchain pinned by rust-toolchain.toml) | exhaustive sum types for signals and verdicts, ownership against aliasing bugs, no runtime imposed on consumers |
| YAML parsing | saphyr-parser, the saphyr family's event parser, in the core | the maintained pure-Rust YAML family with source spans; the syntax component builds its tree from the parser's events because the saphyr loader expands aliases and keeps one value per key, which would erase the duplicate keys and aliases the component must surface (decision 2); serde_yaml is archived and its forks are worse |
| the vendored specification | loom-specification's v2.0/ at loom-specification/v2.0.0, vendored by `cargo xtask vendor-spec` under crates/caramel-oxide/tests/loom-specification/, with each file's SHA-256 in its pin.yaml, computed with sha2 in xtask | the frozen specification the tests read, byte for byte, with no checkout beside the repository, so CI and the merge gate's trial worktree see the same bytes; ci's spec-pin stage holds the copy to its pin, and a later release is taken by re-vendoring in its own issue |
| the vendored pin | serde_yaml, in xtask, and in caramel-oxide-workflow because ows-rs brings it | cargo xtask vendor-spec writes the vendored specification's pin.yaml and ci's spec-pin stage reads it; ows-rs reads a workflow document with it. serde_yaml is archived, so it stays confined to these two and never parses a Loom document. xtask reads no corpus document: sprint-weaver's check gates docs/ (GH-141) |
| emitted artifacts | serde with serde_json | the transition record and the results file; serde never parses Loom documents |
| error types | thiserror in the crates, anyhow in binaries | typed variants callers route on, a context chain where a human reads it |
| diagnostics rendering | miette, in the CLI only, with its fancy-no-syscall feature | pretty spanned output from findings that are already data |
| async runtime | tokio, in caramel-oxide-host and caramel-oxide-workflow only | the executor behind native effect performance, and behind the runner's instances; its signal module takes SIGINT and SIGTERM for a run of the host; the core names none (decision 1) |
| interrupts | tokio-util's CancellationToken, in caramel-oxide-host only | the command's interrupt reaches an effect in flight, which ends its processes before the command goes on; the crate holds nothing else of tokio-util |
| process groups | rustix, in caramel-oxide-host only | ends an exec tool with every process it started, at the time limit and at an interrupt; neither the standard library nor tokio can signal a process group, and rustix can without unsafe code in this repository |
| HTTP | reqwest, in caramel-oxide-host and caramel-oxide-workflow only | REST tools and the model dialect natively, and the runner's calls to the Kubernetes API and to an agent's intake; ows-rs does not compile without it; a WASM host brings its own. The host takes it without its default features and with `rustls` alone: TLS in Rust, over the cryptography of aws-lc-rs, with the certificates the system trusts and no library of the system, so that a build needs a C compiler and nothing else. hyper under it has about half of its tree, and the code that chooses a proxy, makes a tunnel, and opens TLS would be ours; ureq has a third, and blocks a thread that no interrupt reaches. The network policy, the redirects, the credential, the proxies, and every limit are the host's own code (srd024-the-tool-kinds R5), because a checked declaration decides them: the client follows no redirect, sends nothing twice, looks for no proxy, decompresses nothing, and keeps no connection. It adds `Accept: */*` to a request without an `Accept`, which means the same (RFC 9110, section 12.5.1) |
| gzip | flate2, over miniz_oxide, in caramel-oxide-host only | undoes the compression of an answer as it comes, so that the limit on the answer holds for what comes out of it (srd024-the-tool-kinds R5.11), which the client's own decompression does not let the host do |
| workflow interpreter | ows-rs (MIT), unchanged and pinned at a commit, in caramel-oxide-workflow only; it joins the workspace on decision 14's condition | runs a workflow document's tasks behind the interpreter's interface (decision 14) |
| workflow expressions | jaq, in caramel-oxide-workflow only | evaluates a document's expressions as jq does; the ones in ows-rs are a part of jq, and `..` gives a wrong answer there without an error (`facts::the_expressions_are_a_part_of_jq` in trials/ows-rs) |
| an instance's state | one SQLite file, in caramel-oxide-workflow only | the runner's instances, their checkpoints, outputs, and agent steps, on a volume when the runner is a service |
| CLI | clap (derive API) | argument parsing in caramel-oxide-cli |
| tests | insta for record snapshots, proptest for checker invariants, assert_cmd for the CLI's process tests | the specification's fixtures stay the normative evidence |
| wasm32 smoke test | wasmtime, a host tool, as Cargo's target runner for wasm32-wasip1 | runs the core's checker inside a 32-bit wasm build in cargo xtask ci's wasm32-smoke stage; it is a prerequisite on every machine that runs the gate (README, Build and test), and the stage fails rather than skips without it; wasm-bindgen-test under Node was rejected for its crates and toolchain |
| signals around an engine | signal-hook, in xtask and canary only | cargo xtask compare and the canary each put a program before an engine, which passes signals on to it; the standard library has no handler for a signal, and a handler without this crate needs unsafe code |
| build system | cargo, with composite gates in the xtask workspace crate | plain cargo builds and tests; xtask chains gates and audits the docs tree |
| version control | git | replay and the differential runner rely on serialized records |

<!-- field: project_structure -->
## Project structure

Everything is in this repository, mesh-intelligence/caramel-oxide. It is a cargo workspace: Cargo.toml lists the members, today xtask, canary, crates/caramel-oxide (the core), crates/caramel-oxide-host (the host), crates/caramel-oxide-cli (the binaries `caramel` and `caramel-oxide`), and crates/caramel-oxide-wasm-smoke, a test crate that runs the core's checker built for wasm32-wasip1; crates/caramel-oxide-workflow, the runner's, joins with the stories that build it. trials/ows-rs holds the trial of ows-rs, a crate outside this workspace that cargo xtask ci does not build. .cargo/config.toml holds the alias that makes `cargo xtask` resolve to the xtask crate and names wasmtime as the wasm32-wasip1 runner, and rust-toolchain.toml pins the toolchain, 1.97.1 with rustfmt and clippy and the wasm32-unknown-unknown and wasm32-wasip1 targets, so lints and builds fire identically everywhere. Crate versions are pinned in Cargo.toml as each crate lands; docs/external-pins.yaml pins the corpus format's parent release and is not a crate registry.

The core crate's modules follow the components: src/syntax/, src/model/, src/check/, and src/engine/, with src/lib.rs holding module declarations, crate-level lints, and re-exports and no logic. The host crate holds one module per adapter, exec, child, file, and rest, which asks a model too, and the module `run`, which takes a run from its first effect to its end. The cli crate is a library with one function for each of its two binaries. The scripted host is the module `script` of the cli crate, and the core's tests have one of their own. Integration tests go under each crate's tests/, named for the feature they prove.

xtask/ is the build automation, the test-release, ci, advisories, vendor-spec, spec-pin, compare, and canary tasks, a workspace binary outside the engine's component graph. canary/ is outside it too: the program that takes the name `agent-kernel` on the owner's machine and starts caramel-oxide for a word of a repository on its list and the Go engine for any other (st030-tpm-starts-the-rust-engine, st042-the-repositories-move). `cargo xtask canary` puts it in place, moves a repository onto the list and back, and takes it away (README, The canary). docs/ holds the corpus: these Markdown foundation documents, the epics, the features recording the tracer use cases, and beside them the spindle-era corpus, its SRDs, use cases and test suites in Markdown since GH-141 and its interface declarations in YAML, which sprint-weaver's check gates, the interface declarations aside, until the features replace it slice by slice. .sprint-weaver/ vendors the program's sprint-weaver release, which agent-kernel runs.

<!-- field: implementation_status -->
## Implementation status

As of 2026-12-04 the first slice, ft001-the-verdict, is built: syntax, model, and check in the core, the Checked gate, `caramel check` in the cli crate, and the fixture sweep passing all 203 of Loom 2.0.0's fixtures across its 51 fixture-carrying statements; the results file waits on loom-specification's results format (caramel-oxide#112). The engine of ft002-the-scripted-run is built: the loop, its budgets, `for_each`, the record, and `caramel run --script`, with the effects of an exec tool, of a child, and of a REST tool. The host performs each kind of effect: of ft003-the-first-real-tool an exec tool and a child, which runs in a process of its own, and of ft004-the-declared-wire a REST tool and the model behind its dialect, which is built for the dialect of Ollama (srd024-the-tool-kinds R1, R4, R5, R7). The four file tools that a word with a model uses are built too: the core makes their texts, and the host holds each path to the workspace (srd024-the-tool-kinds R10). So every kind of tool that a word uses is built, and the binary `caramel-oxide` runs every word (srd023-the-run R1, R2). 95 of the 96 words of sdlc-manager/v0.20261205.2 did the same on it as on agent-kernel v0.20261203.0, the nine with a model among them, and the other differed by the time alone, and docs/engineering/eng04-two-engines-over-a-release.md is the record. The words that write did so against the real GitHub too, with the exceptions that it names. The words of every member of the program but kernel-of-truth run on caramel-oxide since 2026-12-04, and docs/engineering/eng06-the-roll.md is the record. tpm moved first, as the trial: from 2026-12-04, 00:27 UTC, to 2026-12-05, 02:35 UTC, its daily work took 26 issues and a release of its corpus through on caramel-oxide with no fault of the engine, and docs/engineering/eng07-tpms-daily-work.md is the record. sdlc-manager's check passes over the corpus, 19 SRDs, 14 use cases, and 15 test suites (GH-141). What the engine and the host have to do for a word is specified by srd023-the-run and srd024-the-tool-kinds. ep003-runs-sdlc-manager-words built it for a word without a model, and ep005-words-with-a-model for one with a model. Of the workflow runner, nothing is built. Its components, runner, agent_step, and reply_endpoint, are specified by srd019 to srd022 under tpm's ep004-workflows-around-agents, and those and this document are amended from the trial's report. The trial's own runner, trials/ows-rs, is evidence and not a start of the crate. The architecture above is the settled target, and features ft001-the-verdict to ft006-the-served-endpoint record the tracer use cases that build it, in build order, under ep001-loom-2-engine: the verdict, the scripted run, the first real tool, the declared wire, the example runs, and the served endpoint. Each feature gets its specifications before its Rust, and the implementation is produced from those specifications alone, reading mesh-intelligence/loom-specification and this repository only; the clean-room rule is in AGENTS.md.

The trial settled most of what this document assumed of the workflow runner. docs/engineering/eng03-the-ows-rs-trial.md says what was run. These are still open, and each of srd019 to srd022 ends with a list of its own:

- One document that runs unchanged on a cluster and on one host, with the stand-in in the operator's place. The trial built no stand-in, and no story builds it yet (srd021 R5).
- A runner whose state file is on a network volume. The trial's was on a volume of kind's one node (srd019 R3.5).
- A workflow as a tool of an agent, which no story of the trial ran (srd022).

<!-- field: related_documents -->
## Related documents

- docs/VISION.md
- docs/SPECIFICATIONS.md
- docs/road-map.yaml
- docs/specs/software-requirements/srd001-subsystem.md
- docs/specs/software-requirements/srd018-the-verdict.md
- docs/specs/software-requirements/srd019-the-workflow-runner.md
- docs/specs/software-requirements/srd020-the-agent-step.md
- docs/specs/software-requirements/srd021-an-agents-lifecycle.md
- docs/specs/software-requirements/srd022-a-workflow-as-a-tool.md
- docs/specs/software-requirements/srd023-the-run.md
- docs/specs/software-requirements/srd024-the-tool-kinds.md
- docs/specs/epics/ep001-loom-2-engine.md
- docs/specs/features/README.md
- docs/specs/stories/st014-the-architecture-names-the-runner.md
- docs/specs/stories/st019-amended-from-the-trial.md
- docs/engineering/README.md
- docs/engineering/eng02-the-sans-io-engine.md
- docs/engineering/eng03-the-ows-rs-trial.md
- docs/engineering/eng04-two-engines-over-a-release.md
- docs/engineering/eng05-two-engines-in-one-repository.md
- docs/engineering/eng06-the-roll.md
- docs/engineering/eng07-tpms-daily-work.md
- docs/constitutions/design.md
- docs/constitutions/rust-style.yaml
- docs/ARCHITECTURE.md
