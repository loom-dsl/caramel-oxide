---
id: srd023-the-run
title: "The run of a word: its command, its loop, and its report"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: problem -->
## Problem

sprint-weaver's words are Loom 2.0 declarations, and today the Go binary `agent-kernel` runs them. caramel-oxide is to run them in its place (ep003-runs-sdlc-manager-words). Loom 2.0 states how a machine runs. It does not state the command that starts a run, what the run prints, or the detail of how one step reads another. sprint-weaver depends on what `agent-kernel` does there.

This SRD states the run, for st020-the-run-spec without a model, and in R9 what a model adds to it, for st032-the-model-step-spec. The tools a step can run are in srd024-the-tool-kinds. A requirement restates no Loom 2.0 statement. It cites the statement that holds it, by its id in loom-specification/v2.0.0, or it names what a run of agent-kernel v0.20261127.0 showed on 2026-12-03, in parentheses. Where the parentheses name v0.20261203.0, the run was made later on that day, for st022-the-engine-loop. Those runs used small profiles written for the question and the vendored release sdlc-manager/v0.20261203.1. Nobody read the engine's source (AGENTS.md, Clean room).

R10 states the agent's side of a reply to an item. srd020-the-agent-step stated it until the workflow runner left for kettle-corps (mesh-intelligence/tpm#367, caramel-oxide#306), and neither st050-serve-and-await nor ft006-the-served-endpoint states it. In Loom 2.0 the reply is a step of the agent's own machine. Loom 3.0's R-RUN-008 states a reply that the engine sends itself, and it differs from R10.1 in two places: a run that ends in no terminal state sends a reply with an error, and the reply is sent again until it is taken, with no budget. The story that builds the engine's reply settles which holds.

R11 and R12 state, for ep008-the-applications-run, how the loader reads the applications' files before the check: the expansion of `${}`, and a machine template without `name`. No statement holds either. Where these two name air-apparent v0.20261203.0, which is the Go engine under the name the applications give it, the run was made offline on 2026-12-06 for st045-the-applications-spec, with small profiles written for the question, and nobody read its source (AGENTS.md, Clean room). Each cites its row of docs/engineering/eng08-the-gap-of-the-applications.md.

One fact in st020-the-run-spec was wrong. It says that the report is the last step's output. The report is the run's summary (R2.1).

<!-- field: goals -->
## Goals

- G1: An implementer can say, from this SRD, srd024-the-tool-kinds, and Loom 2.0 alone, what `caramel-oxide` prints and how it exits for any word and request, and what it asks a model.
- G2: The same machine, request, and tool results give the same record on any host.
- G3: Every behaviour that no statement holds is listed for loom-specification.

<!-- req: R1 -->
## R1 - The command

<!-- req: R1.1 -->
### R1.1

`caramel-oxide --profile <file> [--core-root <dir>] [--directory <dir>] [--request <file>] [--child-agent-binary <file>] [--record <file>] [--validate-config] [--version] [--help]` runs one word. It is the program `caramel` under a second name (docs/ARCHITECTURE.md, the command line). A flag takes its value after a space or after `=`. A flag that is not in this list is refused with exit status 1, and an argument that is no flag is ignored. Every flag is read before one of them acts, so a wrong flag is refused beside `--version` too. A flag given twice counts with its last value, and one with an empty value is as if it were not given. `--validate-config` and `--version` also take `=true` and `=false`, and `--` ends the flags. `--help`, and `-h`, print the flags to standard output and exit 0, also beside `--version`. `--profile` is required, unless `--version` or `--help` is given. (agent-kernel v0.20261127.0: `--profile p.yaml extra args` ran; `--bogus` printed `Error: unknown flag: --bogus` and exited 1; no `--profile` printed `Error: --profile is required` and exited 1. agent-kernel v0.20261203.0: `--version --bogus` and `--help --bogus` exited 1; `--profile /nope --profile p.yaml` and `--profile p.yaml --request=` ran; `--profile=` printed `Error: --profile is required`; `--validate-config=false` ran the word; `--version --help` printed the help.)

<!-- req: R1.2 -->
### R1.2

`--core-root <dir>` is the standard library's root. A reference `agent-core-tools:<path>` names the file `<path>` under its `tools`, and a path under `/opt/agent-core/` names the file under the root itself. Every profile in the run's closure, a child's included, gets the same root. (agent-kernel v0.20261127.0: a profile with `packages: [agent-core-tools]` and an import of `agent-core-tools:builtin/done.yaml` loaded from `<core-root>/tools/builtin/done.yaml`.)

<!-- req: R1.3 -->
### R1.3

`--directory <dir>` is the workspace, the directory the tools run in (srd024-the-tool-kinds R1.5). Without it the workspace is the profile's `directory` (R-PROF-007), and without that the directory the command was started in. The profile's `directory` is resolved as every path in a profile is, so a relative one starts at the profile's own directory, and one in a package that the profile does not declare is refused. An absolute one stays as it is written, save under `/opt/agent-core/` (R1.2), where it lies under the standard library's root. An empty one is as if it were not there. `--directory` is a path of the caller and starts where the command was started. A workspace that does not exist fails at the first tool that needs it and not before. (agent-kernel v0.20261127.0: `--directory /tmp/nope` ended with `CommandError` from the first exec tool. agent-kernel v0.20261203.0, with `pwd` as the tool: `directory: work` was `work` beside the profile, from whatever directory the command was started; `directory: /opt/agent-core/tools` was `tools` under `--core-root`, and `/opt/nolib/x`, which did not exist, ended the first step with `CommandError`; `directory: 'gone:w'` was refused.)

<!-- req: R1.4 -->
### R1.4

`--request <file>` is the run's request. Its bytes, unchanged, are the output of a step with the label `seed` that the run starts with (R3.1). A file that holds JSON can be read by its fields, and any other text only as a whole; YAML is text here. An empty file gives a step `seed` with an empty output, and no `--request` gives no such step. A file that cannot be read stops the command before the run with exit status 1. (agent-kernel v0.20261127.0: a request `name: x` gave `step "seed" output is not a JSON object`; `--request /nope.json` printed `Error: read --request file: ...` and exited 1. agent-kernel v0.20261203.0: an optional read of `$from(seed).f` took its default without a `--request`, and with an empty file it failed with `step "seed" output is not a JSON object`.)

<!-- req: R1.5 -->
### R1.5

`--child-agent-binary <file>` names the program a `self_invoke` step starts, and an empty one is none (srd024-the-tool-kinds R4.1).

<!-- req: R1.6 -->
### R1.6

`--record <file>` writes the run's record to the file as it grows (R7). agent-kernel has no such flag; its `--otel-log-file` writes the same facts as trace events, among them one event `state.transition` with `from_state`, `signal`, and `to_state` for each transition.

<!-- req: R1.7 -->
### R1.7

