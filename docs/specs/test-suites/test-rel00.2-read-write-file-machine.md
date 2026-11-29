---
id: test-rel00.2-read-write-file-machine
title: Release 00.2 test suite
release: "00.2"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  File tool cases create their own temporary directory per test and let it
  drop; no case writes to a shared fixture path, because cargo runs tests in
  parallel. Each case's test names the Rust function that implements it.

<!-- field: traces -->
## Traces

- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_2/uc001.rs
- suite_command: cargo test --test rel00_2
- case_command: cargo test rel00_2_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.2 implementation (ExecTool, ReadTool, WriteTool, BuilderRegistry, and the Dispatcher's builder path)
- /bin/echo available for the ExecTool cases; a case that cannot find it logs a skip rather than failing

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.2-uc001-S1-machine-reaches-succeeded-terminal -->
### rel00.2-uc001-S1-machine-reaches-succeeded-terminal

S1: The machine loads and the dispatch loop reaches the Succeeded terminal state.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s1_machine_reaches_succeeded_terminal

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: composing (initial), parsing, validating, succeeded (terminal), failed (terminal)
  transitions:
    - state: composing, signal: ToolDone, next: parsing, action: read_source, builder: seed
    - state: composing, signal: ToolFailed, next: failed, action: noop
    - state: parsing, signal: ToolDone, next: validating, action: write_target, builder: transform
    - state: parsing, signal: ToolFailed, next: failed, action: noop
    - state: validating, signal: ToolDone, next: succeeded, action: read_target, builder: verify
    - state: validating, signal: ToolFailed, next: failed, action: noop
- tools:
  1. - name: read_source
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: reads the source file via a fixed ReadTool, returning contents as a JSON string
  1. - name: write_target
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: writes transformed content to the target path via WriteTool
  1. - name: read_target
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: reads the target file via ReadTool for validation
- builders:
  1. - name: seed
     - output_keys:
       1. path:string
  1. - name: transform
     - output_keys:
       1. path:string
       1. content:string
  1. - name: verify
     - output_keys:
       1. path:string
- operation: Engine::with_builders(machine, registry, builders, noop_tracer)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution record is non-empty
- the last entry has state == "validating", tool == "read_target", signal == ToolDone
- the machine halts at terminal state "succeeded"

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S1](../use-cases/rel00.2-uc001-read-write-file-machine.md#s1)

<!-- case: rel00.2-uc001-S2-read-tool-reads-source-file -->
### rel00.2-uc001-S2-read-tool-reads-source-file

S2: The read tool reads the source file and returns its contents via ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s2_read_tool_reads_source_file

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  ReadTool.execute(params!{"path": source_path}, &token).await on a temp
  file containing "hello world"

<!-- field: expected -->
#### Expected

- execute returns Ok
- the signal is ToolDone
- the result's output == "hello world"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S2](../use-cases/rel00.2-uc001-read-write-file-machine.md#s2)

<!-- case: rel00.2-uc001-S2-read-tool-declares-noop-reversibility -->
### rel00.2-uc001-S2-read-tool-declares-noop-reversibility

S2: The read tool reads the source file and returns its contents via ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s2_read_tool_declares_noop_reversibility

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: ReadTool.reversibility() and ReadTool.undo(ToolResult::default()).await

<!-- field: expected -->
#### Expected

- reversibility() returns Reversibility::NoOp
- undo returns Ok(())

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S2](../use-cases/rel00.2-uc001-read-write-file-machine.md#s2)

<!-- case: rel00.2-uc001-S2-read-tool-non-utf8-file-fails-cleanly -->
### rel00.2-uc001-S2-read-tool-non-utf8-file-fails-cleanly

S2: The read tool reads the source file and returns its contents via ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s2_read_tool_non_utf8_file_fails_cleanly

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  ReadTool.execute(params!{"path": binary_path}, &token).await on a file
  holding bytes that are not valid UTF-8

<!-- field: expected -->
#### Expected

- the signal is ToolFailed
- the result's metadata carries an error_kind identifying the encoding failure
- no panic, and no lossy conversion that would let undo write back content differing from the original

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)

<!-- case: rel00.2-uc001-S3-write-tool-writes-transformed-content -->
### rel00.2-uc001-S3-write-tool-writes-transformed-content

