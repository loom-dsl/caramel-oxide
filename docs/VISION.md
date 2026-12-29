---
id: program-vision
title: caramel-oxide Vision
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: executive_summary -->
## Executive summary

caramel-oxide is a state machine engine for agentic loops, written in Rust. We interpret declarative transition tables, enforce scoped toolsets per state, and record every run as a replayable transition trace. We are not an agent framework, a model host, or a general-purpose workflow engine. We are a fixed engine that turns a YAML machine definition into a runnable, auditable agent loop.

caramel-oxide is the mesh-intelligence program's Rust engine for Loom 2.0 and later. This repository is the sole repository of subsystem srd070-loom-engine and the repository of initiative in004-loom-2-rust in mesh-intelligence/tpm, where the engine is the caramel_oxide component. It was written as agent-machine and renamed loom-engine, then caramel, then caramel-oxide: the program names its engines after invented popcorn flavours, and oxide because the engine is Rust. Today the engine is specified against its own machine format. Loom 2.0, edited in mesh-intelligence/declarative-agents `spec/` until the cutover after 2026-11-27 and held in mesh-intelligence/loom-specification `v2.0/` after it, is its target (ep001-loom-2-engine).

The end-state is a nearly complete declarative agent platform. A machine definition will declare not only control flow but tool construction, where a REST tool is built at load time from an endpoint declaration rather than written as code, and may grow concurrency as parallel branches with named join policies if Loom adopts them; a capability the language does not state is proposed to loom-specification, never settled in the engine. The same engine core runs natively and as a wasmCloud component, so a machine that ran on a developer laptop runs unchanged in a WASM host where capabilities are granted rather than assumed.

We are also an experiment in how such an engine gets built. The specifications in this repository are written to be complete enough that a coding agent produces the implementation from them alone, with no reference to existing source. They came from spindle, a Go engine. In the program the comparison is with declarative-agents' Go engine, which takes the name air-apparent at the cutover: ep001-loom-2-engine R3.2 asks for a differential runner that executes shared machine definitions on both engines and compares their transition sequences.

<!-- field: problem -->
## Problem

Every agent runs the same loop: observe, decide, act, validate. When that loop is written as imperative code, the control flow hides in callbacks and conditionals scattered through the harness. A reviewer cannot trace every path through a loop that branches on every tool outcome, including outcomes from probabilistic tools such as a large language model. When the agent's behaviour needs to change, with a new tool, tighter constraints, or a different routing, the adjustment is a code change that risks breaking unrelated behaviour and must pass through the full development cycle before it reaches production.

Existing agent frameworks approach this piecemeal. Some wrap a model in a script loop but ignore static validation of the control flow. Others model business processes as statecharts but know nothing about agents, model boundaries, or per-phase tool scoping. None combines a declarative transition table, load-time validation of every signal each tool can emit, scoped toolsets per state, and an outcome taxonomy that diagnoses why a run ended the way it did, in a single engine that consumes YAML.

A second problem sits underneath the first. Specification-driven development asserts that specifications are the source of truth and code serves them, but the assertion is rarely tested. Projects write specifications, then write code while looking at earlier code, and the specification quietly becomes a description of what was built rather than an instruction for building it. No one finds out which parts of the specification were load-bearing and which were decoration, because no one ever builds from the specification alone.

<!-- field: what_this_does -->
## What this does

We solve this with a fixed engine that interprets a transition table expressed as data. The machine maps each (state, signal) pair to a next state and a tool to dispatch. The engine loads the machine with the tools its profile declares, and runs the dispatch loop: look up the transition, call the tool, record the result, and loop with the returned signal. The machine never holds logic; the engine never holds domain knowledge.

Before the first transition, the engine validates the machine: every referenced tool resolves among the profile's declared tools, every signal a tool can emit is handled in every state where that tool can be dispatched, terminal states are reachable, and the initial state exists. An unhandled signal is a load-time error caught before the model is called even once, not a silent dead end reached the first time a tool returns the unexpected.

Each tool's phases name the states in which the model may choose it (R-MACH-010, R-TOOL-010). The engine offers the model only the tools of the state that a `$tool` transition leads to, and refuses a reply that names any other (srd024-the-tool-kinds R8), so a tool absent from the manifest is prevented structurally, not by instruction-following. When a run completes, its record is a replayable transition trace, and an engine-local classifier may read Clean, Recovery, Stuck, or Divergent out of its transition patterns; Loom 2.0 states no such taxonomy, so classification stays an analysis of the record, never a conformance claim.

Two capabilities extend the engine toward the declarative end-state. The machine schema may grow parallel states, if loom-specification adopts them: a transition fans out to concurrent branches, each branch runs the same dispatch cycle, and a join state merges them under a declared policy. Concurrency lives in the YAML, validated at load time like every other construct, never in thread primitives, which is what lets the same machine run on hosts that have no threads. And tools stop requiring code: a REST tool declared as endpoint, method, and schema is constructed by the engine at load time and reaches the network through a capability the host grants, so extending an agent's reach is a YAML edit on every platform the engine targets.

The specifications that describe all of this are the deliverable, not a byproduct. Each release is specified end to end, with requirements, a use case, and a test suite, before any Rust is written, and the implementation is produced from those documents. Where a coding agent cannot build a release from its specification, the specification is at fault and gets fixed.

