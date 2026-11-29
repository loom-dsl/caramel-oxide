---
id: test-rel00.3-exercise-file-tools
title: Release 00.3 test suite
release: "00.3"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case creates its own temporary directory and lets it drop; no case
  writes to a shared fixture path, because cargo runs tests in parallel.
  Each case's test names the Rust function that implements it.

<!-- field: traces -->
## Traces

- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_3/uc001.rs
- suite_command: cargo test --test rel00_3
- case_command: cargo test rel00_3_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.3 implementation (ReadTool, WriteTool, EditTool, FindTool, ListTool, BuilderRegistry, and the Dispatcher's builder path)
- A writable temporary directory for the file tool cases

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.3-uc001-S1-machine-reaches-succeeded-terminal -->
### rel00.3-uc001-S1-machine-reaches-succeeded-terminal

S1: The machine loads and the dispatch loop reaches the Succeeded terminal state after dispatching all five file tools in sequence.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s1_machine_reaches_succeeded_terminal

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: reading (initial), writing, editing, finding, listing, succeeded (terminal), failed (terminal)
  transitions:
    - state: reading, signal: ToolDone, next: writing, action: read_source, builder: seed
    - state: reading, signal: ToolFailed, next: failed, action: noop
    - state: writing, signal: ToolDone, next: editing, action: write_target, builder: write
    - state: writing, signal: ToolFailed, next: failed, action: noop
    - state: editing, signal: ToolDone, next: finding, action: edit_target, builder: edit
    - state: editing, signal: ToolFailed, next: failed, action: noop
    - state: finding, signal: ToolDone, next: listing, action: find_target, builder: find
    - state: finding, signal: ToolFailed, next: failed, action: noop
    - state: listing, signal: ToolDone, next: succeeded, action: list_dir, builder: list
    - state: listing, signal: ToolFailed, next: failed, action: noop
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
  1. - name: edit_target
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: edits the target file via EditTool, replacing the first match
  1. - name: find_target
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: finds lines matching a pattern via FindTool
  1. - name: list_dir
     - emits:
       1. ToolDone
       1. ToolFailed
     - behavior: lists directory entries via ListTool
- builders:
  1. - name: seed
     - output_keys:
       1. path:string
  1. - name: write
     - output_keys:
       1. path:string
       1. content:string
  1. - name: edit
     - output_keys:
       1. path:string
       1. pattern:string
       1. replacement:string
  1. - name: find
     - output_keys:
       1. path:string
       1. pattern:string
  1. - name: list
     - output_keys:
       1. directory:string
- operation: Engine::with_builders(machine, registry, builders, noop_tracer)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution record is non-empty
- the last entry has state == "listing", tool == "list_dir", signal == ToolDone
- the machine halts at terminal state "succeeded"

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S1](../use-cases/rel00.3-uc001-exercise-file-tools.md#s1)

<!-- case: rel00.3-uc001-S1-read-tool-reads-source-file -->
### rel00.3-uc001-S1-read-tool-reads-source-file

S1: ReadTool reads the source file and returns its contents via ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s1_read_tool_reads_source_file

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
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S1](../use-cases/rel00.3-uc001-exercise-file-tools.md#s1)

<!-- case: rel00.3-uc001-S2-write-tool-writes-transformed-content -->
### rel00.3-uc001-S2-write-tool-writes-transformed-content

S2: WriteTool writes the transformed content to the target file and returns ToolDone.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s2_write_tool_writes_transformed_content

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
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S2](../use-cases/rel00.3-uc001-exercise-file-tools.md#s2)

<!-- case: rel00.3-uc001-S3-edit-tool-edits-target-file -->
### rel00.3-uc001-S3-edit-tool-edits-target-file

S3: EditTool edits the target file, replacing the first match and recording prior content for undo.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s3_edit_tool_edits_target_file

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  EditTool.execute(params!{"path": target_path, "pattern": "HELLO", "replacement": "GREETING"}, &token).await
  on a file containing "HELLO WORLD\n"

<!-- field: expected -->
#### Expected

- execute returns Ok
- the signal is ToolDone
- the result's output == "GREETING WORLD\n"
- metadata["prior_content"] == "HELLO WORLD\n"
- the target file contains "GREETING WORLD\n"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S3](../use-cases/rel00.3-uc001-exercise-file-tools.md#s3)

<!-- case: rel00.3-uc001-S3-edit-tool-replaces-only-first-occurrence -->
### rel00.3-uc001-S3-edit-tool-replaces-only-first-occurrence

S3: EditTool edits the target file, replacing the first match and recording prior content for undo.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s3_edit_tool_replaces_only_first_occurrence

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  EditTool.execute(params!{"path": target_path, "pattern": "HELLO", "replacement": "GREETING"}, &token).await
  on a file containing "HELLO WORLD\nHELLO AGAIN\n"

<!-- field: expected -->
#### Expected

- the result's output == "GREETING WORLD\nHELLO AGAIN\n"
- the second occurrence is untouched, because the replacement is bounded to one match per srd006-file-tools R3.2

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)

