---
id: srd012-validator
title: Validator (Static Validation of Machine, Tools, Signals, Reachability)
---

<!-- field: problem -->
## Problem

Replaced by srd018-the-verdict, whose statements are those of Loom 2.0. This document stays as the record of the design of 2025 and early 2026.

A machine that references an unregistered tool, leaves a signal unhandled, or
has an unreachable terminal state will fail at runtime in ways that are hard
to diagnose — a silent dead end on the first unexpected tool output, a
transition that never fires, a terminal state the loop can never reach. The
VISION's first success criterion is that these errors are caught before any
tool runs.

We need a Validator that runs cross-artifact consistency checks at load time,
after the Machine is loaded and the Registry is populated, before the first
transition. The Validator checks tool resolution, signal coverage,
reachability, and initial state existence. Every failure is a load-time error
that reports the offending transition, the missing reference, and the rule
violated. No tool runs until the Validator passes, and the Validator's success
is expressed as a distinct type the dispatch loop demands, so the check cannot
be skipped by a caller who forgets to run it.

<!-- field: goals -->
## Goals

- G1: Verify every tool name in the machine resolves in the Registry
- G2: Verify every declared signal is handled in every dispatching state
- G3: Verify every terminal state is reachable from the initial state
- G4: Verify the initial state exists in the machine's state set
- G5: Report each validation failure with the offending transition and rule violated
- G6: Stop the engine before any tool runs on validation failure, enforced by the type system

<!-- req: R1 -->
## R1 - Tool Resolution

<!-- req: R1.1 -->
### R1.1

The Validator must check that every tool name referenced in the machine's transitions (srd001-machine-core R3) resolves in the Registry (srd011-registry R1).

<!-- req: R1.2 -->
### R1.2

An unresolved tool name must produce a load-time error identifying the transition (state, signal) and the missing tool name.

<!-- req: R1.3 -->
### R1.3

The "$tool" dynamic dispatch action (srd001-machine-core R7) is not resolved at load time and must not produce a tool resolution error.

<!-- req: R2 -->
## R2 - Signal Coverage

<!-- req: R2.1 -->
### R2.1

The Validator must check that every signal a tool declares via emits (srd002-tool-contract R1.3) is handled by a transition in every state where that tool can be dispatched.

<!-- req: R2.2 -->
### R2.2

An unhandled signal must produce a load-time error identifying the state, the tool, and the unhandled signal.

<!-- req: R2.3 -->
### R2.3

Signal coverage is checked only for states where the tool is the dispatch action; states that do not dispatch the tool are not checked for that tool's signals.

<!-- req: R2.4 -->
### R2.4

Coverage checking must iterate states and signals in a deterministic order, so the collected failure list in R5.3 is byte-identical across runs of the same machine. Iterating a HashMap to drive the check is prohibited for the reason given in srd011-registry R1.4.

<!-- req: R3 -->
## R3 - Reachability

<!-- req: R3.1 -->
### R3.1

The Validator must check that every terminal state declared in the machine (srd001-machine-core R1) is reachable from the initial state via some path of transitions.

<!-- req: R3.2 -->
### R3.2

An unreachable terminal state must produce a load-time error identifying the terminal state and noting that no path from the initial state reaches it.

<!-- req: R3.3 -->
### R3.3

Reachability is computed via graph traversal over the machine's transitions, treating each transition as a directed edge from state to next.

<!-- req: R4 -->
## R4 - Initial State

<!-- req: R4.1 -->
### R4.1

The Validator must check that the initial state declared in the machine (srd001-machine-core R1) exists in the set of states derived from transitions, initial_state, and terminal_states.

<!-- req: R4.2 -->
### R4.2

A missing initial state must produce a load-time error identifying the declared initial state name.

<!-- req: R4.3 -->
### R4.3

This check overlaps with the machine loader (srd001-machine-core R5.4) but runs again in the Validator as part of the complete validation pipeline.

<!-- req: R5 -->
## R5 - Error Reporting

<!-- req: R5.1 -->
### R5.1

Each validation failure must report the rule violated as a distinct variant of the validation error enum — tool resolution, signal coverage, reachability, or initial state — so a caller can match on the kind rather than parse a message.

<!-- req: R5.2 -->
### R5.2

Each validation failure must carry the offending transition (state and signal) or the missing reference (tool name, signal name, or state name) as fields on the variant.

<!-- req: R5.3 -->
### R5.3

The Validator must collect all failures and report them together, not stop at the first failure, so the user sees the complete set of issues in one pass. The error type therefore carries a list of failures, and its Display implementation renders every one.

<!-- req: R6 -->
## R6 - Fail-Fast

<!-- req: R6.1 -->
### R6.1

The Validator must run after the machine loads and the Registry is constructed, before the first transition.

<!-- req: R6.2 -->
### R6.2

If any validation failure is found, the Engine must not enter the dispatch loop.

<!-- req: R6.3 -->
### R6.3

All validation failures are load-time errors; none are deferred to runtime.

<!-- req: R6.4 -->
### R6.4

The Validator must return Ok only when all checks pass, allowing the Engine to proceed to the dispatch loop.

<!-- req: R6.5 -->
### R6.5

The Validator must consume a Machine and return Result<ValidatedMachine, ValidationError>. ValidatedMachine is a distinct type, and the Dispatcher (srd003-async-dispatcher R1.5) accepts only that type, so dispatching an unvalidated machine fails to compile. This realizes docs/ARCHITECTURE.yaml design decision 2: the ordering is enforced by the compiler rather than by a convention a caller can forget.

<!-- req: R6.6 -->
### R6.6

ValidatedMachine must expose the same read accessors as Machine (srd001-machine-core R1 and R6) so downstream components need no unwrapping step, and it must offer no constructor other than the Validator's, so the type cannot be forged.

<!-- field: non_goals -->
## Non-goals

- We do not define the Machine struct or its loader. That is srd001-machine-core.
- We do not define the Tool trait or emits. That is srd002-tool-contract.
- We do not define the Registry. That is srd011-registry.
- We do not define the dispatch loop. That is srd003-async-dispatcher.
- We do not define the Engine composition root. That is srd010-engine.
- We do not validate YAML schema correctness — serde rejects a malformed document during the machine loader's deserialize step.
- We do not define the data-flow checks over builders. Those are srd013-data-flow R5, which run in the same load-time pass.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

Every tool name in the machine resolves in the Registry, with unresolved names producing load-time errors and $tool exempt as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)

<!-- ac: AC2 -->
### AC2

Every declared signal is handled in every dispatching state, with unhandled signals producing load-time errors and the check iterating in a deterministic order as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)

<!-- ac: AC3 -->
### AC3

Every terminal state is reachable from the initial state via transition graph traversal, with unreachable states producing errors as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)

<!-- ac: AC4 -->
### AC4

The initial state exists in the machine's state set, with missing states producing errors as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

Each validation failure is a distinct error variant carrying the offending reference as fields, and all failures are collected and rendered together as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)

<!-- ac: AC6 -->
### AC6

Validation runs before the first transition, blocks the dispatch loop on failure, and returns a ValidatedMachine that only the Validator can produce and that the Dispatcher alone accepts, so an unvalidated machine cannot be dispatched, as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)
- [R6.6](#r66)
