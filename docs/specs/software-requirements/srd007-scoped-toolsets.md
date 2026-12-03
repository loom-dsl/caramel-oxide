---
id: srd007-scoped-toolsets
title: Scoped Toolsets (Per-State Tool Visibility, Manifest Filtering, Hallucinated-Tool Rejection)
---

<!-- field: problem -->
## Problem

A word without a model has no manifest, so srd023-the-run leaves this document alone. It keeps its intent, and Loom 2.0 decides the detail (R-MACH-010, R-TOOL-010).

When every registered tool appears in every prompt, the model wastes decision
bandwidth on tools irrelevant to the current phase and is tempted to call
tools that are only appropriate in a later state. Instruction-following cannot
enforce phase boundaries: a model may ignore a prompt instruction and name a
tool that should be invisible. The VISION's second success criterion is that a
tool absent from the current state's visible list neither appears in the
prompt manifest nor is accepted at dispatch.

We need three coupled mechanisms. First, the machine declares which tools each
state may call. Second, the PromptAssembler filters the Registry through that
declaration and emits a structured ToolManifest containing only the visible
subset. Third, a model call that names a tool absent from the manifest is
rejected before dispatch, returning a ToolFailed signal with a
manifest-violation error. The default is backward-compatible: a state that
omits the declaration sees every registered tool. The Validator confirms that
every name in every state's visible list resolves in the Registry, so a
typo is a load-time error, not a silent absence at runtime.

<!-- field: goals -->
## Goals

- G1: Let the machine declare a visible_tools list per state
- G2: Build a filtered ToolManifest from the current state's visible list and the Registry
- G3: Reject model calls that name tools absent from the current manifest before dispatch
- G4: Default to full registry visibility when a state omits visible_tools
- G5: Emit a structured ToolManifest suitable for inclusion in a model prompt
- G6: Validate at load time that every name in every visible_tools list resolves in the Registry

<!-- req: R1 -->
## R1 - Per-State Tool Declaration

<!-- req: R1.1 -->
### R1.1

The Machine (srd001-machine-core R1) must accept an optional visible_tools field on each State, holding a list of tool name strings.

<!-- req: R1.2 -->
### R1.2

A State that omits visible_tools must be treated as declaring no restriction, distinct from a State that declares an empty list, which declares that no tools are visible. The field is modelled as Option<Vec<String>>, so None and Some(empty) carry the two meanings without a companion flag.

<!-- req: R1.3 -->
### R1.3

The State must expose its visible tool names via a visible_tools method returning Option<&[String]>, where None reports that the field was not declared.

<!-- req: R1.4 -->
### R1.4

The machine.yaml schema must allow a visible_tools key on each state entry, parsed alongside the existing state, signal, next, and action fields.

<!-- req: R2 -->
## R2 - PromptAssembler Manifest Filtering

<!-- req: R2.1 -->
### R2.1

The PromptAssembler must query the Machine for the current state's visible_tools (R1.3) and resolve each returned name against the Registry (srd011-registry R1).

<!-- req: R2.2 -->
### R2.2

When visible_tools returns Some list, the PromptAssembler must build a ToolManifest containing only the resolved tools, omitting any name not in the Registry.

<!-- req: R2.3 -->
### R2.3

When visible_tools returns None, the PromptAssembler must build a ToolManifest containing every tool in the Registry (srd011-registry R1.4), preserving Registry name order.

<!-- req: R2.4 -->
### R2.4

When visible_tools returns Some empty list, the PromptAssembler must build an empty ToolManifest so no tools reach the model for that state.

<!-- req: R2.5 -->
### R2.5

The PromptAssembler must use the Registry's visible-tools resolution (srd011-registry R5) to resolve names to Tool implementations, preserving the declared order and skipping unregistered names.

<!-- req: R3 -->
## R3 - Manifest Validation at Dispatch

<!-- req: R3.1 -->
### R3.1

Before the Dispatcher (srd003-async-dispatcher) resolves a tool name through the Registry, the engine must check that the named tool appears in the current state's ToolManifest.

<!-- req: R3.2 -->
### R3.2

