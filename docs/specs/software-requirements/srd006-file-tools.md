---
id: srd006-file-tools
title: File Tools (Read, Write, Edit, Find, List) via Native File I/O
---

<!-- field: problem -->
## Problem

Replaced by srd024-the-tool-kinds R10. This document stays as the record of the design of 2025 and early 2026.

Agents manipulate files: read a source, write a target, edit a line, scan
a file for matching lines, list a directory. Each operation is a file-system
mutation or query that the tool layer performs through native I/O.

We define five file tools that reach the filesystem through the capability
port of ARCHITECTURE design decision 11, realized natively by tokio::fs and
the standard library, to
perform file operations directly. Each tool declares its signals and
reversibility so the machine can validate it at load time. Read, find, and
list are read-only (undo no-op, Reversibility::NoOp). Write and edit modify
files (undo reverses, Reversibility::Reversible).

FindTool's name promises more than its behaviour delivers, and that gap is
kept knowingly. The tool reads one named file and returns its matching
lines (R4); it does not walk directories. The name and the narrow behaviour
are both inherited from spindle, and differential testing binds us to both:
machines reference tools by name and run on both engines, so renaming the
tool breaks name parity, and widening it to a directory search diverges
from the behaviour spindle implements. Directory traversal belongs to no
current tool — ListTool lists one directory without recursion — and a
future search tool with traversal, symlink, and ignore rules would be a new
SRD, not a change to this one.

An earlier revision of this SRD specified that each file tool compose the
exec tool (srd004-exec-tool) to shell out to cat, tee, sed, find, and ls. The
design of record uses native filesystem calls instead. Native calls are safer
and faster than shelling out: no subprocess overhead, no argument-injection
surface, and portable across platforms without depending on external
binaries. This is a spec edit made in the open, not a silent
re-specification: the SRD, the roadmap, the use cases, and the test suites
all tell the same story after this change.

<!-- field: goals -->
## Goals

- G1: Define five file tools (read, write, edit, find, list) each implementing the Tool trait from srd002-tool-contract
- G2: Each file tool performs its underlying operation through the filesystem capability port, realized natively by tokio::fs and the standard library
- G3: Each tool declares emittable signals (ToolDone, ToolFailed) and parameters
- G4: Read, find, and list declare Reversibility::NoOp; write and edit declare Reversibility::Reversible
- G5: Write and edit record prior file content in the Result metadata for undo

<!-- req: R1 -->
## R1 - ReadTool

<!-- req: R1.1 -->
### R1.1

ReadTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "read".

<!-- req: R1.2 -->
### R1.2

ReadTool must read the configured path into memory as UTF-8 text through the filesystem port. Native realization: tokio::fs::read_to_string.

<!-- req: R1.3 -->
### R1.3

ReadTool::execute must return a Result with the output field set to the file contents as a JSON string, ToolDone on success, and ToolFailed on error.

<!-- req: R1.4 -->
### R1.4

ReadTool::undo must be a no-op returning Ok(()); reading has no side effects to reverse.

<!-- req: R1.5 -->
### R1.5

ReadTool::emits must return [ToolDone, ToolFailed].

<!-- req: R1.6 -->
### R1.6

ReadTool::parameters must return a single Param with name "path", type "string", required true.

<!-- req: R1.7 -->
### R1.7

ReadTool must declare Reversibility::NoOp per srd002-tool-contract R5.2.

<!-- req: R1.8 -->
### R1.8

ReadTool is deterministic: the same path yields the same output on the same filesystem state.

<!-- req: R2 -->
## R2 - WriteTool

<!-- req: R2.1 -->
### R2.1

WriteTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "write".

<!-- req: R2.2 -->
### R2.2

WriteTool must write content to the configured path through the filesystem port. Native realization: tokio::fs::write.

<!-- req: R2.3 -->
### R2.3

WriteTool::execute must return a Result with ToolDone on success and ToolFailed on error, and the metadata map must record the prior file content (if the file existed) for undo.

<!-- req: R2.4 -->
### R2.4

