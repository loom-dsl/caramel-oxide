---
id: program-architecture
title: caramel-oxide Architecture
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: overview -->
## Overview

caramel-oxide is a Rust library that interprets declarative agent control flow. A machine holds the transition table; a fixed engine loads it, resolves tool names through a registry, validates that every signal each tool can emit is handled, and runs the dispatch loop. Scoped toolsets filter the registry per state before each model call, and an outcome classifier reads a completed execution and assigns one of four convergence types from the transition trace alone. The machine, the tool declarations, and the profile are YAML artifacts the engine consumes; the engine holds no agent-specific behaviour.

The whole subsystem is one component of the program: caramel_oxide in [mesh-intelligence/tpm's architecture](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.11.0/docs/ARCHITECTURE.md#caramel_oxide), owned by subsystem [srd070-loom-engine](https://github.com/mesh-intelligence/tpm/blob/corpus/v0.11.0/docs/specs/software-requirements/srd070-loom-engine.md), whose one implementation target is this repository at its root. The components below are the parts of caramel_oxide. They are specified against the engine's own machine format; ep001-loom-2-engine takes them to Loom 2.0, which declarative-agents' Go engine also implements and against which caramel-oxide is compared.

The engine component is the composition root. It holds a machine and a registry and constructs the runtime objects, the validator, dispatcher, prompt assembler, classifier, tracer, and checkpoint, through its constructors; consuming programs reach them through accessors rather than public fields, because several carry invariants the constructor establishes. The subsystem is a library, not a standalone application; src/main.rs is a binary entry point that parses arguments, wires the engine, and calls run.

A run is the unit of work. It is initialized once the machine is loaded, the registry built, and validation passed; it is running while the dispatch loop is in progress; and it ends succeeded or failed at a terminal state. A run that exhausts its step budget first is marked failed with a budget-exceeded signal. The execution is a structured record of (state, signal, tool, result) entries, and the engine's position reduces to the current state and the last signal, so a run can be serialized after any tool completes and resumed in another process. The initialized state is enforced by the type system: validation consumes a Machine and returns a ValidatedMachine, the only type the dispatch loop accepts, so dispatching an unvalidated machine does not compile.

Before the first transition a four-stage loading pipeline runs to completion: profile resolution extracts the tool-declaration roots, catalog loading parses each declaration into a ToolDef and validates its schema, registry construction registers the ToolDefs by name, and machine validation checks tool resolution, signal coverage, reachability, and the initial state. Any failure is a load-time error caught before any tool runs. After that the dispatch cycle is the only runtime coordination: the engine looks up the current (state, signal), resolves the next tool, calls its execute method, records the result, and loops with the returned signal. The tool never knows the machine's state and the machine never knows the tool's internals; the engine is the only participant that touches both, and it does so generically.

The machine declares control flow but not the data that moves between tools. The builder layer supplies it: each transition may name a builder that turns the previous tool's result into the next tool's parameters, builders resolve at load time beside tools so the validator checks them, and a transition that names none takes the default builder, which forwards the result's output as a single "input" parameter. For `$tool` transitions the builder resolves the tool name from the previous result before building parameters. Before each model invocation the prompt assembler builds the current state's filtered manifest, and manifest validation rejects a call naming a tool outside it. Cancellation crosses the cycle explicitly: the engine holds a cancellation token, passes it to every tool call that can block, and checks it between transitions, so a cancelled run halts at the last completed tool with its record intact and a checkpoint written before it stays resumable.

```mermaid
graph TD
    subgraph artifacts["YAML artifacts"]
        M[machine.yaml<br/>transition table]
        P[profile.yaml<br/>tool declarations]
    end
    subgraph crate["caramel_oxide"]
        E[engine]
        MA[machine]
        R[registry]
        V[validator]
        D[dispatcher]
        PA[prompt_assembler]
        T[tool]
        B[boundary_tool]
        C[outcome_classifier]
        TR[tracer]
        CP[checkpoint]
    end
    M --> MA
    P --> R
    E --> MA
    E --> R
    E --> V
    E --> D
    V -->|ValidatedMachine| D
    D --> PA
    D --> T
    B -->|extends| T
    B -->|nested run| E
    D --> TR
    D --> CP
    D -->|Execution| C
```

Each interface below is declared in a YAML file under docs/interfaces/, which `cargo xtask audit` checks against docs/ARCHITECTURE.yaml, and each component names the YAML SRDs under docs/specs/software-requirements/ that specify it.

<!-- field: interfaces -->
## Interfaces

<!-- interface: Engine and Machine -->
### Engine and Machine

The Engine is the composition root. A consuming program places a machine.yaml and a profile.yaml at configured paths and calls `Engine::from_file(machine_path, profile_path)`, or constructs a Machine in Rust and calls `Engine::new(machine, registry)`; both return `Result`, and the machine file is the sole source of truth for the agent's control flow. Engine is a struct, not a trait, with one implementation by construction. `Engine::run` is async and takes the engine's cancellation token, because it drives tool calls that block. Declared in docs/interfaces/ifc-engine-and-machine.yaml.

<!-- interface: Registry and Tool Declarations -->
### Registry and Tool Declarations

The Registry holds every registered tool with its name, parameters, emittable signals, contract, reversibility, and side effects. The machine references tools by symbolic name and the registry resolves them at load time. Adding a CLI tool is a YAML declaration, not Rust: a factory dispatches each ToolDef to its type's factory, exec, rest, builtin, or boundary. Registry is a struct holding `Box<dyn Tool>` values keyed by name, trait objects because the tool set is read from YAML at load time into one collection, and its methods are synchronous because resolution touches no I/O. Declared in docs/interfaces/ifc-registry-and-tool-declarations.yaml.

<!-- interface: Boundary Tool -->
### Boundary Tool

A BoundaryTool extends Tool with a configured external target. For release 00.x the only adapter is recursive agent delegation: the tool instantiates a nested Engine from a machine.yaml and profile.yaml path, runs the sub-machine, and returns its terminal state as a Signal, with the sub-machine's execution record nested in the parent's result metadata and its trace spans under the parent's execute_tool span. The LLM and human-gate adapters belong to later SRDs. BoundaryTool is a trait with Tool as a supertrait; its async methods take the cancellation token, which the recursive adapter forwards into the nested Engine so cancelling the parent cancels the child, and the nested Engine sits behind a Box because the recursion would otherwise make the type infinitely sized. Declared in docs/interfaces/ifc-boundary-tool.yaml.

<!-- interface: Validator -->
### Validator

The Validator runs the cross-artifact consistency checks before the first transition: every referenced tool resolves, every emittable signal is handled in every dispatching state, terminal states are reachable, and the initial state is declared, each failure a load-time error. Validator is a struct with synchronous methods that read the machine and the registry and touch no I/O. It returns `Result<ValidatedMachine, ValidationError>`, consuming the unvalidated machine and returning a distinct type, so an unvalidated machine cannot reach the dispatch loop. Declared in docs/interfaces/ifc-validator.yaml.

<!-- interface: Dispatcher -->
### Dispatcher

The Dispatcher runs the fixed loop: look up the transition, resolve the tool, call execute, record the result, and loop with the returned signal. It holds no domain logic; conditionals that accumulate there belong in a tool or the machine. Dispatcher is a struct whose run and resume methods are async and take the engine's cancellation token, which it checks between transitions and passes into each tool call. It is generic over neither the tool nor the checkpoint: both arrive as trait objects from the Engine. Declared in docs/interfaces/ifc-dispatcher.yaml.

<!-- interface: PromptAssembler -->
### PromptAssembler

The PromptAssembler reads the machine's tool list for the current state, resolves it against the Registry, and emits a filtered ToolManifest; tools absent from the manifest are invisible to the model, and manifest validation rejects hallucinated tool names before dispatch. PromptAssembler is a struct with synchronous methods: building a manifest reads the machine and the registry, performs no I/O, and needs no cancellation. Declared in docs/interfaces/ifc-prompt-assembler.yaml.

<!-- interface: Outcome Classifier -->
### Outcome Classifier

The classifier is a pure, inference-free function from execution to convergence type. It reads the transition trace, counts retry cycles, detects repetition in late dispatches, and checks the terminal state, with no model, tool, or workspace access. It is a free function taking `&Execution` and returning `Convergence`, an enum of four variants: no trait and no struct, because it holds no state and a trait with one implementation and one method would add indirection without a seam. It is synchronous because it reads a value already in memory. Declared in docs/interfaces/ifc-outcome-classifier.yaml.

<!-- interface: Tracer -->
### Tracer

The Tracer port receives span events for each dispatch cycle and each tool execution and writes them through an adapter: the NDJSON adapter emits OpenTelemetry spans one JSON object per line, and the no-op adapter discards them. The root run span links to an upstream caller trace when a W3C traceparent is supplied. Tracer is a trait with async methods, because an adapter may write to a file or a network endpoint, and adapters are held as `Box<dyn Tracer>`. Span emission takes no cancellation token: a trace write abandoned halfway leaves a truncated record, so emission completes even while the run is cancelling. Declared in docs/interfaces/ifc-tracer.yaml.

<!-- interface: Checkpoint and Resume -->
### Checkpoint and Resume

The Checkpoint port separates what is persisted, the engine's position and execution, from how a storage backend persists it. The position reduces to (current state, last signal), so a run can be serialized after any tool completes, and resume re-enters the loop at the restored position with the full machine and registry loaded. Adapters, in-memory, no-op, and the persistent key-value adapter of decision 12, implement the port and arrive through the Engine's constructor; the engine names no concrete adapter. Checkpoint is a trait with async save and load methods that take the cancellation token, because an adapter may write to a database, and adapters are held as `Box<dyn Checkpoint>`. The port defines the serialized shapes of Position, Execution, and Result through serde, so adapters share one encoding. Declared in docs/interfaces/ifc-checkpoint-and-resume.yaml.

<!-- field: components -->
## Components

<!-- component: engine -->
### engine

The composition root, a part of caramel_oxide in mesh-intelligence/tpm. It holds the Machine and the Registry, provides the new and from_file constructors, and wires the runtime structs, the loader, validator, dispatcher, prompt assembler, classifier, tracer, and checkpoint, which callers reach through accessors rather than public fields because several carry invariants the constructor establishes. Only accessor and cross-utility methods stay on the Engine itself. It owns the types Engine, EngineError, and Position, and srd010-engine and srd001-machine-core specify it.

<!-- field: capabilities -->
#### Capabilities

- construct: build an Engine from a Machine and a Registry, or from machine and profile YAML files
- wire: construct the runtime structs and their dependencies in its constructors
- expose: give callers accessors to the Machine and the Registry
- run: host the dispatch loop's entry point

<!-- field: ownership -->
#### Ownership

- src/engine/

<!-- component: machine -->
### machine

The transition table as pure data, a part of caramel_oxide in mesh-intelligence/tpm: a map from (state, signal) to (next state, tool), with no logic, conditionals, or loops. A state is a node identified by name and carries no behaviour; a signal is the typed outcome a tool returns, which routes the next transition. Each tool declares the finite set of signals it can emit, and the machine must handle every one. It owns Machine, ValidatedMachine, State, Signal, Transition, and Profile, and srd001-machine-core specifies it.

<!-- field: capabilities -->
#### Capabilities

- declare: hold the states, signals, transitions, initial state, and terminal states
- scope: hold each state's visible tool list for scoped toolsets
- serialize: read from and write to YAML through serde

<!-- field: ownership -->
#### Ownership

- src/machine/

<!-- component: registry -->
### registry

The tool table, a part of caramel_oxide in mesh-intelligence/tpm. The machine references tools by symbolic name, and the registry resolves each name to an implementation at load time, constructing tools from their YAML declarations through an exhaustive factory match. During validation every tool name the machine references must resolve here, and every signal each tool declares must be handled by the machine. It owns Registry, ToolDef, ToolFactory, and RegistryError, and srd011-registry and srd001-machine-core specify it.

<!-- field: capabilities -->
#### Capabilities

- register: add tools by name, from YAML declarations through the factory
- resolve: map tool names to implementations
- list: answer which tools are visible in a given state, in a deterministic order

<!-- field: ownership -->
#### Ownership

- src/registry/

<!-- component: tool -->
### tool

The tool contract and the built-in tools, a part of caramel_oxide in mesh-intelligence/tpm. A tool accepts parameters, performs work, possibly with side effects, and returns a result carrying a signal. Every tool declares its input types, the signals it can emit, its output type, and the external state it may affect, and implements execute and undo. The Result carries a receipt, a JSON-encoded rollback context the tool owns, which the engine persists through the checkpoint adapter but never interprets. Undo is a forward reference: the rollback walk that consumes it is deferred to release 99.0. It owns Tool, Result, Receipt, ToolError, ExecTool, and the file tools ReadTool, WriteTool, EditTool, FindTool, and ListTool, which reach the filesystem through the capability port, and srd002-tool-contract, srd004-exec-tool, and srd006-file-tools specify it.

<!-- field: capabilities -->
#### Capabilities

- execute: perform an atomic operation and emit a signal
- undo: reverse a prior operation from its recorded result
- declare: list the signals it can emit, for static validation
- receipt: produce a receipt string the engine persists without interpreting
- launch: run a CLI program as a child process with a configured binary, arguments, working directory, environment, and timeout
- file: read, write, edit, find, and list files

<!-- field: ownership -->
#### Ownership

- src/tools/ (the Tool trait, Result and receipt, the exec tool, and the five file tools)

<!-- component: boundary_tool -->
### boundary_tool

A tool that crosses into an external actor and returns only when that actor finishes, a part of caramel_oxide in mesh-intelligence/tpm. For release 00.x its only adapter is recursive agent delegation: it configures a target, the machine and profile paths, instantiates a nested engine, runs the sub-machine, and maps its terminal state to a signal. The sub-machine's execution record nests in the parent's result metadata, its trace spans nest under the parent's execute_tool span, and undo walks the nested execution backward. The parent machine sees one tool and one signal; the child's control flow is invisible above the boundary. It owns BoundaryTool, RecursiveAdapter, and BoundaryTarget, srd014-boundary-tool, srd002-tool-contract, and srd010-engine specify it, and release 01.1 schedules it.

<!-- field: capabilities -->
#### Capabilities

- configure: hold an external target, the machine and profile paths for the recursive adapter
- delegate: run a nested engine and return the sub-machine's terminal state as a signal
- nest: place the sub-machine's execution record and trace spans under the parent's tool call
- undo: walk the nested execution backward, delegating rollback to the sub-machine

<!-- field: ownership -->
#### Ownership

- src/tools/ (the BoundaryTool trait, RecursiveAdapter, and BoundaryTarget)

<!-- component: validator -->
### validator

The cross-artifact consistency checker that runs before the first transition, a part of caramel_oxide in mesh-intelligence/tpm. It confirms that every referenced tool resolves, every emittable signal is handled in every dispatching state, terminal states are reachable, and the initial state is declared, and on failure reports the offending transition and the missing reference. It returns a ValidatedMachine, the only type the dispatch loop accepts. It owns Validator and ValidationError, and srd012-validator and srd001-machine-core specify it.

<!-- field: capabilities -->
#### Capabilities

- resolve: check every tool name in the machine against the registry
- cover: check that every emittable signal is handled in every dispatching state
- reach: check that the terminal states are reachable from the initial state
- reject: refuse the machine at load time on any failure

<!-- field: ownership -->
#### Ownership

- src/validator/

<!-- component: dispatcher -->
### dispatcher

The fixed execution loop, a part of caramel_oxide in mesh-intelligence/tpm. It looks up the current (state, signal) in the machine; if the next state is terminal it halts and returns the execution, and otherwise it resolves the tool through the registry, calls execute, records the result, and loops with the returned signal. Its behaviour comes from the machine and the tools it references, never from dispatcher logic. It checks the cancellation token between transitions and forwards it into each tool call, holds the step budget, and owns the builder layer that turns one tool's result into the next tool's parameters. It owns Dispatcher, Execution, ExecutionEntry, Builder, BuilderRegistry, StepBudget, and DispatchError, and srd001-machine-core, srd003-async-dispatcher, and srd013-data-flow specify it.

<!-- field: capabilities -->
#### Capabilities

- run: drive the dispatch loop from the initial state
- resume: re-enter the loop from a persisted checkpoint
- record: append each (state, signal, tool, result) entry to the execution
- build: turn the previous result into the next tool's parameters through the transition's builder
- halt: stop at a terminal state, on budget exhaustion, or on cancellation

<!-- field: ownership -->
#### Ownership

- src/dispatcher/ (the dispatch loop, the builder layer, and the step budget)

<!-- component: prompt_assembler -->
### prompt_assembler

The scoped-toolset filter, a part of caramel_oxide in mesh-intelligence/tpm. It reads the machine's tool list for the current state, resolves each name against the registry, and emits a filtered ToolManifest; tools absent from the manifest are invisible to the model, and manifest validation rejects any model call that names one before dispatch. A state that omits the declaration sees the full registry. It owns PromptAssembler, ToolManifest, and ManifestViolation, srd007-scoped-toolsets specifies it, and release 01.0 delivers it.

<!-- field: capabilities -->
#### Capabilities

- query: ask the machine for the current state's visible tools
- resolve: map the visible tool names to their registry entries
- filter: build the manifest the model sees
- reject: refuse a hallucinated tool name before dispatch

<!-- field: ownership -->
#### Ownership

- src/dispatcher/ (PromptAssembler, ToolManifest, and ManifestViolation)

<!-- component: outcome_classifier -->
### outcome_classifier

A pure, inference-free function from execution to convergence type, a part of caramel_oxide in mesh-intelligence/tpm. It reads the transition trace, counts retry cycles, each return from a validation state to a composing state being one, detects repetition, the same (state, tool) pair recurring past a threshold in the late entries, and checks the terminal state, then assigns Clean, Recovery, Stuck, or Divergent. Its result does not depend on hash-map iteration order. It owns Convergence, and srd008-outcome-classifier specifies it.

<!-- field: capabilities -->
#### Capabilities

- count: count the retry cycles in an execution
- detect: find repeated (state, tool) dispatches in the late entries
- check: read the terminal state
- classify: assign exactly one convergence type per execution

<!-- field: ownership -->
#### Ownership

- src/classifier/

<!-- component: tracer -->
### tracer

The trace port and its adapters, a part of caramel_oxide in mesh-intelligence/tpm. It receives span events for each dispatch cycle and each tool execution and writes them through an adapter: the NDJSON adapter emits OpenTelemetry spans one JSON object per line, and the no-op adapter discards them. The span hierarchy is carried by explicit span context, not ambient state, and the root run span links to an upstream caller trace when a W3C traceparent is supplied on the command line. It owns Tracer, NdjsonTracer, NoopTracer, Span, SpanContext, and TraceParent, and srd005-otel-trace-instrumentation specifies it.

<!-- field: capabilities -->
#### Capabilities

- span: open and close a span per dispatch cycle and per tool execution
- nest: place tool spans under the dispatch span and both under the run span
- emit: write spans as NDJSON OpenTelemetry records
- link: join the root run span to an upstream trace from a W3C traceparent

<!-- field: ownership -->
#### Ownership

- src/tracer/

<!-- component: checkpoint -->
### checkpoint

The checkpoint port and its adapters, a part of caramel_oxide in mesh-intelligence/tpm. The port defines save and load for the engine's position, current state and last signal, and its execution record; the engine calls save after each tool completes and resumes through load at the restored position. Concrete adapters, in-memory, no-op, and persistent, arrive through the Engine's constructor, and the engine names none of them. The port defines the serialized shapes of Position, Execution, and Result so adapters share one encoding, and the persistent adapter writes schema-versioned envelopes under run-prefixed keys over a get, put, and scan storage contract. Tool::undo stays on the Tool trait, but the rollback walk that consumes it is not specified in 00.x. It owns Checkpoint, InMemoryCheckpoint, NoopCheckpoint, PersistentCheckpoint, and CheckpointError, and srd009-checkpoint-port and srd015-state-persistence specify it.

<!-- field: capabilities -->
#### Capabilities

- save: serialize the engine's position and execution to a persistent record
- restore: rebuild the engine's position from a persisted record
- resume: continue a run in another process or at another time
- adapt: accept storage backends as adapters behind the port

<!-- field: ownership -->
#### Ownership

- src/checkpoint/

<!-- field: design_decisions -->
## Design decisions

<!-- decision: 1 -->
### 1 - Library with YAML machine and profile

We build a library that consuming programs depend on, configured through machine.yaml and profile.yaml files at configured paths. A consuming program calls `Engine::from_file`, or constructs a Machine in Rust and passes it to `Engine::new`. The YAML files are the sole source of truth for the agent's control flow.

<!-- field: benefits -->
#### Benefits

- machine.yaml records exactly what control flow was used, making runs reproducible
- Consuming programs wire the library into their own harnesses
- No duplicate argument parsing between the library and its consumers

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Standalone CLI only: duplicates configuration concerns, and flag values are not recorded, so runs are not reproducible

<!-- decision: 2 -->
### 2 - Load-time validation before the first transition

Before the first transition, the validator confirms every referenced tool resolves, every emittable signal is handled in every dispatching state, terminal states are reachable, and the initial state is declared, so an unhandled signal is a load-time error caught before any tool runs. Validation consumes a Machine and returns a ValidatedMachine, and the dispatch loop accepts only the latter, so the compiler enforces the ordering rather than a runtime check.

<!-- field: benefits -->
#### Benefits

- A class of runtime errors is eliminated before the model is called even once
- The machine is a checkable artifact in CI
- Reviewers read the transition table and trust it is complete
- Dispatching an unvalidated machine does not compile, so the check cannot be skipped

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Runtime-only validation: silent dead ends reached the first time a tool returns the unexpected
- A boolean validated flag on Machine: the check becomes a convention a caller can forget, and every dispatch path must re-test it

<!-- decision: 3 -->
### 3 - Scoped toolsets per state

Each state declares which tools the model may call in that state. The prompt assembler filters the registry through that declaration and sends only the visible subset to the model, so a tool absent from the manifest is prevented structurally, not by instruction-following.

<!-- field: benefits -->
#### Benefits

- Smaller prompts: tools irrelevant to the current phase never reach the model
- Phase-inappropriate use is prevented structurally, where prompt instructions can be ignored
- Hallucinated tool names are caught by manifest validation before dispatch

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- The full registry in every prompt: wasted decision bandwidth and rising misuse rates

<!-- decision: 4 -->
### 4 - Deterministic outcome classification

The classifier is a pure, inference-free function from execution to convergence type. It reads only the transition trace, counts cycles, detects repetition, and checks the terminal state, with no model, tool, or workspace access.

<!-- field: benefits -->
#### Benefits

- The same execution always yields the same type, so results are cacheable and diffable
- Each type points to a distinct root cause, so teams stop guessing which layer to debug
- Equal pass rates with different distributions reveal quality differences that binary metrics hide

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- LLM-based classification: nondeterministic, expensive, and unnecessary when the trace already encodes the answer

<!-- decision: 5 -->
### 5 - Execution as the unit of audit and resume

Each (state, signal, tool, result) tuple is appended to the execution record. The engine's position reduces to (current state, last signal), so a run can be serialized after any tool completes and resumed in another process. Tool::undo stays on the Tool trait, which existing tools implement, but the rollback walk that consumes undo is not specified in 00.x; a later release may specify it.

<!-- field: benefits -->
#### Benefits

- Runs are replayable and auditable without re-executing tools
- Resume re-enters the loop at the restored position with the full stack
- The receipt on Result carries the data undo will consume once that walk exists, without implying the walk is specified now

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Logs only: reconstructing a run requires re-execution, and resume is impossible

<!-- decision: 6 -->
### 6 - Explicit cancellation over implicit future drop

The engine threads a cancellation token through the dispatch loop and into every tool call that can block; the token type is a construction-time binding (decision 9), which tokio-util's CancellationToken realizes natively. Dropping a future cancels it at the next await point, which is not enough: a tool that has produced a side effect must be recorded in the execution before the run stops, or resume replays it. The dispatcher checks the token between transitions and halts at a recorded boundary.

<!-- field: benefits -->
#### Benefits

- A cancelled run leaves a resumable checkpoint rather than a torn record
- Cancellation propagates into nested engines through boundary tools
- The cancellation point is visible in the signature, so a tool author cannot overlook it

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Relying on future drop alone: cancellation lands wherever the last await happened to be, which may be inside a tool that has already written to the workspace
- A global shutdown flag: invisible in signatures and untestable without process-wide state

<!-- decision: 7 -->
### 7 - Trait objects at the registry, concrete types elsewhere

The registry holds `Box<dyn Tool>`, and the checkpoint and tracer ports arrive as `Box<dyn Trait>`; everywhere else the engine names concrete types. Dynamic dispatch is confined to the three places where the implementation is chosen from configuration at load time and stored in one collection.

<!-- field: benefits -->
#### Benefits

- The tool set is read from YAML, which is exactly the case trait objects exist for
- The rest of the engine keeps monomorphized calls and error messages that name real types
- Test doubles substitute at the three ports without making every signature generic

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Generics throughout: the registry cannot hold a heterogeneous tool set without an enum listing every tool type, which reintroduces the code change per tool that the YAML declaration exists to avoid
- Trait objects throughout: pays dynamic dispatch on every internal call and degrades error messages for no seam anyone uses

<!-- decision: 8 -->
### 8 - Staying on serde_yaml after its author archived it

We keep serde_yaml 0.9.34 as the YAML deserializer. Its author archived the crate, and 0.9.34 is the final release, so the +deprecated suffix in its version is permanent. A review of the serde-compatible alternatives in August 2026 found none that improves on it: serde_norway and serde_yaml_ng are forks of the same source that wrap the same c2rust transliteration of libyaml, and serde_yml carries RUSTSEC-2025-0068. The advisory database holds nothing against the versions we ship: RUSTSEC-2018-0005 reaches serde_yaml 0.8.4 and earlier, and RUSTSEC-2023-0075 reaches unsafe-libyaml 0.2.10 and earlier, while we build against 0.9.34 and 0.2.11. Three conditions reopen the choice: an advisory that reaches a version we ship, a serde-integrated successor with a release history rather than a rename, or a YAML feature the specifications need that 0.9.34 cannot parse. saphyr is the candidate to watch, because it parses YAML in safe Rust with no transpiled C, but it exposes no serde deserializer.

<!-- field: benefits -->
#### Benefits

- No migration is imposed on the parser that reads every machine definition, profile, and specification document
- A crate frozen at its final release cannot deliver a compromised update, which each maintained fork could
- The next reader who notices the +deprecated suffix finds a review with dates and advisory numbers instead of an oversight

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- serde_norway: renames unsafe-libyaml rather than replacing it, and had been quiet for twenty months at the review, so the migration buys a version string without a maintainer
- serde_yaml_ng: depends on the identical unsafe-libyaml crate and had been quiet longer than serde_yaml itself
- serde_yml: RUSTSEC-2025-0068 declares it unsound and unmaintained, trading an archived crate with no advisories for an archived crate with one
- saphyr: the only alternative with a different parser, but not serde-integrated, so it replaces a dependency swap with hand-written deserialization for every document type, a design change rather than a dependency change

<!-- decision: 9 -->
### 9 - Runtime-agnostic core

The engine core names no executor. Library code uses plain async fns and awaits futures; spawning, timeouts, channels, and cancellation tokens come through the engine's construction parameters or are realized in adapters, and tokio and tokio-util appear only in the native binary and native adapters. Decision 6's cancellation contract stands unchanged, but the token type that carries it is a construction-time binding, satisfied by tokio-util natively and by the host's equivalent in a WASM component. The wasmCloud target forces this: a WASM component has no tokio runtime and gets async from the host through WASI interfaces, so a core that calls an executor by name runs on one platform, and the difference surfaces only the day the second target is attempted, as a rewrite.

<!-- field: benefits -->
#### Benefits

- One engine core compiles for native and wasm32 targets, and the platform difference lives in adapters small enough to review
- Specifications state behaviour (spawn, timeout, deliver, cancel) rather than vendor APIs, so they stay testable on both targets
- The executor becomes a construction-time choice, the same seam the checkpoint and tracer ports already use

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- tokio throughout the core: compiles today and welds the engine to the one platform that has tokio, a cost invisible until the WASM build fails wholesale
- A runtime abstraction crate (async-executor, agnostik): adds a dependency to abstract two cases we can name, when a construction parameter does the same with none
- Separate native and WASM engine cores: two implementations of one specification is the divergence problem this project exists to measure, imported into its own codebase

<!-- decision: 10 -->
### 10 - Concurrency as machine constructs

Parallelism is declared in machine.yaml, as parallel states that fan a transition out to concurrent branches and join states that merge them under a declared policy, and interpreted by the engine. Machine authors never touch a thread, a task handle, or a lock; the engine realizes branches however the platform allows, as concurrent tasks natively or host-scheduled work in a component. Synchronization is the join state's declared policy, validated at load time like every other construct, and branch executions are recorded so the audit and resume properties of decision 5 survive fan-out. It is the only concurrency model that works on every target, since WASM components have no threads and wasmCloud scales by instances, not shared memory, and it applies the project's declarative bet to one more dimension. srd016-parallel-machines specifies it, and release 99.1 holds it unscheduled.

<!-- field: benefits -->
#### Benefits

- Concurrency is readable in the YAML and validated before any tool runs, like every transition already is
- The same machine runs on hosts with threads, with an executor, or with neither
- Deterministic outcome classification extends to concurrent runs, because branch results merge at declared points rather than at arbitrary interleavings

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Thread or task primitives in tool code: invisible to the validator, unportable to WASM, and concurrency becomes a property of the implementation instead of the machine
- Instance-level concurrency only, one machine per wasmCloud instance: pushes fan-out into the host application, so the machine no longer describes the agent's control flow

<!-- decision: 11 -->
### 11 - Tool effects through capability ports

Every effectful facility a tool touches, network, filesystem, clock, and process execution, is reached through a port the host binds at engine construction, not through ambient authority. Natively the bindings wrap std, reqwest, or equivalents; in a wasmCloud component they wrap wasi:http, wasi:filesystem, and the host's clock. A tool declaration names the capabilities it needs, and a host that does not grant one fails the tool at load time, not mid-run. WASM makes this mandatory, since a component has only granted interfaces, but it earns its place natively too: a tool whose effects are enumerated in its declaration can be sandboxed, audited, and mocked at the port, and load-time validation extends from signals to capabilities. The REST tools of srd017-declarative-rest-tools reach the network through such a port, a host-bound HTTP capability.

<!-- field: benefits -->
#### Benefits

- The same tool specification runs on both targets; only the port bindings differ
- A machine's full effect surface is readable from its tool declarations before anything runs
- Test doubles bind at the ports, so tool contract tests run without a network or a real filesystem

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- Ambient authority natively, ports only for WASM: the two targets then run different tool code, and the native build stops being evidence about the component build
- Effect enumeration by convention, in documentation only: unverifiable, since the validator cannot reject a tool that reaches past its declaration

<!-- decision: 12 -->
### 12 - Storage port with key-value semantics and versioned serialization

The checkpoint storage contract is get, put, and scan over keys. Version awareness lives in the serialized envelope, not the store: every persisted position and execution carries a schema version, and adapters migrate on read. Any store with ordered key access can be an adapter, wasi:keyvalue in a wasmCloud component and an embedded store or GlueSQL natively, and no adapter is asked for SQL, transactions, or branch history. Narrowing the contract to the least capable target makes the port portable, and versioning in the envelope makes persisted state outlive any one store: a run checkpointed under an old schema restores under a new engine because the envelope announces its version. srd015-state-persistence specifies the adapter.

<!-- field: benefits -->
#### Benefits

- wasi:keyvalue satisfies the contract directly, so the component target needs no storage shim
- Serialized state is portable across adapters, and migrating stores is a copy, not a schema conversion
- Adapters stay small enough to verify, because the contract is three operations rather than a query language

<!-- field: alternatives_rejected -->
#### Alternatives rejected

- SQL as the port contract, with GlueSQL as the interface: couples every adapter to the fattest option, and wasi:keyvalue cannot satisfy it without an embedded SQL engine in the component
- Dolt as the named backend: does not run in a WASM host, and its branch history couples versioning to one database when the envelope can carry the version itself
- Version per store, each adapter defining its own migration: persisted runs stop being portable across adapters, and each backend re-solves the same migration problem

<!-- field: technology_choices -->
## Technology choices

| component | technology | purpose |
| --- | --- | --- |
| language | Rust (edition 2024) | exhaustive sum types for signals and convergence types, ownership against aliasing bugs, and no runtime imposed on a consuming binary |
| async runtime (native) | tokio | the executor of the native binary and native adapters; the core names none (decision 9) |
| cancellation (native) | tokio-util CancellationToken | the native token for explicit cancellation (decision 6), bound at construction (decision 9) |
| WASM host bindings | wasi:http, wasi:keyvalue, wasi:filesystem | the component-target capability ports (decision 11) and storage port (decision 12) |
| serialization | serde with serde_yaml and serde_json | machine, tool declaration, and profile parsing, and execution and receipt encoding for checkpoint adapters (decision 8) |
| error types | thiserror in the library, anyhow in the binary and tests | typed variants callers route on, and a context chain in the binary |
| CLI | clap (derive API) | the machine and profile paths and the --traceparent flag |
| observability | opentelemetry | the span model the tracer port and its NDJSON adapter serialize |
| build system | cargo, with composite gates in the xtask workspace crate | plain cargo builds, tests, lints, and formats; xtask chains gates and audits the docs tree with no tool beyond cargo |
| version control | git | resume and rollback rely on serialized execution records |

<!-- field: project_structure -->
## Project structure

Everything is in this repository, mesh-intelligence/caramel-oxide. It is a cargo workspace: Cargo.toml lists the members, today only xtask, and the caramel-oxide crate joins at release 00.0. .cargo/config.toml holds the alias that makes `cargo xtask` resolve to the xtask crate, and rust-toolchain.toml pins the toolchain, 1.97.1 with rustfmt and clippy, so lints fire identically everywhere.

The crate's layout is specified ahead of its code. src/lib.rs is the crate root, with module declarations, crate-level lints, and public re-exports and no logic, and src/main.rs is the binary entry point, with clap argument parsing, wiring, and the run call. Each component has its module folder: src/engine/, src/machine/, src/registry/, src/validator/, src/dispatcher/ for the dispatcher and the prompt assembler, src/tools/ for the tool and the boundary tool, src/classifier/, src/tracer/, and src/checkpoint/. Integration tests go under tests/, one directory per release, such as tests/rel00_1/, with one file per use case, such as uc001.rs.

xtask/ is the build automation, the audit, test-release, and ci tasks, a workspace binary outside the engine's component graph. docs/ holds the corpus: these Markdown foundation documents and the epics, and beside them the YAML they were filled from with the YAML SRDs, use cases, test suites, interface declarations, and constitutions that docs/SPECIFICATIONS.md lists as not yet converted. .scrum-master/ vendors the program's scrum-master release.

<!-- field: implementation_status -->
## Implementation status

As of 2026-11-24 none of the engine is implemented: every component above is specified and planned, and no src/ folder exists. What builds is the xtask crate. `cargo xtask audit` passes over the YAML corpus, 17 SRDs, 14 use cases, 14 test suites, 9 interfaces, and 15 releases, and `cargo xtask ci` chains formatting, lints, tests, that audit, and a dependency advisory check. Release 00.0, Core Engine and Machine Model, is the first implementation target, delivering the machine, the registry, the validator, and the engine's constructors.

Next is ep001-loom-2-engine, to be agreed, under initiative in004-loom-2-rust. It moves the rest of the corpus to Markdown (R1.2), of which these five foundation documents are the first part; takes the processor and the runtime to Loom 2.0's kinds and statements (R2); and adds a conformance harness over the 2.0 fixtures and a differential runner against declarative-agents' engine (R3). Neither the harness nor the runner is a component yet.

<!-- field: related_documents -->
## Related documents

- docs/VISION.md
- docs/SPECIFICATIONS.md
- docs/road-map.md
- docs/engineering/README.md
- docs/engineering/eng01-loc-estimation-lifecycle.yaml
- docs/constitutions/design.md
- docs/constitutions/interface.yaml
- docs/constitutions/rust-style.yaml
- docs/ARCHITECTURE.yaml