A model call that names a tool absent from the current ToolManifest must be rejected before the Registry is consulted, producing a ToolFailed signal (srd002-tool-contract R3) carrying a manifest-violation error.

<!-- req: R3.3 -->
### R3.3

The manifest-violation error must identify the rejected tool name and the current state so the machine can route to a recovery state via the ToolFailed signal. It is a variant of the tool error enum carrying both as fields, not a formatted string a caller would have to parse.

<!-- req: R3.4 -->
### R3.4

Manifest validation runs on every model-emitted tool call, including calls whose names would otherwise resolve in the Registry, so a tool registered but not visible in the current state is still rejected.

<!-- req: R4 -->
## R4 - Default Visibility

<!-- req: R4.1 -->
### R4.1

A State without a declared visible_tools list (R1.2) must yield a ToolManifest containing every registered tool, so existing machines that omit the field behave as before.

<!-- req: R4.2 -->
### R4.2

The default-visibility manifest must reflect the full Registry contents at the time the PromptAssembler runs, not a cached snapshot from a prior state.

<!-- req: R4.3 -->
### R4.3

Default visibility must not alter the Registry name order (srd011-registry R1.4) in the emitted manifest.

<!-- req: R5 -->
## R5 - ToolManifest Structure

<!-- req: R5.1 -->
### R5.1

The ToolManifest must be a struct holding one entry per visible tool, deriving Serialize so it can be rendered into a model prompt.

<!-- req: R5.2 -->
### R5.2

Each manifest entry must include the tool's name (String), description (String), and parameters (Vec<Param> per srd002-tool-contract R4).

<!-- req: R5.3 -->
### R5.3

The ToolManifest must expose its entries via a tools method returning a slice of manifest entries, and a contains(&self, name: &str) -> bool method for use by manifest validation (R3).

<!-- req: R5.4 -->
### R5.4

The ToolManifest must preserve the order of the visible_tools declaration (R2.2) or the Registry name order under default visibility (R2.3).

<!-- req: R6 -->
## R6 - Validator Integration

<!-- req: R6.1 -->
### R6.1

The Validator (srd012-validator) must check that every tool name in every State's declared visible_tools list (R1.2) resolves in the Registry (srd011-registry R1).

<!-- req: R6.2 -->
### R6.2

An unresolved name in a visible_tools list must produce a load-time error identifying the state and the missing tool name.

<!-- req: R6.3 -->
### R6.3

Validation of visible_tools runs alongside tool resolution for transitions (srd012-validator R1), before the first transition, and a failure must block the dispatch loop.

<!-- req: R6.4 -->
### R6.4

A visible_tools list that is not declared (default visibility, R4) is not validated, since it inherits the full Registry and cannot reference a missing name.

<!-- field: non_goals -->
## Non-goals

- We do not define the Machine struct or its loader. That is srd001-machine-core.
- We do not define the Registry or its visible-tools resolution. That is srd011-registry.
- We do not define the Tool trait, Param, or Signal. That is srd002-tool-contract.
- We do not define the dispatch loop or ToolFailed routing. That is srd003-async-dispatcher.
- We do not define the Validator or its other checks. That is srd012-validator.
- We do not define prompt authoring or prompt templating. The ToolManifest is a structured input the consumer's prompt consumes; we do not write prompts.
- We do not scope signals or transitions, only tools. A state sees a subset of tools, not a subset of signals it must handle.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Machine accepts an optional visible_tools list per State modelled as Option<Vec<String>>, distinguishes omitted from empty, and exposes it via a visible_tools method as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

The PromptAssembler builds a filtered ToolManifest from the current state's visible list, falls back to the full Registry when the field is None, and emits an empty manifest when the list is Some and empty as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

A model call naming a tool absent from the current manifest is rejected before Registry resolution with a ToolFailed manifest-violation error variant carrying the tool and state as fields, as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

A State without a declared visible_tools yields a manifest of every registered tool in Registry order, with no caching across states, as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

The ToolManifest is a Serialize struct with name, description, and parameters per entry, exposed via tools and contains methods and preserving declared order as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- ac: AC6 -->
### AC6

The Validator checks every declared visible_tools name resolves in the Registry at load time, reporting the state and missing name on failure and blocking the dispatch loop, with default visibility exempt as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
