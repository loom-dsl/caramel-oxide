---
id: srd010-engine
title: Engine Composition Root
---

<!-- field: problem -->
## Problem

Replaced by srd018-the-verdict for what is checked before a run and by srd023-the-run for the run itself. The composition root this document states is the command and the host (docs/ARCHITECTURE.md). This document stays as the record of the design of 2025 and early 2026.

The engine has six runtime concerns — loading the machine, resolving tools,
validating the machine at load time, dispatching tools asynchronously,
tracing execution, and checkpointing state. Each is a separate struct with
its own dependencies. Without a composition root, consuming programs would
construct each struct manually, wire dependencies by hand, and repeat the
boilerplate in every integration.

We need an Engine struct that holds the Machine and Registry, constructs all
runtime objects in its constructors, and exposes them through accessors.
Consuming programs call Engine::new(machine, registry) or
Engine::from_file(machine_path, profile_path) and interact with the runtime
through those accessors. The Engine is the single entry point; no global
state, no hidden wiring.

<!-- field: goals -->
## Goals

- G1: Define the Engine struct as the composition root holding Machine, Registry, and runtime objects
- G2: Provide Engine::new(machine, registry) wiring all runtime objects through its own construction
- G3: Provide Engine::from_file(machine_path, profile_path) reading YAML and calling new
- G4: Expose runtime objects through accessors for consuming programs
- G5: Provide Engine::run as the dispatch loop entry point returning the execution record

<!-- req: R1 -->
## R1 - Engine Struct

<!-- req: R1.1 -->
### R1.1

The Engine struct must own a ValidatedMachine (produced by the Validator per srd012-validator R6.5 from a Machine per srd001-machine-core) and a Registry.

<!-- req: R1.2 -->
### R1.2

The Engine struct must hold a Validator, a Dispatcher, a Tracer, and a Checkpoint. The Tracer and Checkpoint are trait objects per docs/ARCHITECTURE.yaml design decision 7.

<!-- req: R1.3 -->
### R1.3

The Engine struct must expose the loaded machine via a machine accessor returning a shared reference.

<!-- req: R1.4 -->
### R1.4

The Engine struct must expose the Registry via a registry accessor returning a shared reference.

<!-- req: R2 -->
## R2 - new Constructor

<!-- req: R2.1 -->
### R2.1

The Engine::new associated function must accept a Machine and a Registry and return Result<Engine, EngineError>. It returns a Result rather than an Engine because it runs validation (srd012-validator) before the Engine exists.

<!-- req: R2.2 -->
### R2.2

new must construct the Validator, Dispatcher, Tracer, and Checkpoint, passing the machine, registry, and other dependencies into each constructor.

<!-- req: R2.3 -->
### R2.3

new must create a NoopTracer by default when no tracer is supplied, and a NoopCheckpoint by default when no checkpoint is supplied per srd009-checkpoint-port R7.3.

<!-- req: R2.4 -->
### R2.4

new must not use global state; all dependencies are passed explicitly.

<!-- req: R2.5 -->
### R2.5

new must run the Validator and store the resulting ValidatedMachine. An Engine whose validation failed must not exist, so a caller holding an Engine holds a validated one and the dispatch loop needs no runtime re-check.

<!-- req: R3 -->
## R3 - from_file Constructor

<!-- req: R3.1 -->
### R3.1

The Engine::from_file associated function must accept a machine file path and a profile file path and return Result<Engine, EngineError>.

<!-- req: R3.2 -->
### R3.2

from_file must call Machine::from_path (srd001-machine-core R5) to read the machine YAML.

<!-- req: R3.3 -->
### R3.3

from_file must read the profile YAML to obtain registry and tracer configuration.

<!-- req: R3.4 -->
### R3.4

from_file must construct the Registry from the profile and call Engine::new(machine, registry).

<!-- req: R3.5 -->
### R3.5

from_file must return an error variant if the machine file or profile file cannot be read, distinguishable from a validation failure so a caller can tell a missing file from a malformed machine.

<!-- req: R4 -->
## R4 - Dependency Wiring

<!-- req: R4.1 -->
### R4.1

