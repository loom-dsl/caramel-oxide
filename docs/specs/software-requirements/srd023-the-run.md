---
id: srd023-the-run
title: "The run of a word: its command, its loop, and its report"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: problem -->
## Problem

sdlc-manager's words are Loom 2.0 declarations, and today the Go binary `agent-kernel` runs them. caramel-oxide is to run them in its place (ep003-runs-sdlc-manager-words). Loom 2.0 states how a machine runs. It does not state the command that starts a run, what the run prints, or the detail of how one step reads another. sdlc-manager depends on what `agent-kernel` does there.

This SRD states the run for a machine without a model, for st020-the-run-spec. The tools a step can run are in srd024-the-tool-kinds. A requirement restates no Loom 2.0 statement. It cites the statement that holds it, by its id in loom-specification/v2.0.0, or it names what a run of agent-kernel v0.20261127.0 showed on 2026-12-03, in parentheses. Those runs used small profiles written for the question and the vendored release sdlc-manager/v0.20261203.1. Nobody read the engine's source (AGENTS.md, Clean room).

One fact in st020-the-run-spec was wrong. It says that the report is the last step's output. The report is the run's summary (R2.1).

<!-- field: goals -->
## Goals

- G1: An implementer can say, from this SRD, srd024-the-tool-kinds, and Loom 2.0 alone, what `caramel-oxide` prints and how it exits for any model-free word and request.
- G2: The same machine, request, and tool results give the same record on any host.
- G3: Every behaviour that no statement holds is listed for loom-specification.

<!-- req: R1 -->
## R1 - The command

<!-- req: R1.1 -->
### R1.1

`caramel-oxide --profile <file> [--core-root <dir>] [--directory <dir>] [--request <file>] [--child-agent-binary <file>] [--record <file>] [--validate-config] [--version]` runs one word. It is the program `caramel` under a second name (docs/ARCHITECTURE.md, the command line). A flag takes its value after a space or after `=`. A flag that is not in this list is refused with exit status 1, and an argument that is no flag is ignored. `--profile` is required, unless `--version` is given. (agent-kernel v0.20261127.0: `--profile p.yaml extra args` ran; `--bogus` printed `Error: unknown flag: --bogus` and exited 1; no `--profile` printed `Error: --profile is required` and exited 1.)

<!-- req: R1.2 -->
### R1.2

`--core-root <dir>` is the standard library's root. A reference `agent-core-tools:<path>` names the file `<path>` under its `tools`, and a path under `/opt/agent-core/` names the file under the root itself. Every profile in the run's closure, a child's included, gets the same root. (agent-kernel v0.20261127.0: a profile with `packages: [agent-core-tools]` and an import of `agent-core-tools:builtin/done.yaml` loaded from `<core-root>/tools/builtin/done.yaml`.)

<!-- req: R1.3 -->
### R1.3

`--directory <dir>` is the workspace, the directory the tools run in (srd024-the-tool-kinds R1.5). Without it the workspace is the profile's `directory` (R-PROF-007), and without that the directory the command was started in. A workspace that does not exist fails at the first tool that needs it and not before. (agent-kernel v0.20261127.0: `--directory /tmp/nope` ended with `CommandError` from the first exec tool.)

<!-- req: R1.4 -->
### R1.4

`--request <file>` is the run's request. Its bytes, unchanged, are the output of a step with the label `seed` that the run starts with (R3.1). A file that holds JSON can be read by its fields, and any other text only as a whole; YAML is text here. A file that is empty, or no `--request` at all, gives no `seed` step. A file that cannot be read stops the command before the run with exit status 1. (agent-kernel v0.20261127.0: a request `name: x` gave `step "seed" output is not a JSON object`; `--request /nope.json` printed `Error: read --request file: ...` and exited 1.)

<!-- req: R1.5 -->
### R1.5

`--child-agent-binary <file>` names the program a `self_invoke` step starts (srd024-the-tool-kinds R4.1).

<!-- req: R1.6 -->
### R1.6

`--record <file>` writes the run's record to the file as it grows (R7). agent-kernel has no such flag; its `--otel-log-file` writes the same facts as trace events, among them one event `state.transition` with `from_state`, `signal`, and `to_state` for each transition.

<!-- req: R1.7 -->
### R1.7

`--validate-config` loads the profile, runs every check of a run over it, and ends without a step (R-RUN-002). A valid profile gives exit status 0, nothing on standard output, and one line on standard error that begins with `config valid: profile <path>`. (agent-kernel v0.20261127.0: `config valid: profile <path> (0 REST client(s), 0 server(s))`.)

