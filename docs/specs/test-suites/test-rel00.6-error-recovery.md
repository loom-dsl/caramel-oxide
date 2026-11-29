---
id: test-rel00.6-error-recovery
title: Release 00.6 test suite
release: "00.6"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case creates its own temporary directory and lets it drop, because
  cargo runs tests in parallel. Each case's test names the Rust function
  that implements it.

<!-- field: traces -->
## Traces

- [rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_6/uc001.rs
- suite_command: cargo test --test rel00_6
- case_command: cargo test rel00_6_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.6 implementation (Dispatcher ToolFailed routing via Machine::lookup, ReadTool and WriteTool emitting error_kind metadata, and the classifier's Recovery assignment)
- The crate builds with the unwind panic strategy, which srd003-async-dispatcher R2.3 requires so a panicking tool surfaces as a JoinError

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.6-uc001-S1-toolfailed-routes-to-recovery-and-succeeds -->
### rel00.6-uc001-S1-toolfailed-routes-to-recovery-and-succeeds

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_toolfailed_routes_to_recovery_and_succeeds

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: error-recovery
  initial_state: Reading
  terminal_states: [Succeeded]
  states:
    - {name: Reading, role: composing}
    - {name: Recovering, role: composing}
    - {name: Succeeded, role: plain}
  transitions:
    - {state: Reading, signal: ToolDone, next: Succeeded, action: read_file}
    - {state: Reading, signal: ToolFailed, next: Recovering, action: write_file}
    - {state: Recovering, signal: ToolDone, next: Reading, action: read_file}
- operation:
  let d = Dispatcher::new(machine, registry, builder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Reading", &SIGNAL_SEED, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the first entry carries ToolFailed (ReadTool on a missing file) with metadata["error_kind"] equal to "file_not_found"
- the second entry carries ToolDone from the corrective WriteTool
- the third entry carries ToolDone from the retried ReadTool
- the machine halts at the Succeeded terminal state
- the execution record holds the full recovery cycle (failed, recover, retry)

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-toolfailed-with-no-recovery-transition-halts -->
### rel00.6-uc001-S1-toolfailed-with-no-recovery-transition-halts

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_toolfailed_with_no_recovery_transition_halts

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: no-recovery
  initial_state: Reading
  terminal_states: [Succeeded]
  states:
    - {name: Reading, role: composing}
    - {name: Succeeded, role: plain}
  transitions:
    - {state: Reading, signal: ToolDone, next: Succeeded, action: read_file}
- operation:
  let d = Dispatcher::new(machine, registry, builder, NoopTracer::new(),
      DispatcherConfig::default());
  let err = d.run("Reading", &SIGNAL_SEED, &token).await.unwrap_err();

<!-- field: expected -->
#### Expected

- run returns Err carrying the unhandled-signal variant, which names ToolFailed and the Reading state as fields
- the execution record holds the single ToolFailed entry
- the dispatcher halts because no transition handles ToolFailed in the Reading state

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)

<!-- case: rel00.6-uc001-S1-toolfailed-from-builder-error-routes-to-recovery -->
### rel00.6-uc001-S1-toolfailed-from-builder-error-routes-to-recovery

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_toolfailed_from_builder_error_routes_to_recovery

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: builder-recovery
  initial_state: Composing
  terminal_states: [Succeeded]
  states:
    - {name: Composing, role: composing}
    - {name: Recovering, role: composing}
    - {name: Succeeded, role: plain}
  transitions:
    - {state: Composing, signal: ToolDone, next: Succeeded, action: step}
    - {state: Composing, signal: ToolFailed, next: Recovering, action: recover}
    - {state: Recovering, signal: ToolDone, next: Succeeded, action: step}
- builder_error: the builder returns Err on the first call and Ok thereafter
- operation:
  let d = Dispatcher::new(machine, registry, failing_builder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Composing", &SIGNAL_SEED, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the first entry carries ToolFailed with a result error identifying the builder as the source
- the second entry carries ToolDone from the recovery transition's tool
- the machine halts at Succeeded

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-toolfailed-from-panic-routes-to-recovery -->
### rel00.6-uc001-S1-toolfailed-from-panic-routes-to-recovery

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_toolfailed_from_panic_routes_to_recovery

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: panic-recovery
  initial_state: Working
  terminal_states: [Succeeded]
  states:
    - {name: Working, role: composing}
    - {name: Recovering, role: composing}
    - {name: Succeeded, role: plain}
  transitions:
    - {state: Working, signal: ToolDone, next: Succeeded, action: step}
    - {state: Working, signal: ToolFailed, next: Recovering, action: recover}
    - {state: Recovering, signal: ToolDone, next: Succeeded, action: step}
- operation:
  let d = Dispatcher::new(machine, registry, builder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Working", &SIGNAL_SEED, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok
- the spawned task's JoinError reports is_panic, and the dispatcher maps it to ToolFailed with the panic payload rendered into the result error
- the recovery transition dispatches the corrective tool and reaches Succeeded
- the engine never terminates; the panic is contained as a signal

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC2](../software-requirements/srd003-async-dispatcher.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)

<!-- case: rel00.6-uc001-S1-classifier-assigns-recovery-after-self-correction -->
### rel00.6-uc001-S1-classifier-assigns-recovery-after-self-correction

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_classifier_assigns_recovery_after_self_correction

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Reading
     - role: composing
  1. - name: Recovering
     - role: composing
  1. - name: Succeeded
     - role: plain
     - terminal: true
- execution:
  1. - state: Reading
     - tool: read_file
  1. - state: Recovering
     - tool: write_file
  1. - state: Reading
     - tool: read_file
  1. - state: Succeeded
     - tool: finish
- terminal_success: true
- operation: let convergence = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Recovery
- the run self-corrected after a validation failure before succeeding
- the classifier identifies the retry cycle by StateRole, not by parsing state names

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-classifier-assigns-clean-when-no-toolfailed -->
### rel00.6-uc001-S1-classifier-assigns-clean-when-no-toolfailed

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_classifier_assigns_clean_when_no_toolfailed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_states:
  1. - name: Reading
     - role: composing
  1. - name: Succeeded
     - role: plain
     - terminal: true
- execution:
  1. - state: Reading
     - tool: read_file
  1. - state: Succeeded
     - tool: finish
- terminal_success: true
- operation: let convergence = classify(&machine, &execution, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- convergence == Convergence::Clean
- the run reached Succeeded with zero retry cycles
- the absence of a ToolFailed entry means no recovery cycle is counted

<!-- field: traces -->
#### Traces

- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-readtool-file-not-found-emits-error-kind -->
### rel00.6-uc001-S1-readtool-file-not-found-emits-error-kind

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_readtool_file_not_found_emits_error_kind

<!-- field: inputs | form: "tree" -->
#### Inputs

- path: <tmpdir>/missing.txt
- operation:
  let r = ReadTool::new("read_file");
  let (result, signal) = r.execute(params!{"path": path}, &token).await?;

<!-- field: expected -->
#### Expected

- the signal is ToolFailed
- the result's error is Some
- metadata["error_kind"] is "file_not_found", derived from the io::ErrorKind rather than from a parsed message
- the result's output is Value::Null

<!-- field: traces -->
#### Traces

- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC3](../software-requirements/srd002-tool-contract.md#ac3)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)

<!-- case: rel00.6-uc001-S1-writetool-corrective-write-succeeds -->
### rel00.6-uc001-S1-writetool-corrective-write-succeeds

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_writetool_corrective_write_succeeds

<!-- field: inputs | form: "tree" -->
#### Inputs

- path: <tmpdir>/created.txt
- content: hello
- operation:
  let w = WriteTool::new("write_file");
  let (result, signal) = w.execute(
      params!{"path": path, "content": content}, &token).await?;

<!-- field: expected -->
#### Expected

- the signal is ToolDone
- the call returns Ok
- metadata["prior_existed"] is "false"
- a subsequent ReadTool execute on the same path returns ToolDone with output equal to "hello"

<!-- field: traces -->
#### Traces

- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC3](../software-requirements/srd002-tool-contract.md#ac3)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-end-to-end-file-recovery-on-temp-dir -->
### rel00.6-uc001-S1-end-to-end-file-recovery-on-temp-dir

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_end_to_end_file_recovery_on_temp_dir

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: file-recovery
  initial_state: Reading
  terminal_states: [Succeeded]
  states:
    - {name: Reading, role: composing}
    - {name: Recovering, role: composing}
    - {name: Succeeded, role: plain}
  transitions:
    - {state: Reading, signal: ToolDone, next: Succeeded, action: read_file}
    - {state: Reading, signal: ToolFailed, next: Recovering, action: write_file}
    - {state: Recovering, signal: ToolDone, next: Reading, action: read_file}
- tmpdir: true
- operation:
  let mut registry = Registry::new();
  registry.register("read_file".into(), Box::new(ReadTool::new("read_file")))?;
  registry.register("write_file".into(), Box::new(WriteTool::new("write_file")))?;

  struct RecoveryBuilder { path: PathBuf }
  impl Builder for RecoveryBuilder {
      fn build(&self, r: &ToolResult, _state: &str, _signal: &Signal)
          -> Result<HashMap<String, Value>, BuilderError> {
          if r.metadata.get("error_kind").map(String::as_str) == Some("file_not_found") {
              Ok(params!{"path": self.path, "content": "recovered"})
          } else {
              Ok(params!{"path": self.path})
          }
      }
      fn declared_keys(&self) -> Option<&[&str]> { None }
  }

  let d = Dispatcher::new(machine, registry, builder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Reading", &SIGNAL_SEED, &token).await?;
  let convergence = classify(&machine, &exec, true, &ClassifierConfig::default());

<!-- field: expected -->
#### Expected

- run returns Ok
- exec[0].signal is ToolFailed with metadata["error_kind"] equal to "file_not_found"
- exec[1].signal is ToolDone from the corrective write
- exec[2].signal is ToolDone from the retried read
- convergence == Convergence::Recovery
- the file at the temp path contains "recovered"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
- [srd008-outcome-classifier](../software-requirements/srd008-outcome-classifier.md) [AC3](../software-requirements/srd008-outcome-classifier.md#ac3)

<!-- case: rel00.6-uc001-S1-toolfailed-routes-to-failed-when-recovery-missing -->
### rel00.6-uc001-S1-toolfailed-routes-to-failed-when-recovery-missing

S1: A ToolFailed signal is routed to a recovery state, the corrective tool succeeds, and the machine reaches Succeeded (srd003 AC7, srd008 AC3).

<!-- field: use_case -->
#### Use case

[rel00.6-uc001-error-recovery](../use-cases/rel00.6-uc001-error-recovery.md)

<!-- field: test -->
#### Test

rel00_6_uc001_s1_toolfailed_routes_to_failed_when_recovery_missing

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: no-recovery-failed
  initial_state: Reading
  terminal_states: [Failed]
  states:
    - {name: Reading, role: composing}
    - {name: Failed, role: plain}
  transitions:
    - {state: Reading, signal: ToolFailed, next: Failed, action: fail}
- operation:
  let d = Dispatcher::new(machine, registry, builder, NoopTracer::new(),
      DispatcherConfig::default());
  let exec = d.run("Reading", &SIGNAL_SEED, &token).await?;

<!-- field: expected -->
#### Expected

- run returns Ok, because the ToolFailed signal routes to the Failed terminal state rather than producing an error
- exec[0].signal is ToolFailed
- the machine halts at the Failed terminal state
- the classifier assigns Stuck or Divergent based on late-entry repetition, not Recovery, since no self-correction occurred

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC7](../software-requirements/srd003-async-dispatcher.md#ac7)
