---
id: srd024-the-tool-kinds
title: "The kinds of tool that a word uses"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: problem -->
## Problem

A word of sprint-weaver without a model uses five kinds of tool: `exec`, `value_predicate`, `compose`, `self_invoke`, and `rest_client_invoke`. Loom 2.0 states what an exec tool is (R-TOOL-009), what a REST definition holds (R-REST-001), and what a child's run returns (R-RUN-004). It names no builtin, and it leaves open how an argument is built, what an output is, and which signal each failure has.

A word with a model uses ten builtins more: `invoke_llm`, `parse_response`, `report_parse_error`, `reset_history`, `nudge_reread`, and `done` for the conversation, and `file_read`, `file_write`, `file_edit`, and `file_find` for the model to work with files. Loom 2.0 states what a chat dialect is (R-MODEL-007) and which tools a model may choose (R-MACH-010, R-TOOL-010), and not the words that the model gets.

This SRD states the five kinds for st020-the-run-spec in R1 to R5 and the ten builtins for st032-the-model-step-spec in R7 to R10: the fields each one reads, what the engine hands to the host, the output, and the signal of each outcome. srd023-the-run states the run around them. The two follow the same rule. A requirement cites the Loom 2.0 statement that holds it, or names what a run of agent-kernel v0.20261127.0 showed on 2026-12-03 in small profiles, with a server on the same machine in GitHub's place. The fields are those that the 285 exec tools, 71 predicates, 4 composed texts, 47 children, and 26 REST operations of sdlc-manager/v0.20261203.1 use.

Native tool calls came later, for st037-native-tool-calls. R7.8 to R7.11 and the last part of R8.2 state them. They name what runs showed on 2026-12-04 of an agent-kernel that was built from the main branch of mesh-intelligence/air-apparent, with mesh-intelligence/air-apparent#1080 and before a release that has it. Here it is agent-kernel with #1080.

ep008-the-applications-run came after that, so that the agents of writing-manager, loom-examples, and cohere-demo-private run. R3.4, R3.5, R7.12, R7.13, and the part of R7.4 on granite state what no document states and they need, for st045-the-applications-spec. Where these name air-apparent v0.20261203.0, which is the Go engine under the name the applications give it, the run was made offline on 2026-12-06 with small profiles and a stub of Ollama on the same machine, and nobody read its source (AGENTS.md, Clean room). Each cites its row of docs/engineering/eng08-the-gap-of-the-applications.md. R7.14 and R11 to R13 state, for st048-data-words-and-the-models-inputs, `llm_timeout` and the four data words that the applications' agents use, with runs of air-apparent made in the same way (rows M1 and D1 to D4).

The program that an exec tool runs is outside every check (R-TOOL-009). So is what a server answers.

<!-- field: goals -->
## Goals

- G1: An implementer can build each kind from this SRD and Loom 2.0 alone, and a word then gives the same report on either engine.
- G2: The engine builds each effect whole, and a host only performs it.

<!-- req: R1 -->
## R1 - exec

<!-- req: R1.1 -->
### R1.1

The engine builds the whole effect from the declaration and the step's input: the program, its arguments, its standard input, its directory, and its time limit. The host starts the program and gives back how it ended, what it wrote, or why it did not run. The program is `binary`, found on the `PATH` of the command (R-TOOL-009).

<!-- req: R1.2 -->
### R1.2

The arguments are the entries of `args` as they are written, with no selector and no slot read in them, and then the values of `argv`. First come the entries of `argv` with a `position` from 1 on, by that number, and then those without one; entries of the same position, and those without one, go by the field's name, whether `positional` or with a flag. The order of the declaration has no effect. An entry with a flag gives the flag and the value as two arguments. An entry with `bool_flag` gives the flag alone. One with neither `flag` nor `positional` gives no argument. (agent-kernel v0.20261127.0: entries c, g, d, h at position 1, a at 2, and e gave `--h h a c d --e e --g g`; `positional` ones z, y, x gave `x y z`; z `positional` and a with a flag gave `--a a z`.) A `position` below 0 is refused when the profile is loaded, because agent-kernel has no one order for it.

<!-- req: R1.3 -->
### R1.3

An entry's value is what its `source` reads (srd023-the-run R3). It is a text, or for a field whose type is an array, a list of texts and numbers, and then each one is an argument, after its flag where there is one. There a text or a number alone is a list of one, a number is written in decimal digits, and a null and an empty text are left out. Any other value ends the step with `CommandError`, with the text `<tool>: resolve exec input: parameter source: parameter "<field>" from "<source>" resolved to <kind>, want string`, and for an array `holds <kind>, want strings`, where the kind is `float64`, `bool`, `<nil>`, `[]interface {}`, or `map[string]interface {}`. A `bool_flag` is set by any text but the empty one, `false` among them, and a true or false is refused like any other value that is no text. The words name these kinds in their reports, so they are kept as agent-kernel writes them. (agent-kernel v0.20261127.0: as shown, for a field without a type and for one of type string, integer, number, or boolean alike.)

Without a `source` the value is the field of that name in the step's message. A text stands for itself, a number is passed without its fraction, and a 0, a null, a true, and a false are as an empty text. Any other value ends the step with `ToolFailed` and `parameter <field> must be a string, got <kind>`, where the kind is `array` or `object`. For a field whose type is an array the value is a list as above, in which an element that is neither a text nor a number is left out, and a true, a false, or an object in the list's place is refused with `must be an array of strings, got boolean` or `object`. A `bool_flag` is set by true and by the text `true`, and an array and an object are refused with `must be a boolean`. These fields are read before any `source`, and the standard input last, each in the order of the arguments, and the first fault ends the step. (agent-kernel v0.20261127.0: 1.5 was passed as `1`; an array for a text ended the step with `ToolFailed` and `parameter f must be a string, got array`, also where the `source` of an entry before it failed.)

<!-- req: R1.4 -->
### R1.4

An empty text takes the entry's `default`, and without one it gives no argument, also where others follow it. So does a value that is absent, for an entry marked `optional` or without a `source`; an absent value of any other `source` is a failed read (srd023-the-run R3.6). A null that a `source` reads is a value and not an absent one, so it is refused as R1.3 says. An array takes no `default`, and a `bool_flag` without a `source` takes one only for an absent field, when it is `true`. A field the input type requires, when nothing is left of it, ends the step: with a `source` by `CommandError` and `<tool>: resolve exec input: parameter source: required parameter "<field>" from "<source>" resolved to an empty string`, or `resolved to no elements` for an array, and without one by `ToolFailed` and `missing required parameter: <field>`. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R1.5 -->
### R1.5

The program runs in the workspace, or in the directory `dir` names, which is absolute in every word; a relative one starts at the workspace. Its standard input is what `stdin_source` reads, byte for byte, and empty without one. A value that is no text ends the step with `CommandError` and `<tool>: resolve exec input: stdin_source "<source>" resolved to <kind>, want string`, an empty text with `resolved to an empty string`, and one longer than `stdin_max_bytes`, which is 1,048,576 where it is not given, with `is <n> bytes, exceeds limit <limit>`. A program that does not read its input is no failure. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R1.6 -->
### R1.6

The output is what the program wrote to standard output and to standard error, in the order it was written, without the newlines at its end. It has no limit of its own; `output_cap` bounds what a model is shown and changes nothing here. Bytes that are no UTF-8 are passed on as they are. (agent-kernel v0.20261127.0: an `output_cap` of 10 left an output of 100 bytes whole; `printf 'a\\n\\n\\n'` gave `a`; `\\377` came through.)

<!-- req: R1.7 -->
### R1.7

The exit status gives the signal, by the table of R-TOOL-009. A program that a signal ended has no exit status and gets the `default` row, or `ToolFailed` without a table. `parse: json` holds the output to be JSON: when it is not, the step ends with `CommandError` and `<tool>: exit <n> output is not JSON for <signal>`. The `default` row can have it too, and `<n>` is -1 there for a program that a signal ended. agent-kernel adds `(srd023 R8.5)` to that text, the number of its own requirement, and caramel-oxide does too while the texts are compared. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: the `default` row.)

<!-- req: R1.8 -->
### R1.8

`precondition: git_repo` runs `git rev-parse --git-dir` in the tool's directory first. When that fails, the program does not start and the step ends with `ToolFailed` and `not a git repository: <directory>: <what git wrote>` (R-TOOL-009), with git's standard error without the white space at its ends, and without the last `: ` when that is empty. The directory is written as it was given, so a workspace `.` stays `.`. When git itself cannot start, the step ends with `ToolFailed` and `checking git repo <directory>: <the failure>`, with the failure as R1.9 writes it after the tool's name. No other precondition is used, and another one is refused when the profile is loaded. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R1.9 -->
### R1.9

A program that cannot start ends the step with `CommandError` and an empty output. The reason is for the line on standard error alone (srd023-the-run R2.3). It is `<tool>: exec: "<binary>": executable file not found in $PATH` when the `PATH` does not hold it, `<tool>: exec: "<binary>": cannot run executable found relative to current directory` when a relative entry of the `PATH` does, and `<tool>: fork/exec <path>: <reason>` when the system refuses to start it, with the system's own words for the reason: `no such file or directory` when its directory is missing, `not a directory`, `permission denied`, `invalid argument` for an argument with a NUL in it, or `argument list too long`. (agent-kernel v0.20261127.0: as shown; the next step read an empty text from `$from(a).$`, and the report was empty. agent-kernel v0.20261203.0: as shown for a relative entry.)

<!-- req: R1.10 -->
### R1.10

At the time limit the host ends the program and every process it started, and the step ends with `CommandError` and `timeout: <tool>`, without what the program wrote. A program that ended while a process it started still holds its output is waited on for two to three seconds more. Then the host ends that process too. When the program had exited with 0, the step ends with `CommandError` and what was written; when nothing was, the output is empty and the reason, as in R1.9, is `<tool>: exec: WaitDelay expired before I/O complete`. Any other status gives its signal as R1.7 says. The limit holds for the precondition too. (agent-kernel v0.20261127.0: `sleep 8 & echo hi` ended after 3.0 seconds with `CommandError` and `hi`, `sleep 1 & echo hi` succeeded, and `sleep 8 & exit 1` ended with `ToolFailed`.)

<!-- req: R2 -->
## R2 - value_predicate

<!-- req: R2.1 -->
### R2.1

`config` holds `left`, `op`, `right`, `operand_type`, and the two signals `satisfied` and `unsatisfied`. An operand that is a selector is read (srd023-the-run R3), and any other text stands for itself. An output that is no JSON object is read by `$.<path>` as the object `{"output": <the text>}`. The core decides the step, with no effect for the host. (agent-kernel v0.20261127.0: `left: "$.output"` read the text `a`.)

<!-- req: R2.2 -->
### R2.2

`op` is one of `eq`, `ne`, `lt`, `gt`, `lte`, `gte`, `empty`, and `non_empty`. The words use `eq`, `ne`, `gt`, `empty`, and `non_empty`. Another operator, or one that needs a `right` and has none or an empty one, is refused when the profile is loaded, and so is an empty `left`, `satisfied`, or `unsatisfied`, and a field R2.1 does not name. (agent-kernel v0.20261127.0: `ge`, `le`, and `contains` were refused as outside a closed set, and so was `eq` with an empty `right`; the other eight ran.)

<!-- req: R2.3 -->
### R2.3

Under `operand_type: string` the operands are compared as plain text (srd023-the-run R3.7), with a number in decimal digits and no exponent. `eq` and `ne` compare the whole text, and `lt` and `gt` its order by code point. No word compares an array or an object, which is written here as agent-kernel's language prints it, `[1 a <nil>]` and `map[k:1]`. So true equals `true`, 3 equals `3` and not `3.0`, and null equals the empty text. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R2.4 -->
### R2.4

