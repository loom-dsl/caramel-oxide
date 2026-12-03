---
id: srd002-tool-contract
title: Tool Trait
---

<!-- field: problem -->
## Problem

Replaced by srd024-the-tool-kinds, which states each kind of tool from Loom 2.0's declarations, and by srd023-the-run, which states the step a tool leaves. A tool is a declaration and not a Rust type, and the engine hands the host an effect (docs/ARCHITECTURE.md decision 1). Undo and receipts have no replacement yet, and no word without a model needs them. This document stays as the record of the design of 2025 and early 2026.

An agent's capability is bounded by its tool set. A model can reason about
any task it can express in language, but it can act only through the tools
the harness provides. When tools are defined as function signatures with
docstrings, neither the machine nor the rollback engine can know how a tool
changes the world, whether that change can be undone, or how it fails
mid-execution. The model infers all of this from experience, and infers
differently across contexts, sessions, and model versions.

We need a typed tool contract where each tool declares its emittable
signals, its parameters, its side effects, and its reversibility. The
machine validates at load time that every signal a tool can emit is handled
in every dispatching state. The rollback engine calls undo with the recorded
result to reverse the tool's effect. Without the contract, static validation
is impossible and rollback is guesswork.

<!-- field: goals -->
## Goals

- G1: Define a Tool trait that every tool implements (execute, undo, emits, parameters, name, reversibility)
- G2: Define a Result struct that captures tool output for rollback and replay
- G3: Define standard signals (ToolDone, ToolFailed) that tools emit
- G4: Define a Param type for declaring tool parameters with name, type, and required flag
- G5: Support reversibility declarations so the rollback engine knows whether undo is a no-op or a real reversal

<!-- req: R1 -->
## R1 - Tool Trait

<!-- req: R1.1 -->
### R1.1

The Tool trait must declare an async execute method accepting a map of named parameters and a cancellation token, returning Result<(Result, Signal), ToolError>.

<!-- req: R1.2 -->
### R1.2

The Tool trait must declare an async undo method accepting a Result and returning Result<(), ToolError>.

<!-- req: R1.3 -->
### R1.3

The Tool trait must declare an emits method returning a slice of Signals the tool can emit.

<!-- req: R1.4 -->
### R1.4

The Tool trait must declare a parameters method returning a slice of Param values describing the tool's input parameters.

<!-- req: R1.5 -->
### R1.5

The Tool trait must declare a name method returning the tool's symbolic name as a string slice.

<!-- req: R1.6 -->
### R1.6

The Tool trait must declare a reversibility method returning the tool's reversibility declaration per R5.

<!-- req: R1.7 -->
### R1.7

The Tool trait must be object-safe so the Registry can hold implementations as trait objects per srd011-registry R1.

<!-- req: R2 -->
## R2 - Result Struct

<!-- req: R2.1 -->
### R2.1

The Result struct must hold a tool_name (String) identifying which tool produced the result.

<!-- req: R2.2 -->
### R2.2

The Result struct must hold an output (serde_json::Value) carrying the tool's return value for replay and inspection. A dynamically typed JSON value replaces the reference implementation's empty interface, because the field must survive serialization through the checkpoint port.

<!-- req: R2.3 -->
### R2.3

The Result struct must hold an error (Option<String>) capturing the display form of any error the tool encountered during execute. The field holds a string rather than an error value because Result is serialized by the checkpoint adapters and no error trait object is serializable; the typed error is returned separately through the execute signature per R1.1.

<!-- req: R2.4 -->
### R2.4

The Result struct must hold a metadata (HashMap<String, String>) for tool-specific rollback context (e.g., prior file content for tools with reversible side effects).

<!-- req: R2.5 -->
### R2.5

The Result struct must hold a receipt (String) carrying a JSON-encoded rollback context the tool owns. Read-only tools return an empty receipt; stateful tools that will support undo encode whatever they need to reverse their effect (prior file content, written paths, exec command, env diffs). The engine treats the receipt as an opaque string it persists through the checkpoint adapter but never interprets; each tool defines its own receipt schema and parses the string into its own type inside its undo method when undo is implemented in a later release. This requirement defines the field and the ownership contract only; it does not define undo semantics, reversibility enforcement, or the rollback walk.

<!-- req: R2.6 -->
### R2.6

The Result struct must derive Serialize and Deserialize so the checkpoint port can persist and restore it per srd009-checkpoint-port.

