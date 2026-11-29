---
id: rel00.4-uc001-dynamic-dispatch
title: Dynamic Dispatch ($tool Resolved from Previous Result)
test_suite: test-rel00.4-dynamic-dispatch
---

<!-- field: summary -->
## Summary

A machine uses action: "$tool" where the tool name is resolved at runtime
from the previous tool's result. The dispatcher reads the tool name from
the result's output, looks it up in the registry, and dispatches it. This
use case verifies that $tool dynamic dispatch resolves the correct tool and
routes the returned signal to the next transition.

<!-- field: actor -->
## Actor

Developer testing dynamic dispatch

<!-- field: trigger -->
## Trigger

Running the engine with a machine.yaml containing action: "$tool"

<!-- field: flow -->
## Flow

- F1: Load machine.yaml via Machine::from_path into a Machine
- F2: Enter the dispatch loop at the initial state with a Seed signal
- F3: Dispatch the first tool (static action: parse_response); it returns a tool name in the result's output
- F4: Dispatcher encounters a transition with action $tool and resolves the tool name from the previous result's output
- F5: Dispatcher looks up the resolved tool name in the registry and dispatches it in a task
- F6: Resolved tool returns ToolDone; dispatcher routes to the next state
- F7: Machine halts at Succeeded terminal state with a complete execution record

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine loader: reads machine.yaml with the $tool action stored as-is (srd001-machine-core R5, R7) |  |
| T2 | Machine::lookup: finds the transition with the $tool action for the current (state, signal) pair (srd001-machine-core R6) |  |
| T3 | Dispatcher resolves $tool from the previous result's output and looks up the tool in the registry (srd003-async-dispatcher R4) |  |
| T4 | Builder: resolves the tool name from the result's output and targets the resolved tool's declared parameters (srd013-data-flow R6) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

Machine::from_path loads a machine with action: "$tool" without error, stored as-is in the Transition

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC7](../software-requirements/srd001-machine-core.md#ac7)

<!-- sc: S2 -->
### S2

The dispatcher resolves $tool to the tool name from the previous result and dispatches the correct tool

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC4](../software-requirements/srd003-async-dispatcher.md#ac4)

<!-- sc: S3 -->
### S3

An output that does not yield a resolvable tool name produces a ToolFailed signal carrying an unknown-tool error

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC6](../software-requirements/srd013-data-flow.md#ac6)

<!-- field: out_of_scope -->
## Out of scope

- Static tool dispatch (covered by rel00.1-uc001)
- Error recovery (covered by rel00.6-uc001)
- Budget exhaustion (covered by rel00.5-uc001)
