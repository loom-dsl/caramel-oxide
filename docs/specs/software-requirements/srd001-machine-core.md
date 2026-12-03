---
id: srd001-machine-core
title: Machine Core
---

<!-- field: problem -->
## Problem

srd023-the-run R4 follows this document for a word without a model. It keeps its intent here, and the statements of Loom 2.0 decide the detail.

An agent's control flow is the product of its harness and its model. When the
harness holds the control flow as imperative code — callbacks, conditionals,
loops — a reviewer cannot trace every path through a loop that branches on
every tool outcome, including from probabilistic tools such as a large
language model. Every adjustment to the agent's behaviour is a code change
that risks breaking unrelated logic and must pass through the full
development cycle before it reaches production.

We need a typed machine model loaded from YAML so that the control flow is
data, not code. The machine maps each (state, signal) pair to a next state
and a tool to dispatch. A fixed engine interprets the table; the table holds
no logic. Before the first transition, the engine validates the machine
against the tool registry — but that validation belongs to a separate SRD.
This SRD defines only the data structures and the loader that produces them.

<!-- field: goals -->
## Goals

- G1: Load a state machine from a YAML file into typed Rust structs
- G2: Represent states, signals, and transitions as data, not code
- G3: Support lookup of a transition by (state, signal) pair in constant time
- G4: Support the $tool dynamic dispatch convention where the tool name is resolved at runtime
- G5: Distinguish terminal from non-terminal states so the engine knows when to halt

<!-- req: R1 -->
## R1 - Machine Struct

<!-- req: R1.1 -->
### R1.1

The Machine struct must hold a name (String), an initial state name (String), a list of terminal state names (Vec<String>), a list of States, and a list of Transitions.

<!-- req: R1.2 -->
### R1.2

The Machine struct must expose the initial state name via an initial_state method returning a string slice.

<!-- req: R1.3 -->
### R1.3

The Machine struct must expose terminal state names via a terminal_states method returning a slice of strings.

<!-- req: R1.4 -->
### R1.4

The Machine struct must expose all states via a states method returning a slice of State values.

<!-- req: R2 -->
## R2 - State Struct

<!-- req: R2.1 -->
### R2.1

The State struct must hold a name (String), a terminal flag (bool), and a role (StateRole).

<!-- req: R2.2 -->
### R2.2

The State struct must expose its name via a name method returning a string slice.

<!-- req: R2.3 -->
### R2.3

The State struct must expose its terminal flag via an is_terminal method returning a bool.

<!-- req: R2.4 -->
### R2.4

The State struct must expose its role via a role method returning a StateRole. The role classifies a state's function in the agent loop — composing (a state that produces or assembles work), validation (a state that checks work before accepting it), or plain (any other state).

<!-- req: R2.5 -->
### R2.5

The StateRole type must be an enum with exactly three variants — Composing, Validation, and Plain — deriving Clone, Copy, Debug, PartialEq, and Eq. The variant used when a state declares no role is Plain, supplied through a Default implementation.

<!-- req: R2.6 -->
### R2.6

The YAML schema for a state declaration must accept an optional `role` field whose value is one of `composing`, `validation`, or `plain`, deserialized into StateRole through a serde rename attribute. States listed only in transitions, initial_state, or terminal_states without an explicit state declaration default to StateRole::Plain.

<!-- req: R3 -->
## R3 - Transition Struct

<!-- req: R3.1 -->
### R3.1

The Transition struct must hold a source state name (String), a signal (Signal), a next state name (String), and an action/tool name (String).

<!-- req: R3.2 -->
### R3.2

The Transition struct must expose its source state via a state method returning a string slice.

<!-- req: R3.3 -->
### R3.3

The Transition struct must expose its signal via a signal method returning a reference to a Signal.

<!-- req: R3.4 -->
### R3.4

The Transition struct must expose its next state via a next method returning a string slice.

<!-- req: R3.5 -->
### R3.5

The Transition struct must expose its action/tool name via an action method returning a string slice.

<!-- req: R4 -->
## R4 - Signal Type

<!-- req: R4.1 -->
### R4.1

The Signal type must be a newtype wrapping a String that represents a typed tool outcome used to route the next state transition.

