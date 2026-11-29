---
id: test-rel99.1-parallel-fan-out-join
title: Release 99.1 test suite
release: "99.1"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Cases that drive the dispatch loop are async and carry #[tokio::test],
  the native test harness's async entry point. Each case's test names
  the Rust function that implements it, per docs/constitutions/testing.yaml
  T1 and T3. Fake tools signal their completion through test-controlled
  gates so a case can force a branch arrival order without sleeping.

<!-- field: traces -->
## Traces

- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel99_1/uc001.rs
- suite_command: cargo test --test rel99_1
- case_command: cargo test rel99_1_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the parallel-machine implementation (schema extension, validator obligations, fan-out dispatch, join resolution)
- The sequential dispatch loop, validator, and classifier from releases 00.0 through 00.6 pass their suites, since the parallel constructs compose with them

<!-- field: test_cases -->
## Test cases

<!-- case: rel99.1-uc001-S1-valid-parallel-machine-loads-and-validates -->
### rel99.1-uc001-S1-valid-parallel-machine-loads-and-validates

S1: load-time acceptance and rejection of parallel constructs

<!-- field: use_case -->
#### Use case

[rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: test -->
#### Test

rel99_1_uc001_s1_valid_parallel_machine_loads_and_validates

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: start (initial), gather (parallel: branches [fetch_a, fetch_b], join: merge),
          merge (join: policy all_branches), done (terminal)
  transitions route start -> gather on ToolDone; fetch_a and fetch_b each
  dispatch one tool and route to merge on ToolDone; merge routes to done
  on JoinSucceeded and on JoinFailed
- operation: load machine.yaml, run the validator

<!-- field: expected -->
#### Expected

- Machine::from_path returns Ok
- validation returns a ValidatedMachine
- the parallel declaration exposes branches [fetch_a, fetch_b] and join merge
- the join declaration exposes policy all_branches

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC1](../software-requirements/srd016-parallel-machines.md#ac1)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S1](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s1)

<!-- case: rel99.1-uc001-S1-single-branch-parallel-state-rejected -->
### rel99.1-uc001-S1-single-branch-parallel-state-rejected

S1: load-time acceptance and rejection of parallel constructs

<!-- field: use_case -->
#### Use case

[rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: test -->
#### Test

rel99_1_uc001_s1_single_branch_parallel_state_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: a parallel state declaring branches [only_one] and a join
- operation: load, then validate

<!-- field: expected -->
#### Expected

- validation fails naming the parallel state and the two-branch minimum (srd016 R2.1)
- no tool runs

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC2](../software-requirements/srd016-parallel-machines.md#ac2)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S1](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s1)

<!-- case: rel99.1-uc001-S1-join-without-declaration-rejected -->
### rel99.1-uc001-S1-join-without-declaration-rejected

S1: load-time acceptance and rejection of parallel constructs

<!-- field: use_case -->
#### Use case

[rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: test -->
#### Test

rel99_1_uc001_s1_join_without_declaration_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: a parallel state whose join field names a state carrying no policy
- operation: load, then validate

<!-- field: expected -->
#### Expected

- validation fails naming the parallel state, the named state, and the missing join declaration (srd016 R2.1)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC2](../software-requirements/srd016-parallel-machines.md#ac2)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S1](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s1)

<!-- case: rel99.1-uc001-S1-branch-reaching-neither-join-nor-terminal-rejected -->
### rel99.1-uc001-S1-branch-reaching-neither-join-nor-terminal-rejected

S1: load-time acceptance and rejection of parallel constructs

<!-- field: use_case -->
#### Use case

[rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: test -->
#### Test

rel99_1_uc001_s1_branch_reaching_neither_join_nor_terminal_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  branch entry loop_a whose transitions cycle loop_a -> loop_b -> loop_a
  with no path to the join or any terminal state
- operation: load, then validate

<!-- field: expected -->
#### Expected

- validation fails with unreachable-join naming loop_a and the cycle states (srd016 R2.3)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC2](../software-requirements/srd016-parallel-machines.md#ac2)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S1](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s1)

<!-- case: rel99.1-uc001-S1-unhandled-join-signal-rejected -->
### rel99.1-uc001-S1-unhandled-join-signal-rejected

S1: load-time acceptance and rejection of parallel constructs

<!-- field: use_case -->
#### Use case

[rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md)

<!-- field: test -->
#### Test

rel99_1_uc001_s1_unhandled_join_signal_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: a join state with a transition on JoinSucceeded but none on JoinFailed
- operation: load, then validate

<!-- field: expected -->
#### Expected

- validation fails naming the join state and the uncovered JoinFailed signal (srd016 R2.4)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC2](../software-requirements/srd016-parallel-machines.md#ac2)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S1](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s1)

<!-- case: rel99.1-uc001-S2-all-branches-unanimous-success -->
### rel99.1-uc001-S2-all-branches-unanimous-success

S2: join policies resolve per their rules

<!-- field: test -->
#### Test

rel99_1_uc001_s2_all_branches_unanimous_success

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches, join policy all_branches
- tools: both branch tools emit ToolDone
- operation: engine.run(&token).await

<!-- field: expected -->
#### Expected

- the join emits JoinSucceeded after both arrivals
- the run continues through the join's JoinSucceeded transition to the terminal state

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S2](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s2)

<!-- case: rel99.1-uc001-S2-all-branches-fails-on-first-failure -->
### rel99.1-uc001-S2-all-branches-fails-on-first-failure

S2: join policies resolve per their rules

<!-- field: test -->
#### Test

rel99_1_uc001_s2_all_branches_fails_on_first_failure

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches, join policy all_branches
- tools: branch one's tool emits ToolFailed while branch two's tool is gated open
- operation: engine.run(&token).await

<!-- field: expected -->
#### Expected

- the join emits JoinFailed on the failed arrival without waiting for branch two
- branch two is cancelled at a recorded boundary and its partial execution remains recorded (srd016 R5.5)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S2](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s2)

<!-- case: rel99.1-uc001-S2-first-success-resolves-early-and-cancels -->
### rel99.1-uc001-S2-first-success-resolves-early-and-cancels

S2: join policies resolve per their rules

<!-- field: test -->
#### Test

rel99_1_uc001_s2_first_success_resolves_early_and_cancels

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches, join policy first_success
- tools: branch one's tool emits ToolDone while branch two's tool is gated open
- operation: engine.run(&token).await

<!-- field: expected -->
#### Expected

- the join emits JoinSucceeded on the first success arrival
- branch two is cancelled and appears in the join aggregate with a null output (srd016 R5.7)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S2](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s2)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S3](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s3)