<!-- field: why_we_build_this -->
## Why we build this

Agentic behaviour at scale requires the harness to be adjustable, auditable, and reversible. When control flow is data, the adjustment is a configuration change. When the machine is validated before execution, a class of runtime errors is eliminated. When the execution is a structured record, the run is replayable and classifiable without re-running the agent. caramel-oxide sits at the intersection of state machine theory, agent harness design, and outcome taxonomy, and connects them in one engine that any agent author drives from YAML.

We build it in Rust, from specifications, with a Go engine to compare against, because that combination makes the specification-completeness claim falsifiable. A rewrite in the same language invites copying. A rewrite with no reference implementation has nothing to check the result against. Two engines in different languages, driven by the same machine definitions and compared on their transition sequences, turn a claim about documentation quality into a test that either passes or fails.

The program gives the comparison a language. Loom 2.0 is the program's revision of Loom, with 92 statements, 8 of them retired, and 283 fixtures, and declarative-agents' Go engine is its reference implementation. Taken to 2.0, caramel-oxide gives the revision a second engine, and running the two on shared definitions tests the specification and both engines (in004-loom-2-rust). caramel-oxide targets Loom 2.0 and later, and may become the program's main implementation.

Six risks are known, and each has its answer. The machine declares control flow but not data flow, so tools exchange data through a channel the machine cannot type-check; a builder layer constructs each tool from the previous result, and an analysis pass beyond the machine covers data flow later. Large machines must handle every state-signal combination and grow verbose; signals group, sub-workflows encapsulate in non-terminal tools, and machine skeletons generate from tool declarations. The outcome classifier may be too coarse, with rate limits, outages, and auth failures all reading Divergent; infrastructure errors are recorded before the classifier runs, and subtypes arrive when failure modes demand them. Differential runs may report divergence that reflects language rather than defect, in task scheduling, map iteration order, or number formatting; the engines are compared on the ordered transition sequence and the outcome classification, not on raw trace bytes, and an order the specification does not fix is a specification defect to pin. WASM constraints may surface late and force a core redesign; the architecture states them now, with no threads, no ambient authority, and capabilities granted by the host, and every SRD holds to runtime-agnostic contract language. And the specification-sufficiency claim may be diluted by an implementer who consults the reference engine's source when a specification is unclear; each release records whether it did, and a consultation is a specification defect to repair, not a violation to hide.

<!-- field: success_criteria -->
## Success criteria

- static_validation: A machine that references an unregistered tool, leaves a signal unhandled, or has an unreachable terminal state fails to load before any tool runs, and the engine reports the offending transition and the missing reference.
- scoped_toolsets: A tool not declared in the current state's visible list does not appear in the prompt manifest, and a model call that names it is rejected by manifest validation before dispatch.
- published_results: Each release carries the engine's verdict on every active Loom 2.0 statement and the examples that run on it, in loom-specification's results format (ep002 st003).
- declarative_adjustment: Adding a tool, changing a routing, or tightening a constraint is a YAML edit; no Rust changes when the agent's behaviour changes, unless a new tool type is introduced.
- loom_2_conformance: caramel-oxide refuses every invalid Loom 2.0 declaration the specification's negative fixtures hold, and accepts and runs its positive ones, statement by statement (srd070-loom-engine G1).
- differential_equivalence: Given the same machine definition and the same tool inputs, caramel-oxide and declarative-agents' engine produce the same sequence of (state, tool, signal) transitions for the definitions both accept; a divergence is either a defect in one engine or an ambiguity in the specification that permitted both readings, and both are findings we act on.
- specification_sufficiency: Each release is implemented by a coding agent working from its software requirements, use case, and test suite, without reading spindle's source; a release that cannot be built this way is recorded as a specification gap, and the specification is repaired before the implementation is accepted.
- platform_portability: The engine core compiles for native and wasm32 targets from the same specification, with executor, network, filesystem, storage, and clock confined to adapters behind ports, and a machine that runs natively produces the same transition sequence when the engine runs as a wasmCloud component with equivalent capability grants.

<!-- field: not -->
## Not

- An agent framework. We do not define agent capabilities, tool use policies, or multi-agent communication; caramel-oxide is a fixed engine that interprets a machine, and the machine and its tools are supplied as data.
- A model host. The model is external, reached only through a boundary tool, and swapping it is a configuration change that touches neither the engine nor the other tools.
- A general-purpose workflow engine. We target agentic loops: a dispatch cycle over a closed set of tool signals, with static validation and outcome classification built in.
- A CI/CD pipeline or an orchestration platform. caramel-oxide runs as a library, a native binary, or a wasmCloud component; the WASM host, not this project, owns scheduling, scaling, and orchestration across instances, and release automation stays out of scope.
- A prompt engineering tool. The tools a model is offered come from the profile's declarations and their phases; prompt authoring is the consumer's job.
- A port of spindle's source. The Go engine the specifications came from is not an input to the implementation, and reading it to resolve a specification question defeats the experiment the project exists to run.
- The Loom specification. Loom 2.0 belongs to mesh-intelligence/loom-specification; a gap found here is reported there, not settled here, and the retired 2.0 statements are out of scope.
- A production deployment. Deploying agents in production is what declarative-agents' engine and operator do today, not this subsystem's work.
