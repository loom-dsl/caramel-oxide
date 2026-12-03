---
id: srd003-async-dispatcher
title: Async Dispatcher with Per-Tool Tasks
---

<!-- field: problem -->
## Problem

srd023-the-run follows this document in its recorded step (R7) and replaces the rest. The engine starts no task for a tool: it returns an effect, and the host performs it (docs/ARCHITECTURE.md decision 1).

A synchronous dispatch loop calls execute, waits for the result, and loops.
This couples the dispatcher to each tool's latency. A tool that blocks — an
LLM call, a human approval gate, a long-running build — blocks the entire
engine. There is no way to enforce a per-tool timeout without wrapping every
call in a task anyway, and no way to run tools concurrently when the machine
eventually allows it.

We need an asynchronous dispatcher where the dispatch loop waits on a channel
for messages from tools, and each tool runs in its own task. The dispatcher
is a message router: it receives a (state, signal, result) tuple, looks up
the next transition, spawns a task for the next tool, and waits for the next
message. Tools report back through the channel when they finish. This
decouples tool execution from the dispatch loop, makes per-tool timeouts
straightforward, and opens a path to concurrent tool dispatch in future
releases.

<!-- field: goals -->
## Goals

- G1: Dispatcher task waits on a channel for tool results and routes transitions
- G2: Each tool dispatch spawns a task that runs execute and sends the result back
- G3: Typed message on the result channel carries signal, result, and originating state
- G4: $tool dynamic dispatch resolves the tool name from the previous tool's result
- G5: Previous tool's result feeds the next tool's parameters via a builder
- G6: Per-tool timeout and step budget enforced by the dispatcher
- G7: Tool panics, closed channels, and unexpected signals handled without crashing the engine
- G8: Cancellation halts the run at a recorded boundary so the checkpoint stays resumable

<!-- req: R1 -->
## R1 - Dispatcher Loop

<!-- req: R1.1 -->
### R1.1

The Dispatcher must run a single loop that receives messages from a result channel and routes transitions.

<!-- req: R1.2 -->
### R1.2

The Dispatcher must look up the next transition via Machine::lookup(state, signal) on each received message.

<!-- req: R1.3 -->
### R1.3

The Dispatcher must halt when the transition's next state is terminal, returning the complete execution record.

<!-- req: R1.4 -->
### R1.4

The Dispatcher must record each (state, signal, tool, result) tuple into the execution record before dispatching the next tool.

<!-- req: R1.5 -->
### R1.5

The Dispatcher must accept a ValidatedMachine (srd012-validator), a Registry, and a result channel receiver at construction time.

<!-- req: R2 -->
## R2 - Per-Tool Task

<!-- req: R2.1 -->
### R2.1

The Dispatcher must run each tool dispatch as a concurrently executing task obtained from the engine's task spawner, so the dispatcher is free while the tool runs. Native realization: tokio::spawn.

<!-- req: R2.2 -->
### R2.2

The per-tool task must call Tool::execute(params, token) and send the result back on the result channel.

<!-- req: R2.3 -->
### R2.3

The per-tool task must convert a panic into a ToolFailed signal instead of crashing the engine: a panic in a tool task aborts only that task, and the dispatcher observes the failure and maps it to ToolFailed carrying the panic payload rendered as a string. The crate must build with the unwind panic strategy, because panic=abort would terminate the process before the failure is observed. Native realization: the spawned task's JoinError, whose is_panic method distinguishes a panic from a cancellation.

<!-- req: R2.4 -->
### R2.4

The per-tool task must enforce a per-tool timeout; if execute does not return within the timeout, the task sends a ToolFailed signal with a timeout error. Native realization: tokio::time::timeout.

<!-- req: R2.5 -->
### R2.5

The per-tool task must not block the dispatcher; the dispatcher continues waiting on the result channel after spawning the task.

<!-- req: R3 -->
## R3 - Result Channel and Message Type

<!-- req: R3.1 -->
### R3.1

The result channel must be an async multi-producer single-consumer channel of Message, where Message carries a Signal, a Result, and an originating state name (String). Native realization: tokio::sync::mpsc.

<!-- req: R3.2 -->
### R3.2

The result channel must be created with capacity 1, the closest available equivalent to the reference implementation's unbuffered channel. A sender blocks until the dispatcher takes the previous message, so the dispatcher observes each result before the next is produced.

<!-- req: R3.3 -->
### R3.3

The Message type must hold the tool name (String) so the dispatcher knows which tool produced the result.

<!-- req: R3.4 -->
### R3.4

The Dispatcher must drop the sender when the machine halts, closing the channel and signalling completion to any waiting task.

<!-- req: R4 -->
## R4 - Dynamic Dispatch ($tool)

<!-- req: R4.1 -->
### R4.1

When a transition's action is "$tool", the Dispatcher must resolve the actual tool name from the previous tool's result output field.

<!-- req: R4.2 -->
### R4.2

The resolved tool name must be looked up in the Registry to obtain the Tool implementation.

<!-- req: R4.3 -->
### R4.3

If the resolved tool name does not exist in the Registry, the Dispatcher must emit a ToolFailed signal with an unknown-tool error.

<!-- req: R4.4 -->
### R4.4

When a transition's action is a static tool name (not "$tool"), the Dispatcher must look up that name directly in the Registry.

<!-- req: R5 -->
## R5 - Result Passing

<!-- req: R5.1 -->
### R5.1

The Dispatcher must pass the previous tool's Result into a builder that constructs the next tool's parameters.