WriteTool::undo must reverse the write: if the file did not exist before execute, undo deletes it; if the file existed, undo restores the prior content from the Result metadata.

<!-- req: R2.5 -->
### R2.5

WriteTool::emits must return [ToolDone, ToolFailed].

<!-- req: R2.6 -->
### R2.6

WriteTool::parameters must return two Params with names "path" and "content", both type "string", both required true.

<!-- req: R2.7 -->
### R2.7

WriteTool must declare Reversibility::Reversible per srd002-tool-contract R5.3.

<!-- req: R2.8 -->
### R2.8

WriteTool is deterministic: the same path and content yield the same filesystem state.

<!-- req: R3 -->
## R3 - EditTool

<!-- req: R3.1 -->
### R3.1

EditTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "edit".

<!-- req: R3.2 -->
### R3.2

EditTool must read the file through the filesystem port, replace the first occurrence of pattern with replacement using str::replacen with a count of 1, and write the result back through the same port. Native realization: tokio::fs.

<!-- req: R3.3 -->
### R3.3

EditTool::execute must return a Result with ToolDone on success and ToolFailed on error, and the metadata map must record the prior file content for undo.

<!-- req: R3.4 -->
### R3.4

EditTool::undo must restore the prior file content from the Result metadata, reversing the edit.

<!-- req: R3.5 -->
### R3.5

EditTool::emits must return [ToolDone, ToolFailed].

<!-- req: R3.6 -->
### R3.6

EditTool::parameters must return Params with names "path" (string, required), "pattern" (string, required), and "replacement" (string, required).

<!-- req: R3.7 -->
### R3.7

EditTool must declare Reversibility::Reversible per srd002-tool-contract R5.3.

<!-- req: R3.8 -->
### R3.8

EditTool is deterministic: the same path, pattern, and replacement yield the same filesystem state.

<!-- req: R4 -->
## R4 - FindTool

<!-- req: R4.1 -->
### R4.1

FindTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "find".

<!-- req: R4.2 -->
### R4.2

FindTool must read the target file through the filesystem port and scan its lines for the pattern. Native realization: tokio::fs::read_to_string.

<!-- req: R4.3 -->
### R4.3

FindTool::execute must return a Result with the output field set to the matching lines as a JSON string, ToolDone on success, and ToolFailed on error.

<!-- req: R4.4 -->
### R4.4

FindTool::undo must be a no-op returning Ok(()); finding has no side effects to reverse.

<!-- req: R4.5 -->
### R4.5

FindTool::emits must return [ToolDone, ToolFailed].

<!-- req: R4.6 -->
### R4.6

FindTool::parameters must return Params with names "path" (string, required) and "pattern" (string, optional, defaults to empty).

<!-- req: R4.7 -->
### R4.7

FindTool must declare Reversibility::NoOp per srd002-tool-contract R5.2.

<!-- req: R4.8 -->
### R4.8

FindTool is deterministic: the same path and pattern yield the same results on the same filesystem state.

<!-- req: R5 -->
## R5 - ListTool

<!-- req: R5.1 -->
### R5.1

ListTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "list".

<!-- req: R5.2 -->
### R5.2

ListTool must list the entries of the configured directory through the filesystem port. Native realization: tokio::fs::read_dir.

<!-- req: R5.3 -->
### R5.3

ListTool::execute must return a Result with the output field set to the directory listing as a JSON string, ToolDone on success, and ToolFailed on error.

<!-- req: R5.4 -->
### R5.4

ListTool::undo must be a no-op returning Ok(()); listing a directory has no side effects to reverse.

<!-- req: R5.5 -->
### R5.5

ListTool::emits must return [ToolDone, ToolFailed].

<!-- req: R5.6 -->
### R5.6

ListTool::parameters must return a single Param with name "directory", type "string", required true.

<!-- req: R5.7 -->
### R5.7

ListTool must declare Reversibility::NoOp per srd002-tool-contract R5.2.

<!-- req: R5.8 -->
### R5.8

ListTool is deterministic: the same directory yields the same listing on the same filesystem state. Directory iteration order is not guaranteed by the platform, so ListTool must sort the entries before producing its output.

