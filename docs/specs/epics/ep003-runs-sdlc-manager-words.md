---
id: ep003-runs-sdlc-manager-words
title: "caramel-oxide runs sdlc-manager's words"
status: agreed
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- horizon: 2026-W49..2026-W51
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/initiatives/in004-loom-2-rust.md
- architecture:
  1. check
  1. engine
  1. host
  1. cli

<!-- field: problem -->
## Problem

sdlc-manager is a set of Loom 2.0 declarations, and the Go binary `agent-kernel` runs them. caramel-oxide is to run them in its place (in004-loom-2-rust R3). Today caramel-oxide has a checker and nothing that runs a machine: the engine and the host of docs/ARCHITECTURE.md are not built.

A tool runs as Loom 2.0 declares it: as a process, a predicate, a child run, or an HTTP request. The workflow runner of decision 13 is the binary's other role and has no part here.

These facts were measured on 2026-12-03 over sdlc-manager/v0.20261203.1, the release vendored in .sdlc-manager. It has 84 words, each a profile with one machine. 75 of them use no model.

**How far each kind of tool gets.** A word can start other words, so the table counts a word only when the words it starts can run too. 53 words start others from inside a shell script, by the name `agent-kernel` on the `PATH`.

| with | model-free words that can run |
| --- | --- |
| `exec` | 3 |
| and a corpus reader | 26 |
| and `value_predicate` | 40 |
| and `self_invoke` and `compose` | 41 |
| and a corpus critic | 44 |
| and `rest_client_invoke` | 75 |

**The corpus reader is in the Go engine.** 53 of the 75 words reach the word `corpus-read`. It reads a Markdown document through the builtin `read_resource`, and the parser behind it is a library inside air-apparent. Five words, `check` and `merge` among them, reach `corpus-critic`, which uses six more builtins that only the Go engine has: `load_corpus`, `validate_specs`, `format_report`, and three that reduce scan results. The program's engine holds no corpus reader (tpm's srd070-loom-engine R3.3), so both words have to run a command in their place. Without that command, 20 of the 75 words can run on caramel-oxide at most.

**The checker does not accept every word yet.** `agent-kernel --validate-config` accepts all 84. `caramel check` accepts 34, gives findings on 34, and cannot resolve a reference of the other 16. There are five causes:

- A profile's `packages` and a reference such as `agent-core-tools:builtin/done.yaml` are not resolved. Loom 2.0 states packages for an application only.
- A machine template, which another machine composes, is judged as a machine of its own. It has no `name`, and a label in it is a parameter (R-MACH-001, R-MACH-011).
- A REST definition that only expands a fragment is judged before the expansion (R-REST-001).
- A tool fragment is judged before its parameters are bound (R-TOOL-001, R-TOOL-007), and the tool it makes is not found (R-PROF-007).
- One unit names a type that no unit it imports declares (R-TOOL-001).

**Loom 2.0 does not state all that sdlc-manager needs from an engine.** It states the machine, the loop, exec tools, REST clients, and exit status. It does not state the command's flags, the report, or the builtins `value_predicate`, `compose`, and `self_invoke`. sdlc-manager depends on what `agent-kernel` does there.

**sdlc-manager's own test suite is most of a gate.** Its magefiles hold 347 Go tests, which name every word, and a stand-in for GitHub. In its installed mode it runs the `agent-kernel` that comes first on the `PATH` (its magefiles/kernel.go). To name a word is not to start it. The comparison ran the suite for the first time on 2026-12-03 (mesh-intelligence/caramel-oxide#202), and the tests that run offline started 50 of the 75 model-free words. Of the other 25, 17 are started only by targets that need the real GitHub, and eight only by tests that need the Go engine's source to make their corpus. With `--otel-log-file`, `agent-kernel` writes each transition of a run into a file, which was tried on one word.

The epic builds on ft002-the-scripted-run, ft003-the-first-real-tool, and ft004-the-declared-wire, in the part these words need. The features stay open and close on their own criteria. The specifications of 2025 and early 2026 stay as the record, and st020-the-run-spec says for each whether the run follows it:

