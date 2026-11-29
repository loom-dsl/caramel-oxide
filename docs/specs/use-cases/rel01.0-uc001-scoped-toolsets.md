---
id: rel01.0-uc001-scoped-toolsets
title: Scoped Toolsets (Per-State Visibility, Manifest Filtering, Hallucinated-Tool Rejection)
test_suite: test-rel01.0-scoped-toolsets
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: summary -->
## Summary

The machine declares a visible_tools list per state. The PromptAssembler
queries the current state's visible list, resolves each name against the
Registry, and builds a filtered ToolManifest containing only the visible
subset. A model call naming a tool absent from the current manifest is
rejected before the Registry is consulted, producing a ToolFailed signal
with a manifest-violation error. A state that omits visible_tools sees
the full Registry (backward-compatible default). The Validator confirms
every declared visible_tools name resolves at load time. This use case
exercises declaration, filtering, rejection, default visibility, and
load-time validation end-to-end.

<!-- field: actor -->
## Actor

Developer scoping tool visibility per state to keep prompts small and prevent phase-inappropriate tool use

<!-- field: trigger -->
## Trigger

Running a machine whose states declare visible_tools and observing the PromptAssembler filter the manifest and the dispatcher reject a hallucinated tool name

<!-- field: flow -->
## Flow

- F1: Author a machine.yaml whose states declare visible_tools lists naming a subset of registered tools
- F2: Load the machine and profile; the Validator checks every declared visible_tools name resolves in the Registry at load time
- F3: On an unresolved name, the Validator reports the state and missing tool name and blocks the dispatch loop
- F4: Enter a state that declares visible_tools; the PromptAssembler reads the declared list and resolves each name against the Registry
- F5: The PromptAssembler builds a ToolManifest containing only the resolved visible tools, preserving declared order
- F6: A model call names a tool that appears in the Registry but is absent from the current state's manifest
- F7: The dispatcher checks the named tool against the manifest before consulting the Registry and rejects it
- F8: The rejection produces a ToolFailed signal carrying a manifest-violation error identifying the rejected tool name and the current state
- F9: The machine routes the ToolFailed signal to a recovery state per its transition table
- F10: Enter a state that omits visible_tools; the PromptAssembler builds a manifest of every registered tool in Registry order (default visibility)

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Per-state tool declaration: the Machine accepts an optional visible_tools list per State as Option<Vec<String>>, distinguishing omitted from empty (srd007-scoped-toolsets R1) |  |
| T2 | PromptAssembler manifest filtering: the PromptAssembler builds a filtered ToolManifest from the current state's visible list, falls back to the full Registry when the field is None, and emits an empty manifest when the list is Some and empty (srd007-scoped-toolsets R2) |  |
| T3 | Manifest validation at dispatch: a model call naming a tool absent from the current manifest is rejected before Registry resolution with a ToolFailed manifest-violation error carrying the tool and state as fields (srd007-scoped-toolsets R3) |  |
| T4 | Default visibility: a State without a declared visible_tools yields a manifest of every registered tool in Registry order, with no caching across states (srd007-scoped-toolsets R4) |  |
| T5 | ToolManifest structure: the ToolManifest holds one entry per visible tool with name, description, and parameters, exposed via tools and contains and preserving declared order (srd007-scoped-toolsets R5) |  |
| T6 | Validator integration: the Validator checks every declared visible_tools name resolves in the Registry at load time, reporting the state and missing name on failure and blocking the dispatch loop (srd007-scoped-toolsets R6) |  |
| T7 | Registry name order: the Registry's names method returns a deterministic order, which the default-visibility manifest preserves (srd011-registry R1.4) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The Machine accepts an optional visible_tools list per State as Option<Vec<String>>, distinguishing an omitted field from a declared empty list without a companion flag

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC1](../software-requirements/srd007-scoped-toolsets.md#ac1)

<!-- sc: S2 -->
### S2

The PromptAssembler builds a filtered ToolManifest from the current state's visible list, falls back to the full Registry when the field is None, and emits an empty manifest when the list is Some and empty

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC2](../software-requirements/srd007-scoped-toolsets.md#ac2)

<!-- sc: S3 -->
### S3

A model call naming a tool absent from the current manifest is rejected before Registry resolution with a ToolFailed manifest-violation error identifying the tool name and current state

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC3](../software-requirements/srd007-scoped-toolsets.md#ac3)

<!-- sc: S4 -->
### S4

A State without a declared visible_tools yields a manifest of every registered tool in Registry order, with no caching across states

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC4](../software-requirements/srd007-scoped-toolsets.md#ac4)
- [srd011-registry](../software-requirements/srd011-registry.md) [AC1](../software-requirements/srd011-registry.md#ac1)

<!-- sc: S5 -->
### S5

The ToolManifest holds one entry per visible tool with name, description, and parameters, exposed via tools and contains and preserving declared order

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC5](../software-requirements/srd007-scoped-toolsets.md#ac5)

<!-- sc: S6 -->
### S6

The Validator checks every declared visible_tools name resolves in the Registry at load time, reports the state and missing name on failure, and blocks the dispatch loop, with default visibility exempt

<!-- field: traces -->
#### Traces

- [srd007-scoped-toolsets](../software-requirements/srd007-scoped-toolsets.md) [AC6](../software-requirements/srd007-scoped-toolsets.md#ac6)

<!-- field: out_of_scope -->
## Out of scope

- Prompt authoring or prompt templating (the ToolManifest is a structured input the consumer's prompt consumes; we do not write prompts)
- Scoping signals or transitions, only tools (a state sees a subset of tools, not a subset of signals it must handle)
- The Registry, Tool trait, dispatch loop, and Validator beyond the visible_tools integration those SRDs define
