---
id: srd013-data-flow
title: Data Flow (Result-to-Parameter Builder Between Tools)
---

<!-- field: problem -->
## Problem

srd023-the-run R3 follows this document for a word without a model. It keeps its intent here, and the statements of Loom 2.0 decide the detail.

The machine (srd001-machine-core) declares control flow: it maps each
(state, signal) pair to a next state and a tool. The dispatcher
(srd003-async-dispatcher) reads that table and runs tools in the right order.
Neither says what data passes between tools. srd003 G5 names a builder that
turns the previous tool's Result into the next tool's parameters, but never
specifies the builder's shape, where it lives, how the machine declares it per
transition, or how the produced parameters get checked against the next tool's
declared parameters (srd002-tool-contract R4).

VISION risk #1 calls this out: the machine declares control flow but not data
flow, so tools exchange data through a channel the machine cannot type-check.
Without a data-flow layer, tools dispatch in the right order but cannot share
data except through ad-hoc code the engine cannot validate, the machine author
cannot name, and the rollback engine cannot trace.

We define the builder layer as data. A builder accepts the previous Result
and returns a parameter map for the next tool. Builders live in a registry
resolved at load time, so the Validator checks every builder a transition
names before the first dispatch. The machine declares a builder per
transition when the mapping is custom, or omits the name and takes the
default builder that forwards the result's output as a single parameter named
"input". A type-safety pass validates that every builder's output satisfies
the next tool's declared parameters. For $tool transitions, the builder
resolves the tool name from the result's output before constructing
parameters.

<!-- field: goals -->
## Goals

- G1: Define a builder that accepts the previous tool's Result and produces a parameter map for the next tool
- G2: Provide a default builder so transitions with no custom mapping still pass data between tools
- G3: Let the machine declare a builder name per transition so custom data mapping is part of the transition table, not engine code
- G4: Resolve builders by name through a registry at load time alongside tools, so the Validator catches missing builders before the first dispatch
- G5: Validate that each builder's output satisfies the next tool's declared parameters so a malformed mapping is a load-time error, not a runtime crash
- G6: Resolve the tool name from the result's output for $tool transitions before constructing parameters, so dynamic dispatch composes with named builders

<!-- req: R1 -->
## R1 - Builder Trait

<!-- req: R1.1 -->
### R1.1

A builder must implement a Builder trait whose build method accepts a Result (srd002-tool-contract R2) and returns Result<HashMap<String, serde_json::Value>, BuilderError>. A trait rather than a bare function type, because R4.3 requires builders to be supplied as trait objects that a consuming project registers.

<!-- req: R1.2 -->
### R1.2

The parameter map keys must be strings matching the name field of the next tool's declared Param values (srd002-tool-contract R4).

<!-- req: R1.3 -->
### R1.3

The build method must receive the originating (state, signal) pair alongside the Result so it can vary its output by transition.

<!-- req: R1.4 -->
### R1.4

The builder must not invoke the next tool; it returns parameters and the dispatcher calls execute with them, keeping the builder a pure mapping.

<!-- req: R1.5 -->
### R1.5

A builder returning an error must cause the dispatcher to emit a ToolFailed signal with the builder error recorded in the Result error field, routed via Machine::lookup like any tool failure.

<!-- req: R1.6 -->
### R1.6

The Builder trait must be object-safe and require Send plus Sync, since the registry holds builders as trait objects and the dispatcher calls them from a task.

<!-- req: R2 -->
## R2 - Default Builder

<!-- req: R2.1 -->
### R2.1

When a transition declares no builder name, the dispatcher must apply the default builder.

<!-- req: R2.2 -->
### R2.2

The default builder must produce a parameter map with a single key "input" holding the result's output (srd002-tool-contract R2.2), so the output flows to the next tool unchanged.

<!-- req: R2.3 -->
### R2.3

The default builder must return an empty parameter map when the result's output is serde_json::Value::Null, so the next tool receives no parameters rather than an entry holding null.

<!-- req: R2.4 -->
### R2.4

The default builder must be the same implementation for every transition; it carries no per-transition state and is resolved by name through the builder registry.

<!-- req: R3 -->
## R3 - Machine-Declared Builders

<!-- req: R3.1 -->
### R3.1

The transition table (srd001-machine-core R3) must accept an optional builder field per transition naming a registered builder, modelled as Option<String> so an omitted field and an empty name are distinguishable.

<!-- req: R3.2 -->
### R3.2

When the builder field is None or empty, the dispatcher must resolve the default builder (per R2) for that transition.

<!-- req: R3.3 -->
### R3.3

A transition's builder name must be resolved through the builder registry at load time; an unresolved name is a load-time error reported by the Validator (srd012-validator).

<!-- req: R3.4 -->
### R3.4

Two transitions may name the same builder; builders are reusable mappings shared across the machine, not tied to one transition.

<!-- req: R3.5 -->
### R3.5

The builder field must not change the transition's (next_state, tool) resolution; it only shapes the parameters fed to that tool.

<!-- req: R4 -->
## R4 - Builder Registry

<!-- req: R4.1 -->
### R4.1

A BuilderRegistry must hold Box<dyn Builder> values keyed by name, resolved at load time alongside tools (srd011-registry R3) in the same loading pipeline.

