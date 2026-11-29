---
id: rel00.2-uc001-read-write-file-machine
title: Read/Write File Machine
test_suite: test-rel00.2-read-write-file-machine
---

<!-- field: summary -->
## Summary

A state machine reads a source file, writes a transformed version to a
target path, and validates the result. The machine transitions through
Composing, Parsing, Dispatching, and Validating states, dispatching the
read and write tools defined in srd006-file-tools. This use case is the
end-to-end tracer bullet that exercises the machine core (srd001), the
tool contract (srd002), the async dispatcher (srd003), and the file tools
(srd006) together.

<!-- field: actor -->
## Actor

Developer running a file-processing agent

<!-- field: trigger -->
## Trigger

Running the engine with a machine.yaml that dispatches read and write tools

<!-- field: flow -->
## Flow

- F1: Load machine.yaml from a configured path into a Machine via Machine::from_path
- F2: Enter the dispatch loop at the initial state (Composing) with a Seed signal
- F3: Dispatcher looks up (Composing, Seed) and dispatches the read tool to read the source file
- F4: Read tool returns ToolDone with the file contents; dispatcher routes to Parsing
- F5: Dispatcher looks up (Parsing, ToolDone) and dispatches the write tool to write the transformed content
- F6: Write tool returns ToolDone; dispatcher routes to Validating
- F7: Dispatcher looks up (Validating, ToolDone) and dispatches the read tool to verify the target file
- F8: Read tool returns ToolDone; dispatcher routes to Succeeded (terminal) and halts
- F9: Execution record contains all (state, signal, tool, result) tuples from the run

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine loader: reads machine.yaml into a Machine (srd001-machine-core R5) |  |
| T2 | Machine::lookup: finds the transition for each (state, signal) pair (srd001-machine-core R6) |  |
| T3 | Dispatcher task: routes transitions via the result channel (srd003-async-dispatcher R1, R2) |  |
| T4 | ReadTool: reads the source file via native file I/O (srd006-file-tools R1) |  |
| T5 | WriteTool: writes the target file via native file I/O (srd006-file-tools R2) |  |
| T6 | Tool trait: execute, emits, parameters, undo (srd002-tool-contract R1, R2) |  |
| T7 | Builder: the read tool's Result flows through a builder into the write tool's parameters, exercising the default and machine-declared builders (srd013-data-flow R1, R2, R3) |  |
| T8 | ExecTool: a standalone dispatchable tool that launches CLI programs as child processes, delivered in 00.2 and exercised by the release test suite (srd004-exec-tool R1, R3, R4) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The machine loads from machine.yaml and the dispatch loop reaches the Succeeded terminal state

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)

<!-- sc: S2 -->
### S2

The read tool reads the source file and returns its contents via ToolDone

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC1](../software-requirements/srd006-file-tools.md#ac1)

<!-- sc: S3 -->
### S3

The write tool writes the transformed content to the target file and returns ToolDone

<!-- field: traces -->
#### Traces

- [srd006-file-tools](../software-requirements/srd006-file-tools.md) [AC2](../software-requirements/srd006-file-tools.md#ac2)

<!-- sc: S4 -->
### S4

The execution record contains all dispatch transitions from Composing through Succeeded

<!-- field: traces -->
#### Traces

- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC1](../software-requirements/srd003-async-dispatcher.md#ac1)

<!-- sc: S5 -->
### S5

ExecTool launches a configured CLI program, captures stdout/stderr/exit code, and emits ToolDone on exit code 0 or ToolFailed on error

<!-- field: traces -->
#### Traces

- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC1](../software-requirements/srd004-exec-tool.md#ac1)
- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC3](../software-requirements/srd004-exec-tool.md#ac3)
- [srd004-exec-tool](../software-requirements/srd004-exec-tool.md) [AC4](../software-requirements/srd004-exec-tool.md#ac4)

<!-- field: out_of_scope -->
## Out of scope

- Concurrent tool dispatch (one tool at a time via the dispatcher)
- Checkpoint and resume (release 00.9, srd009-checkpoint-port)
- Outcome classification (exercised by releases 00.5 and 00.6, srd008-outcome-classifier)
- Rollback via undo (covered by rel99.0-uc001)