Under `operand_type: number`, which holds also when it is absent, each operand is a number or a text that reads as one, with or without white space at its ends, so `"6.0"` equals 6. Any other operand ends the step with `CommandError` and `<tool>: left operand: <value> is not a number`, or `right operand`. (agent-kernel v0.20261127.0: `p: left operand: "str" is not a number`, and the same for null, true, and an empty text.)

<!-- req: R2.5 -->
### R2.5

`empty` holds for null, the empty text, an array without elements, and an object without fields, and for nothing else: neither for 0, nor for false, nor for a space. `non_empty` is its opposite. Both ignore `operand_type`. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R2.6 -->
### R2.6

The output is the JSON object of `held`, `left`, `op`, `operand_type`, and, where the operator has one, `right`, with the operands as they were read. It is the same for both signals. (agent-kernel v0.20261127.0: `{"held":true,"left":3,"op":"gt","operand_type":"number","right":"2"}`.)

<!-- req: R2.7 -->
### R2.7

A read that fails ends the step with `CommandError` and `<tool>: <the failure>`, for every operator, `empty` among them. (agent-kernel v0.20261127.0: `p: selector "$from(seed).missing": path "missing" not found in step "seed" output`.)

<!-- req: R3 -->
## R3 - compose

<!-- req: R3.1 -->
### R3.1

`config.template` is a text with slots `{{name}}` or `{{ name }}`, with one space on each side or none, and `config.inputs` gives each name a selector. The core puts each value in the place of its slot, as plain text (srd023-the-run R3.7), and what it puts in is not searched for slots. A slot that `inputs` does not name, or with other white space, is left as it is. (agent-kernel v0.20261127.0: `{{ a}}` and `{{  a  }}` were left, and `{{{a}}}` gave the value in braces.)

<!-- req: R3.2 -->
### R3.2

The step ends with the signal `config.signal` names, and with `Composed` without one. Its output is the text, unchanged at its end. (agent-kernel v0.20261127.0: `no slots\\n\\n` kept both newlines, and a tool without `signal` sent `Composed`.)

<!-- req: R3.3 -->
### R3.3

A value that cannot be read is its entry in `config.fallbacks`, and the empty text without one (R-MACH-009 states the fallback). That holds for a step or a field that is absent and also for a field of an output that is no JSON object, so a composed text never fails. An empty text and a null are values and take no fallback. A fallback for a name that `inputs` lacks is refused when the profile is loaded. (agent-kernel v0.20261127.0: as shown.)

<!-- req: R3.4 -->
### R3.4

A slot `{{ json name }}`, with the white space of R3.1 at its ends and one space between `json` and the name, puts in the value as JSON, in the form of srd023-the-run R3.7: a text as a JSON string with `<` and `>` escaped, a number as the shortest decimal of its 64-bit float, and an object compact with its fields sorted. A null and a value that cannot be read give `""`, the JSON of an empty text, and a fallback, which is a text, gives that text as a JSON string. `{{json name}}` is the same slot. Any other spelling, as `{{  json name }}`, `{{ json  name }}`, `{{ JSON name }}`, and `{{ jsonx name }}`, stays as it is written, as R3.1 says. What a slot puts in is not searched for slots. A `json` slot whose name `inputs` lacks refuses the profile, where air-apparent leaves it in the text: a slot that caramel-oxide cannot fill is not left for a model to read (owner, 2026-12-06). (air-apparent v0.20261203.0: `"a\"<b>é\n"` for a text with a quote, `<b>`, and a newline; `12345678901234567000` for 12345678901234567890 and `1.5` for 1.50; `{"a":[1,{"c":2,"d":1}],"b":2}`; `""` for a null and for a field that is not there; `"{\"x\": 1}"` for that fallback; `{{ json undeclared }}` stayed in the text. eng08-the-gap-of-the-applications, row P1.)

<!-- req: R3.5 -->
### R3.5

An input `$.` is the output of the step that ended last as the text it is, unchanged, which srd023-the-run R3.5 states. `{{ name }}` puts that text in, and `{{ json name }}` puts it in as one JSON string. `$.$` is that output read as JSON, so `{{ json name }}` writes it again in the form of R3.4, and on an output that is no JSON object `$.` is the text and `$.$` is a value that cannot be read (R3.3). (air-apparent v0.20261203.0: on the output `{"s":"a\"<b>é\n","n":1.50,...}`, `$.` gave it unchanged and as `"{\"s\":\"a\\\"<b>é\\n\",\"n\":1.50,...}"`, and `$.$` gave `{"arr":[1,"x",2000],...,"n":1.5,...}`; on a text output `$.` gave the text, and `{{ json name }}` of `$.$` gave `""`. Row P2.)

<!-- req: R4 -->
## R4 - self_invoke

<!-- req: R4.1 -->
### R4.1

The host starts a process of its own for the child: the program that `--child-agent-binary` names, and without it the program the parent runs. agent-kernel starts `agent-kernel` from the `PATH` without the flag, which is the parent's own program on a machine that has it installed. The arguments are `--profile <path> --core-root <dir> --request <file> --directory <dir>`, in that order, with the parent's core root and workspace, and without `--request` where the child has no request. The profile is an absolute path, and the core root and the workspace are as the parent got them. Each is left out where the parent has none, and a workspace that the parent's profile names is an absolute path. The child starts in the directory the command was started in, with the command's environment and `PWD`, an empty standard input, and a process group of its own. A `--child-agent-binary` without a slash is looked for on the `PATH`, and any other is relative to that directory. (agent-kernel v0.20261127.0: a script in the child's place printed its arguments. agent-kernel v0.20261203.0: the same script printed the rest.)

<!-- req: R4.2 -->
### R4.2

`config.profile` is the child's profile, relative to the file that declares the tool. A profile that cannot be read, or that the checker refuses, stops the parent before its run, because the child's machine is a part of the parent's closure. So does a profile that the engine does not run, what is wrong with the children a child starts, and a profile that would start itself, directly or through another. Only the tools that a transition runs count for this. What a `config` may hold is checked for each tool: `profile`, and at most one of `seed`, with one parameter or more, and `request_from`, which is a `$from(label).<path>`. Any other field is refused, and so is a selector in either that nothing can have published (srd023-the-run R2.5). (agent-kernel v0.20261127.0: a missing one gave exit status 1 and `inspect profile ...: no such file or directory`. agent-kernel v0.20261203.0: each was refused with exit status 1. It looks for a relative path from the parent's profile and then from each directory above that, and never from the file that declares the tool. For all 53 children of the words of sdlc-manager/v0.20261203.2 both rules give one file. It takes a null `seed` as none and a null parameter as an empty text, and caramel-oxide refuses both.)

<!-- req: R4.3 -->
### R4.3