Each runtime object must receive its dependencies at construction time, not through setters or global state.

<!-- req: R4.2 -->
### R4.2

The Validator must receive the Machine and Registry at construction.

<!-- req: R4.3 -->
### R4.3

The Dispatcher must receive the ValidatedMachine, Registry, Tracer, a result channel, and the engine's cancellation token at construction, per srd003-async-dispatcher R1.5 and R8.1.

<!-- req: R4.4 -->
### R4.4

The Tracer must be constructed before the Dispatcher since the Dispatcher depends on it.

<!-- req: R4.5 -->
### R4.5

The Checkpoint must be constructed before the Dispatcher, since the engine calls save inside the dispatch loop per srd009-checkpoint-port R2.1. The reference implementation passed the Dispatcher into the Checkpoint, which would make the two mutually dependent; the dependency runs one way, from the dispatch loop to the port.

<!-- req: R5 -->
## R5 - Runtime Object Access

<!-- req: R5.1 -->
### R5.1

The Engine must expose the Validator, Dispatcher, Tracer, and Checkpoint through accessor methods returning shared references.

<!-- req: R5.2 -->
### R5.2

Consuming programs access runtime objects through those accessors. Public fields are not used, because the constructor establishes invariants — a wired Dispatcher, a validated machine — that a caller could otherwise break by assigning a field directly.

<!-- req: R5.3 -->
### R5.3

The Engine must not expose internal state that consumers do not need; the result channel stays private to the Dispatcher.

<!-- req: R6 -->
## R6 - Run Entry Point

<!-- req: R6.1 -->
### R6.1

The Engine must provide an async run method that enters the dispatch loop from the machine's initial state and accepts a cancellation token per srd003-async-dispatcher R8.1, the token type being the construction-time binding of ARCHITECTURE design decision 9.

<!-- req: R6.2 -->
### R6.2

run must return Result<Execution, EngineError>, where Execution is the list of (state, signal, tool, result) entries from srd009-checkpoint-port R1.4.

<!-- req: R6.3 -->
### R6.3

run must start the Tracer's root run span before entering the dispatch loop and end it on return, including on the error and cancellation paths.

<!-- req: R6.4 -->
### R6.4

run must flush the Tracer before returning so no buffered span is lost. The flush must run on every exit path; a tracer flushed only on the success path loses exactly the spans that explain a failure.

<!-- req: R6.5 -->
### R6.5

run must halt when the machine reaches a terminal state, the step budget is exceeded, or the cancellation token fires.

<!-- field: non_goals -->
## Non-goals

- We do not define the Machine struct or its loader. That is srd001-machine-core.
- We do not define the Tool trait or Result. That is srd002-tool-contract.
- We do not define the async dispatch loop. That is srd003-async-dispatcher.
- We do not define the Tracer port or adapters. That is srd005-otel-trace-instrumentation.
- We do not define checkpoint serialization. That is srd009-checkpoint-port.
- We do not define the Registry or tool name resolution. That is srd011-registry.
- We do not define the validation rules themselves. That is srd012-validator.
- We do not define CLI argument parsing. That is a separate concern handled with clap in the binary, per docs/constitutions/rust-style.yaml.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Engine struct owns a ValidatedMachine and Registry and holds Validator, Dispatcher, Tracer, and Checkpoint with machine and registry accessors as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

Engine::new wires all runtime objects with a default NoopTracer and NoopCheckpoint, uses no global state, and runs validation so an unvalidated Engine cannot exist, as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

Engine::from_file reads machine and profile YAML, constructs the Registry, calls new, and distinguishes a file-read failure from a validation failure as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- ac: AC4 -->
### AC4

Each runtime object receives dependencies at construction with no setters or global state, and the Checkpoint does not depend on the Dispatcher, as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)

<!-- ac: AC5 -->
### AC5

Runtime objects are reached through accessor methods rather than public fields, and internal state stays private, as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)

<!-- ac: AC6 -->
### AC6

Engine::run is async, takes a cancellation token, starts and ends the root span on every exit path, flushes the tracer on every exit path, and returns the execution record as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)