`--validate-config` loads the profile, runs every check of a run over it, and ends without a step (R-RUN-002). It reads no request and writes no record. A valid profile gives exit status 0, nothing on standard output, and one line on standard error that begins with `config valid: profile <path>`. (agent-kernel v0.20261127.0: `config valid: profile <path> (0 REST client(s), 0 server(s))`. agent-kernel v0.20261203.0: with `--request /nope.json` beside it the profile was valid.)

<!-- req: R1.8 -->
### R1.8

`--version`, and `-v`, print one line with the program's name and version to standard output, `caramel-oxide version <version> (commit <commit>)`, or `caramel-oxide version <version> (build of no named commit)` when the build was told no commit, and exit 0. The version of a build of a release is the release's, 0.YYYYMMDD.N, which the build is told with the commit (docs/ARCHITECTURE.md decision 17, st038-a-published-release R1.2). A build that was told no release has the crate's version, and the bracket begins with `no release, `: `caramel-oxide version 0.1.0 (no release, commit <commit>)`. The words before the bracket are those that a comparison reads (st030-tpm-starts-the-rust-engine). (agent-kernel v0.20261127.0: `agent-kernel version v0.20261127.0 (commit ..., built ...)`.)

<!-- req: R1.9 -->
### R1.9

The command reads the environment for six things only: `PATH`, to find programs, `PWD`, to name the directory it was started in, `TMPDIR`, to name the directory of a child's request (srd024-the-tool-kinds R4.3), the variables that a REST definition names for its credentials (srd024-the-tool-kinds R5.5), those that name a proxy (srd024-the-tool-kinds R5.6), and those that a declaration names as `${NAME}` (R11). On Linux, `SSL_CERT_FILE` and `SSL_CERT_DIR` name the trusted certificates in place of the system's, as they do for other programs. Every process it starts gets the environment as the command got it, with nothing added or removed but `PWD`. When the run or the tool names a directory (R1.3, srd024-the-tool-kinds R1.5), the `PWD` of a tool's program is that directory as an absolute path, without `.` and `..` and with the links it was written with, so a shell's `pwd` prints it so. Without one `PWD` stays as it was. On macOS one variable can be added, `__CF_USER_TEXT_ENCODING`: the system's library that knows the trusted certificates sets it in every program that is linked to it, before the program starts, when it is missing. A session of the desktop has it, so there nothing is added. agent-kernel is linked to that library too, and does not pass on what it set. (agent-kernel v0.20261203.0: an exec step's `env` held what the shell held, and no `__CF_USER_TEXT_ENCODING` when the shell had none; with `--directory` naming a link and `PWD=/weird`, the step's `PWD` was the link's path; without `--directory`, `PWD=/stale` stayed.)

A tool declaration's or a REST definition's `${NAME}` and `${NAME:-default}` are replaced by the variables' values before the file is read, and so is a reference in a template's or a fragment's path, as R11 states. Nothing else is: a machine, a profile, and a request mean what they say, whatever the environment holds. The checked text is the text that runs, because `caramel check` and `--validate-config` expand as a run does (R11.7). No model-free word depends on it. In the vendored release only two builtin declarations of agent-core have the form, for an object store and for telemetry, and the comments of `corpus-view`, `corpus-write`, and `sprint-end` say that their scripts avoid it. (agent-kernel v0.20261203.0: the argument `${HOME}` of an exec tool was the home directory, `$HOME` and `${x#y}` stayed as they were, and an unset variable gave the empty text.)

<!-- req: R2 -->
## R2 - What a run prints, and how it exits

<!-- req: R2.1 -->
### R2.1

Standard output holds the run's report and nothing else: the run's summary (R5.1) and one newline after it. A run whose summary is empty, or that has none, prints nothing. The summary is written as it is, so a summary that ends in newlines keeps them. A summary longer than 1,048,576 bytes is cut so that it has that length with the ending `... [terminal summary truncated]`. The report is the summary and not the last step's output: a run of two steps of which only the first is marked prints the first one's output. (R-RUN-003 and R-MACH-014 state the summary and not its form; agent-kernel v0.20261127.0: a step that printed 3,000,000 bytes gave 1,048,576 bytes and a newline.)

<!-- req: R2.2 -->
### R2.2

Standard error ends with two lines, `terminal state: <status>` and `final machine state: <state>`. The status is `succeeded`, `failed`, `budget_exceeded`, or `cancelled`, as R4.6, R4.7, R4.9, and R4.10 decide it, and the state is the one the run ended in. sprint-weaver reads the second line. (agent-kernel v0.20261127.0: the two lines came last, also where telemetry was on, save for one line of the telemetry itself.)

<!-- req: R2.3 -->
### R2.3

Before those lines standard error holds, for a reader: `<tool> failed: <output>` for each step that ended with `CommandError`, `<path>: <value>` for each reported field (R5.3), `run complete: status=<status> iterations=<n> tokens_in=<n> tokens_out=<n> duration=<time>`, where a run without a model has 0 tokens, and for a run whose status is `failed`, and no other, `run failed at <tool>: <state> -> <next> on <signal>: <output>`. That line names the last step, also when the step succeeded, and its output without the white space around it, of which at most 400 bytes stand there, with `...` after a longer one. In place of an empty output stands the reason the step has (srd024-the-tool-kinds R1.9). The lines `run complete` and `run failed at` begin with the date and time, in UTC and with a `Z` after it, and the two lines of R2.2 do not. agent-kernel writes the local time without a zone. The wording of these lines is not compared between the engines, save that of `run complete`, which backlog-reviewer repeats in its report from a run that it starts. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: a `budget_exceeded` end had no line `run failed at`; the line began with `2026/12/03 09:33:06`, and the output `\n  x \n` stood there as `x`.)

<!-- req: R2.4 -->
### R2.4

The exit status is 0 for a run whose status is `succeeded`, 2 for any other status, and 1 when no run started: a flag is wrong, a file cannot be read, or the profile is refused. In the last case the reason is on standard error after `Error: ` and standard output is empty. A report that cannot be written makes the status 2, with a line `Error: ` before the last two lines of R2.2, which are written as for any run. A standard output that was closed before the command started is none, and the status is the run's. agent-kernel ends at a broken pipe by SIGPIPE, before those two lines. (R-RUN-003 asks for zero and a machine-failure code; agent-kernel v0.20261127.0: 2 for a `failed` and for a `budget_exceeded` end, 1 for a machine with a fault. agent-kernel v0.20261203.0: 2 for a run that was cancelled; 0 for a run that succeeded with standard output closed; 141 from a shell for one whose standard output was a pipe that nobody read.)

<!-- req: R2.5 -->
### R2.5