| SRD | the run |
| --- | --- |
| srd001-machine-core, srd013-data-flow | keeps the intent; Loom 2.0's statements decide the detail (srd023-the-run R3, R4) |
| srd003-async-dispatcher | keeps the recorded step; the effect exchange of decision 1 replaces a task for each tool (srd023-the-run R7) |
| srd002-tool-contract | replaced by srd024-the-tool-kinds and srd023-the-run, undo and receipts aside, which no model-free word needs |
| srd004-exec-tool, srd014-boundary-tool, srd017-declarative-rest-tools | replaced by srd024-the-tool-kinds |
| srd010-engine | replaced by the check component and its gate (srd018-the-verdict), and for the run by srd023-the-run |
| srd011-registry, srd012-validator | replaced already, by the check component and its gate (srd018-the-verdict) |
| srd005-otel-trace-instrumentation, srd006-file-tools, srd007-scoped-toolsets, srd008-outcome-classifier, srd009-checkpoint-port, srd015-state-persistence, srd016-parallel-machines | not needed by a model-free word |

<!-- field: goals -->
## Goals

- G1: The program `caramel-oxide` runs every model-free word of an sdlc-manager release with the transitions, the report, and the exit status that `agent-kernel` gives.
- G2: What differs between the two engines is found by a run and not by reading, and each difference is settled in writing.
- G3: The engine holds no corpus reader, and the program keeps one parser of the corpus format.

<!-- req: R1 -->
## R1 - The corpus reader is a command

<!-- req: R1.1 -->
### R1.1

air-apparent releases a command that holds the Go engine's corpus reader and corpus critic. It reads one document into its tree, as `read_resource` does, and it gives the critic's report, as `corpus-critic` does. It is built from the library the Go engine has today, so the program keeps one parser. mesh-intelligence/air-apparent#1041 asks for it.

<!-- req: R1.2 -->
### R1.2

sdlc-manager's `corpus-read` and `corpus-critic` run that command with `exec`, on either engine. mesh-intelligence/sdlc-manager#414 asks for it. Until a release has both, the gate lists the words that reach them as not yet run.

<!-- req: R2 -->
## R2 - The run is specified before it is built

<!-- req: R2.1 -->
### R2.1

The specification states the command, the loop, how values move between steps, the report, and each kind of tool the model-free words use. Where Loom 2.0 states a thing, the statement decides. Where it does not, what `agent-kernel` does when it is run decides, since sdlc-manager depends on it, and each such place is listed for loom-specification (st020-the-run-spec).

<!-- req: R2.2 -->
### R2.2

A session that implements this epic may read sdlc-manager's repository and run `agent-kernel`, and it still does not read the Go engine's source. AGENTS.md says so (st020-the-run-spec).

<!-- req: R3 -->
## R3 - The checker accepts every word

<!-- req: R3.1 -->
### R3.1

`caramel check` accepts every word of the release or gives a finding that a Loom statement supports. Each of the five causes is settled as a fault in the checker, in sdlc-manager's declarations, or in Loom 2.0 (st021-every-word-passes-the-check).

<!-- req: R4 -->
## R4 - The engine and its tools

<!-- req: R4.1 -->
### R4.1

The engine runs a checked machine as an effect exchange and records each transition (st022-the-engine-loop).

<!-- req: R4.2 -->
### R4.2

`caramel-oxide --profile --core-root --directory --request` runs a word of exec tools and prints its report (st023-the-first-words-run; in004 R3.1).

<!-- req: R4.3 -->
### R4.3

`value_predicate`, `compose`, and `self_invoke` run (st025-predicates-and-children).

<!-- req: R4.4 -->
### R4.4

`rest_client_invoke` runs over a REST definition (st026-the-rest-client).

<!-- req: R5 -->
## R5 - The gate of the switch

<!-- req: R5.1 -->
### R5.1

sdlc-manager's suite runs twice, once on each engine, and a report says for each word whether the transitions, the report, and the exit status are the same, differ, or were not run (st024-two-engines-compared).

<!-- req: R5.2 -->
### R5.2

The report shows no model-free word that differs and none that was not run (st027-every-model-free-word; in004 R3.2).