S3: The write tool writes the transformed content to the target file and returns ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s3_write_tool_writes_transformed_content

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: "WriteTool.execute(params!{\"path\": target_path, \"content\": \"HELLO WORLD\"}, \u0026token).await"

<!-- field: expected -->
#### Expected

- execute returns Ok
- the signal is ToolDone
- the result's output == "HELLO WORLD"
- the target file contains "HELLO WORLD"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S3](../use-cases/rel00.2-uc001-read-write-file-machine.md#s3)

<!-- case: rel00.2-uc001-S3-write-tool-declares-reversible-and-restores -->
### rel00.2-uc001-S3-write-tool-declares-reversible-and-restores

S3: The write tool writes the transformed content to the target file and returns ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s3_write_tool_declares_reversible_and_restores

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  WriteTool.execute on an existing file, then WriteTool.undo with the
  recorded result

<!-- field: expected -->
#### Expected

- reversibility() returns Reversibility::Reversible
- metadata["prior_existed"] == "true"
- undo restores the prior content "original"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S3](../use-cases/rel00.2-uc001-read-write-file-machine.md#s3)

<!-- case: rel00.2-uc001-S3-write-tool-undo-deletes-new-file -->
### rel00.2-uc001-S3-write-tool-undo-deletes-new-file

S3: The write tool writes the transformed content to the target file and returns ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s3_write_tool_undo_deletes_new_file

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: WriteTool.execute on a path that does not exist, then WriteTool.undo

<!-- field: expected -->
#### Expected

- metadata["prior_existed"] == "false"
- undo deletes the file
- the path does not exist after undo

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S3](../use-cases/rel00.2-uc001-read-write-file-machine.md#s3)

<!-- case: rel00.2-uc001-S3-file-factory-dispatches-read-and-write -->
### rel00.2-uc001-S3-file-factory-dispatches-read-and-write

S3: The write tool writes the transformed content to the target file and returns ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s3_file_factory_dispatches_read_and_write

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: FileFactory::build with operation "read" and "write"

<!-- field: expected -->
#### Expected

- the read tool's name() == "src" and reversibility() == Reversibility::NoOp
- the write tool's name() == "dst" and reversibility() == Reversibility::Reversible

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)

<!-- case: rel00.2-uc001-S4-execution-record-contains-all-transitions -->
### rel00.2-uc001-S4-execution-record-contains-all-transitions

S4: The execution record contains all dispatch transitions from Composing through Succeeded.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s4_execution_record_contains_all_transitions

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: composing (initial), parsing, validating, succeeded (terminal), failed (terminal)
  transitions:
    - state: composing, signal: ToolDone, next: parsing, action: read_source, builder: seed
    - state: parsing, signal: ToolDone, next: validating, action: write_target, builder: transform
    - state: validating, signal: ToolDone, next: succeeded, action: read_target, builder: verify
