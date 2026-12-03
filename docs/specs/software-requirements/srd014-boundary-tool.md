---
id: srd014-boundary-tool
title: Boundary Tool (Recursive Agent Delegation via Sub-Machine)
---

<!-- field: problem -->
## Problem

Replaced by srd024-the-tool-kinds: a child run is R4, and an HTTP call is R5. This document stays as the record of the design of 2025 and early 2026.

The VISION states that the model is external, reached only through a boundary
tool. The tool contract (srd002-tool-contract) treats every tool as one
dispatch returning one signal, but some tools cross into an external actor
that runs an entire execution before answering. Without a named boundary type,
the registry cannot dispatch such tools from a YAML declaration, the tracer
cannot nest the child's spans under the parent's execute_tool span, and the
rollback engine cannot walk the child's execution backward.

We need a BoundaryTool trait that extends Tool with a method to configure the
external target, and a recursive adapter that instantiates a nested Engine
from a machine.yaml path, runs it, and returns the sub-machine's terminal
state as a Signal. The LLM adapter and the human gate adapter are separate
SRDs for later releases; this SRD specifies only the port and the recursive
adapter. Each machine stays flat and independently validatable; hierarchy
emerges from composition, not from nesting inside a machine's transitions.

<!-- field: goals -->
## Goals

- G1: Define a BoundaryTool trait extending Tool with a method to configure the external target
- G2: Define a recursive adapter that runs a sub-machine via a nested Engine and returns its terminal state as a Signal
- G3: Nest the sub-machine's execution record, trace spans, and undo walk under the parent's tool call so audit, trace, and rollback compose

<!-- req: R1 -->
## R1 - Boundary Port

<!-- req: R1.1 -->
### R1.1

The BoundaryTool trait must have Tool (srd002-tool-contract R1) as a supertrait and add a configure_target method accepting a target descriptor and returning Result<(), BoundaryError>.

<!-- req: R1.2 -->
### R1.2

The target descriptor for the recursive adapter must carry a machine_path pointing to the sub-machine's machine.yaml and a profile_path pointing to the sub-machine's profile.yaml, both typed as PathBuf rather than String so a caller cannot pass an arbitrary string where a path is required.

<!-- req: R1.3 -->
### R1.3

The BoundaryTool trait must declare reversibility per srd002-tool-contract R5; a recursive boundary tool declares Reversible when its sub-machine's tools are all Reversible or NoOp, otherwise Irreversible.

<!-- req: R1.4 -->
### R1.4

The BoundaryTool trait must declare its emittable signals as the set of signals the configured target can produce, so the Validator (srd012-validator) can check coverage at load time.

<!-- req: R1.5 -->
### R1.5

A BoundaryTool with no configured target must fail configure_target with an error identifying the missing target descriptor.

<!-- req: R1.6 -->
### R1.6

A recursive boundary tool must hold its nested Engine behind a Box. The tool is registered in a Registry that the Engine owns, so a tool holding an Engine by value would make the type recursive and infinitely sized.

<!-- req: R2 -->
## R2 - Recursive Adapter

<!-- req: R2.1 -->
### R2.1

The recursive adapter must implement BoundaryTool and, on execute, instantiate a nested Engine via Engine::from_file (srd010-engine R3) using the configured machine_path and profile_path.

<!-- req: R2.2 -->
### R2.2

The recursive adapter must call Engine::run (srd010-engine R6) on the nested Engine and receive its execution record or error.

<!-- req: R2.3 -->
### R2.3

The recursive adapter must map the nested Engine's terminal state to a Signal and return it as the boundary tool's signal, as specified in R3.

<!-- req: R2.4 -->
### R2.4

The recursive adapter must return a Result (srd002-tool-contract R2) whose output holds the nested execution record and whose error field reflects any nested run error.

<!-- req: R2.5 -->
### R2.5

The recursive adapter must enforce a step budget on the nested run; when the nested Engine exhausts its budget, the adapter maps BudgetExceeded to the BoundaryFailed signal.

<!-- req: R2.6 -->
### R2.6

The recursive adapter must construct the nested Engine with its own Registry (srd011-registry) loaded from the sub-machine's profile, so the parent's registry and the child's registry do not share tools.

