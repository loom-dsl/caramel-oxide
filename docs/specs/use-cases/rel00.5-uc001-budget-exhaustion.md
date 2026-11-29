---
id: rel00.5-uc001-budget-exhaustion
title: Budget Exhaustion (Step Budget Enforced, BudgetExceeded Routes to Failed)
test_suite: test-rel00.5-budget-exhaustion
---

<!-- field: summary -->
## Summary

A machine loops on a cycle that never reaches a terminal state under normal
operation. The dispatcher enforces the step budget, emits a BudgetExceeded
signal when the budget is exceeded, and the machine routes it to a Failed
terminal state. This use case verifies that the budget is enforced and the
BudgetExceeded signal is handled correctly.

<!-- field: actor -->
## Actor

Developer testing budget enforcement

<!-- field: trigger -->
## Trigger

Running the engine with a low step budget and a looping machine

<!-- field: flow -->
## Flow

- F1: Load machine.yaml via Machine::from_path into a Machine
- F2: Enter the dispatch loop at the initial state with a Seed signal
- F3: Dispatch tools in a cycle (Composing to Dispatching to Composing) that does not reach a terminal state
- F4: After the configured step budget is exceeded, the dispatcher emits a BudgetExceeded signal
- F5: Machine::lookup finds the transition for (current_state, BudgetExceeded) routing to Failed
- F6: Machine halts at Failed terminal state with the budget-exceeded condition recorded in the execution record
- F7: The classifier reads the completed execution and assigns Stuck or Divergent according to late-entry repetition

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Dispatcher enforces the step budget and emits BudgetExceeded when exceeded (srd003-async-dispatcher R6) |  |
| T2 | Machine::lookup routes BudgetExceeded to the Failed terminal state (srd001-machine-core R6) |  |
| T3 | Outcome Classifier: assigns Stuck or Divergent based on late-entry repetition (srd008-outcome-classifier R4, R5) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC4](../software-requirements/srd008-outcome-classifier.md#ac4)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC5](../software-requirements/srd008-outcome-classifier.md#ac5)

<!-- sc: S2 -->
### S2

A budget-exhausted execution is distinguishable from a cancelled one, so the classifier is never handed a cancelled run as a terminal outcome

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC8](../software-requirements/srd003-async-dispatcher.md#ac8)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)

<!-- field: out_of_scope -->
## Out of scope

- Dynamic dispatch (covered by rel00.4-uc001)
- Error recovery (covered by rel00.6-uc001)
- Checkpoint and resume (release 00.9, srd009-checkpoint-port)