<!-- req: R1.8 -->
### R1.8

`--version`, and `-v`, print one line with the program's name and version to standard output, `caramel-oxide version <version>`, and exit 0. (agent-kernel v0.20261127.0: `agent-kernel version v0.20261127.0 (commit ..., built ...)`.)

<!-- req: R1.9 -->
### R1.9

The command reads the environment for three things only: `PATH`, to find programs, `PWD`, to name the directory it was started in, and the variables that a REST definition names for its credentials (srd024-the-tool-kinds R5.5). Every process it starts gets the environment as the command got it, with nothing added or removed but `PWD`. When the run or the tool names a directory (R1.3, srd024-the-tool-kinds R1.5), `PWD` is that directory as an absolute path, without `.` and `..` and with the links it was written with, so a shell's `pwd` prints it so. Without one `PWD` stays as it was. (agent-kernel v0.20261203.0: an exec step's `env` held what the shell held; with `--directory` naming a link and `PWD=/weird`, the step's `PWD` was the link's path; without `--directory`, `PWD=/stale` stayed.)

<!-- req: R2 -->
## R2 - What a run prints, and how it exits

<!-- req: R2.1 -->
### R2.1

Standard output holds the run's report and nothing else: the run's summary (R5.1) and one newline after it. A run whose summary is empty, or that has none, prints nothing. The summary is written as it is, so a summary that ends in newlines keeps them. A summary longer than 1,048,576 bytes is cut so that it has that length with the ending `... [terminal summary truncated]`. The report is the summary and not the last step's output: a run of two steps of which only the first is marked prints the first one's output. (R-RUN-003 and R-MACH-014 state the summary and not its form; agent-kernel v0.20261127.0: a step that printed 3,000,000 bytes gave 1,048,576 bytes and a newline.)

<!-- req: R2.2 -->
### R2.2

Standard error ends with two lines, `terminal state: <status>` and `final machine state: <state>`. The status is `succeeded`, `failed`, or `budget_exceeded`, as R2.6 and R2.7 decide it, and the state is the one the run ended in. sdlc-manager reads the second line. (agent-kernel v0.20261127.0: the two lines came last, also where telemetry was on, save for one line of the telemetry itself.)

<!-- req: R2.3 -->
### R2.3

Before those lines standard error holds, for a reader: `<tool> failed: <output>` for each step that ended with `CommandError`, `<path>: <value>` for each reported field (R5.3), `run complete: status=<status> iterations=<n> duration=<time>`, and for a failed run `run failed at <tool>: <state> -> <next> on <signal>: <output>`, which names the last step and its output. In place of an empty output stands the reason the step has (srd024-the-tool-kinds R1.9). The last two lines begin with the date and time. The wording of these lines is not compared between the engines. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R2.4 -->
### R2.4

The exit status is 0 for a run whose status is `succeeded`, 2 for any other status, and 1 when no run started: a flag is wrong, a file cannot be read, or the profile is refused. In the last case the reason is on standard error after `Error: ` and standard output is empty. (R-RUN-003 asks for zero and a machine-failure code; agent-kernel v0.20261127.0: 2 for a `failed` and for a `budget_exceeded` end, 1 for a machine with a fault.)

<!-- req: R2.5 -->
### R2.5

A profile that the checker refuses does not run, and no process starts (R-RUN-002, docs/ARCHITECTURE.md decision 3). Its findings go to standard error as `caramel check` renders them, and the exit status is 1. A reference that cannot be resolved is refused in the same way.

<!-- req: R3 -->
## R3 - Steps, labels, and selectors

<!-- req: R3.1 -->
### R3.1

Each action that runs leaves one step in the run's log, in the order they end (R-RUN-001). A step has the tool's name, the label of the transition or none, the signal it ended with, and its output. The step `seed` is the first one when the run has a request. A label of a selector addresses the newest step that carries it as its label or as its tool's name, so a step with a label answers to both (R-MACH-009 gives a step's command name only to a step without a label). (agent-kernel v0.20261127.0: a step of tool `a` with the label `l` was read as `$from(a).$` and as `$from(l).$`, and of two steps with one label the newer was read.)

<!-- req: R3.2 -->
### R3.2

An output is a text. A tool whose outcome says `parse: json`, a REST call, a `value_predicate`, and a join leave JSON text, and any other tool leaves text. A selector that names a field parses the output when it reads it, whatever the signal's type says, and an output that is no JSON object then fails with `step "<label>" output is not a JSON object`, also when the read of an exec tool is optional. A `compose` takes its fallback then (srd024-the-tool-kinds R3.3). An output `null` is as an object without fields. (agent-kernel v0.20261127.0: an optional read of a field of a text request ended the step with `CommandError`, and one of the request `null` was absent.)

