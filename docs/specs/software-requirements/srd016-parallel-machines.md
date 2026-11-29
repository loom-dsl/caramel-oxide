---
id: srd016-parallel-machines
title: Parallel Machines (Fan-Out, Join Policies, Concurrent Branches)
---

<!-- field: problem -->
## Problem

The machine of srd001-machine-core declares one sequential dispatch cycle:
one current state, one signal, one tool at a time. Agent work is not always
sequential. A research machine wants three retrieval tools running at once;
a validation machine wants to try two independent checks and proceed when
either passes; a generation machine wants to produce candidates concurrently
and continue once enough of them arrive. Today that concurrency can only
live outside the engine, in harness code, where it is invisible to the
validator, absent from the execution record, and different on every host.

We extend the machine schema so that concurrency is declared in the YAML:
a parallel state fans a transition out into concurrent branches, and a join
state merges them under a declared policy. The constructs are data, so the
validator checks them at load time, the execution record captures every
branch, and the classifier still assigns one deterministic outcome.
ARCHITECTURE design decision 10 fixes the direction: machine authors never
touch a thread, a task handle, or a lock, and the engine realizes branches
however the platform allows — concurrent tasks natively, host-scheduled
work in a WASM component. This SRD defines the schema, the validation
obligations, the execution-record semantics, the cancellation contract, the
join policies, and the classification guarantee.

<!-- field: goals -->
## Goals

- G1: Declare fan-out and join in machine.yaml so concurrency is readable, diffable data
- G2: Validate every parallel construct at load time with the same rigor srd012-validator applies to sequential ones
- G3: Record branch executions so the resume and audit properties of ARCHITECTURE design decision 5 survive fan-out
- G4: Propagate cancellation into branches and halt each at a recorded boundary per design decisions 6 and 9
- G5: Resolve joins under a closed set of declared policies with defined signals for every outcome
- G6: Keep outcome classification deterministic and invariant under branch interleaving

<!-- req: R1 -->
## R1 - Schema

<!-- req: R1.1 -->
### R1.1

The machine.yaml schema must accept a parallel state declaration: a states entry with a name, an optional role, a branches field listing two or more branch entry state names, and a join field naming the join state. The presence of branches and join is what makes the entry a parallel state; no new top-level section and no separate file format is introduced.

<!-- req: R1.2 -->
### R1.2

The machine.yaml schema must accept a join state declaration: a states entry with a name, a policy field holding one of all_branches, first_success, or quorum, and a threshold field holding a positive integer required when and only when the policy is quorum. A quorum threshold must be at least one and at most the number of branches of the parallel state that names this join.

<!-- req: R1.3 -->
### R1.3

A transition whose next field names a parallel state is a fan-out transition. It must be stored as an ordinary Transition per srd001-machine-core R3; fan-out is a property of the target state, not a new transition form.

<!-- req: R1.4 -->
### R1.4

Branch entry states, the states reachable from them, and the join state must live in the machine's single state namespace. A branch is the subgraph reachable from its entry state up to the join; it is not a nested machine and not a separate document.

<!-- req: R1.5 -->
### R1.5

A machine that declares no parallel states must parse, validate, and execute identically to the schema of srd001-machine-core R5.6. The parallel schema is a superset; existing machines are unaffected.

<!-- req: R1.6 -->
### R1.6

The loaded representation must extend the Machine of srd001-machine-core with the parallel declarations preserved — for each parallel state its branch entry names and join name, for each join state its policy and threshold — exposed through accessor methods, so the validator and dispatcher read declarations, not raw YAML.

<!-- req: R1.7 -->
### R1.7

The join policy set is closed: all_branches, first_success, and quorum, represented as an enum. Extending the set is a schema change carrying new validation obligations, not a user extension point.

<!-- req: R2 -->
## R2 - Validation

<!-- req: R2.1 -->
### R2.1