<!-- req: R6 -->
## R6 - Native I/O Semantics

<!-- req: R6.1 -->
### R6.1

Each file tool must perform its file operation through the filesystem port without spawning subprocesses.

<!-- req: R6.2 -->
### R6.2

Each file tool must map the native call result into its own Result with the appropriate output value, recording failure categories under the metadata key "error_kind".

<!-- req: R6.3 -->
### R6.3

Each file tool must handle native I/O failure by emitting ToolFailed with the underlying io::Error rendered into the Result error field and the io::ErrorKind recorded as the error_kind metadata value.

<!-- req: R6.4 -->
### R6.4

The file tool owns its Result metadata for undo; no external layer records rollback context.

<!-- req: R6.5 -->
### R6.5

Each file tool must record prior file content in the Result metadata before mutating, so undo can restore it (write and edit only).

<!-- req: R6.6 -->
### R6.6

A file whose bytes are not valid UTF-8 must produce ToolFailed with an error_kind identifying the encoding failure, rather than a panic or a lossy conversion. The tools read text, and a lossy read would let undo write back content that differs from what was there.

<!-- req: R7 -->
## R7 - Reversibility Declarations

<!-- req: R7.1 -->
### R7.1

ReadTool, FindTool, and ListTool must declare Reversibility::NoOp per srd002-tool-contract R5.2.

<!-- req: R7.2 -->
### R7.2

WriteTool and EditTool must declare Reversibility::Reversible per srd002-tool-contract R5.3.

<!-- req: R7.3 -->
### R7.3

WriteTool and EditTool must record prior file content in the Result metadata before the mutation runs, so undo can restore it.

<!-- req: R7.4 -->
### R7.4

The reversibility declaration is advisory; the rollback engine calls undo regardless per srd002-tool-contract R5.5.

<!-- field: non_goals -->
## Non-goals

- We do not implement the Tool trait, Result, Signal, or Param types. Those are srd002-tool-contract.
- We do not shell out to external CLI binaries (cat, tee, sed, find, ls). Each tool uses native file I/O.
- We do not implement the registry, dispatch loop, or prompt assembly. Those are srd011-registry, srd003-async-dispatcher, and srd007-scoped-toolsets.
- We do not implement streaming or incremental file reads. execute captures the full output after completion.
- We do not implement the model adapter or boundary tools. That is srd014-boundary-tool.
- We do not implement recursive directory traversal in FindTool. It scans one named file, per R4.2.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

ReadTool implements Tool, reads a file through the filesystem port, emits ToolDone/ToolFailed, undo is a no-op, and declares Reversibility::NoOp as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)
- [R1.8](#r18)

<!-- ac: AC2 -->
### AC2

WriteTool implements Tool, writes through the filesystem port, records prior content in metadata, undo reverses, and declares Reversibility::Reversible as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)
- [R2.7](#r27)
- [R2.8](#r28)

<!-- ac: AC3 -->
### AC3

EditTool implements Tool, reads and writes through the filesystem port with str::replacen limited to one occurrence, records prior content in metadata, undo restores, and declares Reversibility::Reversible as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)
- [R3.7](#r37)
- [R3.8](#r38)

<!-- ac: AC4 -->
### AC4

FindTool implements Tool, scans a file for matching lines, emits ToolDone/ToolFailed, undo is a no-op, and declares Reversibility::NoOp as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)
- [R4.6](#r46)
- [R4.7](#r47)
- [R4.8](#r48)

<!-- ac: AC5 -->
### AC5

ListTool implements Tool, lists a directory through the filesystem port, sorts entries for determinism, emits ToolDone/ToolFailed, undo is a no-op, and declares Reversibility::NoOp as specified in R5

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

Each file tool performs its operation through native file I/O without subprocesses, maps the native result into its Result, records error_kind metadata, owns its metadata, and fails cleanly on non-UTF-8 content as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)
- [R6.6](#r66)

<!-- ac: AC7 -->
### AC7

Reversibility declarations are NoOp for read/find/list and Reversible for write/edit, with prior content recorded in metadata as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)