`config.seed.parameters` is a map from a name to a text. Each text that is a `$from(label).<path>` is read, and any other one is the value, a `$.<path>` among them. The child's request is the JSON object of the values (srd023-the-run R3.7), without a `parameters` around it and without a newline, in a file only its owner can read, which is removed when the child has ended or the run is cancelled. The file is `agent-seed-<number>.json` in the directory that the variable `TMPDIR` names, and in `/tmp` without one (srd023-the-run R1.9). One that cannot be written ends the step with `CommandError` and `<tool>: write seed request: open <file>: <the system's words>`. A value keeps its type, so a number stays one. A read that fails ends the step with `CommandError` and `<tool>: seed parameter <name> "<selector>" did not resolve: <the failure>`, and no child starts. With several, the first by name is told. (agent-kernel v0.20261127.0: `{"p":[1,"q"]}` in a file with mode 600. agent-kernel v0.20261203.0: the file of `{"a":"x"}` had 9 bytes, and `$.x` came as that text.)

<!-- req: R4.4 -->
### R4.4

`config.request_from` names a text that is the path of the child's request file, in place of `seed`. An empty one ends the step with `CommandError`, `<tool>: request_from: selector "<selector>" resolved to an empty string`, one that is no text with `resolved to <kind>, want string` in those words' place, and one that is not there with `<tool>: request_from: <the failure>`. The path goes to the child as it is. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: the kinds were `float64`, `bool`, `<nil>`, and `[]interface {}`.)

<!-- req: R4.5 -->
### R4.5

The step ends with `ToolDone` when the child exits with 0 and with `ToolFailed` when it exits with any other status or cannot start (R-RUN-004). The output is the child's standard output, unchanged, and empty for a child that cannot start. The child's standard error goes nowhere, because sprint-weaver looks for `final machine state: Done` anywhere in what a word says, and a child's line would stand for its parent's. A child that a signal ended gives `ToolFailed` and what it wrote. So does one whose output another process still holds three seconds after its end, whatever its exit status, and that process is ended. A child that cannot start leaves its reason for the run's reader alone (srd023-the-run R2.3). (agent-kernel v0.20261127.0: exit statuses 1, 2, and 3 gave `ToolFailed`, and so did a `--child-agent-binary` that does not exist, without an output. agent-kernel v0.20261203.0: nothing of a child's standard error reached the parent's, and the reason of a child that cannot start was told nowhere.)

<!-- req: R4.6 -->
### R4.6

A child has ten minutes, and the `command_timeout` of a machine that starts one has to be longer, or the profile is refused when it is loaded. A child that runs longer is ended, and the step ends with `ToolFailed` and what the child has written, the summary of its cancelled run among it (R-RUN-004). The host ends a child, here and when the run is cancelled (srd023-the-run R4.9), by sending its process group SIGTERM, so that a child which is an engine ends the programs of its own step, and it kills after ten seconds what is left of the group. Loom decides this: a cancelled run stops at the step it was on (R-RUN-001), and cancellation is the same for a child agent as for an exec tool (R-MODEL-006), whose programs are ended with it (R1.10). agent-kernel kills the group at once, so the child writes no summary, and the programs of its step, which have groups of their own, go on. (agent-kernel v0.20261127.0: a `command_timeout` of one minute was refused with `operation duration must be strictly below command_timeout`, and a child that slept 700 seconds was ended after 600.1 seconds with `ToolFailed` and no report. agent-kernel v0.20261203.0: `10m` was refused and `10m1ns` was not; a child that had printed `begun` was killed after ten minutes, and `begun` was the step's output; a `sleep` in a group of its own went on after the limit, after SIGINT, and after SIGTERM.)

<!-- req: R5 -->
## R5 - rest_client_invoke

<!-- req: R5.1 -->
### R5.1

`config` names a client, `rest_ref`, and one of its operations, `operation`, in the profile's REST definitions (R-REST-001). The core builds the whole request when it makes the effect: the method, the URL, the headers without the credential, the body, the limits, and the network policy. The host adds the credential and sends it. A field that holds a mapping and has another value, such as `network: elsewhere`, refuses the profile, and one that is null is as one that is not there. (agent-kernel v0.20261203.0: as shown, for `network`, `redirect`, `params`, `path`, `query`, `body_schema`, `input_mapping`, and `response`.)

<!-- req: R5.2 -->
### R5.2

`params.input_mapping` gives each parameter a selector, `$from(label).path`, which is judged before the run (srd023-the-run R2.5), and a value in its place refuses the profile. An operation that has no parameter says so with `body_source: none`. A read that fails ends the step with `CommandError`. A path parameter takes the place of `{name}`, with every character but letters, digits, and `-_.~$&+:=@` written as `%XX`, a slash among them. A value that is null, empty, or blank is refused: `path param "<name>" is required`. So is a value that is `.` or `..`, after the parameters were held to `body_schema` (R5.4) and before the network policy: `path param "<name>" must not hold the path segment ".."`, where of two such values the first one in `path` is named. The step then ends with `CommandError` and the stage `request_rendering` (R5.10), and nothing is sent. A slash in a value is written as `%2F`, so no value makes several segments, and `../x` is sent as `..%2Fx`. agent-kernel also has `{name...}`, whose value may hold several segments, and refuses it when one of them is `.` or `..`. No word uses it, and caramel-oxide refuses a profile whose path has it. An engine that takes it holds each segment to the same rule. A `.` or `..` that the declaration writes in `path` itself is resolved. One that is written there with `%2e` for a dot, as in `/a/%2e%2e/b`, refuses the profile, because agent-kernel sends it as it is written and a library for URLs resolves it. No word has one, and a `base_url` with any path is refused. The entries of `params.query` follow, sorted by name, each with its parameter's value or else its own, which is sent as it is when it looks like a selector. Of several reads that fail, agent-kernel names any, and caramel-oxide the first by its name. (agent-kernel v0.20261127.0: the owner `o w` gave `o%20w`, the label `a/b c` gave `a%2Fb%20c`, and `per_page=100&state=all` was the query. agent-kernel v0.20261203.0: the value `five` was refused with `must be a $from(label).path selector`, `/a/%2e%2e/b` was sent, and `q: $from(nobody).x` in `query` was sent as that text.)

The refusal of `.` and `..` departs from agent-kernel v0.20261203.0, which resolves them in a value too, so that the label `..` made `delete_label` send `DELETE /repos/<owner>/<repo>/`, the path of the repository itself. The owner decided on 2026-12-03 that both engines refuse them, with the same text (mesh-intelligence/air-apparent#1047). Loom 2.0 has no statement on it, and R6.1 names it.

`body_source` says where the parameters come from, and `command_state` reads them as the paragraphs above say. `previous_result` reads each one with a `$.path` from the output of the step that ended last (srd023-the-run R3.5). A field that is not there, and every field of an output that is no JSON object, is a parameter that is not given, so `body field "<name>" is required` or `path param "<name>" is required` names it, and a null is a value that R5.4 holds to its type. An `input_mapping` entry of another form, `$from(label).path`, a literal, and `$.` alone among them, refuses the profile: `input_mapping selector "<s>" must use the $. prefix`. An operation without `body_source` takes the step's explicit input, `params`: the fields of the previous output are its parameters by their names, and a field that it does not declare ends the step with `runtime param "<name>" is not declared` and the stage `request_rendering`. Of several such fields air-apparent names any, and caramel-oxide the first by its name. An output that is no JSON object gives no parameter. In the applications only the targets of a compensation have no `body_source` (R5.12), and no tool names one. (air-apparent v0.20261203.0, against a stub on loopback that recorded each request: `$.c`, `$.q`, `$.n`, and `$.deep.v` gave the path `/c/col%20one/add` and the body `{"fixed":5,"n":5,"prompt":"what \u003cis\u003e it","vs":[[0.5,1,2000]]}`; without `n` the step ended with `body field "n" is required`, with `n: null` with `must be integer`, and on a text output with `path param "collection" is required`; `$from(emit).q`, `literal`, and `$.` were refused as shown; without `body_source` the output `{"q": "only q"}` gave the body `{"ids":["only q"]}` and `{"q": "q", "ids": "x"}` gave `runtime param "ids" is not declared`. rest-tool-format.md, body_source and input_mapping; agent-core's srd028 R12.1 and R13.4. eng08-the-gap-of-the-applications, row C2.)

<!-- req: R5.3 -->
### R5.3

A number in a path is written as Go's `%v` writes a float, so one of seven digits or more has an exponent, and so has one below 0.0001. No number that large reaches a path in sprint-weaver, and the list of R6.1 names it as a likely fault. (agent-kernel v0.20261127.0: the issue number 1234567890 gave `/issues/1.23456789e+09`.)

<!-- req: R5.4 -->
### R5.4

The body is the JSON of `body`, sorted by name. An entry `{{ params.name }}` is the parameter's value with its type, so a list stays a list and a null a null. A whole number that `body` itself has keeps its digits, as far as 64 bits hold it, and one that a parameter reads is a 64-bit float, as each number of a run is. A text around such entries is a text with each value as R5.3 writes it, and any other entry is itself. The parameters are held to `params.body_schema` first: `body field "<name>" is required`, then `body field "<name>" must be <type>`, then, for a number, `body field "<name>" must be at least <minimum>` and `must be at most <maximum>`, with the bound written as R5.3 writes a number. A property's `minimum` or `maximum` that is no number refuses the profile, and the schema's other keywords change nothing. air-apparent accepts `minimum` and `maximum` and holds no value to them, and caramel-oxide does by the owner's decision of 2026-12-06 (R6.1). A body has `Content-Type: application/json`; an operation without `body`, or with an empty one, sends none. (agent-kernel v0.20261127.0: `{"body":"...","labels":[],"milestone":null,"title":"..."}`, and `{"assignees":[]}` for `clear_assignees`. agent-kernel v0.20261203.0: `"x {{ params.a }}"` gave the text with the value in it, and 9007199254740993 was sent as it is from `body` and as 9007199254740992 from a parameter. air-apparent v0.20261203.0: against `minimum: 1, maximum: 32` the values 0, 33, and -1 were sent, 1.5 and `"5"` gave `must be integer`, and `minimum: x`, a `minimum` above the `maximum`, `minimum` on a text, `pattern`, and a keyword of no schema were accepted. rest-tool-format.md, body_schema and its allowed fields. Row C3.)

<!-- req: R5.5 -->
### R5.5

A client's `auth_ref` names an auth profile of `type` `bearer` or `none`. Under `none`, as for a client without `auth_ref`, the request has no `Authorization` header and no credential is read, and an auth profile of type `none` with another field, such as `token_ref`, refuses the profile, where air-apparent passes the field over. (air-apparent v0.20261203.0: no `Authorization` header under `none`, also with `token_ref` or `header` beside it; `type: None` gave `auth profile "none" has unsupported type "None"`. agent-core's srd058 R1.5; rest-tool-format.md, Auth profile. Row C1.) Under `bearer` the credential is the environment variable `auth.token_ref` names, sent as `Authorization: Bearer <value>`. An empty or missing one ends the step before anything is sent, with the stage `auth_resolution` and `credential ref "<name>" is not resolved`. A credential that no header can hold, such as one with a line break, sends nothing either and has the stage `network_io` (R5.11). The credential is in no output, no log, and no record (srd023-the-run R7.2), and where a server sends it back, the host puts `[redacted]` in its place, also where some of its characters are JSON's escapes, such as `\/` or `\u002b`. agent-kernel does not do the last. (agent-kernel v0.20261203.0: the stages, and a server that sent the credential back had it in the report.)

<!-- req: R5.6 -->
### R5.6

Before a connection is opened, and again for each redirect, the URL's scheme, host, and port have to be in `limits.network`. A URL outside it is not sent, and the step has the stage `network_policy` and `host "<host>" is not allowed`, or `port "<port>"`, or `scheme "<scheme>"`. After a redirect the text begins with `<Method> "<URL>": `, with the method of the first request as a word, such as `Get`, and the URL as the answer's `Location` has it. A request is built first (R5.2 to R5.4), then held to this policy, then to `max_request_bytes` (R5.11), and then the credential is read (R5.5), so the first of these that fails is the reason. (agent-kernel v0.20261127.0: as shown, for a host and for a port. agent-kernel v0.20261203.0: the order, with two faults at a time, `Patch` after a 301, and `"//elsewhere/z"` for the URL.)

The policy is about the URL's server and not about a proxy. A request goes through the proxy that `HTTP_PROXY` names, or `HTTPS_PROXY` for a URL with `https`, unless `NO_PROXY` names the host; each of the three counts in small letters too, and `ALL_PROXY` does not. A request to the machine itself, `localhost` or `127.0.0.1`, never goes through one. (agent-kernel v0.20261203.0: as shown, with a proxy on the same machine.)

<!-- req: R5.7 -->
### R5.7

`limits.redirect` with `mode: same_host` follows a redirect on 301, 302, 303, 307, and 308, and takes the credential along, because the policy of R5.6 holds for the new URL too. On 307 and 308 the method and the body stay. On 301, 302, and 303 the body is left out, a HEAD stays one, and any other method is a GET. At most `max_redirects` requests are sent in all, and the answer to the last one counts. The answer counts too when it leads to another host or port that the policy permits, and when it has no `Location`. Each redirect is held to the policy first, so also the last answer ends the step with `network_policy` when it leads outside the policy. A `Location` that is no URL has the stage `network_io`. With `mode: none` the first answer counts, wherever it leads. (agent-kernel v0.20261127.0: a PATCH was sent again on 308 and became a GET on 301; with `max_redirects: 3` a loop of redirects ended after three requests with `status 301 is not mapped`. agent-kernel v0.20261203.0: a HEAD stayed one on 301, 302, and 303, and a GET lost its body; a 302 to another port in the policy gave `status 302 is not mapped`, and the third answer of `max_redirects: 3`, to another host outside it, gave `network_policy`.)

<!-- req: R5.8 -->
### R5.8

The answer's status gives the signal: `success` for a status it names, and the row of `failures` that names it. Any other status ends the step with `CommandError`, the stage `status_mapping`, and `status <n> is not mapped`. An operation that maps a status more than once, or the stage `network_policy` (R5.10), refuses the profile. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: `maps HTTP status 404 more than once`.)

<!-- req: R5.9 -->
### R5.9

For a status with a signal, a failure's among them, the output is the JSON object of `body`, `carried`, `domain_error_code` (the one that is declared beside the status, or else empty), `headers` (by their names in lower case), `mapped`, `operation`, `request_id` (null), `resource` (empty), `resource_id` (null), `rest_ref`, `retry_count` (0), `selected_authority` (the scheme of `base_url`, its host in lower case, and its port, which is the scheme's own when the URL names none), and `status`. A header that came more than once has the list of its values. The headers that say only how the answer came are left out: `Transfer-Encoding`, with `Trailer` beside it, and `Connection` with `close`. `body` is the answer when it is a JSON object or `null`, `{}` when it is empty, and `{"raw": "<the text>"}` when it is anything else, an array among them. An answer nested deeper than 127 levels is such a text too, which is the limit of the JSON library. `mapped` is `response.output`, each entry read from `body`, and null where there is nothing; an operation without it has an empty object. `carried` holds the parameters that `params.carry_forward` names, as they were, and is there only with it. (agent-kernel v0.20261127.0: as shown; `$.raw` in `response.output` is how the words read a list. agent-kernel v0.20261203.0: `null`, and `"set-cookie":["a=1","b=2"]`; a chunked answer had no header, and `Connection: keep-alive` stayed; `domain_error_code: gone` in a row of `failures` gave `"gone"`; an answer of 9999 levels was read; `https://api.github.com` gave `https://api.github.com:443`, and `http://API.Example.test:80` gave `http://api.example.test:80`.)

<!-- req: R5.10 -->
### R5.10

A step that ends without a mapped status has the output `{"failure_stage": "<stage>", "message": "<reason>", "operation": ..., "resource": "", "rest_ref": ..., "signal": "<signal>"}`, sorted by name. The stages are `request_rendering`, `auth_resolution`, `network_policy`, `network_io`, `response_mapping`, `size_limit`, and `status_mapping`. The signal is `CommandError`, save for `network_policy`, the one stage a row of `failures` can name (R-REST-001), whose signal is that row's. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: `response_mapping`, and a row with another stage refused the profile.)

<!-- req: R5.11 -->
### R5.11

