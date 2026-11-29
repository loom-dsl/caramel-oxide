---
id: rel00.3-uc001-exercise-file-tools
title: Exercise File Tools (Read, Write, Edit, Find, List)
test_suite: test-rel00.3-exercise-file-tools
---

<!-- field: summary -->
## Summary

A state machine dispatches all five file tools in sequence — read a source
file, write a new file, edit it, find lines matching a pattern, and list a
directory — verifying that each tool performs its file operation via native
file I/O and emits the right signals. This is the tracer bullet for the file
tools layer defined in srd006-file-tools.

<!-- field: actor -->
## Actor

Developer testing the file tools layer

<!-- field: trigger -->
## Trigger

Running the engine with a machine.yaml that dispatches all five file tools

<!-- field: flow -->
## Flow

- F1: Load machine.yaml via Machine::from_path into a Machine
- F2: Enter the dispatch loop at the initial state with a Seed signal
- F3: Dispatch ReadTool to read a source file; verify ToolDone with file contents
- F4: Dispatch WriteTool to write a new target file; verify ToolDone
- F5: Dispatch EditTool to edit the target file; verify ToolDone with prior content in the result metadata
- F6: Dispatch FindTool to find lines matching a pattern in the target file; verify ToolDone with results
- F7: Dispatch ListTool to list the directory contents; verify ToolDone with a sorted listing
- F8: Machine halts at Succeeded terminal state with a complete execution record

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine loader: reads machine.yaml into a Machine (srd001-machine-core R5) |  |
| T2 | ReadTool: reads the source file via native file I/O (srd006-file-tools R1) |  |
| T3 | WriteTool: writes the target file via native file I/O (srd006-file-tools R2) |  |
| T4 | EditTool: edits the target file via native file I/O (srd006-file-tools R3) |  |
| T5 | FindTool: scans a file for matching lines via native file I/O (srd006-file-tools R4) |  |
| T6 | ListTool: lists a directory via native file I/O, sorting entries for determinism (srd006-file-tools R5) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

ReadTool reads the source file and returns its contents via ToolDone

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)

<!-- sc: S2 -->
### S2

WriteTool writes the target file and returns ToolDone with prior content in the result metadata

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)

<!-- sc: S3 -->
### S3

EditTool edits the target file and returns ToolDone with prior content in the result metadata for undo

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC3](../software-requirements/srd006-file-tools.md#ac3)

<!-- sc: S4 -->
### S4

FindTool finds the lines matching the pattern and returns results via ToolDone

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC4](../software-requirements/srd006-file-tools.md#ac4)

<!-- sc: S5 -->
### S5

ListTool lists the directory contents in sorted order and returns the listing via ToolDone

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC5](../software-requirements/srd006-file-tools.md#ac5)

<!-- field: out_of_scope -->
## Out of scope

- Async dispatcher internals (covered by rel00.1-uc001)
- OTel tracing (covered by rel00.7-uc001)
- Checkpoint and resume (release 00.9, srd009-checkpoint-port)
- Outcome classification (exercised by releases 00.5 and 00.6, srd008-outcome-classifier)
- Recursive directory traversal in FindTool, which scans one named file (srd006-file-tools R4.2)