<!-- req: R3.3 -->
### R3.3

`$from(label).$` is the whole output, as the text it is, with the white space a tool wrote inside JSON. `$from(label).<path>` is the value at the path, whose segments are separated by dots: a name is an object's field and a number an array's element, counted from 0. `$from(label:Signal).<path>` reads the newest step that carries the label and ended with that signal (R-MACH-009). (agent-kernel v0.20261127.0: `$from(seed).a.0` gave the first element, and `.a[0]` gave nothing.)

<!-- req: R3.4 -->
### R3.4

A first segment `body` names the message's body and not a field (R-TOOL-001). So `$from(request).body.title` reads the field `title`, `$from(request).body.body` the field `body`, and `$from(request).body` the whole output. `source` as the path is the label or the name by which the selector addresses the step, and `request_id` is absent outside a request-reply exchange. A field of the body that has one of these two names goes before the envelope's. (agent-kernel v0.20261127.0: a request `{"body": {"x": 1}, "x": 2}` gave 2 for `.body.x`, 1 for `.body.body.x`, and `seed` for `.source`; a request `{"source": "q"}` gave `q`, and `.request_id` gave `path "request_id" not found in step "seed" output`.)

<!-- req: R3.5 -->
### R3.5

`$.<path>` reads the output of the step that ended last, with the same paths. It knows no envelope, so `$.body` is the field `body`, and `$.$` is the whole object. A path that leads to nothing there is `operand "$.<path>" did not resolve against the previous result`. A text that begins with neither `$from(` nor `$.` is no selector and stands for itself where a declaration takes a literal. One that begins so and is no selector, as `$from(seed)` without a path, is refused when the profile is loaded. (agent-kernel v0.20261127.0: a `value_predicate` with `left: "$.s"` read the request, and one with `left: "$from(seed)"` was refused.)

<!-- req: R3.6 -->
### R3.6

A read fails when no step carries the label, `no prior step labeled "<label>"`, or when the path leads to nothing, `path "<path>" not found in step "<label>" output`. Both follow the selector's own text, as `selector "$from(seed).x": ...`. A failed read ends the step with `CommandError` before the tool runs, with that text as its output, unless the declaration calls the read optional; then the value is absent (R-MACH-009). A field that is null is there, and its value is null.

<!-- req: R3.7 -->
### R3.7

A value that is written as text takes one of two forms. As JSON, it is compact, an object's fields are sorted by name, the characters `<`, `>`, `&`, U+2028, and U+2029 are written as `\u003c` and so on, and a number is the shortest decimal that gives the same 64-bit float, with an exponent only below 1e-6 or from 1e21 on. As plain text, a string is itself, true and false are those words, null is empty, a number is as in JSON, and an array or an object is its JSON. The requirements of srd024-the-tool-kinds say which form is used where. (agent-kernel v0.20261127.0: 12345678901234567890 came back as 12345678901234567000, and `{"z": 1, "a": "<"}` as `{"a":"\u003c","z":1}`.)

<!-- req: R4 -->
## R4 - The loop and its budgets

<!-- req: R4.1 -->
### R4.1

The run starts in `initial_state` with the signal `Seed` (R-MACH-005). In each state it takes the signal that arrived and the one transition for both, runs the transition's action, records the step, and moves to `next`, where the step's signal arrives (R-RUN-001). A transition without an action leads to a terminal state (R-MACH-011), and the run ends there with that state's `run_status`. A transition with an action may lead to a terminal state too. Then the action runs, and the run ends when it has, with the state's `run_status` whatever signal the action ended with. (agent-kernel v0.20261127.0: a program that failed on a transition into a succeeded state gave exit status 0.)

<!-- req: R4.2 -->
### R4.2

A machine is a machine after its templates are composed, its parameters bound, and its exits mapped (R-MODEL-001, R-MODEL-004, R-MODEL-005). The engine sees only the composed one, and the record and the report name its states.

<!-- req: R4.3 -->
### R4.3

The engine itself ends a step with `CommandError` when the tool's input cannot be built, the tool cannot be started, the tool runs longer than it may, or its message does not fit the type its signal declares (R-TOOL-003). The step's output is then the reason as a text, save for a program that cannot start, whose output is empty (srd024-the-tool-kinds R1.9). For a message the reason is `tool <name> sent a <signal> message that does not conform to its type: <path> is <type> where <type> is expected`, or `<path> is required and missing`, or `<path> is <value>, not one of [<a> <b>]`; a field the type does not name is no fault. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R4.4 -->
### R4.4