A request longer than `max_request_bytes` is not sent, `request body exceeds max_request_bytes <n>`. An answer longer than `max_response_bytes` ends the step with the stage `size_limit` and `REST response exceeds configured max_response_bytes: limit <n>`. The host asks for an answer compressed with gzip and undoes that, and the limit is on the length without it. The answer then has no header `Content-Encoding` and no `Content-Length`. A profile without `max_response_bytes` has 1048576, and one without `max_request_bytes` no limit. `timeout` bounds the whole exchange, and `read_timeout` bounds nothing, but one that is no duration refuses the profile. The `command_timeout` of a machine that runs the tool has to be longer than both, or the profile is refused when it is loaded, so it never ends a request. No answer in time, no connection, and one that breaks before an answer have the stage `network_io`. An answer that breaks off, or whose end does not come in time, has `response_mapping`. The reason is the host's own text then and is not compared. (agent-kernel v0.20261127.0: as shown. agent-kernel v0.20261203.0: an answer after 5 s was taken with a `read_timeout` of 1 s, one of `soon` was refused, and half an answer gave `response_mapping` and `unexpected EOF`; an object of 100012 bytes, which gzip made 148, was too long for a limit of 1000, and gzip that was cut short gave `response_mapping`; a `command_timeout` of 1.5 s beside a `timeout` or a `read_timeout` of 30 s was refused with `operation duration must be strictly below command_timeout`, and was not when no transition ran the tool.)

<!-- req: R5.12 -->
### R5.12

No model-free word declares `retry`, so a request is sent once. `side_effects`, `reversibility`, and `requires_confirmation` are the checker's and change nothing in a run. (agent-kernel v0.20261127.0: an operation with `requires_confirmation: true` was sent at once.)

An operation's `compensation` names with `operation` the operation of the same client that would undo it, and says why with `reason`. Nothing runs it, since no machine declares a rollback, so a step sends the same request and ends the same with it and without it. One whose `operation` the client lacks refuses the profile, as air-apparent refuses it: `compensation target "<name>" is not defined in the same REST operation scope`. So does another field in it, which air-apparent passes over. air-apparent also refuses a compensatable operation without a compensation, a target that needs a parameter the operation's receipt cannot give, and a tool whose reversibility disagrees with its operation's. Only a run of a compensation needs those, and caramel-oxide does not build them. (air-apparent v0.20261203.0: an operation with a compensation sent one request, and the refusals were as shown. agent-core's srd028 R10. Row C4.)

<!-- req: R6 -->
## R6 - What Loom 2.0 does not state

<!-- req: R6.1 -->
### R6.1

mesh-intelligence/loom-specification#83 lists these behaviours with those of srd023-the-run R8.1: the order of the arguments, the optional entry and the empty text, and the texts of a failed input (R1.2 to R1.5); the output of an exec tool, and the program that a signal ended (R1.6, R1.7); `git_repo` (R1.8); the two ends of a time limit (R1.10); all of `value_predicate`, `compose`, and the part of `self_invoke` that R-RUN-004 leaves open (R2, R3, R4); and of a REST client the path's and the body's form, the redirects, the policy's texts, the output, the stages, and the limits (R5.2 to R5.11). It also proposes that Loom states the refusal of `.` and `..` in a path's value (R5.2).

The runs for st032-the-model-step-spec add the messages of a request, the text of the system message and the manifest, and what `output_cap` cuts (R7.2 to R7.4); the failures of a provider (R7.5 to R7.7); how a call is found in a reply, and the words of each refusal (R8.2 to R8.6); the outputs of the four small builtins (R9); and the file tools, with the three places where caramel-oxide departs from agent-kernel (R10.2, R10.7).

The runs for st037-native-tool-calls add how tools are sent and native calls are read and kept (R7.8 to R7.11), and the call that is read whole (R8.2). For these R-MODEL-007 has to change too. It says that a dialect carries no other key than those it names, and `native_tools` is none of them.

The runs of air-apparent for st045-the-applications-spec add compose's slot `{{ json name }}` and its input `$.` (R3.4, R3.5), what the response profile granite changes (R7.4), and `answer_only` and `user_prompt_from` (R7.12, R7.13). They come with two departures that the owner decided on 2026-12-06: a `json` slot whose name no input gives refuses the profile (R3.4), and a `user_prompt_from` that is no `$from(...)` refuses it, and one whose read fails ends the step (R7.13).

The runs of air-apparent for st047-the-rest-client-and-compose-widened add auth `none` (R5.5), the parameters that come from the previous result or are the step's explicit input (R5.2), and the compensation that is read and never run (R5.12). They come with departures that the owner decided on 2026-12-06: a value outside a property's `minimum` or `maximum` ends the step, where air-apparent sends it (R5.4), and a field that caramel-oxide does not know in an auth profile `none` or in a compensation refuses the profile.

The runs of air-apparent for st049-the-ollama-provider-granite-and-max-duration add `provider: ollama` in place of a dialect (R7.1).

The runs of air-apparent for st048-data-words-and-the-models-inputs add `llm_timeout` (R7.14), `normalize_vector` (R11), `list_resource` and `read_resource` (R12), and `parse_structured` (R13). They come with departures that the owner decided on 2026-12-06: an empty list is `[]`, a list is read line by line also where its lines end in `\r\n`, a read without a path is denied as one of `.` is, and a pattern matches as a glob does (R12); and `parse_structured` checks the keywords of R13.2 alone and refuses any other, and gives the faults of several fields in one order (R13.3).

<!-- req: R6.2 -->
### R6.2

Where a text of agent-kernel names its own language or its own requirement, as R1.3 and R1.7 do, the issue proposes a text without it. caramel-oxide keeps agent-kernel's until the switch, because a word prints these texts and the comparison is over what a word prints.

<!-- req: R7 -->
## R7 - invoke_llm

<!-- req: R7.1 -->
### R7.1

`invoke_llm` sends the conversation (srd023-the-run R9.1) to a model and ends with `LLMResponded` and the reply's text, unchanged. `config` holds `model`, `provider_url`, `dialect`, `manifest_state`, `response_profile`, `max_time`, `llm_timeout`, `system_prompt`, `temperature`, `seed`, `num_ctx`, `native_tools`, `answer_only`, and `user_prompt_from`. The first five have to be there, and `max_time` or `llm_timeout` (R7.14), and `temperature` is 0, `seed` 42, `system_prompt` empty, and `native_tools` and `answer_only` false where they are not (R7.12, R7.13). `max_time` is a whole number of seconds above 0, and the `command_timeout` of the machine has to be longer. A field that this requirement does not name refuses the profile, and so does a value of another type. A text in `config` stands for itself, with no selector and no slot read in it. (agent-kernel v0.20261203.0: `invoke_llm config requires model`, `requires provider_url`, `json: unknown field "top_p"`, and `operation duration must be strictly below command_timeout`; without `dialect` it sent the same request and without `response_profile` it chose one by the model's name. caramel-oxide refuses both, because all nine words name them.)

`provider: ollama` may stand in place of `dialect`. It names agent-core-tools' providers/ollama/chat-dialect.yaml beside the core root, with no `libraries` entry, and the request is the one that dialect sends. A config that names both refuses the profile with `invoke_llm config names both provider "<name>" and dialect "<path>"; a dialect replaces the provider`, and another provider refuses it with `unsupported invoke_llm provider "<name>"; name a dialect instead`, `cohere` among them until st052-the-request-words-and-cohere. A config with neither is refused too, where air-apparent takes Ollama, and no application has one. (air-apparent v0.20261203.0, against a stub of Ollama on loopback: the same request with `provider: ollama` and with the dialect, and the refusals as shown. agent-core's srd058 R3.2 and srd017 R2.7. eng08-the-gap-of-the-applications, row M3.)

<!-- req: R7.2 -->
### R7.2

`dialect` is an llm-configuration (R-MODEL-007), and a path under `/opt/<name>` names a file of the library that the profile's `libraries` bind to the name. The request is a POST to `provider_url`, without slashes at its end, followed by `path`. The body is `body`, in which `{{ params.<name> }}` is the value of `model`, `messages`, `temperature`, `seed`, `num_ctx`, or `tools`, with its type. An entry whose parameter has no value is left out. `num_ctx` has none when it is absent or not above 0, and `tools` has none without native tool calls (R7.9). The body is JSON as srd023-the-run R3.7 writes it, with `Content-Type: application/json`. `auth` with another `type` than `none` refuses the profile. So does a dialect that lacks one of `provider_name`, `path`, `body`, `response.text`, and `failures`, whose `body` does not have the messages once or has another slot, which gives a status two signals or one that is none of `ProviderUnauthorized`, `ProviderThrottled`, and `ProviderUnavailable`, or whose path into the reply does not begin with `$.`. (agent-kernel v0.20261203.0: `{"messages":[...],"model":"m1","options":{"seed":42,"temperature":0},"stream":false}` for the dialect of Ollama; `http://host/base/` gave `/base/api/chat`.)

<!-- req: R7.3 -->
### R7.3

`messages` is a list of objects with `content` and `role`, save for a native call and its result (R7.11). The first one has the role `system` and is not a part of the conversation. It is made for each request from the step's own `config`. Then comes the conversation, at whose end stands now the output of the step that ended last, with the role `user`. A run whose first step asks the model has its request there, `Resume.` for an empty one, and `Begin.` without any. When the step ran an exec tool that has an `output_cap` above 0, and the output has more lines, it has the first `output_cap` lines, an empty line, and `... <n> lines omitted`. No other kind of tool is cut here, and `file_find` cuts its own output (R10.7). An `output_cap` that is no number, or one above 9223372036854775807, refuses the profile. When the reply is there, its text follows with the role `assistant`, also when it is empty. A call that fails leaves the conversation with the user's message at its end. (agent-kernel v0.20261203.0: six lines under a cap of 5 gave `5\n\n... 1 lines omitted`; an output of 3,000,000 bytes without a cap was sent whole; a cap of 9223372036854775807 cut nothing, and the next number was refused as the declarations were read; a second call after a failed one sent two messages of the user.)

<!-- req: R7.4 -->
### R7.4

This is the system message without native tool calls, and R7.9 states the one with them. It starts with `system_prompt` as it is written. After it comes this text, in which `\n` is a newline: `\n\n\n\n## Available Tools\n\nIMPORTANT: Every response must be exactly one tool call. Wrap it in [tool_call] / [/tool_call] tags. Call one tool at a time. Do not include any other text. The format is:\n\n[tool_call]\n{"tool": "<tool_name>", "parameters": {<parameters>}}\n[/tool_call]\n\nWhen you have completed the task, call the done tool:\n\n[tool_call]\n{"tool": "done", "parameters": {"summary": "<brief summary of what you did>"}}\n[/tool_call]\n\nThe available tools and their parameter schemas are listed below.`. It is the text of the `response_profile` with the name `qwen`.