The validator must reject a parallel state that declares fewer than two branches, a branches list naming a state that does not exist, or a join field naming a state that carries no join declaration.

<!-- req: R2.2 -->
### R2.2

The validator must reject a join declaration that no parallel state references, and a join state that is also a branch entry of the same parallel state.

<!-- req: R2.3 -->
### R2.3

The validator must confirm that from every branch entry state, every path reaches the declared join state or a terminal state of the machine. A branch path that can loop forever without touching either is unreachable-join, a load-time error reported with the branch entry and the states on the offending cycle.

<!-- req: R2.4 -->
### R2.4

The validator must extend signal coverage per srd012-validator to the parallel constructs: for every signal that can enter the parallel state, each branch entry must handle that signal; and for every signal the join can emit under its policy (R5), the join state must have a transition handling it.

<!-- req: R2.5 -->
### R2.5

A branch may contain a nested parallel state; its branches and join fall under the same obligations, and the nested join must be reachable inside the enclosing branch. Validation must terminate because the state set is finite and each parallel state is visited once.

<!-- req: R2.6 -->
### R2.6

Every validation failure must report the parallel state or join state involved, the rule violated, and the offending states or signals, in the error style of srd012-validator R5.

<!-- req: R3 -->
## R3 - Execution Record

<!-- req: R3.1 -->
### R3.1

Branch execution entries must be recorded in the execution with a branch context: the parallel state name, the branch entry name, and the fan-out occurrence, so a machine that enters the same parallel state twice records the two fan-outs distinguishably. Trunk entries carry no branch context.

<!-- req: R3.2 -->
### R3.2

The engine position during a fan-out must be serializable after any tool completes in any branch. The position comprises the trunk position at the parallel state plus, per unresolved branch, that branch's current state and last signal.

<!-- req: R3.3 -->
### R3.3

Resume from a position captured mid-fan-out must re-enter each unresolved branch at its recorded state without re-executing recorded tools, and must not restart branches whose arrival at the join is already recorded.

<!-- req: R3.4 -->
### R3.4

Branch entries must fold into the trunk record at the join in a defined order — by branch declaration order, not by arrival time — so two runs with identical branch traces produce identical serialized executions regardless of interleaving.

<!-- req: R4 -->
## R4 - Cancellation

<!-- req: R4.1 -->
### R4.1

The engine's cancellation token (the construction-time binding of ARCHITECTURE design decision 9) must propagate into every branch; each branch checks it between its own transitions exactly as the trunk loop does per srd003-async-dispatcher R8.

<!-- req: R4.2 -->
### R4.2

A cancelled fan-out must halt every branch at a recorded boundary, and the join must observe the cancellation and resolve rather than wait for arrivals that will never come.

<!-- req: R4.3 -->
### R4.3

A run cancelled during a fan-out must remain distinguishable from a completed and from a budget-exhausted run per srd003-async-dispatcher R8.4, and its serialized position must satisfy R3.2 so it is resumable.

<!-- req: R5 -->
## R5 - Join Semantics

<!-- req: R5.1 -->
### R5.1

Each branch arrives at the join with its final signal. An arrival is a success when its signal is in the join's success set; the success set is the singleton ToolDone unless the join declaration lists success_signals explicitly.

<!-- req: R5.2 -->
### R5.2

Policy all_branches must emit JoinSucceeded after all branches arrive with success, and JoinFailed as soon as any branch arrives without success.

<!-- req: R5.3 -->
### R5.3

Policy first_success must emit JoinSucceeded as soon as any branch arrives with success, and JoinFailed after all branches arrive without success.

<!-- req: R5.4 -->
### R5.4

Policy quorum must emit JoinSucceeded as soon as successful arrivals reach the threshold, and JoinFailed as soon as enough branches have arrived without success that the threshold can no longer be met.

<!-- req: R5.5 -->
### R5.5

