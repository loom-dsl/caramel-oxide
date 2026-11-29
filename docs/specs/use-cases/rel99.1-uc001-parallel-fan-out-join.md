---
id: rel99.1-uc001-parallel-fan-out-join
title: Parallel Fan-Out and Join
test_suite: test-rel99.1-parallel-fan-out-join
---

<!-- field: summary -->
## Summary

A machine declares a parallel state that fans one transition out into
concurrent branches and a join state that merges them under a declared
policy. The engine validates the constructs at load time, runs the branches
concurrently, resolves the join by policy, aggregates the branch results for
the next tool, and classifies the run deterministically regardless of how
the branches interleaved.

<!-- field: actor -->
## Actor

Developer running an agent whose machine declares concurrent branches

<!-- field: trigger -->
## Trigger

A run enters a parallel state through a fan-out transition

<!-- field: flow -->
## Flow

- F1: Load a machine whose states list declares a parallel state (branches, join) and a join state (policy, threshold where quorum)
- F2: Validate the parallel constructs: branch count, reference resolution, branch reachability to the join, signal coverage at branch entries and at the join
- F3: Dispatch until a transition's next names the parallel state; fan out one branch per declared entry
- F4: Run each branch through the ordinary dispatch cycle, recording each branch entry with its branch context
- F5: Resolve the join when its policy is satisfied; cancel still-running branches on early resolution at recorded boundaries
- F6: Emit JoinSucceeded or JoinFailed from the join state and route onward through ordinary transitions
- F7: Aggregate each branch's final result output keyed by branch entry name into the join Result for the next tool's builder
- F8: Fold branch entries into the execution record in declaration order and classify the completed run

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine schema: parallel and join state declarations parsed as a superset of the sequential schema (srd016-parallel-machines R1) |  |
| T2 | Validator: parallel construct checks joining the sequential validation pass (srd016-parallel-machines R2; srd012-validator R5) |  |
| T3 | Execution record: branch context, mid-fan-out position, declaration-order fold (srd016-parallel-machines R3) |  |
| T4 | Cancellation: token propagation into branches and join resolution under cancellation (srd016-parallel-machines R4) |  |
| T5 | Join policies: all_branches, first_success, quorum resolution and the aggregated join Result (srd016-parallel-machines R5) |  |
| T6 | Classifier: interleaving-invariant classification over the folded record (srd016-parallel-machines R6; srd008-outcome-classifier R6) |  |
| T7 | Dispatcher: the per-branch dispatch cycle is the sequential loop unchanged (srd003-async-dispatcher R1) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

A machine declaring parallel and join states loads and validates, and each malformed construct — too few branches, dangling references, a branch path reaching neither join nor terminal, uncovered signals — is rejected at load time naming the construct and rule

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC1](../software-requirements/srd016-parallel-machines.md#ac1)
- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC2](../software-requirements/srd016-parallel-machines.md#ac2)

<!-- sc: S2 -->
### S2

Each join policy resolves per its rule — all_branches on unanimous success or first failure, first_success on first success or unanimous failure, quorum on threshold met or unmeetable — emitting JoinSucceeded or JoinFailed, and early resolution cancels remaining branches with their partial executions retained

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)

<!-- sc: S3 -->
### S3

The join Result aggregates branch outputs keyed by branch entry name, with null for branches cancelled by early resolution, and the tool after the join receives it through its builder

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)

<!-- sc: S4 -->
### S4

A position serialized mid-fan-out restores with completed arrivals preserved and unresolved branches resuming at their recorded states without re-execution

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC3](../software-requirements/srd016-parallel-machines.md#ac3)

<!-- sc: S5 -->
### S5

Cancellation during a fan-out halts every branch at a recorded boundary, resolves the join, and leaves a resumable position distinguishable from completion

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC4](../software-requirements/srd016-parallel-machines.md#ac4)

<!-- sc: S6 -->
### S6

Two runs with identical per-branch traces and join resolutions produce identical serialized executions and identical outcome classes regardless of branch interleaving

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC3](../software-requirements/srd016-parallel-machines.md#ac3)
- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC6](../software-requirements/srd016-parallel-machines.md#ac6)

<!-- field: out_of_scope -->
## Out of scope

- Shared mutable state or mid-flight communication between branches (excluded by srd016-parallel-machines non_goals)
- Distribution of branches across wasmCloud instances (host platform's business per the VISION boundaries)
- Builder-language extensions for mapping the aggregated join Result beyond srd013-data-flow's existing contract
- Nested-parallel exercises beyond validation termination; a nested fan-out executes by the same rules and needs no separate scenario
- The boundary tool and nested engines (release 01.1, srd014-boundary-tool)