A profile that the checker refuses does not run, and no process starts (R-RUN-002, docs/ARCHITECTURE.md decision 3). Its findings go to standard error as `caramel check` renders them, and the exit status is 1. That holds for the profile of each child that the run would start, too (srd024-the-tool-kinds R4.2). A reference that cannot be resolved is refused in the same way. So is a profile that passes the checker and that the engine does not run: a tool whose configuration cannot be built (srd024-the-tool-kinds), an action that is no tool of the profile, a machine without the limits of R4.4 and R4.5, a `report_output` that is no `$.<path>`, and a machine with a part of Loom that the non-goals name. The engine leaves out nothing in silence, and its reason names the tool or the part.

A selector that reads what no step can have published is such a finding, and cites R-MACH-009 (srd018-the-verdict R6.3). The checker follows every path of the composed machine from its initial state, and judges a selector for each transition that runs its tool. It refuses a label that no step on a path to the transition publishes, a signal that no step of the label ends with, a path that a message of the label's newest step lacks, and a required read that some path reaches without its label. An `argv` entry marked `optional` and a `compose` input with a fallback are refused only when no path publishes the label. The finding stands at the selector: in an exec tool's `argv` or `stdin_source`, in the `inputs` of a `compose`, in the `input_mapping` of the REST operation a tool calls, in any value of another builtin's `config` that is a selector as a whole, each parameter of a child's `seed` and its `request_from` among them, or in the `items` or `body` of a `for_each`. A tool that no transition runs is not judged. (agent-kernel v0.20261203.0: an `argv` source `$from(nobody).x` was refused before the run with `unresolved selector labels` and exit status 1, with `optional: true` too, and passed in a tool that nothing ran. Each of the four faults in a `seed` parameter and in a `request_from` was refused before the run as well.)

The statement leaves some of this open, and the checker then does what agent-kernel does. `CommandError` and `BudgetExhausted` may arrive in every state, in the initial state with the external labels alone (R-MACH-005), and a step that ended with `CommandError` has published its label. A selector with a signal is held against that signal's message. One without a signal is held against every message of the step, whichever signal fires the read, save three kinds: a text, which may be that of an object; a message that holds nothing, beside others that do; and that of a signal whose name ends with `Failed`, `Error`, `Rejected`, `Exhausted`, `Timeout`, `TimedOut`, `Unauthorized`, `Unavailable`, or `Throttled`. Every variant of a union has to hold the path, and a generic type and an object without a field list decide nothing. Every end of a REST step has the fields of srd024-the-tool-kinds R5.9 here, also one without a mapped status, so after its `CommandError` the path `mapped.title` passes, and `message`, which R5.10 there gives that output, is refused. A transition that no path takes is held to its labels and signals alone. (agent-kernel v0.20261203.0: as shown by `--validate-config` on small machines. Of the 88 words of sdlc-manager v0.20261203.2 the two programs refuse none for a selector.)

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

`$.<path>` reads the output of the step that ended last, with the same paths. It knows no envelope, so `$.body` is the field `body`, and `$.$` is the whole object. `$.` alone is that output as the text it is, unchanged, also where it is no JSON (air-apparent v0.20261203.0, in a `compose` input, srd024-the-tool-kinds R3.5). A path that leads to nothing there is `operand "$.<path>" did not resolve against the previous result`. A text that begins with neither `$from(` nor `$.` is no selector and stands for itself where a declaration takes a literal. One that begins so and is no selector, as `$from(seed)` without a path, is refused when the profile is loaded. (agent-kernel v0.20261127.0: a `value_predicate` with `left: "$.s"` read the request, and one with `left: "$from(seed)"` was refused.)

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

The engine itself ends a step with `CommandError` when the tool's input cannot be built, the tool cannot be started, the tool runs longer than it may, or its message does not fit the type its signal declares (R-TOOL-003). The step's output is then the reason as a text, save for a program that cannot start, whose output is empty (srd024-the-tool-kinds R1.9). A tool's own outcome can be `CommandError` too, and its output is then the program's. For a message the reason is `tool <name> sent a <signal> message that does not conform to its type: ` and what is wrong, in one of these forms. The first is `<path> is <type> where <type> is expected`. The types are `null`, `boolean`, `integer`, `number`, `string`, `array`, and `object`, and a number without a fraction is an `integer`. The second is `<path> is required and missing`. The third, for an `enum`, which is looked at before the type, is `<path> is <value>, not one of [<a> <b>]`. For a union it is `<path> is <value>, which names no variant of the union`, where the path is that of the discriminator, or `<path> is <type> where an object of a union is expected`.

A path has its segments separated by dots, as a selector's, and the message itself is `the value`. The first fault is the one named: at each level the missing fields by their names, and then each field's own faults by the fields' names. A field the type does not name is no fault, and a null is one for a field with a type, also for a field that is not required. A type without `type` holds its `enum` alone, `builtin.Object` holds any JSON, and a message that is a text is any output. (agent-kernel v0.20261127.0 and v0.20261203.0: as shown.)

<!-- req: R4.4 -->
### R4.4

