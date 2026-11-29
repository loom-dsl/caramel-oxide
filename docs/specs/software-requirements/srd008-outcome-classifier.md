---
id: srd008-outcome-classifier
title: Outcome Classifier (Clean, Recovery, Stuck, Divergent from Trace)
---

<!-- field: problem -->
## Problem

Evaluation that reports only pass or fail says what happened, never why. When
a dashboard shows a middling success rate, three questions follow: is the
model too weak, are the tasks too hard, or is the harness misconfigured?
Pass/fail cannot distinguish them. Teams then debug the wrong layer — retuning
prompts when the model was cycling on identical calls, upgrading the model
when most tasks succeeded first-try and only the rest needed correction
cycles, or raising the budget when the agent was diverging into unrelated
calls.

Each mode has a different fix. Cycling wants a prompt or model change; budget
exhaustion after productive correction wants more budget; aimless exploration
wants tighter machine or tool constraints; correct first-attempt execution
wants nothing. Convergence classification gives each mode a name, a detection
rule, and a remediation. It is mechanical — no inference in the classifier —
and deterministic: the same execution always yields the same type.

We need a pure function that reads a completed execution trace and assigns
exactly one of four convergence types — Clean, Recovery, Stuck, or Divergent
— from the transition patterns alone. The classifier holds no model access,
no tool access, and no workspace access; only the trace. This is VISION
success criterion #3.

<!-- field: goals -->
## Goals

- G1: Define a pure, inference-free classifier function from execution to convergence type
- G2: Assign exactly one of Clean, Recovery, Stuck, or Divergent per completed execution
- G3: Detect retry cycles by counting returns from a validation state to a composing state, where a validation state and a composing state are identified by the State role declared in srd001-machine-core (R2.4-R2.6), not by parsing state names
- G4: Detect repetition by counting the same (state, tool) pair in the late entries of the execution
- G5: Make the repetition threshold and late-entries window configurable at construction
- G6: Guarantee determinism so the same execution always yields the same type, cacheable and diffable

<!-- req: R1 -->
## R1 - Classifier Function

<!-- req: R1.1 -->
### R1.1

The classifier must be a pure function that accepts an execution record (a slice of (state, signal, tool, result) tuples from srd003-async-dispatcher R1.4) and returns exactly one Convergence value.

<!-- req: R1.2 -->
### R1.2

The Convergence type must be an enum with exactly four variants — Clean, Recovery, Stuck, and Divergent — deriving Clone, Copy, Debug, PartialEq, and Eq.

<!-- req: R1.3 -->
### R1.3

The classifier must hold no access to the model, the registry, the workspace, or any tool; it reads only the arguments passed in.

<!-- req: R1.4 -->
### R1.4

The classifier must accept a repetition threshold and a late-entries window size, both covered in R7, as a configuration struct parameter rather than through a constructor, since the classifier holds no state of its own.

<!-- req: R1.5 -->
### R1.5

The classifier must assign a type for every completed-or-exhausted execution; classification is exhaustive and total.

<!-- req: R1.6 -->
### R1.6

The classifier must accept the ValidatedMachine whose execution it classifies so it can read each State's role (srd001-machine-core R2.4) to identify validation and composing states for retry-cycle detection. The machine is pure data (no behaviour, no model, no tool), so reading roles from it does not violate R1.3. The classifier takes it by shared reference and does not call lookup or any other method that depends on the registry.

<!-- req: R1.7 -->
### R1.7

A cancelled execution (srd003-async-dispatcher R8.4) must not be passed to the classifier. Cancellation is not a convergence outcome, and classifying one would report Stuck or Divergent for a run the operator stopped.

<!-- req: R2 -->
## R2 - Clean

<!-- req: R2.1 -->
### R2.1

The classifier must assign Clean when the execution reached a success terminal state and no retry cycle occurred.

<!-- req: R2.2 -->
### R2.2

A retry cycle is a return from a validation state to a composing state, counted once per return as specified in R3. A validation state is a State whose role is StateRole::Validation and a composing state is a State whose role is StateRole::Composing, as declared in srd001-machine-core R2.4-R2.6. The classifier reads the role from each State in the machine; it does not infer the role from the state's name.

<!-- req: R2.3 -->
### R2.3

Clean indicates the run handled its task on the first approach without correction.

<!-- req: R3 -->
## R3 - Recovery

<!-- req: R3.1 -->
### R3.1

The classifier must assign Recovery when the execution reached a success terminal state and one or more retry cycles occurred.

<!-- req: R3.2 -->
### R3.2

Each return from a validation state to a composing state in the trace counts as one retry cycle; consecutive retries count separately. Validation and composing states are identified by the State role (srd001-machine-core R2.4-R2.6), not by parsing state names.