<!-- req: R5.3 -->
### R5.3

sdlc-manager's suite starts every model-free word of a release in a test that runs offline: with no credential, no network but the suite's stand-in, and no source of the Go engine (st028-every-word-starts-offline). The tests are sdlc-manager's, and that story names its issues.

<!-- req: R6 -->
## R6 - The plan

<!-- req: R6.1 -->
### R6.1

The stories st020 to st028 are 39 points, all in the sprint that ends on 2026-12-08. st020 and st021 start side by side, and so does the work of R1 in the other two repositories. Then come st022 and st023. st024, st025, and st026 can run side by side after that. st028 is work in sdlc-manager and runs beside all of them. st027 closes the gate.

<!-- req: R6.2 -->
### R6.2

The first risk is R1, because it needs a release of air-apparent and then one of sdlc-manager, and the sprint gets 20 of the 75 words without it. Its two issues start on the first day. If the week runs short, st026-the-rest-client is cut first, which leaves 44 of the 75 words. Then st025-predicates-and-children is cut. The comparison of the engines, st024, is never cut. The second risk is R5.3, because the comparison runs the suite of the release that is installed, so the tests have to be in a release of sdlc-manager too. A word whose test misses that release is listed as not yet run, and the gate stays open for it. A word that needs a cut tool is listed as not yet run. The sprint then delivers in004 R3.1 and a part of R3.2, and the sprint review says which part.

<!-- req: R6.3 -->
### R6.3

The nine words with a model come after this epic, with the model's replies replayed, due 2026-12-15 (in004 R3.2). They need `invoke_llm`, `parse_response`, `report_parse_error`, `reset_history`, `nudge_reread`, and `done`, and the file tools `read`, `write`, `edit`, `find`, and `list_files`. This epic first put tpm as the canary after them. On 2026-12-03 the owner chose the canary first, since daily work in tpm starts almost no word with a model, and ep004-tpm-runs-on-caramel-oxide plans it. Its record ends with the owner's choice between the words with a model and the roll (ep004 R4.2, in004 R3.4). The stories of the words with a model are drafted at the Sprint Planning after that choice.

<!-- field: non_goals -->
## Non-goals

- A tool or a word as a workflow document, and any use of ows-rs.
- The application and population families of Loom 2.0, which in004 leaves out.
- The words with a model, which the next sprint takes.
- Changing a declaration of sdlc-manager only so that caramel-oxide accepts it. A change there needs a Loom statement that the declaration breaks, or R1.2.
- The program's differential suite (in020 R5), which compares the engines over shared definitions and not over sdlc-manager's words.
- A second parser of the corpus format, in Rust. The command of R1 can be rewritten later, and no word would change.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

One command outside the engine gives what `corpus-read` and `corpus-critic` give today, and a release of sdlc-manager runs it.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- a comparison of both words' reports over this repository's corpus, before and after the change (R1.1, R1.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

The specification of the run is merged, and AGENTS.md says what a session of this epic may read.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)

<!-- field: tests -->
#### Tests

- agent-kernel --profile .sdlc-manager/agents/check/profile.yaml (R2.1)
- owner review (R2.1, R2.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

`caramel check` over every profile of the release gives no finding that is not settled in writing.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)

<!-- field: tests -->
#### Tests

- a test that checks every profile under .sdlc-manager/agents (R3.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

The comparison over an sdlc-manager release reports every model-free word as the same on both engines, and none as different or not run.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)
- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R6.1](#r61)
- [R6.2](#r62)

<!-- field: tests -->
#### Tests

- the comparison over sdlc-manager's suite (R4.1, R4.2, R4.3, R4.4, R5.1, R5.2, R5.3, R6.1, R6.2)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

The stories of the words with a model are drafted at the Sprint Planning after the owner's choice of ep004-tpm-runs-on-caramel-oxide R4.2.

<!-- field: traces -->
#### Traces

- [R6.3](#r63)

<!-- field: tests -->
#### Tests

- the backlog-check profile over those stories (R6.3)

<!-- field: applicability -->
#### Applicability

local