Each action that runs is one iteration, each element of a `for_each` is one, and each join is one. When `max_iterations` are used up, the next signal to arrive is `BudgetExhausted` in place of the step's own, also when the step's own signal would have ended the run (R-MACH-013). It is every signal from then on, so a transition on `BudgetExhausted` that has an action runs it, and the run has more iterations than `max_iterations`. An action on a transition into a terminal state ends the run before the budget is looked at. Within a `for_each` the budget is looked at after each element. When it is spent there, neither the next element nor the join runs, and `BudgetExhausted` arrives in the `next` of the transition. A join that takes the last iteration runs, and `BudgetExhausted` arrives in `join.next`. A machine without `max_iterations`, or with 0, is refused. (agent-kernel v0.20261127.0: a machine of two steps with `max_iterations: 2` never reached its terminal state. agent-kernel v0.20261203.0: one step into a terminal state with `max_iterations: 1` had the state's status, and a loop of three elements with the budget of two left no join.)

<!-- req: R4.5 -->
### R4.5

`command_timeout` bounds each action, and a tool's own limits can only be shorter (R-MACH-013). A tool that runs longer is stopped, and its step ends with `CommandError` and the output `timeout: <tool>`. The bound is written as Go writes a duration, a number and a unit, or several, as `12m`, `1m30s`, and `1500ms`. One without a unit, one of 0 or less, and a machine without one are refused. (agent-kernel v0.20261127.0: `timeout: a`. agent-kernel v0.20261203.0: `90`, `0s`, `-1s`, `1 m`, and `1d` were each an `invalid positive duration`.)

<!-- req: R4.6 -->
### R4.6

A run that reaches a terminal state has the status the state gives it, and nothing runs after it.

<!-- req: R4.7 -->
### R4.7

A signal that has no transition in the state it arrives in ends the run with the status `failed` in that state (R-RUN-001). The same holds for a `BudgetExhausted` without a transition. A machine can reach a terminal state with `run_status: budget_exceeded` by a transition on `BudgetExhausted`, and the run then has that status. (agent-kernel v0.20261127.0: as shown, with exit status 2 for each.)

<!-- req: R4.8 -->
### R4.8

A tool does not run on a message that lacks what its input requires (R-TOOL-003). Where the input type requires a field that the tool does not read from a step by a `source`, the message that arrives is held to the whole type, with the faults of R4.3, save that a field with a `source` may be missing. The step then ends with `CommandError` and `tool <name> receives a <signal> message that does not fit its input: <fault> (R-TOOL-003)`. This holds for every kind of tool. It does not hold for the step of an element, whose input is the element, and not for a message that is no JSON object. An exec tool says of such a message `missing required parameter: <field>` and ends with its signal for a failure (srd024-the-tool-kinds R1). (agent-kernel v0.20261203.0: as shown, for exec, `compose`, and `value_predicate` tools.)

<!-- req: R4.9 -->
### R4.9

A run is cancelled when the command gets the signal SIGINT or SIGTERM. The step that runs ends with `CommandError` and the output `cancelled: <tool>`. It is an iteration, and it takes a mark for the summary as any step does. No transition follows it. The run ends with the status `cancelled` in the state the transition led to, so the report, the last two lines, and the record are there as for any run (R2, R7). (agent-kernel v0.20261203.0: either signal during the second of two steps gave exit status 2, `terminal state: cancelled`, and `final machine state: S2`, the `next` of the transition that had started the step.)

<!-- req: R4.10 -->
### R4.10

`budget.max_duration` bounds the whole run, counted from its start. It is written as `command_timeout` is (R4.5), and one without a unit, one of 0 or less, and any other text refuse the machine. When it elapses the run is cancelled as R4.9 says: the step that runs ends with `CommandError` and the output `cancelled: <tool>`, its processes are ended, and the run ends with the status `cancelled` in the state its transition led to, and not with `BudgetExhausted`. A machine without it has no such bound. air-apparent passes over a value that it cannot read and runs without a bound, and caramel-oxide refuses the machine by the owner's decision of 2026-12-06 (R8.1). (air-apparent v0.20261203.0, against a stub of Ollama on loopback: with `max_duration: 2s` a model step whose stub answered after 5 s, and an exec step of `sleep 5`, each ended after 2 s with exit status 2, `<tool> failed: cancelled: <tool>`, `terminal state: cancelled`, and the `next` of the step's transition as the final state; the exec step's process was ended before it wrote a file; `1.5s` and `1s500ms` bounded the run; `soon`, `2`, `0s`, and `-1s` let a step of 3 s end. machine-format.md, max_duration; R-MACH-013. eng08-the-gap-of-the-applications, row M5.)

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

`report_output: $.<path>` on a transition writes the value at the path of its step's output to standard error, as `<path>: <value>`, and leaves the summary alone. A transition with a label writes `<label> <path>: <value>`. A text, a number, and a truth value are written, and a number has an exponent of two digits below 1e-4 and from 1e6 on, as `1e+06`, which is neither form of R3.7. A path that leads to nothing, a null, an array, and an object write nothing. The step may have failed, and its output may be a text that is JSON. On a `for_each` the first step reports, as in R5.2. A text that is no `$.<path>` refuses the profile. (agent-kernel v0.20261127.0: `x.y: 3` for a number; an object wrote nothing. agent-kernel v0.20261203.0: `l s: A` for the path `$.s` on a transition with the label `l`, and `n: 1.23456789012e+11` for a long number.)

<!-- req: R6 -->
## R6 - for_each

<!-- req: R6.1 -->
### R6.1

`items` is an array, read when the transition is taken. Each element is bound under the name of `as` for as long as its action runs, as a step of that label would be, so `$from(as).<field>` reads the element, and `$from(as).value` one that is no object (R-MACH-016). For the actions, `$.` and the message stay those of the step that ended last, which after the first element is the element before. After the loop `$.` is the join's output, and the transition's label addresses the last element's step. Elements run one after the other in the array's order under `mode: sequential`, which is the only mode a model-free word uses. The record holds one transition for the loop and each element's step, with the transition's label (R-MACH-016, R-MACH-017). That transition leads to the transition's own `next`, also when `items` cannot be read, and to `join.next` for an empty array, which joins at once. (agent-kernel v0.20261203.0: as shown, where the two states differed.)

When `items` cannot be read, or is no array, one step of the tool name `for_each` ends with `CommandError`, with `for_each items: ` and the reason of R3.6, or with `for_each items selector "<selector>" did not resolve to an array`. It is an iteration and takes the transition's marks. No join runs, and its signal arrives in the transition's `next`. (agent-kernel v0.20261203.0: as shown, for an optional field that was not there.)

<!-- req: R6.2 -->
### R6.2

With `dispatch`, the action of an element is the one that `actions` names for the value of the element's `field` (R-MACH-018). For an element without that field, or with one that is no string, a step of the tool name `for_each.dispatch` ends with `CommandError` and `for_each item <index>: dispatch field "<field>" is absent or not a string`. (agent-kernel v0.20261203.0: as shown.)

<!-- req: R6.3 -->
### R6.3

An element whose signal is in `continue_on` is done and counts as a success, also when the signal is a tool's failure. One whose signal is in `fail_on`, under `collect_all`, counts as failed and the next one runs. One whose signal is in `abort_on` counts as failed and ends the loop, whatever `failure` says (R-MACH-016). One whose signal is in both `continue_on` and `abort_on` counts as a success and ends the loop. (agent-kernel v0.20261203.0: the last, as shown.)

<!-- req: R6.4 -->
### R6.4

The join follows the last element, as a step of the tool name `for_each.join` with the label `join.label`. Its signal is `empty` for an empty array, `all_success` when no element that ran failed, `failed` when all that ran failed or when some did and the loop was ended by `abort_on` or `fail_fast`, and `partial` otherwise. The run is then in `join.next`. (agent-kernel v0.20261127.0: one of three elements failing gave `partial` under `collect_all` and `failed` under `fail_fast`, and one ended by `abort_on` under `collect_all` gave `failed`. agent-kernel v0.20261203.0: a loop whose second element succeeded and ended it gave `all_success`, and `failed` when the first element had failed.)

<!-- req: R6.5 -->
### R6.5

The join's output is the JSON object `{"failed": n, "items": [...], "policy": "<failure>", "succeeded": n}`. Each entry of `items` holds `index`, `input` (the element), `command_name` (the tool), and `result`, with the step's `signal`, `output` (as the text it is, also where that is JSON), and `cost`, in that order. An empty `output` is left out. `cost` is `{"duration": <nanoseconds>, "tokens_in": 0, "tokens_out": 0, "dollars": 0}`. agent-kernel writes `redaction_version: 1` and `redaction_status: "applied"` after it, and caramel-oxide writes them too, because a word may print a join. (agent-kernel v0.20261127.0: as shown.)

Two more fields stand in some results. `error`, after `output`, is there for a step that the engine itself ended with `CommandError` (R4.3), and not for a program's own outcome of that name. It is the step's output, save in three cases: for a program that cannot start it is the reason, and `output` is left out; for a time limit it is `timeout executing <tool> after <limit>`; and for an output that a process still holds it is `<tool>: exec: WaitDelay expired before I/O complete` (srd024-the-tool-kinds R1.9, R1.10). sprint-weaver's `close-delivered` reads it. `structured_output`, at the end, is the output as JSON, for a step whose outcome says `parse: json`, for a `value_predicate`, and for each end of a REST call, where `error` is the failure's `message` alone. It is the JSON text without the white space between its parts, with its fields in their order, its numbers as they are spelled, and the characters of R3.7 escaped. A child's result has neither. The duration is the time the host gives, and 0 for a tool that the core decides by itself. (agent-kernel v0.20261203.0: as shown.)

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

`--record <file>` writes one JSON object for each entry and each entry on its own line, with the field `type` first. Each line is written when its entry is added. The file begins with one line more, before the run's first entry, which names the program that ran it: `{"type": "engine", "version": <the line that --version prints>}` (st038-a-published-release R1.2). It is no entry of the engine's record, so R7.2 holds for the lines after it. A file that cannot be written stops the command before the run with exit status 1.

<!-- req: R8 -->
## R8 - What Loom 2.0 does not state

<!-- req: R8.1 -->
### R8.1

These behaviours come from runs of agent-kernel alone, and mesh-intelligence/loom-specification#83 lists them together with those of srd024-the-tool-kinds (R6.1 there): the command's flags and the package reference (R1.1 to R1.8); the request's form and the step `seed` (R1.4); the form of the report and its limit (R2.1); the last two lines of standard error (R2.2); the statuses 1 and 2 (R2.4); a labelled step that also answers to its tool's name (R3.1); `body` as a path's first segment, and `$.` (R3.4, R3.5); the two forms of a value (R3.7); an action on a transition into a terminal state (R4.1); the iteration that a join costs, and the budget that overtakes a step's last signal (R4.4); the summary of a for_each (R5.2); the order in which `abort_on` and `failure` decide a join's signal (R6.4); and the fields of a join's output (R6.5).

The runs for st022-the-engine-loop showed more, which that issue is to get too: an empty request (R1.4); the variables in a tool declaration (R1.9); the order and the words of a message's faults (R4.3); the budget within a loop, and the action on `BudgetExhausted` (R4.4); the words for an input that does not fit, and that a message without fields goes to the tool (R4.8); the end of a cancelled run (R4.9); the label of a reported field (R5.3); `items` that is no array, and an element without its dispatch field (R6.1, R6.2); a signal in both `continue_on` and `abort_on` (R6.3); and `error` and `structured_output` (R6.5).

The runs for st023-the-first-words-run, the command's, add these: the reading of repeated, empty, and wrong flags (R1.1); the profile's `directory` (R1.3); and a standard output that is closed or that nobody reads (R2.4). Those for the check of selectors add which messages a selector without a signal is held against, and which fields the end of a REST step has for it (R2.5).

The runs for st032-the-model-step-spec add the output of `ArgumentsRejected` (R9.4), what counts as a parse error in a row and the words when the limit is reached (R9.5), and when `max_tokens` is looked at (R9.6). R-MACH-010 and R-MACH-013 hold the rest.

The runs of air-apparent for st045-the-applications-spec add the grammar of `${}` and the files it is applied to, which go to loom-specification as a proposal of their own (R11), and two readings that the owner agreed to: R-MACH-001, R-MACH-011, and R-MACH-012 judge an included template's composed machine and not the template alone, and a final state that `exit` maps is not in the result, where R-MODEL-005 says nothing (R12). The runs for st046-the-loader-reads-the-applications add how a package's reference is found through packages.yaml, which air-apparent's applications state only in part (R13).

The runs for st049-the-ollama-provider-granite-and-max-duration add the end of a run whose `max_duration` elapses (R4.10), with one departure that the owner decided on 2026-12-06: a `max_duration` that is no positive duration refuses the machine, where air-apparent runs without a bound.

<!-- req: R8.2 -->
### R8.2

Six behaviours of agent-kernel differ from a statement, and no model-free word depends on one of them.

It gives a labelled step two addresses, and R-MACH-009 gives a step its command name only without a label. caramel-oxide accepts both (R3.1), because the second address takes nothing away from the first.

It refuses `$from(as).value` where the array's type declares elements that are no objects, which is where R-MACH-016 asks for it. An element that is no object and has no declared type is read by `.value` there as here. caramel-oxide follows the statement.

It runs only the first element of a `for_each` whose transition leads to a terminal state, and no join. R-MACH-016 and R-MACH-017 have each element run and the join follow, and caramel-oxide does that.

It accepts no number in an `enum` of numbers, so nothing fits such a type. R-TOOL-002 lets an `enum` stand beside `type: integer`, and caramel-oxide accepts a number that it lists.

It reads `$from(label:Signal)` by the signal that the step's transition took, where R-MACH-009 has the one the step ended with, and caramel-oxide follows the statement (R3.3). Before the run it holds the signal to those the step emits, as the statement says, so such a read can fail in every run. No word has a selector with a signal. (agent-kernel v0.20261203.0: after a step `first` that the signal `Seed` started and that ended with `Ran`, `$from(first:Ran).x` failed with `step "first" emitted Seed, not Ran`.)

It holds a selector to less than R-MACH-009 says, and caramel-oxide follows the statement (R2.5). It does not judge the `input_mapping` of a REST operation, and not the tools that `$tool` may choose, whose run then fails at the read. It takes the signals and the type of a label from the last transition that has it, whichever step a path comes from. It accepts any signal on the label of an element, a join, `$tool`, or the request, and `ToolDone` and `ToolFailed` on a program whose outcomes never raise them. It counts a loop's own label after an empty array, which ran no element, and does not follow a loop into the `next` of its transition, where an array that cannot be read and a budget spent on an element lead (R4.4, R6.1). It lets a name lead into an array, and any path into a message that holds nothing. It also refuses what the statement does not: a path into an object of a type without a field list, which R-TOOL-003 calls open, and into the `headers` of a REST answer. (agent-kernel v0.20261203.0: as shown by `--validate-config` on small machines, on some 30,000 machines of random shape, and on the words with one selector changed.)

The issue names the first two.

<!-- req: R9 -->
## R9 - A run with a model

<!-- req: R9.1 -->
### R9.1

A machine with a model has a transition whose action is `$tool` (R-MACH-010). On the way to it the builtins of srd024-the-tool-kinds R7 to R9 ask the model, read its reply, and refuse a reply that is no call. A run has one conversation, a list of messages from the user and the assistant in their order. It is empty at the start, every step that asks a model uses the same one, and a child's run has its own. It is in the core and in no record (R7.2). A run without a model has none.

A reply may be a native call (srd024-the-tool-kinds R7.10). The conversation then holds the call beside the reply's text, and the user's message after it is the result of that call. Which form the two have in a request is up to the step that asks (srd024-the-tool-kinds R7.11), so steps with other dialects or settings share one conversation. A native call that `parse_response` refuses counts as any other reply that is no call (R9.5). (agent-kernel with mesh-intelligence/air-apparent#1080, built on 2026-12-04 before a release had it: as shown, and three native calls of a tool that is not there ended a run with `max_consecutive_parse_errors` of 3.)

<!-- req: R9.2 -->
### R9.2

`$tool` reads the message that arrived, which `parse_response` left: `{"tool": <name>, "parameters": <arguments>}`. It runs the tool of that name in the directory, with the limits, and with the signals that the tool has when a transition names it, and the arguments are the message that the tool gets. Parameters that are missing or null are `{}`. A message that is no call ends the step with `CommandError`, under the tool `$tool`, and so does a name that `$tool` may not run. The reason is `failed to unmarshal ToolRequest: ` and the fault of srd024-the-tool-kinds R8.3, `no builder for tool "<name>"`, or `tool "<name>" is not available for dynamic dispatch`. After `parse_response` none of them arises. In the record the transition's action is `$tool` and the step's tool is the one that ran, with the transition's label (R7.1). It is one iteration. (agent-kernel v0.20261203.0: the arguments of an exec tool without a `source` were the fields of the model's `parameters`.)

<!-- req: R9.3 -->
### R9.3

The tools that a model may choose in a state are those of R-MACH-010 and R-TOOL-010: the external tools of the profile whose phases include the state that the `$tool` transition leads to. A profile is refused when an external tool has no phase, and when an `invoke_llm` or a `parse_response` on the way to a `$tool` transition has no `manifest_state` or one that is not that state. caramel-oxide also refuses a `manifest_state` that is no state of the machine where nothing leads to a `$tool` transition. With two such transitions, the declared `phases` of a tool say which of the two states have to route its signals (R-TOOL-010), where agent-kernel asks it of both. (agent-kernel v0.20261203.0: `tool "never" derives no dynamic phase: target "Work" has no transition for emitted signals [Nowhere]`; `manifest_state "Parse" disagrees with $tool target "Work" after Parse/ToolDone`; `requires manifest_state "Work" for $tool target after Parse/ToolDone`. The wording of a refusal before the run is not compared.)

<!-- req: R9.4 -->
### R9.4

The arguments are held to the tool's input type before the tool runs (R-MACH-010). When they do not fit, the step ends with `ArgumentsRejected` and the output `{"tool":"<name>","reason":"<fault>"}`, in that order, with the faults and the words of R4.3. The tool does not run. The step is an iteration and the model's reply was one that parsed, so it does not count for R9.5. A whole number that is written with a fraction, as `2.0`, fits an integer, and a field that the type does not name is passed on. An input that is a text or a `builtin.Object` takes any arguments. (agent-kernel v0.20261203.0: `text is integer where string is expected`, `tags.0 is integer where string is expected`, `n is null where integer is expected`, `kind is c, not one of [a b]`, `in.d is required and missing`, and for parameters that are a text `the value is string where object is expected`.)

<!-- req: R9.5 -->
### R9.5

`max_consecutive_parse_errors` counts the steps of `report_parse_error` since the last reply that parsed. The one that reaches the number ends with `BudgetExhausted` in place of `ToolDone`, with the output `parse error retry limit reached: <error>`, and the model is not asked again. Without the budget, or with 0, nothing is counted. Then a `report_parse_error` that is declared as reversible and with side effects ends with `CommandError` and `tool report_parse_error changed state and reported ToolDone without a receipt, so its effect could not be reversed after a restart`, because the receipt is the count (R-TOOL-008), and a `parse_response` that is declared so ends every call in the same way, with its own name and signal. A number below 0 refuses the profile, where agent-kernel takes it for no limit, and no word has one. (agent-kernel v0.20261203.0: with 3, two bad replies, a good one, and three bad ones asked the model six times, and three bad ones at the start three times.)

<!-- req: R9.6 -->
### R9.6

`max_tokens` is held against the sum of the input and the output tokens of every reply of the run. When a step has ended and the sum is not below it, `BudgetExhausted` arrives in place of the step's own signal and in place of each one after it, as with `max_iterations` (R-MACH-013, R4.4). 0 is no limit, and a number below 0 refuses the profile as in R9.5. No word has the budget. (agent-kernel v0.20261203.0: with 10 tokens a reply, a budget of 10 ended the run after the first reply and one of 11 after the second.)

<!-- req: R9.7 -->
### R9.7

`run complete` on standard error (R2.3) has the sums of the input and of the output tokens. A run that is cancelled while it waits for a model ends as R4.9 says, with the output `cancelled: invoke_llm`. (agent-kernel v0.20261203.0: as shown.)

<!-- req: R10 -->
## R10 - The reply to an item

<!-- req: R10.1 -->
### R10.1

An agent that was sent an item answers with one reply for each run that comes to a result, whichever result it is. It sends the reply again while the endpoint does not take it, within its machine's budget, because the sender may be starting again. A run whose budget ends before the reply is taken ends in a terminal state of its own, which says that no reply was sent. A run that ends without a terminal state sends none (R-RUN-001), and neither does an agent that is killed. (srd020-the-agent-step R3.3 at b9598b1, from `kind.sh runs missed`, a run of the trial that kettle-corps took: a reply fell due while the runners changed places, got no answer for 30 seconds, and was taken when the agent's machine sent it again.)