<!-- req: R2.7 -->
### R2.7

The recursive adapter must forward the cancellation token it receives (srd002-tool-contract R1.1) into the nested Engine's run call, so cancelling the parent cancels the child at the child's own recorded boundary rather than abandoning it mid-tool.

<!-- req: R3 -->
## R3 - Signal Mapping

<!-- req: R3.1 -->
### R3.1

The recursive adapter must map the sub-machine's terminal state name to a Signal via a configurable mapping declared in the tool's YAML (for example, terminal state "Succeeded" becomes signal "BoundaryDone" and "Failed" becomes "BoundaryFailed").

<!-- req: R3.2 -->
### R3.2

The mapping must declare one entry per terminal state of the sub-machine; an unmapped terminal state produces a BoundaryFailed signal with an unmapped-terminal error at run time.

<!-- req: R3.3 -->
### R3.3

BoundaryDone and BoundaryFailed must be the default signal names; the YAML mapping may override them with custom signal names that the parent machine handles.

<!-- req: R3.4 -->
### R3.4

When the nested run returns an error, the adapter must emit BoundaryFailed with the error recorded in the Result error field regardless of the terminal state mapping.

<!-- req: R4 -->
## R4 - Parameter Passing

<!-- req: R4.1 -->
### R4.1

The parent tool's result output must be passed as input parameters to the sub-machine's initial dispatch via the builder (srd013-data-flow R1).

<!-- req: R4.2 -->
### R4.2

The boundary tool's execute must accept a map of named parameters and forward them as the initial parameters to the nested Engine's first dispatch.

<!-- req: R4.3 -->
### R4.3

Parameters not consumed by the sub-machine's initial tool must be ignored; missing parameters the sub-machine requires must produce a BoundaryFailed signal with a missing-parameter error.

<!-- req: R5 -->
## R5 - Execution Record Nesting

<!-- req: R5.1 -->
### R5.1

The sub-machine's execution record must be stored in the parent's Result metadata under a "nested_execution" key so the full trace is available for rollback and audit.

<!-- req: R5.2 -->
### R5.2

The nested execution record must be the complete list of (state, signal, tool, result) entries returned by the nested Engine's run.

<!-- req: R5.3 -->
### R5.3

The parent's execution record must show the boundary tool as a single entry whose metadata references the nested execution, preserving the flat parent trace while keeping the nested detail retrievable.

<!-- req: R5.4 -->
### R5.4

The metadata map holds strings (srd002-tool-contract R2.4), so the nested execution must be stored as its JSON serialization. The engine's checkpoint wire format excludes metadata (srd009-checkpoint-port R1.10), so a boundary tool that needs the nested record to survive a checkpoint must also place it in its receipt.

<!-- req: R6 -->
## R6 - Tracer Nesting

<!-- req: R6.1 -->
### R6.1

The sub-machine's trace spans must be children of the parent's execute_tool span (srd005-otel-trace-instrumentation R3, R6), producing a nested span hierarchy.

<!-- req: R6.2 -->
### R6.2

The recursive adapter must pass the parent's Tracer into the nested Engine so the nested run's spans attach to the parent's execute_tool span. The Tracer is a trait object shared by reference-counted handle, since both engines hold it at once.

<!-- req: R6.3 -->
### R6.3

The nested run's root span (agent.run per srd005-otel-trace-instrumentation R6.1) must be a child of the parent's execute_tool span, not a sibling, so a trace visualization shows the nested run inside the parent tool call. The parent's span context is passed explicitly per srd005-otel-trace-instrumentation R6.5.

<!-- req: R6.4 -->
### R6.4

The nested run's step_index sequence must restart at zero within the nested execution so the nested trace and nested execution record join on the same step IDs.

<!-- req: R7 -->
## R7 - Undo

<!-- req: R7.1 -->
### R7.1

The boundary tool's undo must walk the sub-machine's execution record backward, calling undo on each sub-tool with its recorded result, delegating rollback to the sub-machine's rollback walk.

<!-- req: R7.2 -->
### R7.2

When the sub-machine's declared reversibility is NoOp, undo must return Ok(()) without walking the nested execution.

<!-- req: R7.3 -->
### R7.3

When the sub-machine's declared reversibility is Irreversible, undo must return an error identifying the irreversible sub-tool and skip remaining nested undo calls.