- operation: Engine::with_builders(...)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 3
- exec[0].state == "composing", tool == "read_source", signal == ToolDone
- exec[0].result.output == "hello world"
- exec[1].state == "parsing", tool == "write_target", signal == ToolDone
- exec[2].state == "validating", tool == "read_target", signal == ToolDone

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S4](../use-cases/rel00.2-uc001-read-write-file-machine.md#s4)

<!-- case: rel00.2-uc001-S4-transformed-file-contains-expected-content -->
### rel00.2-uc001-S4-transformed-file-contains-expected-content

S4: The execution record contains all dispatch transitions from Composing through Succeeded.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s4_transformed_file_contains_expected_content

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: end-to-end read/write machine with a transform builder uppercasing the source
- operation: Engine::with_builders(...)?.run(&token).await, then read the target file

<!-- field: expected -->
#### Expected

- the execution has length 3
- exec[2].result.output == "HELLO WORLD"
- the target file contains "HELLO WORLD"

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S3](../use-cases/rel00.2-uc001-read-write-file-machine.md#s3)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S4](../use-cases/rel00.2-uc001-read-write-file-machine.md#s4)

<!-- case: rel00.2-uc001-S4-custom-builder-shapes-write-parameters -->
### rel00.2-uc001-S4-custom-builder-shapes-write-parameters

S4: The execution record contains all dispatch transitions from Composing through Succeeded.

<!-- field: use_case -->
#### Use case

[rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md)

<!-- field: test -->
#### Test

rel00_2_uc001_s4_custom_builder_shapes_write_parameters

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: end-to-end read/write machine with a transform builder
- operation:
  Engine::with_builders(...)?.run(&token).await, then inspect the write
  tool's result output

<!-- field: expected -->
#### Expected

- the execution has length 3
- exec[1].result.output == "DATA", the uppercased source

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC1](../software-requirements/srd013-data-flow.md#ac1)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC4](../software-requirements/srd013-data-flow.md#ac4)
- [rel00.2-uc001-read-write-file-machine](../use-cases/rel00.2-uc001-read-write-file-machine.md) [S4](../use-cases/rel00.2-uc001-read-write-file-machine.md#s4)

<!-- case: rel00.2-uc001-srd013-default-builder-forwards-read-output -->
### rel00.2-uc001-srd013-default-builder-forwards-read-output

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_default_builder_forwards_read_output

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  two-tool machine with the default builder; inspect the second tool's
  received params

<!-- field: expected -->
#### Expected

- toolB receives params["input"] == "payload"
- the default builder forwards the result's output under the key "input"

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)

<!-- case: rel00.2-uc001-srd013-builder-registry-resolves-default-and-custom -->
### rel00.2-uc001-srd013-builder-registry-resolves-default-and-custom

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_builder_registry_resolves_default_and_custom

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  BuilderRegistry::new, resolve the reserved default name, register a
  custom builder, then register the same name again

<!-- field: expected -->
#### Expected

- the default builder resolves
- the custom builder resolves
- the duplicate registration returns Err

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC4](../software-requirements/srd013-data-flow.md#ac4)

<!-- case: rel00.2-uc001-srd013-default-builder-empty-map-for-null-output -->
### rel00.2-uc001-srd013-default-builder-empty-map-for-null-output

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_default_builder_empty_map_for_null_output

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: DefaultBuilder.build(&result_with_output(Value::Null), "s1", &signal)

<!-- field: expected -->
#### Expected

- returns an empty map
- returns Ok

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC2](../software-requirements/srd013-data-flow.md#ac2)

<!-- case: rel00.2-uc001-srd013-validator-rejects-unregistered-builder -->
### rel00.2-uc001-srd013-validator-rejects-unregistered-builder

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_validator_rejects_unregistered_builder

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: a transition references builder "missing", which is not in the registry
- operation: Engine::with_builders(...) — construction runs validation

<!-- field: expected -->
#### Expected

- construction returns Err, so no Engine exists to run
- the error carries the builder-resolution failure naming "missing" and the transition that references it

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC5](../software-requirements/srd013-data-flow.md#ac5)

<!-- case: rel00.2-uc001-srd013-builder-error-surfaces-tool-failed -->
### rel00.2-uc001-srd013-builder-error-surfaces-tool-failed

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_builder_error_surfaces_tool_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two-tool machine whose second transition names a builder that returns Err
- operation: run the dispatch loop, then inspect the execution record

<!-- field: expected -->
#### Expected

- the execution has length 2
- exec[1].signal == ToolFailed
- exec[1].result.error is Some

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC1](../software-requirements/srd013-data-flow.md#ac1)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC5](../software-requirements/srd013-data-flow.md#ac5)

<!-- case: rel00.2-uc001-srd013-missing-required-param-tool-failed -->
### rel00.2-uc001-srd013-missing-required-param-tool-failed

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_missing_required_param_tool_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: a builder produces no "path" key for WriteTool, whose path parameter is required
- operation: run the dispatch loop, then inspect the execution record

<!-- field: expected -->
#### Expected

- the execution has length 2
- exec[1].signal == ToolFailed, carrying a missing-parameter error

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC5](../software-requirements/srd013-data-flow.md#ac5)

<!-- case: rel00.2-uc001-srd013-builder-registry-injectable -->
### rel00.2-uc001-srd013-builder-registry-injectable

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_builder_registry_injectable

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: Engine::with_builders, then the builders accessor and run

<!-- field: expected -->
#### Expected

- the builders accessor returns the registry that was supplied
- run dispatches 2 tools successfully

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC4](../software-requirements/srd013-data-flow.md#ac4)

<!-- case: rel00.2-uc001-srd013-dollar-tool-deferred-to-runtime -->
### rel00.2-uc001-srd013-dollar-tool-deferred-to-runtime

srd013-data-flow: default builder and builder registry

<!-- field: test -->
#### Test

rel00_2_uc001_srd013_dollar_tool_deferred_to_runtime

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  The Validator exempts "$tool" transitions from builder type-safety,
  because the next tool is resolved at runtime from the previous
  result's output (srd013-data-flow R6, srd003-async-dispatcher R4).
  This case traces to AC6 documenting that $tool data flow lands in
  rel00.4; the BuilderRegistry and default builder path exercised here
  are the foundation for dynamic dispatch.

<!-- field: expected -->
#### Expected

- $tool transitions are exempt from load-time builder type-safety
- builder resolution for $tool is deferred to runtime

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC6](../software-requirements/srd013-data-flow.md#ac6)

<!-- case: rel00.2-uc001-srd004-exec-tool-declares-trait -->
### rel00.2-uc001-srd004-exec-tool-declares-trait

srd004-exec-tool: trait, config, execute, signals, undo, params

<!-- field: test -->
#### Test

rel00_2_uc001_srd004_exec_tool_declares_trait

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  ExecTool::new("exec", ExecConfig { binary: "/bin/echo".into(), ..Default::default() });
  inspect name, emits, reversibility, parameters

<!-- field: expected -->
#### Expected

- name() == "exec"
- emits() == [ToolDone, ToolFailed]
- reversibility() == Reversibility::Irreversible
- parameters() has 5 entries, and binary is required

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC1](../software-requirements/srd004-exec-tool.md#ac1)
- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC6](../software-requirements/srd004-exec-tool.md#ac6)

<!-- case: rel00.2-uc001-srd004-exec-tool-yaml-config -->
### rel00.2-uc001-srd004-exec-tool-yaml-config

srd004-exec-tool: trait, config, execute, signals, undo, params

<!-- field: test -->
#### Test

rel00_2_uc001_srd004_exec_tool_yaml_config

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: ExecTool::new with binary, args, working_dir, env, and timeout set

<!-- field: expected -->
#### Expected

- construction succeeds
- all configured fields are applied to the child process

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC2](../software-requirements/srd004-exec-tool.md#ac2)
- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC7](../software-requirements/srd004-exec-tool.md#ac7)

<!-- case: rel00.2-uc001-srd004-exec-tool-launches-binary -->
### rel00.2-uc001-srd004-exec-tool-launches-binary

srd004-exec-tool: trait, config, execute, signals, undo, params

<!-- field: test -->
#### Test

rel00_2_uc001_srd004_exec_tool_launches_binary

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: ExecTool.execute with /bin/echo and the argument "probe"

<!-- field: expected -->
#### Expected

- the signal is ToolDone
- the output's exit_code == 0
- the output's stdout contains "probe"

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC3](../software-requirements/srd004-exec-tool.md#ac3)
- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC4](../software-requirements/srd004-exec-tool.md#ac4)

<!-- case: rel00.2-uc001-srd004-exec-tool-undo-irreversible -->
### rel00.2-uc001-srd004-exec-tool-undo-irreversible

srd004-exec-tool: trait, config, execute, signals, undo, params

<!-- field: test -->
#### Test

rel00_2_uc001_srd004_exec_tool_undo_irreversible

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: ExecTool.undo(ToolResult::default()).await

<!-- field: expected -->
#### Expected

- undo returns Err
- the error variant states that exec is irreversible

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC5](../software-requirements/srd004-exec-tool.md#ac5)

<!-- case: rel00.2-uc001-srd004-exec-tool-cancellation-kills-child -->
### rel00.2-uc001-srd004-exec-tool-cancellation-kills-child

srd004-exec-tool: trait, config, execute, signals, undo, params

<!-- field: test -->
#### Test

rel00_2_uc001_srd004_exec_tool_cancellation_kills_child

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  ExecTool.execute with a long-running binary, cancelling the token
  before the process exits

<!-- field: expected -->
#### Expected

- the signal is ToolFailed, carrying a cancellation error
- the child process is killed explicitly and awaited, so no orphan remains after execute returns

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC7](../software-requirements/srd004-exec-tool.md#ac7)