`response_profile` names one of two profiles, `qwen` and `granite`, and another one refuses the profile. A response profile is data: its name, the envelope `[tool_call]` and `[/tool_call]` that a call is asked for in, and whether its format is strict. qwen's is strict, and its text is the one above. granite's is not, and its text is the same without ` Do not include any other text.`, the sentence and the space before it. Nothing else differs. The manifest is the same, and `parse_response` reads a reply under granite as R8.2 says, as it does under qwen. air-apparent's YAML of the two profiles names steps for reading a reply, and granite's has two more, `strip_code_fences` and `extract_braces`. On every reply that the runs tried, the reading was the same under both, so caramel-oxide reads a reply in one way and builds no step of a profile (owner, 2026-12-06). (air-apparent v0.20261203.0, against a stub of Ollama: the two system messages differed in that sentence alone; twelve replies were read the same under both, among them an envelope, a fenced envelope, a fenced call, text around an envelope, a bare call, text around a bare call, a think block, two calls, an unclosed envelope, prose, and text around braces with more braces after; `response_profile: nosuch` gave `invoke_llm response_profile "nosuch" not found`. agent-core's srd017 R2.1, R2.4, and R2.8, and its profiles granite.yaml and qwen.yaml. Row M4.)

Then comes the manifest, one part for each tool that the model may choose in `manifest_state` (srd023-the-run R9.3), sorted by name. `done` is not among them. A part is ``\n\n### <name>\n<description>\n\n```json\n<schema>\n``` ``, without a newline at the end. The description is the tool's as it is written. The schema is that of the body of the tool's input, as JSON with the types that it names put in, the fields sorted by name, each level two spaces further in, an empty list and an empty object on one line, and the characters of srd023-the-run R3.7 escaped. An input that carries nothing has `{"properties": {}, "type": "object"}`. In a machine without a `$tool` transition the model may choose every external tool. Without any tool to choose the system message is `system_prompt` alone, without the newlines at its end. (agent-kernel v0.20261203.0: as shown, for the tools of agent-core and for small ones; it has profiles for other models as well, which no word names.)

<!-- req: R7.5 -->
### R7.5

A reply with the status 200 has its text at `response.text` and its tokens at `response.input_tokens` and `response.output_tokens`. A text that is not there, or that is no text, is the empty one. A token count that is not there is 0, and a fraction is cut off. A dialect with `response.text_required` and an empty text ends the step as R7.6 says, with `<name> response contains no text at <path>`. A reply that is compressed with gzip is read. (agent-kernel v0.20261203.0: as shown, for `{"message": {}}`, a `content` of 5, and 7.9 tokens.)

<!-- req: R7.6 -->
### R7.6

A failed call ends the step with `CommandError` and is not made again. Its text begins with the dialect's `provider_name`, here `<name>`. Without a connection, without a reply in `max_time`, and when the connection breaks before one, it is `<name> chat request failed: Post "<URL>": ` and the reason, which is the host's own text and is not compared. The URL is that of the last request, after a redirect the one that it led to, with `***` for a password. The body of an answer is read to its end before its status counts. For a status other than 200 it is `<name> <path> returned status <n> (<signal>): <body>`, with the signal that `failures` gives the status or `unmapped`, and of the body at most the first 4096 bytes, from which the white space at the ends is then taken. For a body that is no JSON it is `decode <name> response: ` and the fault as in R8.3. For a token count that is no number it is `<name> usage at <path> is <kind>, not a number`, with the kinds of R1.3. For a body longer than 1,048,576 bytes, and for one that breaks off, it is `read <name> chat response: exceeds 1048576 bytes or failed`. (agent-kernel v0.20261203.0: as shown, for 401, 403, 429, 500, 503, 404, 400, 201, and 204; `Retry-After` changed nothing.)

<!-- req: R7.7 -->
### R7.7

A redirect is followed, at most ten requests in all. 301, 302, and 303 make the second request a GET without a body, and 307 and 308 send the same one again. A proxy is used as R5.6 says. A credential goes to the host of `provider_url` alone. caramel-oxide sends neither the credential that a `Location` names nor a `Referer`, and agent-kernel sends both. No word's provider redirects. No network policy holds this request: the profile itself names the provider. (agent-kernel v0.20261203.0: as shown for 302 and 307 to another port, and `HTTP_PROXY` got a request for a host that is not the machine.)

<!-- req: R7.8 -->
### R7.8

A dialect may have `native_tools`, which says how the provider takes tools and gives calls. The dialect of Ollama has it. `declaration` is the object that tells the provider of one tool, `call_message` the one that a call is in the history, and `result_message` the one that its result is. `{{ params.<name> }}` stands in each as in R7.2, also more than once. A `declaration` has `name`, `description`, and `parameters`, a `call_message` has `call` and may have `content`, and a `result_message` has `content` and may have `name` and `id`. `calls` is the path to the list of calls in a reply, and `name`, `arguments`, and `id` are paths from one call on. `id` alone may be missing.

The `body` of a dialect with `native_tools` has `{{ params.tools }}` once, and that of one without has it nowhere. A dialect is refused when it breaks this, lacks a field or a slot that it has to have, or has another field or slot, and the profile with it, also when no binding has `native_tools` on. So is a binding that has it on over a dialect without it. caramel-oxide departs from agent-kernel twice here. It refuses a slot with other text around it, as in `body`, where agent-kernel puts the value into the text, and it refuses a `native_tools` with nothing in it, which agent-kernel takes as none. No dialect has either.

R-MODEL-007 gives a dialect no such key. caramel-oxide takes it and `caramel check` does too, because the dialect of agent-core has it and no word with a model would load otherwise (R6.1). Any other key is refused as before. (agent-kernel with #1080: `native_tools.calls is required`; `native_tools.declaration does not place params.description`; `native_tools.call_message references params.name, which invoke_llm does not supply`; `body places params.tools, and the dialect declares no native_tools`; `body places params.tools 2 times; a dialect that declares native_tools places them exactly once`; `invoke_llm config sets native_tools, and dialect "..." declares none`; `cannot unmarshal string into Go struct field LLMToolConfig.native_tools of type bool`. Each was refused with `native_tools` off too, the last two aside.)

<!-- req: R7.9 -->
### R7.9

With `native_tools` off, `tools` has no value, a native call in a reply is not looked at, and the request is the one that R7.2 to R7.4 state, byte for byte.

With it on, `tools` is a list of one `declaration` for each tool of the manifest (R7.4), sorted by name. `name` and `description` are the tool's, and the description is empty where there is none. `parameters` is the schema of R7.4 without white space. After them always comes `done`, also behind a tool of that name, with the description `Say that the task is complete.` and the parameters `{"type":"object","properties":{"summary":{"type":"string","description":"A brief summary of what you did."}},"required":["summary"]}`, in this order.

The system message is then `system_prompt` as it is written and this text: `\n\n\n\n## Tools\n\nIMPORTANT: Every response must be exactly one tool call. Call one tool at a time. When you have completed the task, call the done tool with a brief summary of what you did.`. The manifest is not in it.

Where the model has no tool to choose, `tools` has no value, so that the list has no `done` either, and the system message is the prompt alone, as in R7.4. A native call is read all the same. (agent-kernel with #1080: as shown, for the tools of both parts of a small machine and for a machine without any.)

<!-- req: R7.10 -->
### R7.10

With `native_tools` on, a reply is a native call when `calls` leads to a list that is not empty. The first one is the call, and the others are only counted (R7.11). The step ends with `LLMResponded` and the call as a text, `{"tool":<name>,"parameters":<arguments>}` without white space between its parts, whatever text the reply has beside it. `parse_response` reads that as it reads any reply (R8), so a tool that is not there or may not be chosen, a missing argument, and `done` are treated as in a text. A list that is empty, another value at `calls`, and none are no call. Then the reply is its text, and without a text the step ends with an empty one, which `parse_response` refuses with `malformed JSON: unexpected end of JSON input`. `response.text_required` refuses an empty text only without a call.

The name is the text at `name`, with the characters of srd023-the-run R3.7 escaped. It is empty where there is none or null, also when the call is no object. Arguments that are no text are written as JSON with the names of each object sorted, of a name that stands twice the last one, each number as the provider wrote it, and `<`, `>`, and `&` as themselves. Arguments that are a text, as some providers send them, stand as they are, without the white space at the ends. They are `{}` when they are missing, null, or a text of white space. So a text that is no JSON is a call that is refused with its fault: `{"text": ` gives `malformed JSON: invalid character '}' looking for beginning of value`.

An `id` or a name that is no text is written as agent-kernel's language prints it, with its numbers as the provider wrote them: `7.50`, `[1 b <nil>]`, and `map[k:1]`. (agent-kernel with #1080: as shown, on some 130 replies. The arguments `{"text":"a","n":3.0,"z":1.50}` gave `{"tool":"echo_it","parameters":{"n":3.0,"text":"a","z":1.50}}`.)

<!-- req: R7.11 -->
### R7.11

The conversation holds a native call with the text that the reply had, and the message of the user that follows is its result (srd023-the-run R9.1). That is the output of whatever step ended before the next question: the tool, `report_parse_error`, or `nudge_reread`. After `reset_history` neither is there.

An `invoke_llm` with `native_tools` on sends the two as its own dialect's `call_message` and `result_message`. `call` is the first call with all its fields, as JSON with the names sorted, the numbers as they were written, and the characters of srd023-the-run R3.7 escaped. The other calls of the reply are not in it. `content` is the reply's text, empty without one, and in the result what the model is told, with the cap of R7.3. `name` is the call's. `id` is its `id` as a text, and has no value when that is missing, null, or empty, so the entry is left out. When the reply made more calls than one, an empty line and this text follow in the result: `Your last reply made <n> tool calls. Only the first, <name>, was taken, and the others did not run. Make one tool call in a reply.`. The white space at the ends of the whole is then left out.

An `invoke_llm` with it off sends them as any other messages. The one of the assistant is the reply's text, a newline, and the call as the step's output has it, without the white space at the ends. The one of the user is what the model was told, and nothing is said there of further calls. A reply without a native call, and what follows it, is sent as in R7.3 by both. (agent-kernel with #1080: as shown. `{"content":"","role":"assistant","tool_calls":[{"function":{"arguments":{"text":"a"},"name":"echo_it"},"id":"c1"}]}` and `{"content":"a","role":"tool","tool_call_id":"c1","tool_name":"echo_it"}` for the dialect of Ollama; a second part with another dialect sent the calls of the first part in its own form, and one with `native_tools` off sent `A\n{"tool":"echo_it","parameters":{"text":"a"}}`.)

<!-- req: R7.12 -->
### R7.12

`answer_only: true` asks the model for an answer and not for a call. The system message is `system_prompt` as it is written and nothing after it: no text of a response profile and no manifest, also where the model has external tools to choose. The step ends with `LLMResponded` and the reply's text, unchanged, as without it, and the step that reads it, as a `parse_structured`, says what the text has to be. The rest of the request is as R7.2 and R7.3 say. No application has it beside `native_tools`. (air-apparent v0.20261203.0, against a stub of Ollama: the system message was `SYS` alone for the prompt `SYS`, with an external tool in `manifest_state`, and the reply was the output as it came. agent-core's srd058 R6.2 names it. Row M2.)

<!-- req: R7.13 -->
### R7.13

`user_prompt_from` is a selector `$from(...)` of srd023-the-run R3.3, and its value is the user's message that ends the request, in the place of the output of the step that ended last (R7.3). `$from(label)` without a path, which is no selector elsewhere (srd023-the-run R3.5), is that step's whole output as the text it is, as `$from(label).$`. A path gives the value as plain text (srd023-the-run R3.7). The conversation keeps the message as it was sent. The selector is judged before the run as every selector is (srd023-the-run R2.5), and a `user_prompt_from` that is no `$from(...)`, as `$.q` or a text, refuses the profile. A read that fails in the run ends the step with `CommandError` and the text of srd023-the-run R3.6, and the model is not asked. air-apparent then falls back in silence to the output of the step that ended last, and caramel-oxide does not, so a question that cannot be read is not replaced by another (owner, 2026-12-06). (air-apparent v0.20261203.0, against a stub of Ollama: `$from(ctx)` sent the output of the step `ctx` and `$from(ctx).q` the value of its field `q`, where the last step's output was another; `$from(nobody)`, `$from(ctx).nope`, a field of a text output, a literal text, and `$.q` each sent the last step's output. Row M2.)

<!-- req: R7.14 -->
### R7.14

`llm_timeout` is written as `max_time` is and held to the same: a whole number of seconds above 0, below the `command_timeout` of the machine. Where both are there, each is held to it, and `llm_timeout` is the time that a call may take, in the place of `max_time` in R7.6. A call that takes longer ends the step as R7.6 says, and it is not made again. (air-apparent v0.20261203.0, against a stub of Ollama that answered after 3 s: `llm_timeout: 1` ended the step after 1 s with `CommandError` and `ollama chat request failed: Post "<URL>": context deadline exceeded`, and the stub had one request; `llm_timeout: 10` beside `max_time: 1` was answered, and `llm_timeout: 1` beside `max_time: 10` was not; 0, -1, 1.5, a text, and null were refused in either field, `llm_timeout: 0` beside `max_time: 5` too, and so was `max_time: 5` beside `llm_timeout: 1` under a `command_timeout` of 2s. agent-core's llm-config-format.md says that such a call is cancelled and retried, and no run made a second request. Every application that has `llm_timeout` has `max_time` of the same value. Row M1.)

<!-- req: R8 -->
## R8 - parse_response

<!-- req: R8.1 -->
### R8.1

`parse_response` reads the reply that arrived as one call of a tool. `config` holds `manifest_state` alone. (agent-kernel v0.20261203.0 also takes `response_profile` there, which no word has.) A call ends the step with `ToolDone` and `{"tool":<name>,"parameters":<arguments>}`, in that order and without white space. Arguments that stood under `parameters` keep their order and the spelling of their numbers, with the characters of srd023-the-run R3.7 escaped. Anything else ends it with `ParseFailed` and the reason. (agent-kernel v0.20261203.0: `{"tool":"echo_it","parameters":{"text":"a","z":1,"n":2.0,"b":"\\u003c\\u0026é"}}`.)

<!-- req: R8.2 -->
### R8.2

The JSON text of a reply is found in four steps. First, each `<think>` with all up to the next `</think>` is taken out, wherever it stands, and after that each `<thinking>` up to the next `</thinking>`. One that is not closed takes all that follows it along. Second, when the rest holds `[tool_call]` with a `[/tool_call]` after it, the text is what stands between the first of them and the next end. Third, when there is no such pair, the rest begins after the first `[tool_call]`, if it has one, and when it holds a `{` the text goes from the first one to the last `}`, or to the end when no `}` follows. A code fence may stand before it. Fourth, without a `{`, it is the whole rest.

White space at its ends is left out. A text that is no JSON is read once more with each newline, carriage return, and tab inside a string written as `\n`, `\r`, or `\t`, and when that fails too the fault is the one of the text itself. So a call in a code fence, between `<tool_call>` tags, in an array, or with words around it is read, and two calls without tags are not. (agent-kernel v0.20261203.0: as shown, on some 90 replies.)

With `native_tools` on, a reply that is one call as a whole comes before these steps. That is one JSON object, with white space around it or none, that has a `tool` which is a text and not empty, and no other field than `tool` and `parameters`. No `<think>` and no `[tool_call]` is looked for in it, so that an argument may have one in its text. Any other reply is read in the four steps. It is on for a `parse_response` when it is on for an `invoke_llm` with the same `manifest_state`. (agent-kernel with #1080: `{"tool":"echo_it","parameters":{"text":"a <think>b</think> c"}}` gave the argument `a <think>b</think> c`, as a native call and as a text, and `a  c` with `native_tools` off or with a third field.)

caramel-oxide departs from agent-kernel where the order of the tools in the selection counts there. Of two `invoke_llm` with the same `manifest_state`, agent-kernel goes by the last one that is selected before the `parse_response`, and caramel-oxide reads the whole call when either has `native_tools` on. A `parse_response` that is selected before every such `invoke_llm` reads the whole call in agent-kernel without `native_tools` too, and in caramel-oxide it does not. Each word with a model has one `invoke_llm` and selects it first. (agent-kernel with #1080, and v0.20261203.0 for the last: as shown, with each order of three.)

<!-- req: R8.3 -->
### R8.3

A text that is no JSON is refused with `malformed JSON: ` and its first fault. The faults are `unexpected end of JSON input`, ``invalid escape sequence `<what>` in string``, and `invalid character '<c>' ` with the place: `looking for beginning of value`, `looking for beginning of object key string`, `after object key`, `after object key:value pair`, `after array element`, `after top-level value`, `in string`, `in numeric literal`, or `in literal <word> (expecting '<c>')`. More than 10,000 values inside each other are `exceeded max depth`. JSON that is no object is refused with `malformed JSON: json: cannot unmarshal <kind> into Go value of type llm.responseEnvelope`, where the kind is `array`, `string`, `number`, or `bool`, and a `tool` that is no text with `malformed JSON: json: cannot unmarshal <kind> into Go struct field responseEnvelope.tool of type string`, where it can be `object` too. `null` is as an empty object.

These words reach the model, so they are kept as they are while the engines are compared. (agent-kernel v0.20261203.0: `not json` gave `invalid character 'o' in literal null (expecting 'u')`, an empty reply `unexpected end of JSON input`, and a byte 1 in a string `invalid character '\x01' in string`.)

<!-- req: R8.4 -->
### R8.4

The object has `tool` and `parameters`. Both names count in any case of their letters, and of a name that stands twice the last one counts. Without `parameters` the arguments are the object's other fields, sorted by name, of which only the one that is written `tool` is left out, and `{}` for a text that was read only the second time (R8.2). Fields beside `parameters` are ignored. A `tool` that is missing, null, or empty is refused with `missing required field "tool"`. (agent-kernel v0.20261203.0: `{"tool":"echo_it","text":"b","name":"z"}` gave the arguments `{"name":"z","text":"b"}`, and `{"tool":"echo_it","arguments":{"text":"a"}}` lacked `text`.)

<!-- req: R8.5 -->
### R8.5

`done` ends the step with `TaskCompleted`, whether the profile selects it or not. The output is the argument `summary`, in any case of its letters, when that is a text that is not empty, and else the arguments as JSON, `{}` without any. Arguments under `parameters` are given as they are written. (agent-kernel v0.20261203.0: `{"summary":5}` for a number and `"fin"` for parameters that are a text.)

<!-- req: R8.6 -->
### R8.6

A name that is no external tool of the profile is refused with `unknown tool "<name>"; available tools: [<names>]`, with the names of R7.4 and `, ` between them. An external tool that the model may not choose in `manifest_state` is refused with `tool "<name>" is not available in state "<state>"; available tools: [<names>]` (R-MACH-010). Arguments that lack a field which the tool's input type requires, or that are no object, are refused with `tool "<name>" missing required parameters: [<names>]`, with `, ` between the names, sorted for an object and else in the order of the type. The tools that an unknown name is told are those of every state. Arguments of a tool that requires nothing pass here and are held to their type by `$tool` (srd023-the-run R9.4). (agent-kernel v0.20261203.0: as shown, with two states that each have a `$tool`; an internal tool was unknown.)

<!-- req: R9 -->
## R9 - report_parse_error, reset_history, nudge_reread, and done

<!-- req: R9.1 -->
### R9.1

`report_parse_error` ends with `ToolDone` and `config.feedback_template`, in which each `{{error}}` is the output that arrived. An empty template refuses the profile. srd023-the-run R9.5 says when it ends with `BudgetExhausted` or `CommandError`. (agent-kernel v0.20261203.0: `{{ error }}` was left.)

<!-- req: R9.2 -->
### R9.2

`reset_history` empties the conversation and ends with `ToolDone` and the output `Begin.`, which the next request then has as the only message after the system's. (agent-kernel v0.20261203.0: as shown.)

<!-- req: R9.3 -->
### R9.3

`nudge_reread` ends with `ToolDone` and the output that arrived, an empty line, and `config.nudge_text`. (agent-kernel v0.20261203.0: as shown, after an `edit`.)

<!-- req: R9.4 -->
### R9.4

`done` as the action of a transition ends with `TaskCompleted` and the output `task completed`. No word runs it. The model calls it, and `parse_response` answers that call (R8.5). (agent-kernel v0.20261203.0: as shown.)

<!-- req: R10 -->
## R10 - The four file tools

<!-- req: R10.1 -->
### R10.1

`file_read`, `file_write`, `file_edit`, and `file_find` work on files of the workspace (srd023-the-run R1.3). Their arguments are the fields of the message that arrives, or of the model's call, and none of them reads `config`. A field that the type requires and that is empty ends the step with `ToolFailed` and `missing required parameter: <field>`, before the disk is looked at. The order is `path`, `old_string`, `new_string`, and `query` for `file_find`. A field of another type than its own is as none, and a number loses its fraction, so a `start_line` of 2.5 is 2. An empty `content` is a content, and an empty `path` of `file_find` is none. At the machine's time limit a step ends with `CommandError` and `timeout: <kind>`, where the kind is `read`, `write`, `edit`, or `find`, whatever the tool's name is. Undo and the receipts of `file_write` and `file_edit` are not a part of this (Non-goals). (agent-kernel v0.20261203.0: as shown; an empty `new_string` was refused, so `file_edit` cannot take a text away alone.)

<!-- req: R10.2 -->
### R10.2

A `path` that is not absolute is from the workspace. It is cleaned as a text first: `.`, a second slash, a slash at the end, and `x/..` go. Then its links are followed, and the result has to be in the workspace, whose own links are followed too. Anything else ends the step with `ToolFailed`. Outside the workspace it is `path rejected: path <path> is outside the workspace`, whether something is there or not. What is not there is `path rejected: path not found: <path>`, for every tool but `file_write`, and so is a link in the workspace to nothing, wherever it leads. Any other fault is `path rejected: cannot resolve path <path>: <reason>`, also on a way that leads out. The reason is `not a directory`, `EvalSymlinks: too many links` after 255 of them, or `lstat <absolute path>: ` with the system's words. A workspace that is not there gives `path rejected: cannot resolve workspace root: lstat <absolute path>: no such file or directory`. The path stands there as it was given. A name that begins with the workspace's name is outside. (agent-kernel v0.20261203.0: as shown, for `..`, an absolute path, a link to a file, a link to a directory on the way, a link to itself, and a directory without permission.)

caramel-oxide departs from agent-kernel twice, so that a tool works in the workspace and nowhere else. A workspace that is written as a relative path, `.` among them, and one that was not named, is the directory that it names. agent-kernel refuses every file that is there as outside then, and the skills start a word with `--directory .`. For the same reason the workspace `/` holds every path, where agent-kernel refuses each absolute one. And `file_write` follows a link whose target does not exist before it looks where it leads, so such a link out of the workspace is refused as outside, and so is a path behind it. agent-kernel makes the file there, and for a path behind it ends with `CommandError`, because the link is in the way of a directory. (agent-kernel v0.20261203.0: `path rejected: path a.txt is outside the workspace` with `--directory .`; a write through the link `dangout -> ../none` made `../none`.) The owner decided both on 2026-12-04 (mesh-intelligence/air-apparent#1064, mesh-intelligence/air-apparent#1065). Loom 2.0 has no statement on either, and R6.1 names them.

<!-- req: R10.3 -->
### R10.3

Two names of a file stand in the texts. A refusal of R10.2 and a text about a directory name the path as it was given. The system's words name the absolute path, with the links of an old file followed and those of a new one left in it. The texts that R10.4 to R10.6 write with `<file>` name the file itself, with its links followed, as a relative path from the workspace as the run has it. When the workspace has a link in it, that relative path goes out of the link and down again, as `../work/a.txt`. A file that `file_write` makes is named by its cleaned path. (agent-kernel v0.20261203.0: `wrote 1 bytes to ../work/a.txt` for a workspace that was a link to `work`, and `../../../../../../../private/var/...` under the temporary directory of macOS.)

<!-- req: R10.4 -->
### R10.4

`file_read` ends with `ToolDone` and the file's lines, each as `<number>|<line>`, joined by newlines. The number has spaces before it up to the width of the last number shown. The file is split at each newline, so one that ends with a newline has one empty line more, and an empty file has the output `1|`. `start_line` and `end_line` count from 1 and are both in the range, each can be there alone, and one that is not above 0 is as none. An `end_line` after the last line is the last line, and a range that holds no line gives an empty output. `raw: true` gives the file's bytes and takes no notice of a range. Bytes that are no UTF-8 are passed on as they are, and there is no limit of the length. A file with a NUL in its first 512 bytes ends the step with `ToolFailed` and `file appears to be binary: <file>`, also with `raw`. So does a directory, with `path is a directory, not a file: <path>\nContents: <names>\nUse read on a specific file.`, where the names of all its entries are sorted by their bytes with `, ` between them, and a file that cannot be opened, with `cannot read <path>: open <absolute path>: <reason>`. (agent-kernel v0.20261203.0: as shown.)

<!-- req: R10.5 -->
### R10.5

`file_write` writes `content` over the file, in place, or makes the file with the mode 0644 and the directories above it with 0755, both less the umask. An old file keeps its mode and its links. It ends with `ToolDone` and `wrote <n> bytes to <file>`. A failure of the disk ends the step with `CommandError` and an empty output, and the reason is for the line on standard error alone, as in R1.9: `write snapshot <path>: ` for an old file that cannot be read or is a directory, `write mkdir <path>: ` for a directory that cannot be made, or `write <path>: `, each with the system's words. Directories that were made before stay. (agent-kernel v0.20261203.0: as shown; `write snapshot d: d is a directory`.)

<!-- req: R10.6 -->
### R10.6

`file_edit` puts `new_string` in the place of `old_string`, byte for byte, where the file has it once. It writes as `file_write` does and ends with `EditDone` and `replacement applied in <file>`, also when the two texts are the same. Several occurrences, counted without overlap, end it with `ToolFailed` and `ambiguous match: <n> occurrences found in <file>`, although the declaration says that the first one is replaced. None ends it with `ToolFailed` and `search text not found in <file>\n\nCurrent file contents:\n` and the file as `file_read` shows it, of more than 100 lines only the first 100, and then `\n\n... <n> lines omitted`. A binary file is treated as any other. A failure of the disk is as in R10.5, with `edit read <path>: ` or `edit write <path>: `. (agent-kernel v0.20261203.0: as shown; 101 lines with a newline at the end gave `... 2 lines omitted`.)

<!-- req: R10.7 -->
### R10.7

`file_find` runs the program `rg` from the `PATH` in the workspace, with the environment that srd023-the-run R1.9 gives a program and an empty standard input. The arguments are `--no-heading`, `--line-number`, the query, and with a `path` the absolute path of what it names, with its links followed. The exit status 0 gives `ToolDone` and what `rg` wrote to standard output without the newlines at its end. 1 gives `ToolDone` and an empty output. Any other gives `ToolFailed` and `find failed (exit <n>): <standard output>\nNote: query uses ripgrep regex syntax, not glob. Use \.go$ to match Go files.` Standard error is dropped. An output of `ToolDone` with more lines than `output_cap`, or than 200 where that is not above 0, is cut in the step itself, as R7.3 cuts it. A `rg` that cannot start gives `ToolFailed` and `find error: ` with the reason of R1.9, and one that a signal ended `find error: <nil>`. A `rg` that ended with 0 and whose output another program still holds gives `find error: exec: WaitDelay expired before I/O complete`. An `output_cap` is refused as R7.3 says. The time limit is the machine's, as for any program (R1.10). The order of the files is ripgrep's and differs from run to run. (agent-kernel v0.20261203.0: as shown, with `rg` 16.0.0 and with scripts in its place.)

caramel-oxide departs from agent-kernel once here too. It gives the query after `--regexp`, so a query that begins with `-` is a pattern, as the declaration says of every query. agent-kernel gives it alone, and `rg` takes it for an option. (agent-kernel v0.20261203.0: the query `--pre=sh` ran a file that the model had written as a script, and an option that follows links showed a file outside the workspace.) The owner decided this too on 2026-12-04 (mesh-intelligence/air-apparent#1064). Loom 2.0 has no statement on it, and R6.1 names it.

<!-- req: R11 -->
## R11 - normalize_vector

<!-- req: R11.1 -->
### R11.1

`normalize_vector` reads the output of the step that ended last as one JSON object. Its `config` holds `path` and `signal`, texts that have to be there, and nothing else. `path` is keys joined by dots, none of them empty, and another form refuses the profile, as `a..b` and `a.b.` do. A `$` or a number in it is a key like any other. The value at the path is a vector, a list of numbers that is not empty, or a matrix of one row, a list that holds one such list. The step ends with `signal` and the whole object as srd023-the-run R3.7 writes JSON, with the vector at the path: the matrix's row, or the vector as it was. Every other field is kept. (air-apparent v0.20261203.0: `{"z":1,"mapped":{"embedding":[0.5,1,2],"a":"x"},"b":[1,2],"k":null}` gave `{"b":[1,2],"k":null,"mapped":{"a":"x","embedding":[0.5,1,2]},"z":1}`, and `[[0.1,2,-3.5]]` became `[0.1,2,-3.5]`; `a..b` gave `config path "a..b" is not a dotted map-key path`. The applications take the tool from agent-core's units embed-document-words and embed-query-words, with the path `mapped.embedding`. agent-core's srd022 R7.12. Row D1.)

<!-- req: R11.2 -->
### R11.2

Any other value ends the step with `CommandError` and a text that begins with the tool's name and `: `. It goes on with `decode previous result object: ` and the fault of R8.3 for an output that is no JSON, `previous result is not an object` for JSON that is no object, `field "<path>" is absent` where a key is not there, `field "<path>" component "<key>" resolved to <type>, want object` where a value on the way is no object, and `field "<path>": resolved to <type>, want numeric vector or single-row matrix` for a value that is no list. For a list it goes on with `field "<path>": ` and `vector is empty`, `matrix row is empty`, `matrix has <n> rows, want exactly one` where the first member is a list and there are others, or `vector[<i>] resolved to <type>, want number` for the first member of the vector or of the row that is no number. `<type>` is Go's name of a type, as `%T` writes it: `<nil>`, `bool`, `float64`, `string`, `[]interface {}`, and `map[string]interface {}`. (air-apparent v0.20261203.0: as shown, for `[]`, `[[]]`, `[[1,2],[3,4]]`, `[[1],2]`, `[1,[2]]`, `[1,"2"]`, null, 5, a text, an object, a missing key at each depth, a list on the way, text that is no JSON, and a list as the output.)

<!-- req: R12 -->
## R12 - list_resource and read_resource

<!-- req: R12.1 -->
### R12.1

`list_resource` and `read_resource` read a corpus, a directory that the profile names, and nothing outside it. Their `config` holds `resource`, a name, and `resources`, which maps the name to `root`, `include`, `extensions`, `modes`, `max_bytes`, and, for a list, `category_rules`, a list of a `pattern` and a `category` each. Another field refuses the profile, and so does a `resource` that `resources` does not name, which air-apparent refuses when the step runs. `root` is a directory, relative to the run's directory or absolute. `include` is a list of patterns (R12.4), and `extensions` a list of extensions, written with the dot or without it and compared with case; without `include` every path is included, and without `extensions` every extension. `modes` says what a read gives, and `raw` is the one mode, the file's text: another refuses the profile, since no application names one. `max_bytes` is the most bytes of a file that a read gives, and 0, less, and none set no limit. (air-apparent v0.20261203.0: writing-manager's corpus-ingest, which the corpus-ingest agents of loom-examples and cohere-demo-private take as a package, has `root: "."`, `include: ["**/*.md"]`, `extensions: [".md"]`, `modes: [raw]`, `max_bytes: 1048576`, and for the list `category_rules: [{pattern: "*.md", category: overview}]`; an unknown field gave `config: json: unknown field "<k>"`, and a resource that is not there `resource "<name>" is not configured`. agent-core's srd031 R2 to R5. Rows D2 and D3.)

<!-- req: R12.2 -->
### R12.2

`list_resource` reads the output of the step that ended last as text without white space at its ends, and each of its lines as a path, without a `\r` at its end. An empty line is passed over. A path is made clean, so that `./a.md`, `sub/../a.md`, and `sub//a.md` are `a.md` and `sub/a.md`. An absolute path, or one that leaves the root, denies the whole list with `DocumentResourceDenied` and `resource_denied: invalid_path`, and one that is the root itself, as `.`, with `resource_denied: path_required`. A path that is not there, a directory, a path whose extension is not allowed, and one that no pattern of `include` matches are left out. The step ends with `DocumentListReady` and a JSON list of objects with `path`, `name`, `category`, `extension`, and `size`, in this order, sorted by path byte by byte, with a path that is given twice listed twice. `name` is the file's name without its extension, `extension` the extension without the dot as the name writes it, and `size` the file's bytes, a link's those of its target. `category` is that of the first of `category_rules` whose pattern matches the path, else `root` for a file at the root and the first directory for any other. An empty list is `[]`, where air-apparent writes `null`. (air-apparent v0.20261203.0: as shown, over a corpus of `Z.md`, `a.md`, `sub/b.md`, `sub/deep/c.md`, and `.hidden/h.md`; the corpus-ingest agents give it the paths of a program that runs `find` and `sort` before it. It took a line with `\r` at its end for a path that is not there, so that a list with `\r\n` kept its last line alone.)

<!-- req: R12.3 -->
### R12.3

`read_resource` reads the output of the step that ended last as a JSON object, and its `path`, a text. Its `resource` is passed over, and the config's is read. An output that is no JSON object, and a path that is not there, empty, or no text, end the step with `DocumentResourceDenied` and `resource_denied: path_required`, where air-apparent ends it with `ToolFailed`, a signal that the tool does not declare, and `missing required parameter: path`. Then, in this order: an absolute path, one that leaves the root, and one with a NUL give `DocumentResourceDenied` and `resource_denied: invalid_path`; the root itself `resource_denied: path_required`; a path whose extension is not allowed or that no pattern of `include` matches `resource_denied: resource path is not allowed`; a directory `resource_denied: directory reads are not allowed`; a file that is not there `DocumentMissing` and `resource not found`; a file of more than `max_bytes` `CommandError` and `size_limit_exceeded: <path>`; and a file with a NUL in its first 512 bytes `DocumentResourceDenied` and `resource_denied: binary files are not allowed`. Otherwise the step ends with `DocumentReady` and an object with `path`, `raw`, `content_type`, `extension`, and `size`, in this order. `path` is the path as it was given, made clean. `raw` is the file's text, with a byte that is no UTF-8 as U+FFFD, and is left out where the file is empty. `content_type` is `text/plain; charset=utf-8` for `.md`, `.markdown`, `.txt`, and a file without an extension, `application/x-yaml` for `.yaml` and `.yml`, `application/json` for `.json`, and `text/html; charset=utf-8` for `.html`. `extension` and `size` are as a list gives them. (air-apparent v0.20261203.0: as shown, the checks in this order, `" a.md "` denied as not allowed, and a file of exactly `max_bytes` read.)

<!-- req: R12.4 -->
### R12.4

A pattern of `include` or of `category_rules` matches a whole path, with case. `*` is any characters but `/`, `?` one of them, `[...]` one of a set, and `**`, as a part of the path between slashes, any number of directories, none among them. Braces are no part of a pattern's grammar. Names that begin with a dot are matched as others are. A path is held to the root after its links are followed: a link whose target leaves the root ends the step with `CommandError` and `path <path> is outside the workspace`, in a list and in a read, and a link inside the root is followed. `%2e%2e` is a name like any other, which cannot leave the root. (air-apparent v0.20261203.0, over `a.md`, `sub/b.md`, `sub/deep/c.md`, and `.hidden/h.md`: `**/*.md` matched all four and `*.md` `a.md` alone, as here. Its own matching took `**` alone for the files at the root only, and `sub/**/*.md` without `sub/b.md`, and caramel-oxide does not follow it there; no application has either. A link out of the root failed the whole list. agent-core's srd031 R3.)

<!-- req: R13 -->
## R13 - parse_structured

<!-- req: R13.1 -->
### R13.1

`parse_structured` reads a text as JSON and holds it to a schema. Its `config` holds `source`, `schema`, `parsed`, and `unparsed`, all four, and nothing else. `source` is `$.output`, the output of the step that ended last, or a selector `$from(<label>).<path>` of srd023-the-run R3.3, in which the path `$` or `body` is the whole output and a path that begins with `body.` begins at its root. Any other form refuses the profile, compose's `$.` among them. `schema` is an object that is not empty (R13.2), and `parsed` and `unparsed` are the signals that the step ends with. A read that fails ends the step with `CommandError` and the text of srd023-the-run R3.6, after the tool's name and `: `. The value has to be a text, which is read as JSON with white space around it. A value that is no text ends the step with `unparsed` and `selected output is <type>, want string`, with Go's name of the type (R11.2). A text that is no JSON ends it with `unparsed`, `malformed JSON: `, and the fault of R8.3; a fenced block is no JSON. A value that the schema does not accept ends it with `unparsed` and the text of R13.3. Otherwise it ends with `parsed` and the value as srd023-the-run R3.7 writes JSON. (air-apparent v0.20261203.0: as shown; `$.`, `$.a`, and `$from(emit)` gave `config source must be $.output or a $from(label).path selector`. The 34 tools of the applications read `$.output`, `$from(<step>).body.response`, and `$from(<step>).$`. agent-core's srd022 R7.4. Row D4.)

<!-- req: R13.2 -->
### R13.2

A schema is JSON Schema of draft 2020-12 with these keywords: `type`, a name or a list of names, `properties`, `required`, `items`, `additionalProperties`, `minLength`, `maxLength`, `pattern`, `const`, `enum`, `minimum`, `maximum`, `minItems`, `maxItems`, `contains`, `allOf`, `if`, and `then`, and `title` and `description`, which hold nothing to. Another keyword refuses the profile with its name, where air-apparent holds a value to all of draft 2020-12 and passes over `format`. So does a value that the draft does not allow, as a type that is none or a `minLength` of -1. A `pattern` is a regular expression as Go reads one, searched for anywhere in the text: `\d`, `\w`, `\s`, and `\b` hold to ASCII alone, `\d` the digits 0 to 9, `\w` those, the letters a to z and A to Z, and `_`, `\s` the tab, the newline, the form feed, the carriage return, and the space, and `\b` the border of such a word, while `.`, `\p{...}`, and a case-blind match are of Unicode. A pattern that Go cannot read, as a lookahead or a backreference, refuses the profile. A length counts characters, and 1.0 is an integer. (air-apparent v0.20261203.0: these are the keywords of the 34 schemas of the applications, with the type `[array, string, object]` in the four specialist editors of writing-manager and patterns such as `(?s)` and `\p{L}`; `ééé` passed a `maxLength` of 3; a lookahead was refused when the run started.)

<!-- req: R13.3 -->
### R13.3

The text of a value that the schema does not accept is lines. The first is `schema validation failed: jsonschema validation failed with 'urn:declarative-agents:<tool>#'`. Each fault has a line `- at '<place>': <fault>`, where the place is a JSON pointer into the value, `''` for the whole of it, and the faults that cause one of `allOf` or `contains` follow it, two spaces further in. A fault of `then` stands alone, with no line of `if`. The faults are `additional properties '<name>' not allowed`; `missing property '<name>'`, or `missing properties '<name>', '<name>'` in the order of `required`; `got <type>, want <type>`, with ` or ` between the names of a list, in the order `null`, `boolean`, `number`, `integer`, `string`, `array`, `object` whatever order the schema gives them; `'allOf' failed`; `no items match contains schema`; `value must be <value>` for `const` and for an `enum` of one value, and `value must be one of <value>, <value>` for an `enum` of more, a text written as `'x'`, a number as srd023-the-run R3.7 writes it, and null as `<nil>`, and `'const' failed` or `'enum' failed` where a value is an object or a list; `'<text>' does not match pattern '<pattern>'`, a `'` in either written `\'`; and `minLength: got <n>, want <m>`, and so `maxLength`, `minItems`, `maxItems`, `minimum`, and `maximum`. The faults at one place come in the order of the keywords in the schema, and those of the fields of an object in the order of their names, where air-apparent's order changes from run to run. (air-apparent v0.20261203.0: as shown, for a fault of each keyword; the faults of `/m`, `/z`, and `/a` came as `/m /z /a` in one run and `/z /a /m` in five; an `enum` of `x` and 1 gave `value must be one of 'x', 1`, of `x` alone `value must be 'x'`, of `x` and a list `'enum' failed`; a `const` of null gave `value must be <nil>`; the type `[object, array, string]` gave `want string or array or object`.)

<!-- field: non_goals -->
## Non-goals

- `load_corpus` and the other builtins of `corpus-read` and `corpus-critic`, which a command replaces (ep003-runs-sdlc-manager-words R1).
- The other builtins of agent-core, the other dialects of its providers, the response profiles beside `qwen` and `granite`, the modes of a read beside `raw` (R12.1), and the keywords of JSON Schema beside those of R13.2. No word and no agent that ep008-the-applications-run's part one runs uses them.
- Streaming, and running more than the first of the native calls of one reply.
- REST servers (R-REST-002), and `auth` of another type than `bearer` and `none`, the two that R5.5 states.
- Undo, receipts, and a compensation that runs, which no word and no agent of ep008-the-applications-run's part one needs (R5.12).

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

An exec tool does what R1 says.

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
- [R1.10](#r110)

<!-- field: tests -->
#### Tests

- core tests of the arguments and the input of a step, each case of R1.2 to R1.5 (R1.1 to R1.5)
- host tests with small shell scripts for each way a program can end (R1.6, R1.7, R1.9, R1.10)
- a host test inside and outside a git repository (R1.8)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The core decides a predicate and composes a text as R2 and R3 say.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)
- [R2.7](#r27)
- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)
- [R3.5](#r35)

<!-- field: tests -->
#### Tests

- core tests of each operator with each kind of operand, a missing one among them (R2.1 to R2.7)
- core tests of the slots, the values, and the fallbacks (R3.1 to R3.3)
- core tests of a `json` slot over each kind of value, a null, a value that cannot be read, and a fallback, of each spelling, of a slot that names no input, and of `$.` and `$.$` over an object and a text, with the texts that air-apparent composed (R3.4, R3.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

A child runs as a process of its own, and each way it can end reaches the parent as R4 says.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R4.5](#r45)
- [R4.6](#r46)

<!-- field: tests -->
#### Tests

- command tests with a small parent and a child that succeeds, fails, cannot start, and runs too long (R4.1 to R4.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

A REST operation sends what agent-kernel sends and answers as R5 says.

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
- [R5.9](#r59)
- [R5.10](#r510)
- [R5.11](#r511)
- [R5.12](#r512)

<!-- field: tests -->
#### Tests

- a test that sends each operation of .sprint-weaver/units/github.yaml from both programs to a local server and compares the requests (R5.1 to R5.4)
- host tests against a local server for the credential, the policy, the redirects, each kind of answer, and the limits (R5.5 to R5.12)
- a test that holds the core and the program to a record of air-apparent's runs over the applications' own operations, with auth `none`, the parameters from the previous result and from the explicit input, `minimum` and `maximum`, and a compensation, and core tests of each refusal (R5.2, R5.4, R5.5, R5.12)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

An issue in mesh-intelligence/loom-specification holds the list of R6.

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)

<!-- field: tests -->
#### Tests

- owner review (R6.1, R6.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

A run asks a model with the request that R7 states, and reads its reply as R7 and R8 say.

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)
- [R7.4](#r74)
- [R7.5](#r75)
- [R7.6](#r76)
- [R7.7](#r77)
- [R7.8](#r78)
- [R7.9](#r79)
- [R7.10](#r710)
- [R7.11](#r711)
- [R7.12](#r712)
- [R7.13](#r713)
- [R7.14](#r714)
- [R8.1](#r81)
- [R8.2](#r82)
- [R8.3](#r83)
- [R8.4](#r84)
- [R8.5](#r85)
- [R8.6](#r86)
- [R9.1](#r91)
- [R9.2](#r92)
- [R9.3](#r93)
- [R9.4](#r94)

<!-- field: tests -->
#### Tests

- core tests of the request of each turn, of the manifest for each form of an input type, and of the cap (R7.1 to R7.4)
- core tests of each reply and of each refusal, with the replies that agent-kernel was given (R7.5, R7.6, R8.1 to R8.6, R9.1 to R9.4)
- core tests of a dialect that native calls cannot be made with, and of each odd form of a call (R7.8, R7.10, R8.2)
- command tests of a word with a model against a stand-in for the provider, with a native call, a call in a text, both, two calls, and an empty reply, with other dialects and settings in one conversation, and with `native_tools` off, on caramel-oxide and on agent-kernel where there is one that has them (R7.8 to R7.11, R8.2)
- host tests against a local server for the limits, the redirects, the proxy, and each way that a provider does not answer (R7.6, R7.7)
- core tests of the system message under granite, of `answer_only` with and without tools, and of `user_prompt_from` with each form, a read that fails, and a form that is refused, against the requests that air-apparent sent to a stub (R7.4, R7.12, R7.13)
- core tests of `llm_timeout` beside `max_time` and alone, and of each refusal, and a command test against a stand-in for the provider that answers late, on caramel-oxide and on air-apparent where it is installed (R7.14)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

The four file tools do what R10 says.

<!-- field: traces -->
#### Traces

- [R10.1](#r101)
- [R10.2](#r102)
- [R10.3](#r103)
- [R10.4](#r104)
- [R10.5](#r105)
- [R10.6](#r106)
- [R10.7](#r107)

<!-- field: tests -->
#### Tests

- core tests of the texts, the lines, the ranges, and the refusals of each tool (R10.1, R10.3, R10.4, R10.6, R10.7)
- host tests with a path that leaves the workspace in each way, and with a workspace that is a link and one that is relative (R10.2, R10.3)
- the cases that agent-kernel was given, with its outputs and files, on caramel-oxide, and on agent-kernel where it is named as the engine, the three departures aside (R10.1 to R10.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC8 -->
### AC8

The four data words do what R11 to R13 say.

<!-- field: traces -->
#### Traces

- [R11.1](#r111)
- [R11.2](#r112)
- [R12.1](#r121)
- [R12.2](#r122)
- [R12.3](#r123)
- [R12.4](#r124)
- [R13.1](#r131)
- [R13.2](#r132)
- [R13.3](#r133)

<!-- field: tests -->
#### Tests

- core tests of each vector, each failure, and each refusal of `normalize_vector` (R11.1, R11.2)
- host tests of a list and a read over a temporary corpus, with a path that leaves it in each way, a link out of it, each denial in its order, the size limit, and a binary file (R12.1 to R12.4)
- core tests of each form of `source`, each keyword with a value that passes and one that fails, each refusal of a schema, and several faults in their order (R13.1 to R13.3)
- a test that holds every `pattern` of the applications' 34 schemas, with texts that match it and texts that do not, among them digits, letters, and space of Unicode beyond ASCII, to the same answers on caramel-oxide and on air-apparent run as a black box (R13.2)
- command tests of machines without a model over these cases, on caramel-oxide and on air-apparent where it is installed, with the outputs and signals set side by side, save the departures that R12 and R13 name (R11 to R13)

<!-- field: applicability -->
#### Applicability

local