<!-- req: R3 -->
## R3 - Standard Signal Constants

<!-- req: R3.1 -->
### R3.1

The Signal type is defined in srd001-machine-core R4 as a String newtype representing a typed tool outcome. This SRD references that definition and does not redefine the type.

<!-- req: R3.2 -->
### R3.2

Two standard signals must be defined: SIGNAL_TOOL_DONE and SIGNAL_TOOL_FAILED, as constants or associated functions producing the corresponding Signal values.

<!-- req: R3.3 -->
### R3.3

SIGNAL_TOOL_DONE indicates the tool completed successfully.

<!-- req: R3.4 -->
### R3.4

SIGNAL_TOOL_FAILED indicates the tool encountered an error and could not complete.

<!-- req: R4 -->
## R4 - Param Type

<!-- req: R4.1 -->
### R4.1

The Param struct must hold a name (String), a type_name (String), and a required (bool) flag. The field is named type_name because `type` is a Rust keyword; the YAML key stays `type` through a serde rename.

<!-- req: R4.2 -->
### R4.2

The type_name field must use language-agnostic type names (string, integer, bool, array, object).

<!-- req: R4.3 -->
### R4.3

The required flag indicates whether the parameter must be provided to execute; when false, the parameter is optional.

<!-- req: R5 -->
## R5 - Reversibility Declarations

<!-- req: R5.1 -->
### R5.1

Each tool must declare its reversibility as a Reversibility enum with exactly three variants: Reversible, NoOp, and Irreversible.

<!-- req: R5.2 -->
### R5.2

Read-only tools declare Reversibility::NoOp because undo has nothing to reverse.

<!-- req: R5.3 -->
### R5.3

Tools that modify state and can undo their changes declare Reversibility::Reversible.

<!-- req: R5.4 -->
### R5.4

Tools that modify state but cannot undo their changes declare Reversibility::Irreversible.

<!-- req: R5.5 -->
### R5.5

The reversibility declaration is advisory for the rollback engine; the engine calls undo regardless and relies on the tool's implementation to act correctly.

<!-- req: R5.6 -->
### R5.6

The receipt field on Result (R2.5) is the data undo consumes when undo is implemented in a later release. This SRD does not define undo semantics, the rollback walk, or reversibility enforcement; those arrive in a later release that specifies the engine's rollback walk over the recorded Execution.

<!-- field: non_goals -->
## Non-goals

- We do not implement the tool registry or tool name resolution. That is the Registry's responsibility (srd011-registry).
- We do not implement the dispatch loop that calls execute. That is the Dispatcher's responsibility (srd003-async-dispatcher).
- We do not implement specific tools (read, write, edit, find, list, exec). Those are srd004-exec-tool and srd006-file-tools.
- We do not implement scoped toolsets, per-state tool visibility, or prompt assembly. That is srd007-scoped-toolsets.
- We do not implement the model adapter or boundary tools (invoke_llm). That is srd014-boundary-tool.
- We do not implement non-terminal tools that run sub-machines. That is the recursive delegation adapter in srd014-boundary-tool.
- We do not define undo semantics, the rollback walk, or reversibility enforcement. Those arrive in a later release that specifies the engine's rollback walk over the recorded Execution calling Tool::undo on each recorded Result. The receipt field (R2.5) defines only the data the tool will consume; the walk that consumes it is not specified here.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Tool trait declares execute, undo, emits, parameters, name, and reversibility methods and is object-safe as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)

<!-- ac: AC2 -->
### AC2

The Result struct holds tool_name, output, error, metadata, and receipt for rollback and replay, and derives Serialize and Deserialize, as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.6](#r26)

<!-- ac: AC3 -->
### AC3

Standard signal constants SIGNAL_TOOL_DONE and SIGNAL_TOOL_FAILED are defined, referencing the Signal type from srd001-machine-core R4 as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

The Param struct holds name, type_name, and required with language-agnostic type names and a serde rename keeping the YAML key `type`, as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

Each tool declares reversibility through the Reversibility enum as NoOp, Reversible, or Irreversible as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)
- [R5.6](#r56)

<!-- ac: AC6 -->
### AC6

The Result struct includes a receipt String field holding a JSON-encoded rollback context the engine treats as opaque (it persists the string but never interprets it), and each tool that will support undo defines its own receipt schema as specified in R2.5

<!-- field: traces -->
#### Traces

- [R2.5](#r25)
