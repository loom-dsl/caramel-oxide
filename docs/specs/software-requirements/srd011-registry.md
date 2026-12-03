---
id: srd011-registry
title: Registry (Tool Name Resolution, YAML Declarations, Factory)
---

<!-- field: problem -->
## Problem

Replaced by srd018-the-verdict: the check component resolves each tool a machine names, and the engine gets only a checked machine (docs/ARCHITECTURE.md decision 3). This document stays as the record of the design of 2025 and early 2026.

The machine references tools by symbolic name, but it does not know how to
construct them. Without a registry, each consuming program would build tools
by hand, wire them into a lookup table, and repeat the boilerplate in every
integration. Adding a new CLI tool would mean writing Rust code to construct
it and register it.

We need a Registry that holds every registered tool, resolves tool names to
implementations at load time, and constructs tools from YAML declarations via
type-specific factories. Adding a CLI tool becomes a YAML declaration, not a
code change. The Registry also serves visibility queries for scoped toolsets
and rejects duplicate registrations at load time.

<!-- field: goals -->
## Goals

- G1: Hold registered tools by name and provide register and resolve methods
- G2: Accept YAML tool declarations with a typed ToolDef schema
- G3: Dispatch each ToolDef to a type-specific factory (exec, boundary, builtin)
- G4: Resolve all tool names in the machine against the Registry before the first transition
- G5: Support visibility queries listing tools visible in a given state
- G6: Reject duplicate registrations at load time

<!-- req: R1 -->
## R1 - Registry Struct

<!-- req: R1.1 -->
### R1.1

The Registry struct must hold a HashMap of tool names to Box<dyn Tool> values (srd002-tool-contract R1). Trait objects rather than a generic parameter, because the tool set is read from YAML at load time and stored in one collection, per docs/ARCHITECTURE.yaml design decision 7.

<!-- req: R1.2 -->
### R1.2

The Registry must provide a register(&mut self, name: String, tool: Box<dyn Tool>) method returning Result<(), RegistryError>, so a duplicate name is reported rather than silently overwritten per R6.

<!-- req: R1.3 -->
### R1.3

The Registry must provide a resolve(&self, name: &str) method returning Option<&dyn Tool>, which is Some for a registered name and None otherwise.

<!-- req: R1.4 -->
### R1.4

The Registry must provide a names method returning the registered tool names in a deterministic order. Iterating the underlying HashMap directly is prohibited, because its order varies between runs and the manifest order in srd007-scoped-toolsets R2.3 depends on this method.

<!-- req: R2 -->
## R2 - YAML Tool Declarations

<!-- req: R2.1 -->
### R2.1

The ToolDef schema must include name (string, required) and type (string, required: exec, rest, boundary, or builtin), deserialized with serde. The Rust field for `type` must be named tool_type with a serde rename, because `type` is a keyword. The rest type's fields are srd017-declarative-rest-tools R1.

<!-- req: R2.2 -->
### R2.2

The ToolDef schema must include parameters (list of Param from srd002-tool-contract R4).

<!-- req: R2.3 -->
### R2.3

The ToolDef schema must include emits (list of Signal from srd001-machine-core R4).

<!-- req: R2.4 -->
### R2.4

The ToolDef schema must include reversibility (no-op, reversible, or irreversible) deserialized into the Reversibility enum from srd002-tool-contract R5.

<!-- req: R2.5 -->
### R2.5

For exec tools, the ToolDef must include exec-specific fields (binary, args, working_dir, env, timeout) per srd004-exec-tool R2.

<!-- req: R2.6 -->
### R2.6

The Registry must accept a list of ToolDefs and construct tools from them via factory dispatch.

<!-- req: R3 -->
## R3 - Factory Dispatch

<!-- req: R3.1 -->
### R3.1

Each ToolDef type must dispatch to a type-specific factory that constructs the Tool implementation. Dispatch is a match over the ToolDef type enum, so adding a variant fails compilation at the match rather than falling through to an unknown-type branch.