<!-- req: R5.2 -->
### R5.2

The builder must accept a Result and return a HashMap<String, serde_json::Value> of named parameters for the next tool.

<!-- req: R5.3 -->
### R5.3

When the transition's action is a static tool name with no $tool dependency, the builder may return an empty or default parameter map.

<!-- req: R5.4 -->
### R5.4

The builder must be injectable so consuming projects can customize how tool outputs become tool inputs. Builders are supplied as trait objects held in a builder registry resolved at load time, so the Validator can check every referenced builder name before the first dispatch.

<!-- req: R6 -->
## R6 - Budget and Timeout

<!-- req: R6.1 -->
### R6.1

The Dispatcher must enforce a step budget (maximum number of dispatches); when exceeded, the Dispatcher halts with a BudgetExceeded signal.

<!-- req: R6.2 -->
### R6.2

The step budget must be configurable via the Dispatcher's constructor and defaults to a reasonable maximum (e.g., 1000).

<!-- req: R6.3 -->
### R6.3

The per-tool timeout must be configurable and defaults to a reasonable duration (e.g., 300 seconds).

<!-- req: R6.4 -->
### R6.4

When the step budget is exceeded, the Dispatcher must record the budget-exceeded condition in the execution record and halt.

<!-- req: R6.5 -->
### R6.5

The BudgetExceeded signal must route to a transition in the machine; if no transition handles it, the Dispatcher halts with an error.

<!-- req: R7 -->
## R7 - Error Handling

<!-- req: R7.1 -->
### R7.1

When a tool task sends a ToolFailed signal, the Dispatcher must route it via Machine::lookup; if no transition handles ToolFailed in the current state, the Dispatcher halts with an unhandled-signal error.

<!-- req: R7.2 -->
### R7.2

When the result channel closes unexpectedly (every sender dropped without the Dispatcher halting), the Dispatcher must halt with a channel-closed error.

<!-- req: R7.3 -->
### R7.3

When a tool task panics, the recovered payload must be packaged as a ToolFailed signal with the panic message in the Result error field.

<!-- req: R7.4 -->
### R7.4

The Dispatcher must never panic; every failure must be returned as a Result or routed as a signal. The Dispatcher must not call unwrap or expect on any value derived from a machine definition, a tool result, or a channel operation.

<!-- req: R8 -->
## R8 - Cancellation

<!-- req: R8.1 -->
### R8.1

The Dispatcher must accept a cancellation token at construction and pass it into every Tool::execute call. The token type is the engine's construction-time cancellation binding per ARCHITECTURE design decision 9; native realization: tokio_util::sync::CancellationToken.

<!-- req: R8.2 -->
### R8.2

The Dispatcher must check the token between transitions, after recording the completed tool's tuple into the execution record and before dispatching the next tool.

<!-- req: R8.3 -->
### R8.3

When the token is cancelled, the Dispatcher must halt and return the execution record recorded so far, so a checkpoint written before cancellation remains resumable.

<!-- req: R8.4 -->
### R8.4

A cancelled run must be distinguishable from a completed run and from a budget-exhausted run, so the outcome classifier (srd008-outcome-classifier) is never handed a cancelled execution as if it were a terminal outcome.

<!-- req: R8.5 -->
### R8.5

The Dispatcher must not rely on dropping the dispatch future to cancel a run. Dropping cancels at the next await point, which may fall inside a tool that has already produced a side effect not yet recorded; R8.2 halts at a recorded boundary instead.

<!-- field: non_goals -->
## Non-goals

- We do not implement the Machine struct or its loader. That is srd001-machine-core.
- We do not implement the Tool trait, Result, or Signal types. That is srd002-tool-contract.
- We do not implement the Registry or tool name resolution. That is srd011-registry.
- We do not implement concurrent multi-tool dispatch. The dispatcher dispatches one tool at a time but receives results asynchronously.
- We do not implement checkpoint, resume, or rollback. That is srd009-checkpoint-port.
- We do not implement the outcome classifier. That is srd008-outcome-classifier.
- We do not implement scoped toolsets or prompt assembly. That is srd007-scoped-toolsets.
- We do not define the builder functions themselves or the default builder's mapping. That is srd013-data-flow.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Dispatcher runs a single loop that receives messages from a result channel and routes transitions via Machine::lookup as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- ac: AC2 -->
### AC2

Each tool dispatch runs as a concurrent task that executes the tool, sends the result back, converts a panic into ToolFailed without crashing the engine, and respects a timeout as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

The result channel is an mpsc channel of Message carrying signal, result, tool name, and originating state, created with capacity 1 and closed on halt as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

$tool dynamic dispatch resolves the tool name from the previous result and falls back to static lookup as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)

<!-- ac: AC5 -->
### AC5

The builder passes the previous tool's result into the next tool's parameters as a HashMap of JSON values and is injectable through a builder registry as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- ac: AC6 -->
### AC6

The step budget and per-tool timeout are enforced and configurable as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)

<!-- ac: AC7 -->
### AC7

Tool panics, closed channels, and unhandled signals are handled without crashing the engine, and the Dispatcher calls no unwrap or expect on external data, as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)

<!-- ac: AC8 -->
### AC8

Cancellation is taken as a token, checked at a recorded boundary between transitions, halts with the execution record intact, and is distinguishable from completion and budget exhaustion, as specified in R8

<!-- field: traces -->
#### Traces

- [R8.1](#r81)
- [R8.2](#r82)
- [R8.3](#r83)
- [R8.4](#r84)
- [R8.5](#r85)