<!-- case: rel00.3-uc001-S3-edit-tool-undo-restores -->
### rel00.3-uc001-S3-edit-tool-undo-restores

S3: EditTool edits the target file, replacing the first match and recording prior content for undo.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s3_edit_tool_undo_restores

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  EditTool.execute on an existing file, then EditTool.undo with the
  recorded result

<!-- field: expected -->
#### Expected

- undo returns Ok(())
- the file content is restored to the prior content "HELLO WORLD\n"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S3](../use-cases/rel00.3-uc001-exercise-file-tools.md#s3)

<!-- case: rel00.3-uc001-S4-find-tool-returns-edited-line -->
### rel00.3-uc001-S4-find-tool-returns-edited-line

S4: FindTool returns the line EditTool produced, matching the search pattern to the replacement.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s4_find_tool_returns_edited_line

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  FindTool.execute(params!{"path": target_path, "pattern": "GREETING"}, &token).await
  on a file containing "GREETING WORLD\nalpha\n"

<!-- field: expected -->
#### Expected

- execute returns Ok
- the signal is ToolDone
- the result's output == "GREETING WORLD"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC4](../software-requirements/srd006-file-tools.md#ac4)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S4](../use-cases/rel00.3-uc001-exercise-file-tools.md#s4)

<!-- case: rel00.3-uc001-S4-find-returns-edited-line-end-to-end -->
### rel00.3-uc001-S4-find-returns-edited-line-end-to-end

S4: FindTool returns the line EditTool produced, matching the search pattern to the replacement.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s4_find_returns_edited_line_end_to_end

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  end-to-end five-tool machine: read "hello world" -> write uppercased
  -> edit "HELLO" to "GREETING" -> find "GREETING" -> list directory
- operation:
  Engine::with_builders(...)?.run(&token).await, then inspect the find
  tool's result output

<!-- field: expected -->
#### Expected

- the execution has length 5
- exec[3].result.output == "GREETING WORLD"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC4](../software-requirements/srd006-file-tools.md#ac4)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S4](../use-cases/rel00.3-uc001-exercise-file-tools.md#s4)

<!-- case: rel00.3-uc001-S5-list-tool-lists-directory -->
### rel00.3-uc001-S5-list-tool-lists-directory

S5: ListTool lists the directory entries including the target file produced by the earlier steps.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s5_list_tool_lists_directory

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  ListTool.execute(params!{"directory": dir}, &token).await on a temp dir
  containing source.txt and target.txt

<!-- field: expected -->
#### Expected

- execute returns Ok
- the signal is ToolDone
- the result's output includes "source.txt" and "target.txt"
- the entries are sorted, so the output is identical across runs regardless of the platform's directory iteration order

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC5](../software-requirements/srd006-file-tools.md#ac5)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S5](../use-cases/rel00.3-uc001-exercise-file-tools.md#s5)

<!-- case: rel00.3-uc001-S5-listing-includes-target-file -->
### rel00.3-uc001-S5-listing-includes-target-file

S5: ListTool lists the directory entries including the target file produced by the earlier steps.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_s5_listing_includes_target_file

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: end-to-end five-tool machine with a list step over the working directory
- operation:
  Engine::with_builders(...)?.run(&token).await, then inspect the list
  tool's result output

<!-- field: expected -->
#### Expected

- the execution has length 5
- exec[4].result.output includes "source.txt" and "target.txt"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC5](../software-requirements/srd006-file-tools.md#ac5)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S5](../use-cases/rel00.3-uc001-exercise-file-tools.md#s5)

<!-- case: rel00.3-uc001-execution-record-contains-all-transitions -->
### rel00.3-uc001-execution-record-contains-all-transitions

Execution record and end-to-end content verification.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_execution_record_contains_all_transitions

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine:
  states: reading, writing, editing, finding, listing, succeeded, failed
  transitions: the five-tool sequence with ToolFailed routed to failed
- operation: Engine::with_builders(...)?.run(&token).await

<!-- field: expected -->
#### Expected

- run returns Ok
- the execution has length 5
- exec[0].state == "reading", tool == "read_source", signal == ToolDone
- exec[0].result.output == "hello world"
- exec[1].state == "writing", tool == "write_target", signal == ToolDone
- exec[2].state == "editing", tool == "edit_target", signal == ToolDone
- exec[3].state == "finding", tool == "find_target", signal == ToolDone
- exec[4].state == "listing", tool == "list_dir", signal == ToolDone

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S1](../use-cases/rel00.3-uc001-exercise-file-tools.md#s1)

<!-- case: rel00.3-uc001-transformed-and-edited-file-contains-expected-content -->
### rel00.3-uc001-transformed-and-edited-file-contains-expected-content

Execution record and end-to-end content verification.

<!-- field: use_case -->
#### Use case

[rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md)

<!-- field: test -->
#### Test

rel00_3_uc001_transformed_and_edited_file_contains_expected_content

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: end-to-end five-tool machine with transform and edit builders
- operation: Engine::with_builders(...)?.run(&token).await, then read the target file

<!-- field: expected -->
#### Expected

- the execution has length 5
- the target file contains "GREETING WORLD"
- exec[2].result.output == "GREETING WORLD"

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S2](../use-cases/rel00.3-uc001-exercise-file-tools.md#s2)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S3](../use-cases/rel00.3-uc001-exercise-file-tools.md#s3)

<!-- case: rel00.3-uc001-srd006-file-factory-dispatches-all-five-tools -->
### rel00.3-uc001-srd006-file-factory-dispatches-all-five-tools

srd006-file-tools: factory dispatch and reversibility declarations

<!-- field: test -->
#### Test

rel00_3_uc001_srd006_file_factory_dispatches_all_five_tools

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: FileFactory::build with operation "read", "write", "edit", "find", and "list"

<!-- field: expected -->
#### Expected

- the read tool's name() == "src" and reversibility() == Reversibility::NoOp
- the write tool's name() == "dst" and reversibility() == Reversibility::Reversible
- the edit tool's name() == "ed" and reversibility() == Reversibility::Reversible
- the find tool's name() == "fd" and reversibility() == Reversibility::NoOp
- the list tool's name() == "ls" and reversibility() == Reversibility::NoOp

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC6](../software-requirements/srd006-file-tools.md#ac6)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)

<!-- case: rel00.3-uc001-srd006-reversibility-declarations -->
### rel00.3-uc001-srd006-reversibility-declarations

srd006-file-tools: factory dispatch and reversibility declarations

<!-- field: test -->
#### Test

rel00_3_uc001_srd006_reversibility_declarations

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: reversibility() for ReadTool, WriteTool, EditTool, FindTool, and ListTool

<!-- field: expected -->
#### Expected

- ReadTool.reversibility() == Reversibility::NoOp
- WriteTool.reversibility() == Reversibility::Reversible
- EditTool.reversibility() == Reversibility::Reversible
- FindTool.reversibility() == Reversibility::NoOp
- ListTool.reversibility() == Reversibility::NoOp

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC4](../software-requirements/srd006-file-tools.md#ac4)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC5](../software-requirements/srd006-file-tools.md#ac5)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)

<!-- case: rel00.3-uc001-srd006-read-only-tools-undo-is-noop -->
### rel00.3-uc001-srd006-read-only-tools-undo-is-noop

srd006-file-tools: factory dispatch and reversibility declarations

<!-- field: test -->
#### Test

rel00_3_uc001_srd006_read_only_tools_undo_is_noop

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: undo(ToolResult::default()).await for ReadTool, FindTool, and ListTool

<!-- field: expected -->
#### Expected

- each undo returns Ok(())

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC4](../software-requirements/srd006-file-tools.md#ac4)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC5](../software-requirements/srd006-file-tools.md#ac5)
- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC7](../software-requirements/srd006-file-tools.md#ac7)

<!-- case: rel00.3-uc001-srd013-custom-builder-shapes-write-parameters -->
### rel00.3-uc001-srd013-custom-builder-shapes-write-parameters

srd013-data-flow: builder registry and custom builders

<!-- field: test -->
#### Test

rel00_3_uc001_srd013_custom_builder_shapes_write_parameters

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: end-to-end five-tool machine with a write builder uppercasing the source
- operation:
  Engine::with_builders(...)?.run(&token).await, then inspect the write
  tool's result output

<!-- field: expected -->
#### Expected

- the execution has length 5
- exec[1].result.output == "HELLO WORLD", the uppercased source

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC1](../software-requirements/srd013-data-flow.md#ac1)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC3](../software-requirements/srd013-data-flow.md#ac3)
- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC4](../software-requirements/srd013-data-flow.md#ac4)
- [rel00.3-uc001-exercise-file-tools](../use-cases/rel00.3-uc001-exercise-file-tools.md) [S2](../use-cases/rel00.3-uc001-exercise-file-tools.md#s2)

<!-- case: rel00.3-uc001-srd013-builder-registry-injectable -->
### rel00.3-uc001-srd013-builder-registry-injectable

srd013-data-flow: builder registry and custom builders

<!-- field: test -->
#### Test

rel00_3_uc001_srd013_builder_registry_injectable

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation: Engine::with_builders, then the builders accessor and run

<!-- field: expected -->
#### Expected

- the builders accessor returns the registry that was supplied
- run dispatches 5 tools successfully

<!-- field: traces -->
#### Traces

- [srd013-data-flow](../software-requirements/srd013-data-flow.md) [AC4](../software-requirements/srd013-data-flow.md#ac4)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)
