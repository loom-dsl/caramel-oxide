---
id: rel00.1-uc001-run-dispatch-loop
title: Run Dispatch Loop
test_suite: test-rel00.1-run-dispatch-loop
---

<!-- field: summary -->
## Summary

The engine runs the fixed dispatch loop from the initial state to a
terminal state, recording each (state, signal, tool, result) tuple into
the execution record. The default builder forwards the previous tool's
result output as the next tool's input so builtin and fake tools share
data without a custom builder per transition.

<!-- field: actor -->
## Actor

Developer running an agent

<!-- field: trigger -->
## Trigger

Starting an agent run from the initial state

<!-- field: flow -->
## Flow

- F1: Enter the dispatch loop at the machine's initial state
- F2: Look up the current (state, signal) in the machine
- F3: Resolve the next tool by its static name through the registry and call execute
- F4: Record the (state, signal, tool, result) tuple into the execution record
- F5: Apply the default builder to forward the result's output as the next tool's input parameter
- F6: Loop with the returned signal until the transition's next state is terminal

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Dispatcher: fixed loop that reads (state, signal), resolves the next tool, calls execute, and halts at a terminal state (srd003-async-dispatcher R1) |  |
| T2 | Registry: resolves static tool names to implementations at dispatch time (srd003-async-dispatcher R4) |  |
| T3 | Execution record: appends each (state, signal, tool, result) tuple per transition (srd003-async-dispatcher R1) |  |
| T4 | Default builder: forwards the result's output as a single input parameter for the next tool's parameters (srd013-data-flow R2) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The dispatch loop halts at a terminal state with a complete execution record of (state, signal, tool, result) tuples

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)

<!-- sc: S2 -->
### S2

The default builder forwards the previous tool's result output as the next tool's input parameter, with no custom builder or builder registry

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)

<!-- field: out_of_scope -->
## Out of scope

- ExecTool and the file tools (release 00.2, srd004-exec-tool and srd006-file-tools)
- BuilderRegistry and per-transition custom builders (release 00.2, srd013-data-flow)
- $tool dynamic dispatch resolving the tool name from the previous result (release 00.4)
- Step budget enforcement and the BudgetExceeded signal (release 00.5)
- ToolFailed routing to a recovery state and error recovery (release 00.6)
- Outcome classifier reading the execution record to assign a convergence type (exercised by releases 00.5 and 00.6)
- Boundary tool collapsing a nested sub-machine execution into a single dispatch (unscheduled, srd014-boundary-tool)
- Manifest validation and scoped toolsets rejecting tool calls absent from the current state's manifest (release 01.0, srd007-scoped-toolsets)
- PromptAssembler building a filtered tool manifest per state (release 01.0, srd007-scoped-toolsets)
- Checkpoint save timing and resume (release 00.9, srd009-checkpoint-port)
- Cancellation halting the run at a recorded boundary (srd003-async-dispatcher R8, exercised by release 00.9 resume)