Each action that runs is one iteration, each element of a `for_each` is one, and each join is one. When `max_iterations` are used up, the next signal to arrive is `BudgetExhausted` in place of the step's own, also when the step's own signal would have ended the run (R-MACH-013). (agent-kernel v0.20261127.0: a machine of two steps with `max_iterations: 2` never reached its terminal state.)

<!-- req: R4.5 -->
### R4.5

`command_timeout` bounds each action, and a tool's own limits can only be shorter (R-MACH-013). A tool that runs longer is stopped, and its step ends with `CommandError` and the output `timeout: <tool>`. (agent-kernel v0.20261127.0: `timeout: a`.)

<!-- req: R4.6 -->
### R4.6

A run that reaches a terminal state has the status the state gives it, and nothing runs after it.

<!-- req: R4.7 -->
### R4.7

A signal that has no transition in the state it arrives in ends the run with the status `failed` in that state (R-RUN-001). The same holds for a `BudgetExhausted` without a transition. A machine can reach a terminal state with `run_status: budget_exceeded` by a transition on `BudgetExhausted`, and the run then has that status. (agent-kernel v0.20261127.0: as shown, with exit status 2 for each.)

<!-- req: R5 -->
## R5 - The summary and a reported field

<!-- req: R5.1 -->
### R5.1

The summary is the output of the last step that a transition with `summary: true` started, or that ended with the signal `summary_signal` names (R-MACH-014). An empty output replaces an older summary as any other does. A failed run prints its summary like any other run. (agent-kernel v0.20261127.0: the steps `one` and then a failing one without output, both marked, gave an empty report; a later step that failed and was not marked left `one`.)

<!-- req: R5.2 -->
### R5.2