<!-- req: R4.2 -->
### R4.2

The BuilderRegistry must register the default builder under a reserved name so the dispatcher resolves it through the same path as custom builders.

<!-- req: R4.3 -->
### R4.3

The BuilderRegistry must be supplied through the Engine's constructor, so consuming projects register custom builders without modifying engine code.

<!-- req: R4.4 -->
### R4.4

The BuilderRegistry must expose a resolve method returning Result<&dyn Builder, BuilderRegistryError>, erroring when the name is not registered.

<!-- req: R4.5 -->
### R4.5

The BuilderRegistry must reject duplicate registrations of the same name with an error, so two modules cannot silently shadow one another's builders.

<!-- req: R5 -->
## R5 - Type Safety

<!-- req: R5.1 -->
### R5.1

The Validator must, at load time, check that the parameter map a transition's builder produces can satisfy the next tool's declared parameters (srd002-tool-contract R4).

<!-- req: R5.2 -->
### R5.2

For each required Param, the Validator must confirm the builder's declared output keys include that Param's name; a missing required parameter is a load-time error.

<!-- req: R5.3 -->
### R5.3

For parameters whose type the builder declares statically, the Validator must check the declared type is compatible with the next tool's Param type (srd002-tool-contract R4.2); a mismatch is a load-time error.

<!-- req: R5.4 -->
### R5.4

The Builder trait must expose a declared_keys method returning the output keys the builder produces when they are known, and None when they are not. The Validator checks builders that declare their keys and defers the rest to run time with a load-time warning naming the transition and tool. Rust offers no reflection over a trait object's behaviour, so a builder that does not declare its keys cannot be inspected — the declaration is the only static signal available.

<!-- req: R5.5 -->
### R5.5

At run time, the dispatcher must reject a parameter map missing a required parameter by emitting a ToolFailed signal with a missing-parameter error, so a deferred static gap still surfaces deterministically.

<!-- req: R6 -->
## R6 - $tool Data Flow

<!-- req: R6.1 -->
### R6.1

When a transition's action is "$tool" (srd001-machine-core R7, srd003-async-dispatcher R4), the builder must resolve the actual tool name from the result's output before constructing parameters.

<!-- req: R6.2 -->
### R6.2

The builder must look up the resolved tool name in the Registry (srd011-registry) to obtain the tool's declared parameters, so the produced parameter map targets the resolved tool, not the literal "$tool" name.

<!-- req: R6.3 -->
### R6.3

When the transition declares a custom builder, that builder must receive the previous Result and the resolved tool's declared parameters, so it can map data to a dynamically chosen tool.

<!-- req: R6.4 -->
### R6.4

When the transition declares no custom builder, the default builder must forward the result's output as the "input" parameter to the resolved tool, applying R2 to the dynamic target.

<!-- req: R6.5 -->
### R6.5

When the result's output does not yield a resolvable tool name, the builder must return an error and the dispatcher must emit a ToolFailed signal with an unknown-tool error (srd003-async-dispatcher R4.3).

<!-- field: non_goals -->
## Non-goals

- We do not implement the Tool trait, Result, or Param types. Those are srd002-tool-contract.
- We do not implement the machine transition table or lookup. That is srd001-machine-core.
- We do not implement the dispatch loop or per-tool tasks. That is srd003-async-dispatcher.
- We do not implement the Registry or tool factories. That is srd011-registry.
- We do not implement the Validator's control-flow checks (signal coverage, reachability). This SRD adds data-flow checks that run in the same load-time pass; it does not replace srd012-validator.
- We do not implement the outcome classifier, checkpoint, or tracer. Those are srd008-outcome-classifier, srd009-checkpoint-port, and srd005-otel-trace-instrumentation.
- We do not define a DSL for builder bodies. Builders are registered as trait implementations; how a consuming project computes a builder's output is out of scope.
- We do not implement concurrent or fan-out data flow. One builder feeds one next tool per transition.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

A builder implements an object-safe Send plus Sync Builder trait whose build method accepts a Result and an originating (state, signal) pair, returns a parameter map whose keys match the next tool's declared Param names, never invokes the tool itself, and surfaces a ToolFailed signal on error as specified in R1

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

The default builder forwards the result's output as a single "input" parameter, returns an empty map when the output is Null, and is resolved by name through the builder registry as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)

<!-- ac: AC3 -->
### AC3

The transition table accepts an optional per-transition builder name as Option<String>, falls back to the default builder when absent, resolves names at load time via the builder registry, and leaves (next_state, tool) resolution unchanged as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- ac: AC4 -->
### AC4

A BuilderRegistry holds trait objects by name, registers the default builder under a reserved name, is supplied through the Engine's constructor, resolves names with an error on miss, and rejects duplicate registrations as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)

<!-- ac: AC5 -->
### AC5

The Validator checks at load time that a builder's declared_keys satisfy the next tool's required parameters and statically known types, defers builders that declare no keys with a warning, and the dispatcher rejects missing required parameters at run time as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)

<!-- ac: AC6 -->
### AC6

For $tool transitions the builder resolves the tool name from the result's output, looks up the resolved tool's parameters, applies a custom builder or the default builder to the dynamic target, and surfaces a ToolFailed unknown-tool error when the name does not resolve as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)
