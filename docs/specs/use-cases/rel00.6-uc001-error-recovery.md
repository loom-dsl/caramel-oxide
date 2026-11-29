---
id: rel00.6-uc001-error-recovery
title: Error Recovery (ToolFailed Routes to Recovery State)
test_suite: test-rel00.6-error-recovery
---

<!-- field: summary -->
## Summary

A tool emits ToolFailed, and the machine routes the signal to a recovery
state instead of halting. The recovery state dispatches a corrective tool,
which succeeds (ToolDone), and the machine continues to a terminal state.
This use case verifies that the dispatcher handles ToolFailed without
crashing and routes it through the machine's transition table.

<!-- field: actor -->
## Actor

Developer testing error recovery

<!-- field: trigger -->
## Trigger

Running the engine with a machine that has a ToolFailed transition to a recovery state

<!-- field: flow -->
## Flow

- F1: Load machine.yaml via Machine::from_path into a Machine
- F2: Enter the dispatch loop at the initial state with a Seed signal
- F3: Dispatch a tool that returns ToolFailed (for example, file not found)
- F4: Dispatcher receives ToolFailed and routes it via Machine::lookup to a Recovery state
- F5: Recovery state dispatches a corrective tool (for example, write the missing file)
- F6: Corrective tool returns ToolDone; dispatcher routes to Succeeded
- F7: Machine halts at Succeeded terminal state with a complete execution record including the recovery cycle
- F8: The classifier reads the completed execution and assigns Recovery, because the run returned from a validation-role state to a composing-role state before succeeding

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Dispatcher routes ToolFailed via Machine::lookup without crashing (srd003-async-dispatcher R7) |  |
| T2 | ToolFailed signal emitted by the failing tool (srd002-tool-contract R3) |  |
| T3 | Recovery state dispatches the corrective tool, which returns ToolDone (srd003-async-dispatcher R2) |  |
| T4 | Outcome Classifier: assigns Recovery when the run self-corrects and succeeds, reading state roles from the machine (srd008-outcome-classifier R3) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- sc: S2 -->
### S2

A tool that panics is reported as ToolFailed rather than terminating the engine, and routes through the same recovery transition

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC2](../software-requirements/srd003-async-dispatcher.md#ac2)

<!-- field: out_of_scope -->
## Out of scope

- Budget exhaustion (covered by rel00.5-uc001)
- Dynamic dispatch (covered by rel00.4-uc001)
- Checkpoint and resume (release 00.9, srd009-checkpoint-port)