<!-- case: rel99.1-uc001-S2-quorum-met-at-threshold -->
### rel99.1-uc001-S2-quorum-met-at-threshold

S2: join policies resolve per their rules

<!-- field: test -->
#### Test

rel99_1_uc001_s2_quorum_met_at_threshold

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: three branches, join policy quorum with threshold 2
- tools: two branch tools emit ToolDone, the third is gated open
- operation: engine.run(&token).await

<!-- field: expected -->
#### Expected

- the join emits JoinSucceeded when the second success arrives
- the third branch is cancelled per srd016 R5.5

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S2](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s2)

<!-- case: rel99.1-uc001-S2-quorum-unmeetable-fails-early -->
### rel99.1-uc001-S2-quorum-unmeetable-fails-early

S2: join policies resolve per their rules

<!-- field: test -->
#### Test

rel99_1_uc001_s2_quorum_unmeetable_fails_early

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: three branches, join policy quorum with threshold 3
- tools: one branch tool emits ToolFailed, the others are gated open
- operation: engine.run(&token).await

<!-- field: expected -->
#### Expected

- the join emits JoinFailed as soon as the failure makes threshold 3 impossible
- remaining branches are cancelled with partial executions retained

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S2](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s2)

<!-- case: rel99.1-uc001-S3-join-aggregates-branch-outputs-by-entry-name -->
### rel99.1-uc001-S3-join-aggregates-branch-outputs-by-entry-name

