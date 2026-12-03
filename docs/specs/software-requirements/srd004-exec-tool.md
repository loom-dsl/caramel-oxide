---
id: srd004-exec-tool
title: Exec Tool (Configurable CLI Program Launcher)
---

<!-- field: problem -->
## Problem

Replaced by srd024-the-tool-kinds R1. This document stays as the record of the design of 2025 and early 2026.

Agents must call CLI programs: cargo build, git commit, make, ls, cat, sed,
find. Each is a process with a binary name, arguments, a working directory,
and environment variables. Hard-coding each as a Rust function couples the
agent to the implementation and prevents configuration changes without a
recompile.

We need a single exec tool that launches any CLI program as a child process,
configured by YAML. The tool captures stdout, stderr, and exit code, and
emits standard signals (ToolDone on exit code 0, ToolFailed on non-zero or
error). It declares its parameters and reversibility so the machine can
validate it at load time. Exec is irreversible — a process that mutates the
filesystem cannot be undone by killing it — so undo documents this and the
reversibility declaration is Irreversible.

<!-- field: goals -->
## Goals

- G1: Launch any CLI program as a child process with configurable binary, args, working directory, and environment
- G2: Capture stdout, stderr, and exit code in the Result
- G3: Emit ToolDone on exit code 0 and ToolFailed on non-zero exit or launch error
- G4: Declare parameters via the Tool trait so the machine validates them at load time
- G5: Declare reversibility as Irreversible so the rollback engine knows undo cannot reverse the effect
- G6: Support a per-exec timeout configurable via YAML or dispatcher default

<!-- req: R1 -->
## R1 - ExecTool Struct

<!-- req: R1.1 -->
### R1.1

ExecTool must implement the Tool trait (srd002-tool-contract R1) with the symbolic name "exec".

<!-- req: R1.2 -->
### R1.2

ExecTool::emits must return [SIGNAL_TOOL_DONE, SIGNAL_TOOL_FAILED] as defined in srd002-tool-contract R3.

<!-- req: R1.3 -->
### R1.3

ExecTool::name must return "exec".

<!-- req: R1.4 -->
### R1.4

ExecTool must declare Reversibility::Irreversible per srd002-tool-contract R5.

<!-- req: R2 -->
## R2 - YAML Configuration

<!-- req: R2.1 -->
### R2.1

The exec tool must accept a YAML configuration specifying the binary name (string, required).

<!-- req: R2.2 -->
### R2.2

The YAML configuration must specify an args list (list of strings, optional, defaults to empty).

<!-- req: R2.3 -->
### R2.3

The YAML configuration must specify a working directory (string, optional, defaults to the current directory).

<!-- req: R2.4 -->
### R2.4

The YAML configuration must specify environment variables (map of string to string, optional, defaults to the current environment).

<!-- req: R2.5 -->
### R2.5

The YAML configuration must specify a timeout in seconds (integer, optional, defaults to the dispatcher timeout or 300 seconds).

<!-- req: R3 -->
## R3 - Execute Method

<!-- req: R3.1 -->
### R3.1

ExecTool::execute must launch the configured binary with the specified args through the process-execution capability port per ARCHITECTURE design decision 11. Native realization: tokio::process::Command.

<!-- req: R3.2 -->
### R3.2

ExecTool::execute must set the working directory on the command when configured.

<!-- req: R3.3 -->
### R3.3

ExecTool::execute must set environment variables on the command when configured, merging with the current environment.

<!-- req: R3.4 -->
### R3.4

ExecTool::execute must capture stdout and stderr as byte vectors.

<!-- req: R3.5 -->
### R3.5

ExecTool::execute must wait for the process to complete or the timeout to elapse, whichever comes first.

<!-- req: R3.6 -->
### R3.6

ExecTool::execute must return a Result whose output field is a JSON object containing stdout (string), stderr (string), and exit_code (integer).

<!-- req: R4 -->
## R4 - Signal Emission

<!-- req: R4.1 -->
### R4.1

ExecTool::execute must emit ToolDone when the process exits with code 0.

<!-- req: R4.2 -->
### R4.2

ExecTool::execute must emit ToolFailed when the process exits with a non-zero code, with stderr included in the Result error field.

