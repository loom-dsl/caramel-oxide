---
id: test-rel00.5-budget-exhaustion
title: Release 00.5 test suite
release: "00.5"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case's test names the Rust function that implements it, per
  docs/constitutions/testing.yaml T1 and T3.

<!-- field: traces -->
## Traces

- [rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_5/uc001.rs
- suite_command: cargo test --test rel00_5
- case_command: cargo test rel00_5_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.5 implementation (the classifier, StateRole on State, and Dispatcher budget enforcement)

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.5-uc001-S1-clean-success-with-no-retry-cycles -->
### rel00.5-uc001-S1-clean-success-with-no-retry-cycles

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_clean_success_with_no_retry_cycles

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
  1. - name: Validating
     - role: validation
  1. - name: Succeeded
     - role: plain
     - terminal: true
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Validating
     - tool: validate
- terminal_success: true
- operation: let convergence = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Clean

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC2](../software-requirements/srd008-outcome-classifier.md#ac2)

<!-- case: rel00.5-uc001-S1-recovery-after-validation-to-composing-return -->
### rel00.5-uc001-S1-recovery-after-validation-to-composing-return

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_recovery_after_validation_to_composing_return

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
  1. - name: Validating
     - role: validation
  1. - name: Succeeded
     - role: plain
     - terminal: true
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Validating
     - tool: validate
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Succeeded
     - tool: finish
- terminal_success: true
- operation: let convergence = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Recovery
- the retry cycle is detected by StateRole (Validation to Composing), not by state name

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.5-uc001-S1-stuck-on-budget-exhaustion-with-repetition -->
### rel00.5-uc001-S1-stuck-on-budget-exhaustion-with-repetition

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_stuck_on_budget_exhaustion_with_repetition

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
  1. - name: Failed
     - role: plain
     - terminal: true
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Composing
     - tool: invoke_llm
- terminal_success: false
- operation:
  let config = ClassifierConfig { repetition_threshold: 3, late_window: 20 };
  let convergence = classify(&machine, &execution, false, &config);

<!-- field: expected -->
#### Expected

- convergence == Convergence::Stuck
- the (Composing, invoke_llm) pair recurs at the threshold within the late-entries window

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC4](../software-requirements/srd008-outcome-classifier.md#ac4)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC7](../software-requirements/srd008-outcome-classifier.md#ac7)

<!-- case: rel00.5-uc001-S1-divergent-on-budget-exhaustion-without-repetition -->
### rel00.5-uc001-S1-divergent-on-budget-exhaustion-without-repetition

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_divergent_on_budget_exhaustion_without_repetition

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
  1. - name: Failed
     - role: plain
     - terminal: true
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Composing
     - tool: parse
  1. - state: Composing
     - tool: search
- terminal_success: false
- operation: let convergence = classify(&machine, &execution, false, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Divergent
- no (state, tool) pair recurs at or above the threshold in the late entries

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC5](../software-requirements/srd008-outcome-classifier.md#ac5)

<!-- case: rel00.5-uc001-S1-determinism-same-execution-same-type -->
### rel00.5-uc001-S1-determinism-same-execution-same-type

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_determinism_same_execution_same_type

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
  1. - name: Validating
     - role: validation
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Validating
     - tool: validate
  1. - state: Composing
     - tool: invoke_llm
- operation:
  let first = classify(&machine, &execution, true, &ClassifierConfig::default());
  let second = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- first == second
- the classifier holds no mutable state between calls and performs no I/O, clock, random, or network access
- repeated runs of the same binary agree, because the repetition count does not read results back in HashMap iteration order

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC6](../software-requirements/srd008-outcome-classifier.md#ac6)

<!-- case: rel00.5-uc001-S1-threshold-and-window-configurable-with-defaults -->
### rel00.5-uc001-S1-threshold-and-window-configurable-with-defaults

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_threshold_and_window_configurable_with_defaults

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
- execution:
  1. - state: Composing
     - tool: invoke_llm
  1. - state: Composing
     - tool: invoke_llm
- operation:
  let default_config = ClassifierConfig::default();
  let custom = ClassifierConfig { repetition_threshold: 2, late_window: 20 };
  let with_default = classify(&machine, &execution, false, &default_config);
  let with_custom = classify(&machine, &execution, false, &custom);

<!-- field: expected -->
#### Expected

- the Default implementation gives repetition_threshold 3 and late_window 20
- with_default == Convergence::Divergent, since the count of 2 is below the threshold of 3
- with_custom == Convergence::Stuck, since the count of 2 meets the threshold of 2
- the decision tree applies terminal state first, then cycle count on success, then repetition flag on failure

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC7](../software-requirements/srd008-outcome-classifier.md#ac7)

<!-- case: rel00.5-uc001-S1-state-role-read-from-machine-not-name-matched -->
### rel00.5-uc001-S1-state-role-read-from-machine-not-name-matched

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_state_role_read_from_machine_not_name_matched

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Builder
     - role: composing
  1. - name: Checker
     - role: validation
  1. - name: Done
     - role: plain
     - terminal: true
- execution:
  1. - state: Builder
     - tool: build
  1. - state: Checker
     - tool: check
  1. - state: Builder
     - tool: build
  1. - state: Done
     - tool: finish
- terminal_success: true
- operation: let convergence = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Recovery
- the validation state is named "Checker" and the composing state is named "Builder"; neither name contains "valid" or "compos", so name-matching would miss the cycle, and role-based detection catches it

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.5-uc001-S1-empty-and-single-entry-executions-are-total -->
### rel00.5-uc001-S1-empty-and-single-entry-executions-are-total

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_empty_and_single_entry_executions_are_total

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
- execution_empty: []
- execution_single:
  1. - state: Composing
     - tool: invoke_llm
- operation:
  let empty_success = classify(&machine, &[], true, &ClassifierConfig::default());
  let empty_failure = classify(&machine, &[], false, &ClassifierConfig::default());
  let single_success = classify(&machine, &single, true, &ClassifierConfig::default());
  let single_failure = classify(&machine, &single, false, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- empty_success == Convergence::Clean
- empty_failure == Convergence::Divergent
- single_success == Convergence::Clean
- single_failure == Convergence::Divergent
- classification is exhaustive and total for every execution

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)

<!-- case: rel00.5-uc001-S1-cancelled-execution-is-not-classified -->
### rel00.5-uc001-S1-cancelled-execution-is-not-classified

S1: The dispatcher halts with BudgetExceeded after the step budget is exceeded and the machine routes to Failed; the classifier assigns Stuck or Divergent based on late-entry repetition (srd008 AC4, AC5).

<!-- field: use_case -->
#### Use case

[rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_cancelled_execution_is_not_classified

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Composing
     - role: composing
- execution:
  1. - state: Composing
     - tool: invoke_llm
- operation:
  run the dispatch loop with a token cancelled after the first tool,
  then inspect the halt reason before classifying

<!-- field: expected -->
#### Expected

- the halt reason reports cancellation, distinct from reaching a terminal state and from budget exhaustion
- the caller does not pass a cancelled execution to the classifier, so an operator-stopped run is never reported as Stuck or Divergent

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC1](../software-requirements/srd008-outcome-classifier.md#ac1)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC8](../software-requirements/srd003-async-dispatcher.md#ac8)
- [rel00.5-uc001-budget-exhaustion](../use-cases/rel00.5-uc001-budget-exhaustion.md) [S2](../use-cases/rel00.5-uc001-budget-exhaustion.md#s2)

<!-- case: rel00.5-uc001-S1-budget-exceeded-routes-to-failed -->
### rel00.5-uc001-S1-budget-exceeded-routes-to-failed

Budget enforcement and per-tool timeout (srd003 R6, AC6)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_budget_exceeded_routes_to_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: budget-loop
  initial_state: Composing
  terminal_states: [Failed]
  states:
    - {name: Composing, role: composing}
    - {name: Failed, role: plain}
  transitions:
    - {state: Composing, signal: ToolDone, next: Composing, action: loop}
    - {state: Composing, signal: BudgetExceeded, next: Failed}
- step_budget: 3
- operation:
  let d = Dispatcher::new(machine, registry, DefaultBuilder, NoopTracer::new(),
      DispatcherConfig { step_budget: 3, ..Default::default() });
  let exec = d.run("Composing", &SIGNAL_TOOL_DONE, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok, because BudgetExceeded routes to Failed rather than producing an error
- the last execution entry carries the BudgetExceeded signal
- the entry's result error mentions the step budget
- the entry's metadata["budget_exceeded"] is "true"
- the machine halts at the Failed terminal state

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)

<!-- case: rel00.5-uc001-S1-budget-exceeded-no-handling-halts-with-error -->
### rel00.5-uc001-S1-budget-exceeded-no-handling-halts-with-error

Budget enforcement and per-tool timeout (srd003 R6, AC6)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_budget_exceeded_no_handling_halts_with_error

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: budget-unhandled
  initial_state: Composing
  terminal_states: [Done]
  transitions:
    - {state: Composing, signal: ToolDone, next: Composing, action: loop}
- step_budget: 2
- operation:
  let d = Dispatcher::new(machine, registry, DefaultBuilder, NoopTracer::new(),
      DispatcherConfig { step_budget: 2, ..Default::default() });
  let err = d.run("Composing", &SIGNAL_TOOL_DONE, &token).await.unwrap_err();

<!-- field: expected -->
#### Expected

- run returns Err carrying the budget-exceeded variant
- the execution record ends with a BudgetExceeded entry
- the dispatcher halts because no transition handles BudgetExceeded

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)

<!-- case: rel00.5-uc001-S1-default-budget-allows-normal-run -->
### rel00.5-uc001-S1-default-budget-allows-normal-run

Budget enforcement and per-tool timeout (srd003 R6, AC6)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_default_budget_allows_normal_run

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: budget-default
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step1}
- operation:
  let d = Dispatcher::new(machine, registry, DefaultBuilder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Start", &SIGNAL_TOOL_DONE, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 1
- the default step budget is 1000 and does not trigger BudgetExceeded for a single-step run, so releases 00.1 through 00.4 do not regress

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)

<!-- case: rel00.5-uc001-S1-per-tool-timeout-emits-toolfailed -->
### rel00.5-uc001-S1-per-tool-timeout-emits-toolfailed

Budget enforcement and per-tool timeout (srd003 R6, AC6)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_per_tool_timeout_emits_toolfailed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: timeout-machine
  initial_state: Start
  terminal_states: [Failed]
  transitions:
    - {state: Start, signal: ToolDone, next: Mid, action: slow}
    - {state: Mid, signal: ToolFailed, next: Failed, action: recover}
- tool_timeout: 50ms
- operation:
  let d = Dispatcher::new(machine, registry, DefaultBuilder, NoopTracer::new(),
      DispatcherConfig { tool_timeout: Duration::from_millis(50), ..Default::default() });
  let exec = d.run("Start", &SIGNAL_TOOL_DONE, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok, because the ToolFailed signal routes to Failed rather than producing an error
- the first entry's signal is ToolFailed
- the first entry's result error mentions the timeout
- the first entry's metadata["timeout"] is "true"
- the second entry dispatches the recover tool and reaches Failed

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)

<!-- case: rel00.5-uc001-S1-per-tool-timeout-default-allows-normal-run -->
### rel00.5-uc001-S1-per-tool-timeout-default-allows-normal-run

Budget enforcement and per-tool timeout (srd003 R6, AC6)

<!-- field: test -->
#### Test

rel00_5_uc001_s1_per_tool_timeout_default_allows_normal_run

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: timeout-default
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - {state: Start, signal: ToolDone, next: Done, action: step1}
- operation:
  let d = Dispatcher::new(machine, registry, DefaultBuilder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Start", &SIGNAL_TOOL_DONE, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 1
- the default 300-second timeout does not interfere with normal execution

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC6](../software-requirements/srd003-async-dispatcher.md#ac6)