<!-- req: R7.4 -->
### R7.4

When a nested tool's undo returns an error, the boundary tool's undo must record the error in the Result metadata and continue walking the remaining nested tools so compensation is best-effort.

<!-- req: R8 -->
## R8 - YAML Declaration

<!-- req: R8.1 -->
### R8.1

Boundary tools must be declared in tool YAML with type: boundary per srd011-registry R2.1, so the registry's boundary factory (srd011-registry R3.4) constructs them.

<!-- req: R8.2 -->
### R8.2

The ToolDef for a boundary tool must include a machine_path field (string, required) pointing to the sub-machine's machine.yaml.

<!-- req: R8.3 -->
### R8.3

The ToolDef for a boundary tool must include a profile_path field (string, required) pointing to the sub-machine's profile.yaml.

<!-- req: R8.4 -->
### R8.4

The ToolDef for a boundary tool must include a signal_map field (map of terminal state name to Signal, required) used by the recursive adapter per R3.

<!-- req: R8.5 -->
### R8.5

The ToolDef for a boundary tool must include emits (list of Signal) listing every signal the signal_map can produce, so load-time validation (srd012-validator) checks the parent machine handles them.

<!-- req: R8.6 -->
### R8.6

The ToolDef for a boundary tool must include reversibility (no-op, reversible, or irreversible) per srd002-tool-contract R5, reflecting the sub-machine's overall reversibility.

<!-- field: non_goals -->
## Non-goals

- We do not implement the LLM adapter (invoke_llm). That is a separate SRD for a later release.
- We do not implement the human gate adapter (serve_ui). That is a separate SRD for a later release.
- We do not implement subprocess child delegation. That is a separate SRD for a later release.
- We do not define the Engine, Registry, or Validator. Those are srd010-engine, srd011-registry, and srd012-validator.
- We do not define the Tracer port or adapters. That is srd005-otel-trace-instrumentation.
- We do not define the Tool trait, Result, or Signal types. Those are srd002-tool-contract and srd001-machine-core.
- We do not implement peer-to-peer agent negotiation. Composition flows parent-to-child only.
- We do not specify the engine's rollback walk that would consume R7. R7 defines the boundary tool's own undo; the walk that calls it is deferred per srd009-checkpoint-port non-goals.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The BoundaryTool trait has Tool as a supertrait and adds configure_target accepting a target descriptor with PathBuf machine_path and profile_path, declares reversibility and emittable signals, and holds its nested Engine behind a Box as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)

<!-- ac: AC2 -->
### AC2

The recursive adapter instantiates a nested Engine via Engine::from_file, calls run, maps the terminal state to a Signal, enforces a step budget, uses its own Registry, and forwards the cancellation token as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)
- [R2.7](#r27)

<!-- ac: AC3 -->
### AC3

Terminal state names map to Signals via a configurable YAML mapping with BoundaryDone and BoundaryFailed defaults, unmapped terminals and nested errors produce BoundaryFailed as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

The parent tool's result output is forwarded as initial parameters to the sub-machine's first dispatch, with unused parameters ignored and missing required parameters producing BoundaryFailed as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

The sub-machine's execution record is stored in the parent's metadata under nested_execution as a JSON string, the parent's trace shows the boundary tool as a single entry, and a record needing to survive a checkpoint is also placed in the receipt, as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- ac: AC6 -->
### AC6

The sub-machine's trace spans are children of the parent's execute_tool span via a shared reference-counted Tracer with the parent span context passed explicitly, the nested root span is a child not a sibling, and the nested step_index restarts at zero as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)

<!-- ac: AC7 -->
### AC7

undo walks the nested execution backward calling undo on each sub-tool, returns Ok for NoOp, errors for Irreversible, and best-effort continues on nested undo errors as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)

<!-- ac: AC8 -->
### AC8

Boundary tools are declared in tool YAML with type: boundary, machine_path, profile_path, signal_map, emits, and reversibility fields as specified in R8

<!-- field: traces -->
#### Traces

- [R8.1](#r81)
- [R8.2](#r82)
- [R8.3](#r83)
- [R8.4](#r84)
- [R8.5](#r85)
- [R8.6](#r86)