When a policy resolves before every branch has arrived, the engine must cancel the still-running branches through the R4 mechanism — the same recorded-boundary cancellation as design decision 6, not a second path. Their partial executions remain in the record, marked cancelled by the fan-out resolution.

<!-- req: R5.6 -->
### R5.6

JoinSucceeded and JoinFailed must be well-known signals; the join state routes onward through ordinary transitions on them, which R2.4 obliges the validator to find handled.

<!-- req: R5.7 -->
### R5.7

The join must produce a Result whose output aggregates each branch's final Result output keyed by branch entry name, so the data-flow builder of srd013-data-flow has a defined input for the tool dispatched after the join. Branches cancelled by early resolution appear with a null output under their name.

<!-- req: R5.8 -->
### R5.8

A branch path that reaches a terminal state of the machine instead of the join halts the entire run: the fan-out resolves by termination, remaining branches are cancelled per R5.5, and the machine ends in that terminal state. This is the declared escape hatch for fatal paths inside a branch.

<!-- req: R6 -->
## R6 - Classification

<!-- req: R6.1 -->
### R6.1

The outcome class of a run must be invariant under branch interleaving: two executions with identical per-branch traces and identical join resolutions must classify identically, regardless of the order in which branch entries were recorded during the run.

<!-- req: R6.2 -->
### R6.2

The classifier must consume the folded record of R3.4, in which branch entries appear in declaration order, so srd008-outcome-classifier operates on a deterministic serialization and needs no concurrency awareness of its own.

<!-- req: R6.3 -->
### R6.3

Role-based cycle detection per srd008-outcome-classifier G3 must apply within each branch's trace as it does on the trunk; a retry cycle inside one branch is the same evidence of Recovery it would be sequentially.

<!-- field: non_goals -->
## Non-goals

- We do not permit shared mutable state between branches. Branches communicate only through their Results at the join; a tool that wants cross-branch coordination mid-flight is out of scope by design decision 10.
- We do not name thread, task, or executor primitives in this contract. Realization is the platform's business per design decision 9; natively the branches run as concurrent tasks under the engine's spawner, and a WASM host schedules them its own way.
- We do not define multi-agent communication. Branches are one engine's concurrent work on one machine, not agents addressing each other.
- We do not distribute branches across wasmCloud instances. This SRD specifies concurrency within one engine; cross-instance orchestration belongs to the host platform per the VISION's boundaries.
- We do not extend the data-flow builder language beyond the aggregated join Result of R5.7. How a builder maps that aggregate into the next tool's parameters is srd013-data-flow's contract.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The schema accepts parallel and join state declarations with branches, join, policy, threshold, and optional success_signals fields, stores fan-out transitions as ordinary transitions, keeps one state namespace, leaves parallel-free machines unchanged, and exposes the declarations through accessors as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)

<!-- ac: AC2 -->
### AC2

The validator rejects malformed parallel constructs — too few branches, dangling references, unreferenced or self-referential joins, branch paths that reach neither join nor terminal, uncovered entry or join signals — reporting the construct, rule, and offenders, and terminates on nested parallel states as specified in R2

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

Branch entries carry branch context with fan-out occurrence, the mid-fan-out position serializes after any tool completion, resume re-enters unresolved branches without re-execution, and the record folds in declaration order as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

Cancellation propagates into every branch, halts each at a recorded boundary, resolves the join, and leaves a resumable position distinguishable from completion and budget exhaustion as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- ac: AC5 -->
### AC5

Each policy emits JoinSucceeded or JoinFailed exactly per its resolution rule, early resolution cancels remaining branches through the R4 mechanism with their partial executions retained, the join aggregates branch outputs keyed by entry name, and a branch reaching a terminal state halts the run as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)
- [R5.5](#r55)
- [R5.6](#r56)
- [R5.7](#r57)
- [R5.8](#r58)

<!-- ac: AC6 -->
### AC6

Classification is invariant under branch interleaving, consumes the declaration-ordered fold, and applies role-based cycle detection within branches as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