<!-- req: R4.3 -->
### R4.3

ExecTool::execute must emit ToolFailed when the process cannot be launched (binary not found, permission denied), with the launch error in the Result error field.

<!-- req: R4.4 -->
### R4.4

ExecTool::execute must emit ToolFailed when the timeout elapses before the process completes, with a timeout error in the Result error field and the process killed.

<!-- req: R5 -->
## R5 - Undo

<!-- req: R5.1 -->
### R5.1

ExecTool::undo must return an error variant documenting that exec is irreversible and the side effects of the launched process cannot be reversed.

<!-- req: R5.2 -->
### R5.2

ExecTool::undo must not attempt to reverse any filesystem or state changes made by the launched process.

<!-- req: R5.3 -->
### R5.3

The reversibility declaration must be Reversibility::Irreversible per srd002-tool-contract R5.4, signalling to the rollback engine that undo returns an error rather than performing a reversal.

<!-- req: R6 -->
## R6 - Parameter Declaration

<!-- req: R6.1 -->
### R6.1

ExecTool::parameters must return Params for binary (string, required), args (array, optional), working_dir (string, optional), env (object, optional), and timeout (integer, optional).

<!-- req: R6.2 -->
### R6.2

The binary parameter must be marked required=true.

<!-- req: R6.3 -->
### R6.3

The args, working_dir, env, and timeout parameters must be marked required=false.

<!-- req: R6.4 -->
### R6.4

Parameter types must use language-agnostic names (string, array, object, integer) per srd002-tool-contract R4.2.

<!-- req: R7 -->
## R7 - Timeout and Cancellation

<!-- req: R7.1 -->
### R7.1

ExecTool::execute must enforce a per-exec timeout on the process wait. Native realization: tokio::time::timeout.

<!-- req: R7.2 -->
### R7.2

The timeout defaults to the value configured in the YAML configuration, or 300 seconds if not configured.

<!-- req: R7.3 -->
### R7.3

When the timeout elapses, ExecTool::execute must kill the child process and return ToolFailed with a timeout error. Dropping the child handle alone does not guarantee termination, so the implementation must call kill explicitly and await the child's exit before returning.

<!-- req: R7.4 -->
### R7.4

The timeout is independent of the dispatcher's per-tool timeout (srd003-async-dispatcher R6); the shorter of the two applies.

<!-- req: R7.5 -->
### R7.5

ExecTool::execute must observe the cancellation token it receives per srd002-tool-contract R1.1, killing the child process and returning ToolFailed with a cancellation error when the token fires before the process exits.

<!-- field: non_goals -->
## Non-goals

- We do not implement the Tool trait, Result, Signal, or Param types. Those are defined in srd002-tool-contract.
- We do not implement the registry or tool name resolution. That is srd011-registry.
- We do not implement the dispatch loop. That is srd003-async-dispatcher.
- We do not implement file tools (read, write, edit, find, list). Those are srd006-file-tools, which use native file I/O.
- We do not implement the model adapter or boundary tools (invoke_llm). That is srd014-boundary-tool.
- We do not implement streaming or piped stdin. execute captures the full output after completion.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

ExecTool implements the Tool trait with name "exec", emits [ToolDone, ToolFailed], and declares Reversibility::Irreversible as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

The YAML configuration specifies binary, args, working directory, environment, and timeout as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

execute launches the binary as a child process, sets working directory and environment, captures stdout/stderr/exit code, and enforces the timeout as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)

<!-- ac: AC4 -->
### AC4

Signal emission maps exit code 0 to ToolDone and non-zero, launch error, and timeout to ToolFailed as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)

<!-- ac: AC5 -->
### AC5

undo returns an error documenting irreversibility and does not attempt to reverse process side effects as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)

<!-- ac: AC6 -->
### AC6

parameters declares binary (required), args, working_dir, env, and timeout (all optional) with language-agnostic types as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)

<!-- ac: AC7 -->
### AC7

The per-exec timeout is enforced, defaults to 300 seconds, kills the child explicitly on expiry, interacts with the dispatcher timeout, and honours the cancellation token as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)
- [R7.5](#r75)