<!-- req: R3.3 -->
### R3.3

Recovery indicates the run self-corrected after one or more validation failures before succeeding.

<!-- req: R4 -->
## R4 - Stuck

<!-- req: R4.1 -->
### R4.1

The classifier must assign Stuck when the execution reached a failure terminal state or was halted by budget exhaustion and the repetition detector flagged repeated (state, tool) dispatches in the late entries.

<!-- req: R4.2 -->
### R4.2

Stuck indicates the agent was cycling on identical calls without progress; the fix is a prompt or model change.

<!-- req: R5 -->
## R5 - Divergent

<!-- req: R5.1 -->
### R5.1

The classifier must assign Divergent when the execution reached a failure terminal state or was halted by budget exhaustion and no repetition was flagged in the late entries.

<!-- req: R5.2 -->
### R5.2

Divergent indicates the agent was making varied but unproductive calls and not converging; the fix is tighter machine or tool constraints.

<!-- req: R6 -->
## R6 - Determinism

<!-- req: R6.1 -->
### R6.1

The same execution record must always yield the same Convergence value for a given classifier configuration.

<!-- req: R6.2 -->
### R6.2

The classifier must perform no I/O, hold no mutable state between calls, and depend on no source of nondeterminism (no clock, no random, no network).

<!-- req: R6.3 -->
### R6.3

The classifier output must be cacheable and diffable so two runs over the same execution compare equal.

<!-- req: R6.4 -->
### R6.4

Where the classifier iterates a collection to count repetition, it must iterate in a deterministic order. Counting through a HashMap and then reading results back in iteration order is prohibited, because that order varies between runs of the same binary.

<!-- req: R7 -->
## R7 - Threshold Configuration

<!-- req: R7.1 -->
### R7.1

The classifier configuration must carry a repetition threshold (a positive integer); a (state, tool) pair recurring at or above this count within the late-entries window flags repetition.

<!-- req: R7.2 -->
### R7.2

The classifier configuration must carry a late-entries window size (a positive integer); the window is the trailing N entries of the execution over which repetition is counted.

<!-- req: R7.3 -->
### R7.3

The repetition threshold must default to a reasonable value (e.g., 3) and the late-entries window must default to a reasonable fraction of the execution (e.g., the final 20 entries), supplied through a Default implementation on the configuration struct.

<!-- req: R7.4 -->
### R7.4

The classifier must apply the decision tree in a fixed order — terminal state first (success vs failure), then cycle count (zero vs one or more) on success, then repetition flag on failure.

<!-- field: non_goals -->
## Non-goals

- We do not define the execution record or the (state, signal, tool, result) tuple. That is srd003-async-dispatcher.
- We do not define the Machine, its states, or its transitions. That is srd001-machine-core.
- We do not implement the dispatch loop that produces the execution. That is srd003-async-dispatcher.
- We do not record infrastructure errors (rate limits, outages, auth failures) before the classifier runs; those are a separate concern recorded upstream of classification.
- We do not define subtypes of the four convergence types; subtypes arrive in a later release when failure modes demand them.
- We do not implement grid evaluation, per-model aggregation, or CI regression gates; those are evaluation-harness concerns built on top of this classifier.
- We do not classify cancelled executions. R1.7 excludes them; cancellation is an operator action, not a convergence outcome.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The classifier is a pure function accepting an execution record and the ValidatedMachine whose execution it classifies, returning exactly one Convergence variant with no model, tool, or workspace access, and rejecting cancelled executions as specified in R1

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

Clean is assigned when the execution reached a success terminal state and zero retry cycles occurred, where a retry cycle is a return from a Validation-role state to a Composing-role state read from the machine, as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)

<!-- ac: AC3 -->
### AC3

Recovery is assigned when the execution reached a success terminal state and one or more retry cycles (Validation-role to Composing-role returns, identified by State role not state name) occurred, as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)

<!-- ac: AC4 -->
### AC4

Stuck is assigned when the execution reached a failure terminal state or budget exhaustion and the repetition detector flagged repeated (state, tool) dispatches in the late entries, as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)

<!-- ac: AC5 -->
### AC5

Divergent is assigned when the execution reached a failure terminal state or budget exhaustion and no repetition was flagged in the late entries, as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)

<!-- ac: AC6 -->
### AC6

The same execution record always yields the same Convergence value for a given configuration, with no I/O, no mutable state, no source of nondeterminism, and no dependence on hash-map iteration order, as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)

<!-- ac: AC7 -->
### AC7

The repetition threshold and late-entries window size are carried in a configuration struct with a Default implementation, and the decision tree is applied in the order terminal state then cycle count then repetition flag, as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)