<!-- req: R4.2 -->
### R4.2

The Signal type must derive PartialEq, Eq, and Hash so it can serve as part of a HashMap key for transition lookup.

<!-- req: R5 -->
## R5 - Machine Loader

<!-- req: R5.1 -->
### R5.1

The loader must be an associated function Machine::from_path accepting a path and returning Result<Machine, MachineError>.

<!-- req: R5.2 -->
### R5.2

Machine::from_path must read the YAML file at the given path and deserialize it into the Machine struct using serde with serde_yaml.

<!-- req: R5.3 -->
### R5.3

Machine::from_path must return an error variant if the file cannot be read or the YAML is malformed.

<!-- req: R5.4 -->
### R5.4

Machine::from_path must return an error variant if the machine has no initial state.

<!-- req: R5.5 -->
### R5.5

Machine::from_path must populate the states list from the union of all state names referenced in transitions, initial_state, terminal_states, and any explicit state declarations, setting the terminal flag for states listed in terminal_states and the role from the explicit declaration or StateRole::Plain when none is given.

<!-- req: R5.6 -->
### R5.6

The YAML schema must follow the machine.yaml format: top-level name (string), initial_state (string), terminal_states (list of strings), an optional states list (each entry an object with a name and an optional role of composing|validation|plain), and transitions (list of objects with state, signal, next, action fields).

<!-- req: R6 -->
## R6 - Machine Lookup Method

<!-- req: R6.1 -->
### R6.1

The Machine must implement a lookup(&self, state: &str, signal: &Signal) method returning Option<&Transition>.

<!-- req: R6.2 -->
### R6.2

lookup must return Some with the transition whose source state and signal match the arguments, and None when no match is found. Option replaces the paired value-and-found-flag return of the reference implementation; the semantics are identical.

<!-- req: R6.3 -->
### R6.3

lookup must be backed by a HashMap keyed by (state, signal) pairs built once at load time so repeated lookups are constant time.

<!-- req: R7 -->
## R7 - Dynamic Dispatch Convention

<!-- req: R7.1 -->
### R7.1

The action field value "$tool" must be stored as-is in the Transition's action field; the dispatcher resolves it at runtime from the preceding tool result.

<!-- req: R7.2 -->
### R7.2

The action field value "$tool" must not cause Machine::from_path to fail; it is a valid action that indicates dynamic dispatch.

<!-- req: R7.3 -->
### R7.3

Any other action field value must be stored as-is and treated as a static tool name resolved through the registry at load time.

<!-- field: non_goals -->
## Non-goals

- We do not implement the dispatch loop. That is the Dispatcher's responsibility (srd003-async-dispatcher).
- We do not implement load-time validation of tool references or signal coverage. That is the Validator's responsibility (srd012-validator).
- We do not implement the tool registry or tool name resolution. That is the Registry's responsibility (srd011-registry).
- We do not implement tool execution, undo, or the Tool trait. That is srd002-tool-contract.
- We do not implement scoped toolsets, per-state tool visibility, or prompt assembly. That is srd007-scoped-toolsets.
- We do not define the ValidatedMachine type the dispatch loop accepts. The Validator produces it; see srd012-validator.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Machine struct holds name, initial state, terminal states, states list, and transitions list as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

The State struct holds a name, terminal flag, and role with accessor methods as specified in R2, and the StateRole enum exposes exactly Composing, Validation, and Plain with Plain as the Default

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

The Transition struct holds source state, signal, next state, and action with accessor methods as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- ac: AC4 -->
### AC4

The Signal type is a String newtype deriving PartialEq, Eq, and Hash so it is usable in a HashMap key as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)

<!-- ac: AC5 -->
### AC5

Machine::from_path reads a YAML file and returns a populated Machine, erroring on unreadable files, malformed YAML, or missing initial state, populating state roles from explicit state declarations or defaulting to Plain as specified in R5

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

Machine::lookup returns Some with the matching transition for a (state, signal) pair and None when no match exists, backed by a prebuilt HashMap as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)

<!-- ac: AC7 -->
### AC7

The $tool action convention is stored as-is and does not cause Machine::from_path to fail; static tool names are stored as-is as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