A transition marked `summary` on a `for_each` marks the first step that runs under it. That is the first element, or the join when the array is empty. (agent-kernel v0.20261127.0: three elements left the output of the first one, and no element the join's output.)

<!-- req: R5.3 -->
### R5.3

`report_output: $.<path>` on a transition writes the value at the path of its step's output to standard error, as `<path>: <value>`, and leaves the summary alone. A path that leads to nothing writes nothing. (agent-kernel v0.20261127.0: `x.y: 3` for a number; an object wrote nothing.)

<!-- req: R6 -->
## R6 - for_each

<!-- req: R6.1 -->
### R6.1

`items` is an array, read when the transition is taken. Each element is bound under the name of `as` for as long as its action runs, as a step of that label would be, so `$from(as).<field>` reads the element, and `$from(as).value` one that is no object (R-MACH-016). Elements run one after the other in the array's order under `mode: sequential`, which is the only mode a model-free word uses. The record holds each element's step, with the transition's label (R-MACH-016, R-MACH-017).

<!-- req: R6.2 -->
### R6.2

With `dispatch`, the action of an element is the one that `actions` names for the value of the element's `field` (R-MACH-018).

<!-- req: R6.3 -->
### R6.3

An element whose signal is in `continue_on` is done and counts as a success, also when the signal is a tool's failure. One whose signal is in `fail_on`, under `collect_all`, counts as failed and the next one runs. One whose signal is in `abort_on` counts as failed and ends the loop, whatever `failure` says (R-MACH-016).

<!-- req: R6.4 -->
### R6.4

The join follows the last element, as a step of the tool name `for_each.join` with the label `join.label`. Its signal is `empty` for an empty array, `all_success` when no element failed, `failed` when all that ran failed or the loop was ended by `abort_on` or `fail_fast`, and `partial` otherwise. The run is then in `join.next`. (agent-kernel v0.20261127.0: one of three elements failing gave `partial` under `collect_all` and `failed` under `fail_fast`, and one ended by `abort_on` under `collect_all` gave `failed`.)

<!-- req: R6.5 -->
### R6.5

The join's output is the JSON object `{"failed": n, "items": [...], "policy": "<failure>", "succeeded": n}`. Each entry of `items` holds `index`, `input` (the element), `command_name` (the tool), and `result`, with the step's `signal`, `output` (as the text it is, also where that is JSON), and `cost`, in that order. `cost` is `{"duration": <nanoseconds>, "tokens_in": 0, "tokens_out": 0, "dollars": 0}`. agent-kernel writes `redaction_version: 1` and `redaction_status: "applied"` after it, and caramel-oxide writes them too, because a word may print a join. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R7 -->
## R7 - The record

<!-- req: R7.1 -->
### R7.1

The engine's record is a list of entries in the order of the run. A `transition` entry holds the state, the signal, the action's tool or null, the label or null, and the next state, and is added when the transition is taken. A `step` entry holds the tool, the label or null, the signal it ended with, and, for an element of a `for_each`, its index. An `end` entry holds the final state, the status, and the number of iterations.

<!-- req: R7.2 -->
### R7.2

The record is complete whenever the engine waits for a result, so a run that is stopped leaves a record of everything it did (docs/ARCHITECTURE.md, the engine). It holds no input, no output, and no time, so the same machine with the same results gives the same record on any host, and no credential can be in it.

<!-- req: R7.3 -->
### R7.3

`--record <file>` writes one JSON object for each entry and each entry on its own line, with the field `type` first. Each line is written when its entry is added. A file that cannot be written stops the command before the run with exit status 1.

<!-- req: R8 -->
## R8 - What Loom 2.0 does not state

<!-- req: R8.1 -->
### R8.1

These behaviours come from runs of agent-kernel alone, and mesh-intelligence/loom-specification#83 lists them together with those of srd024-the-tool-kinds (R6.1 there): the command's flags and the package reference (R1.1 to R1.8); the request's form and the step `seed` (R1.4); the form of the report and its limit (R2.1); the last two lines of standard error (R2.2); the statuses 1 and 2 (R2.4); a labelled step that also answers to its tool's name (R3.1); `body` as a path's first segment, and `$.` (R3.4, R3.5); the two forms of a value (R3.7); an action on a transition into a terminal state (R4.1); the iteration that a join costs, and the budget that overtakes a step's last signal (R4.4); the summary of a for_each (R5.2); the order in which `abort_on` and `failure` decide a join's signal (R6.4); and the fields of a join's output (R6.5).

<!-- req: R8.2 -->
### R8.2

Two behaviours of agent-kernel differ from a statement. It gives a labelled step two addresses, and R-MACH-009 gives a step its command name only without a label; caramel-oxide accepts both (R3.1), because the second address takes nothing away from the first. And it refuses `$from(as).value` for an element that is no object, which R-MACH-016 asks for; caramel-oxide follows the statement. The issue names both.

<!-- field: non_goals -->
## Non-goals

- The words with a model: `$tool`, a manifest, `invoke_llm`, and the budgets `max_tokens` and `max_consecutive_parse_errors`.
- `mode: parallel`, `expect`, `on_failure`, `AwaitApproval`, resuming a run, undo, and checkpoints. No model-free word uses them, and ft002-the-scripted-run to ft004-the-declared-wire keep them.
- agent-kernel's other flags: applications, channels, telemetry, and Dolt.
- The wording of standard error before its last two lines.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

`caramel-oxide` takes the flags of R1, prints what R2 says, and exits as R2.4 says, for a run that succeeds, one that fails, and one that never starts.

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
- [R1.9](#r19)
- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- field: tests -->
#### Tests

- command tests over a small profile for each flag and each exit status (R1.1 to R1.8, R2.1 to R2.5)
- a command test that compares a tool's environment with the test's own (R1.9)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The engine reads the request and earlier steps as R3 says.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)
- [R3.6](#r36)
- [R3.7](#r37)

<!-- field: tests -->
#### Tests

- core tests with one case for each selector form, failure, and value form (R3.1 to R3.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

The engine runs a machine, its budgets, its summary, and its loops as R4, R5, and R6 say.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)
- [R4.6](#r46)
- [R4.7](#r47)
- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
- [R6.5](#r65)

<!-- field: tests -->
#### Tests

- scripted runs of sdlc-manager's machines to each terminal state (R4.1, R4.2, R4.6, R4.7)
- core tests of a message outside its type, of each budget, and of a timeout (R4.3, R4.4, R4.5)
- core tests of the summary and the reported field (R5.1 to R5.3)
- core tests of a for_each over no element, one, and several, with each failure policy and with dispatch (R6.1 to R6.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

A run's record is the same natively and on wasm32, and `--record` writes it.

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)

<!-- field: tests -->
#### Tests

- a snapshot of the record of one scripted run, compared on wasm32 by cargo xtask ci (R7.1, R7.2)
- a command test of --record (R7.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

An issue in mesh-intelligence/loom-specification holds the list of R8.

<!-- field: traces -->
#### Traces

- [R8.1](#r81)
- [R8.2](#r82)

<!-- field: tests -->
#### Tests

- owner review (R8.1, R8.2)

<!-- field: applicability -->
#### Applicability

local