<!-- req: R10.2 -->
### R10.2

An agent's listener refuses an item from a root that the application's manifest does not name as an emitter of the item's channel. Its intake has answered 202 by then, so the sender is not told, and a step that waits for the reply ends at its own time limit. (srd020-the-agent-step R3.6 at b9598b1, from `kind.sh runs limits`.)

<!-- req: R11 -->
## R11 - `${}` expansion, a proposal

<!-- req: R11.1 -->
### R11.1

Loom 2.0 states no expansion, and its grammar is a decision of the language. So R11 states it as air-apparent v0.20261203.0 ran it, as a proposal to mesh-intelligence/loom-specification, and both engines load the same files alike until loom-specification decides. The owner agreed to the proposal on 2026-12-06 (caramel-oxide#337), and it goes to loom-specification as an issue. One edge is for it to decide above all: an unset name without a default gives the empty text without a word (R11.2). st045-the-applications-spec R1.1 said that the default stands for an empty variable too, and the run and agent-core's srd013 R5.6 say that a set variable wins. R11 follows those two. The runs used an exec tool `printf` whose arguments held each form, with some variables set, some set to the empty text, and some unset, and machines that compose a template by a path with a reference. (eng08-the-gap-of-the-applications, row L1.)

<!-- req: R11.2 -->
### R11.2

`${NAME}` and `${NAME:-default}` are replaced, where NAME matches `[A-Za-z_][A-Za-z0-9_]*`. `${NAME}` gives the variable's value, and the empty text when the variable is unset, with no finding and no line on standard error. `${NAME:-default}` gives the variable's value when it is set, also when it is set to the empty text, and the default when it is unset. The default is the text up to the first `}`, so one reference does not hold another. (agent-core's srd013 R5.6: "A set variable wins; otherwise the default applies, or empty when the variable is unset with no default." air-apparent v0.20261203.0: `${E:-d}` with `E` set to the empty text gave the empty text; with `U` unset, `${U:-${A}}` gave `${A}` and `${U:-x}y}` gave `xy}`. Row L1.)

<!-- req: R11.3 -->
### R11.3

Everything else stays as it is written: `$NAME`; a reference whose name has another form, as `${1:-x}` and `${9a}`; a shell's other operators, as `${N-d}`, `${N:=d}`, `${N:?d}`, `${N:+d}`, and `${x#y}`; white space inside the braces, as `${ N }`; `${}`; and a `${N` that is not closed. The text is read once, from its start, and what a reference gives is not read again, so a value that holds `${A}` keeps it. There is no escape: `$${A}` gives `$` and the value of `A`, and `\${A}` gives `\` and the value. (air-apparent v0.20261203.0: as shown. Row L1.)

<!-- req: R11.4 -->
### R11.4

A file is expanded as text, comments included, before it is parsed, so a value can change what the file holds. `args: [x, ${L}]` with `L` set to `b, c` gives three arguments, and with `L` set to `b, [c` the file is no YAML and is refused as any such file is. A finding points into the file as it is written. A position after a reference is moved back to where it stands in the written text, and a position within what a reference gave is the span of the reference. A finding's message quotes a reference as it is written, so no variable's value is in a finding, and none is in the record (R7.2). (air-apparent v0.20261203.0: as shown, and a reference in a comment was expanded. Row L1.)

<!-- req: R11.5 -->
### R11.5

The text of a document of kind `tool-declaration` or `rest-definition` is expanded, and that of no other kind (agent-core's srd013 R5.6; air-apparent's rest-tool-format.md, "Environment expansion"). A machine, a profile, and a tool selection are read as they are written, and so is a template's own text: in each the reference stays in the value. A request is no declaration and is not expanded (R1.4). (air-apparent v0.20261203.0: `command_timeout: "${T:-1m}"` in a machine was refused as `invalid positive duration`; `tool_declarations: ["${D:-declarations.yaml}"]` in a profile was not found; a selection `"${S:-show}"` selected a tool that was not declared; a template's `meaning: "a ${A}"` stayed so in `--dump-config`. Row L1.)

<!-- req: R11.6 -->
### R11.6

A compose entry's `template` path and an `expand` entry's `fragment` path take `${NAME:-default}` alone, so the environment chooses among files that exist and cannot rewrite a machine (agent-core's srd052 R4.3 and srd064 R2.1). The path is expanded as R11.2 says, each reference in it: `tmpl-${V:-a}.yaml` is `tmpl-a.yaml` with `V` unset, `tmpl-b.yaml` with `V` set to `b`, and `tmpl-.yaml` with `V` set to the empty text, and `${V:-}` is allowed. The load is refused, naming the path as it is written, for `${V}` without a default, whether `V` is set or not, for any other text that begins with `${` and is not of that form, as `${V-a}`, and for a path whose default names a file that is missing, also when `V` chooses a file that exists. `$V` stays as it is written. Nothing else of the machine is expanded (R11.5). (air-apparent v0.20261203.0, with template paths: `reference ${PV} needs the form ${NAME:-default}`, `is not ${NAME:-default}`, and `default variant tmpl-c.yaml is missing`. The fragment path, which the runs did not try, is srd052 R4.3's. Row L1.)

<!-- req: R11.7 -->
### R11.7

The core reads no environment (docs/ARCHITECTURE.md decision 1). The program that drives the loading hands it the variables as data before the loading starts. The command hands it its own environment, so `caramel check`, `--validate-config`, and a run expand alike. A build that has no environment, as wasm32, hands it none, so each `${NAME:-default}` takes its default and each `${NAME}` is the empty text. (Row L1.)

<!-- req: R12 -->
## R12 - A machine template without a name

<!-- req: R12.1 -->
### R12.1

A machine that a `compose` entry includes as its `template` is checked alone only for its shape: its keys and their forms, and its names unique (R-MACH-012). R-MACH-001's `name`, R-MACH-011's rule that a transition names a state and a signal that the machine declares, and R-MACH-012's rule that a state carries `run_status` exactly when it is terminal judge the composed machine, which R-MODEL-005 checks as one written by hand, and not the template alone. So a template without `name`, with signals that only its host declares, and with a final state without `run_status` is read, as agent-core's embed-query, embed-document, and rerank are. A machine that no entry includes is judged alone. The owner agreed to this reading on 2026-12-06 (caramel-oxide#337), and it goes on the list for loom-specification (R8.1). (air-apparent v0.20261203.0: a template without `name` and `signals`, whose final state `Done` had no `run_status`, was composed and run; caramel-oxide at 0799ed7 refused it with R-MACH-001, and, with a `name`, with R-MACH-012 and R-MACH-011. agent-core's srd064 R1.2 and R4.3, and srd054 R1.1. Row L3.)

<!-- req: R12.2 -->
### R12.2

A final state of a template that the entry's `exit` maps is no state of the composed machine: each transition into it leads to the mapped state, and nothing else is left of it. R-MODEL-005 redirects the transitions and says nothing of the state. A final state that `exit` does not map stays a final state of the composed machine, where R-MODEL-005 declares it, with its `run_status`, and one without `run_status` is refused there by R-MACH-012. (air-apparent v0.20261203.0, `--dump-config`: with `exit: {Done: Shown}` the result held no `Done` of the template, and the template's `Failed` stayed among the terminal states; an unmapped `Done` without `run_status` was refused with `required machine policy missing: [states.Done.run_status]`. agent-core's srd064 R2.3. Row L4.)

<!-- req: R13 -->
## R13 - A package's reference

<!-- req: R13.1 -->
### R13.1

A reference `<package>:<path>` to a package other than agent-core-tools (R1.2) names the file `<path>` of that package. The package has to be in the `packages` of the profile whose file makes the reference. A file that a package's reference reaches belongs to that package, and so does each file that it names by a relative path. A reference that such a file makes may name the package's `dependencies`, which the profile need not declare. Any other package refuses the profile. (air-apparent's applications srd014 R3.1: "A profile's packages list governs the references its own files make; a reference inside a package belongs to that package's dependencies." air-apparent v0.20261203.0: `pk:declarations.yaml: package "pk" is not declared by the profile`. eng08-the-gap-of-the-applications, row L5.)

<!-- req: R13.2 -->
### R13.2

A package is found through a packages.yaml, an index whose `image_packages` lists packages, each with its `dependencies` and its `sources`. The core asks for the file packages.yaml in the directory of the file that makes the reference and then in each directory above it, through the loading exchange, as it asks for any file (docs/ARCHITECTURE.md, Documents and Findings), and the first whose `image_packages` names the package gives it. One that does not name it, and one that cannot be read, are passed over. When none names it, the core asks for the packages.yaml beside the core root, in the directory that holds the root. The index's `packages` list is not looked at. A file named by a relative path is walked up to the working directory and on through it, which the program hands the core as an absolute path, as it hands the environment (R11.7); the wasm32 build hands none, and its walk ends where the path as written ends. (srd014 R3.1: "the nearest packages.yaml that names it"; loom-examples' packages.yaml: "the nearest packages.yaml above the referring profile ... and then through the packages.yaml beside its core root". air-apparent v0.20261203.0: a nearer packages.yaml that did not name the package was passed over for one that did; a package that only the `packages` list named was not found; loom-examples' corpus-ingest, which names `corpus-ingest:machine.yaml` and three files more of that package, was valid with the core root at air-apparent's agent-core, and a copy of its profile with no index above it found `corpus-ingest` in air-apparent's packages.yaml too. Row L5.)

<!-- req: R13.3 -->
### R13.3

The package's entry has one source with an empty `prefix`, and the file `<path>` is `<path>` under the source's directory, from the directory of the packages.yaml. The entry's `include` and `exclude` say what the image of a release holds, and they are not looked at. A file that the source does not have is missing at that path, as any missing file is. The load is refused, with the package's name, for a package that no packages.yaml names and for an entry with a `prefix` that is not empty or with more than one source. air-apparent falls back in these cases to `/packages/<name>/<path>`, where a cluster mounts the package, and fails there as a missing file. caramel-oxide builds no such mount, which is the operator's (srd014 R3.2), so it names the reason in place of a path that cannot be there. (air-apparent v0.20261203.0: `pk:declarations.yaml` with the source `lib` and the prefix "" was `lib/declarations.yaml` beside the packages.yaml; with `include: ["declarations.yaml"]`, `pk:other.yaml` loaded as well; a package that no index named, and one whose source had the prefix `sub`, failed with `open /packages/<name>/<path>: no such file or directory`. Row L5.)

<!-- req: R13.4 -->
### R13.4

`--core-root` names agent-core-tools as R1.2 says, and the command has no flag for an index of packages (st046-the-loader-reads-the-applications R1.4).

<!-- field: non_goals -->
## Non-goals

- Streaming, running several calls of one reply, and suspending a run in a conversation. The words with a model use none of them.
- `mode: parallel`, a `for_each` with `body` or `order`, `expect`, `on_failure`, `AwaitApproval`, `action_channels`, the status `suspended`, resuming a run, undo, and checkpoints. No model-free word uses them, and ft002-the-scripted-run to ft004-the-declared-wire keep them.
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
- [R4.8](#r48)
- [R4.9](#r49)
- [R4.10](#r410)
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

- scripted runs of sprint-weaver's machines to each terminal state (R4.1, R4.2, R4.6, R4.7)
- core tests of a message outside its type, of an input that lacks a field, of each budget, and of a timeout (R4.3, R4.4, R4.5, R4.8)
- a core test of a run that is cancelled, and a command test of each of the two signals (R4.9)
- host tests of a run whose `max_duration` elapses during a model step and during an exec step, and core tests of each value that is refused (R4.10)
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

<!-- ac: AC6 -->
### AC6

A run with a model goes as R9 says.

<!-- field: traces -->
#### Traces

- [R9.1](#r91)
- [R9.2](#r92)
- [R9.3](#r93)
- [R9.4](#r94)
- [R9.5](#r95)
- [R9.6](#r96)
- [R9.7](#r97)

<!-- field: tests -->
#### Tests

- scripted conversations in the core, natively and on wasm32, with each refusal and each budget (R9.1, R9.2, R9.4 to R9.6)
- core tests of a profile with a tool that no state admits and with a wrong manifest_state (R9.3)
- a command test of the tokens and of a cancelled conversation (R9.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

An agent that was sent an item answers it as R10 says.

<!-- field: traces -->
#### Traces

- [R10.1](#r101)
- [R10.2](#r102)

<!-- field: tests -->
#### Tests

- a served agent on loopback whose reply is taken only on the second post, one whose budget ends first, and one sent an item by a root that its manifest does not name (R10.1, R10.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC8 -->
### AC8

The loader expands `${}` as R11 says, in the files and paths that it names and nowhere else, with every finding in the text as it is written, and the same for the same variables natively and on wasm32.

<!-- field: traces -->
#### Traces

- [R11.1](#r111)
- [R11.2](#r112)
- [R11.3](#r113)
- [R11.4](#r114)
- [R11.5](#r115)
- [R11.6](#r116)
- [R11.7](#r117)

<!-- field: tests -->
#### Tests

- owner review of the proposal, and its issue in mesh-intelligence/loom-specification (R11.1)
- core tests of each form, with the variable set, set to the empty text, and unset (R11.2, R11.3)
- core tests of a value that changes a file's structure, of one that makes it no YAML, and of a finding's span and message after a reference (R11.4)
- core tests of a reference in each kind of document, and of each refusal of a template's and a fragment's path (R11.5, R11.6)
- the wasm32 build with no variables, and a command test with variables set (R11.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC9 -->
### AC9

A template without `name` is composed and checked as R12 says, and the composed machine is the one air-apparent's `--dump-config` shows.

<!-- field: traces -->
#### Traces

- [R12.1](#r121)
- [R12.2](#r122)

<!-- field: tests -->
#### Tests

- core tests that compose agent-core's embed-query, embed-document, and rerank, and a template whose final state that `exit` does not map lacks `run_status` (R12.1, R12.2)
- owner review of the reading (R12.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC10 -->
### AC10

A reference to a package other than agent-core-tools is found and refused as R13 says.

<!-- field: traces -->
#### Traces

- [R13.1](#r131)
- [R13.2](#r132)
- [R13.3](#r133)
- [R13.4](#r134)

<!-- field: tests -->
#### Tests

- core tests of a reference through the nearest packages.yaml that names its package, past one that does not, and through the one beside the core root, and of a reference that a package's file makes to its dependency (R13.1, R13.2)
- core tests of each refusal, and of a file that the source lacks (R13.1, R13.3)
- owner review (R13.3)

<!-- field: applicability -->
#### Applicability

local