S3: aggregated join result feeds the next tool

<!-- field: test -->
#### Test

rel99_1_uc001_s3_join_aggregates_branch_outputs_by_entry_name

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches fetch_a and fetch_b, all_branches, a recording tool after the join
- tools: fetch_a's tool outputs "alpha", fetch_b's tool outputs "beta"
- operation: engine.run(&token).await; inspect the post-join tool's received parameters

<!-- field: expected -->
#### Expected

- the join Result output maps fetch_a to "alpha" and fetch_b to "beta" (srd016 R5.7)
- the post-join tool receives the aggregate through the default builder

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC5](../software-requirements/srd016-parallel-machines.md#ac5)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S3](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s3)

<!-- case: rel99.1-uc001-S4-mid-fan-out-position-restores-and-resumes -->
### rel99.1-uc001-S4-mid-fan-out-position-restores-and-resumes

S4: resume across a fan-out boundary

<!-- field: test -->
#### Test

rel99_1_uc001_s4_mid_fan_out_position_restores_and_resumes

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches, all_branches
- tools: branch one's tool completes and its arrival is recorded; branch two is gated open
- operation:
  serialize the position after branch one's arrival; drop the engine;
  restore into a new engine and resume with branch two's gate released

<!-- field: expected -->
#### Expected

- the restored position lists branch one as arrived and branch two at its recorded state (srd016 R3.2)
- resume does not re-execute branch one's recorded tool (srd016 R3.3)
- the join resolves and the run completes

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC3](../software-requirements/srd016-parallel-machines.md#ac3)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S4](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s4)

<!-- case: rel99.1-uc001-S5-cancellation-halts-branches-at-recorded-boundaries -->
### rel99.1-uc001-S5-cancellation-halts-branches-at-recorded-boundaries

S5: cancellation during fan-out

<!-- field: test -->
#### Test

rel99_1_uc001_s5_cancellation_halts_branches_at_recorded_boundaries

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches whose tools are gated to run multiple transitions
- operation: cancel the engine's token after each branch records at least one entry

<!-- field: expected -->
#### Expected

- each branch halts at a recorded boundary; no torn entries (srd016 R4.2)
- the join resolves under cancellation instead of waiting
- the run reports cancelled, distinguishable from completion and budget exhaustion (srd016 R4.3)
- the serialized position satisfies the resume contract

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC4](../software-requirements/srd016-parallel-machines.md#ac4)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S5](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s5)

<!-- case: rel99.1-uc001-S6-identical-branch-traces-fold-and-classify-identically -->
### rel99.1-uc001-S6-identical-branch-traces-fold-and-classify-identically

S6: interleaving invariance

<!-- field: test -->
#### Test

rel99_1_uc001_s6_identical_branch_traces_fold_and_classify_identically

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two branches, all_branches, both branches recording two transitions each
- operation:
  run twice with gates forcing opposite arrival orders (a before b, then
  b before a); serialize both executions; classify both

<!-- field: expected -->
#### Expected

- the two serialized executions are byte-identical (srd016 R3.4)
- the two outcome classes are identical (srd016 R6.1)

<!-- field: traces -->
#### Traces

- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC3](../software-requirements/srd016-parallel-machines.md#ac3)
- [srd016-parallel-machines](../software-requirements/srd016-parallel-machines.md) [AC6](../software-requirements/srd016-parallel-machines.md#ac6)
- [rel99.1-uc001-parallel-fan-out-join](../use-cases/rel99.1-uc001-parallel-fan-out-join.md) [S6](../use-cases/rel99.1-uc001-parallel-fan-out-join.md#s6)