<!-- req: R3.2 -->
### R3.2

The exec factory must construct an ExecTool (srd004-exec-tool) from the ToolDef's exec-specific fields.

<!-- req: R3.3 -->
### R3.3

The builtin factory must construct a Rust-implemented tool (for example ReadTool or WriteTool from srd006-file-tools) registered programmatically.

<!-- req: R3.4 -->
### R3.4

The boundary factory must construct a boundary tool from the ToolDef's boundary-specific fields per srd014-boundary-tool R8.

<!-- req: R3.5 -->
### R3.5

The rest factory must construct a generated REST tool from the ToolDef's rest-specific fields per srd017-declarative-rest-tools R2.

<!-- req: R3.6 -->
### R3.6

A ToolDef whose type string does not deserialize into a known variant must produce an error at load time, naming the offending value and the declaration it came from.

<!-- req: R4 -->
## R4 - Load-Time Resolution

<!-- req: R4.1 -->
### R4.1

The Registry must resolve every tool name referenced in the machine's transitions against the registered tools before the first transition.

<!-- req: R4.2 -->
### R4.2

An unresolved tool name in the machine must produce a load-time error identifying the missing tool and the transition that references it.

<!-- req: R4.3 -->
### R4.3

The "$tool" dynamic dispatch action (srd001-machine-core R7) is not resolved at load time; it is resolved at runtime by the dispatcher from the previous result.

<!-- req: R5 -->
## R5 - Visibility Queries

<!-- req: R5.1 -->
### R5.1

The Registry must provide a visible_tools(&self, names: &[String]) method returning Vec<&dyn Tool>, resolving a list of tool names to Tool implementations.

<!-- req: R5.2 -->
### R5.2

visible_tools must skip names not in the registry, returning only the resolved tools, for use by the PromptAssembler when building a filtered manifest per srd007-scoped-toolsets R2.5.

<!-- req: R5.3 -->
### R5.3

visible_tools must preserve the order of the input names in the returned list.

<!-- req: R6 -->
## R6 - Duplicate Detection

<!-- req: R6.1 -->
### R6.1

Registering a tool with a name that already exists in the Registry must return an error variant rather than replacing the existing entry.

<!-- req: R6.2 -->
### R6.2

The error must identify the duplicate name and the existing tool's type as fields on the error variant, not as a formatted string a caller would have to parse.

<!-- req: R6.3 -->
### R6.3

Duplicate detection runs at load time, before any tool is dispatched.

<!-- field: non_goals -->
## Non-goals

- We do not define the Tool trait, Result, Signal, or Param types. Those are srd002-tool-contract.
- We do not define the Machine struct or its transitions. That is srd001-machine-core.
- We do not define the async dispatch loop. That is srd003-async-dispatcher.
- We do not define the exec tool itself. That is srd004-exec-tool.
- We do not define file tools. Those are srd006-file-tools.
- We do not define scoped toolsets or prompt assembly. That is srd007-scoped-toolsets.
- We do not define the Engine composition root. That is srd010-engine.
- We do not define the builder registry. That is srd013-data-flow R4, which resolves in the same loading pipeline but holds builders, not tools.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Registry struct holds Box<dyn Tool> values by name with register, resolve, and names methods, where names returns a deterministic order as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

The ToolDef schema includes name, type (renamed to tool_type in Rust), parameters, emits, and reversibility with exec-specific fields as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)

<!-- ac: AC3 -->
### AC3

Factory dispatch is an exhaustive match constructing tools from ToolDefs by type, with an unrecognized type value erroring at load time as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)

<!-- ac: AC4 -->
### AC4

All tool names in the machine are resolved at load time with errors for unresolved names, and $tool is deferred as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

visible_tools resolves a list of names to tools, skips unregistered names, and preserves order as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)

<!-- ac: AC6 -->
### AC6

Duplicate registration returns an error variant carrying the name and existing tool type as fields, detected at load time as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
