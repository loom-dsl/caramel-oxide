---
id: srd018-the-verdict
title: "The verdict: the contract of caramel check"
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: problem -->
## Problem

ft001-the-verdict slices the Loom 2.0 pipeline through syntax, model, check, and cli, and no document in this corpus states the tool those components make. We state it here, for st004-the-verdict-spec: what `caramel check` loads, what a finding carries, how a run's findings are written for a reader and for a program, how the run exits, what the core may depend on, and which statements the slice covers. Each requirement cites the design decision of docs/ARCHITECTURE.yaml it leans on.

The checks' meaning is not this SRD's to state. The specification of what is checked is mesh-intelligence/loom-specification at the release tag loom-specification/v2.0.0 (commit 00d15d1), frozen on 2026-11-26: the statements of v2.0/language.yaml and the fixtures under v2.0/fixtures/. At that tag language.yaml holds 92 statements, 8 of them retired. Of the 84 active statements, 46 bind the specification and 23 the processor; these 69 are the statically checkable ones this slice covers, and the 11 runtime and 4 population statements wait for the engine. 51 of the 69 carry fixtures and 18 carry none.

Where the specification at the tag leaves a question about the tool open, such as how a set of documents is gathered, what form a node path takes, or what a span's columns count, we settle it here for caramel-oxide and name it as a gap for loom-specification. Nothing is read from the Go engine or its tests (AGENTS.md, Clean room).

<!-- field: goals -->
## Goals

- G1: An implementer can state, from this SRD and loom-specification at loom-specification/v2.0.0 alone, what `caramel check` does on a passing set, on a failing set, and on a set it cannot load.
- G2: The terminal, the fixture harness, the results file, the differential suite's adapter, and the wasm32 build all read one finding data structure.
- G3: The slice's coverage of Loom 2.0.0's static statements is stated exactly, and every statement the specification gives no fixture is named as a gap.

<!-- req: R1 -->
## R1 - Loading a declaration set

<!-- req: R1.1 -->
### R1.1

`caramel check [--format text|json] [--library <name>=<path>]... [--core-root <dir>] <path>...` checks one declaration set. Each path names a file or a directory, and at least one path is required. A named file is an entry document whatever its name. A named directory contributes as entry documents every regular file beneath it, at any depth, whose name ends in `.yaml` or `.yml`, passing over files and directories whose names begin with a dot. The documents an invocation's paths reach form one set, and checking two sets takes two invocations. The CLI does the reading and the core decides what is read (decision 1).

<!-- req: R1.2 -->
### R1.2

The set holds its entry documents and every document their references reach, transitively, at the positions R-INTRO-004 lists, among them an application-profile service's source (R-APP-001), the machine an agent-profile names (R-PROF-001), each `compose` template (R-MODEL-004), the selections and declaration units a profile lists (R-PROF-007), and each import (R-TOOL-005) and fragment (R-MODEL-002). A directory a profile names under `tool_config_dirs` or `rest_config_dirs` contributes its files as a named directory does in R1.1. An entry document is held to the kind it declares, and a reached document also to the kinds its position accepts (R-INTRO-004). A document belongs to the set once, however many references reach it, so a statement about one document yields its findings once; a statement about a closure is checked for each profile in the set whose closure it binds (decisions 2 and 6).

<!-- req: R1.3 -->
### R1.3

A reference resolves as R-PROF-007, R-PROF-008, and R-TOOL-005 state. A relative path resolves against the directory of the file that holds it, an absolute path stands as written, and a path under `/opt/<name>/` resolves against the directory of library root `<name>`, which a profile in the closure declares under `libraries` relative to its own file and `--library <name>=<path>` overrides for the run. Resolution is lexical: the core joins the path, removes `.` and `..` steps, writes `/` between steps, and consults no file system, so a reference resolves to the same path on every host. A named path keeps the form it was given in, normalized the same way. The resolved path is the document's identity in the set and the file its findings name. A reference the statements refuse, an import by any other absolute path (R-TOOL-005) or under a root no profile declares (R-PROF-008), is a finding of that statement and is not followed. caramel-oxide ships no standard library, so a path under `/opt/agent-core/` resolves only when `--core-root <dir>` names the directory of one, or `--library agent-core=<path>`, which wins over it. A path of the form `<package>:<path>` names a file of a package that a profile of the set lists under `packages`. The package `agent-core-tools` is the `tools` directory of the core root, and the command line names no other. Loom 2.0.0 states packages for an application alone (R-APP-019, mesh-intelligence/loom-specification#85), so this form is the one `agent-kernel` takes when it runs (decisions 1 and 4).

<!-- req: R1.4 -->
### R1.4

The core reads no file. It takes each document as its path and its text, resolves every reference the document makes, and returns what it still needs, each a file to read or a directory to list. Its caller reads or lists each one and hands back the text, the listing, or the fact that it could not, and the exchange ends when nothing is outstanding. The CLI is that caller natively, the fixture harness is one in tests, and a wasm32 host supplies text it already holds. A caller gives the core the library roots and the core root of R1.3 as paths, and the core resolves against them without reading them. This is decision 1's effect exchange applied to loading, and decision 4 keeps the file system out of the core's manifest.

<!-- req: R1.5 -->
### R1.5

A named path that does not exist or cannot be read, and a named directory that cannot be listed, is an I/O error. A reference whose resolved path cannot be read or listed is an unresolved reference, as is one to a package that no profile of the set lists, or to a package or a standard library that the command line places nowhere. It is not a finding, because no statement at the tag requires a referenced file to exist and the fixtures at the tag name files the fixture tree lacks: fixtures/specification/document-kind/valid.yaml names a machine.yaml and a tools.yaml beside it, and neither is there. The run reports each unresolved reference with the referring file, the span and node path of the reference, and the resolved path or the name that leads nowhere, and checks the rest of the set. A statement that needs a missing document yields no finding over the closure that lacks it; every other statement is checked as usual (decisions 1 and 6).

<!-- req: R1.6 -->
### R1.6

Text that does not parse as one YAML document, a syntax error or a stream of more than one document, breaches R-INTRO-001. Its finding's span starts and ends where the parser stopped or where the second document begins, and its node path is empty. saphyr does the parsing, and the syntax component turns its errors into this finding (decision 2).

<!-- req: R1.7 -->
### R1.7

A machine with `compose` entries is checked as composition makes it (R-MODEL-005), and a declaration unit or a rest-definition with `expand` entries as expansion makes it (R-MODEL-002), each parameter bound to its argument or its default (R-MACH-008). A machine a profile names is checked with its parameters at their defaults. A template or a fragment is also checked on its own with its parameters open, and then yields only what is wrong whatever they are bound to. A finding that both readings yield is reported once. Where Loom 2.0.0 does not say how a template or a fragment joins what uses it, the core does what `agent-kernel` does when it runs, and the module that joins it lists each such point (decisions 2 and 6).

<!-- req: R2 -->
## R2 - The finding

<!-- req: R2.1 -->
### R2.1

A finding is data, made by the model's refusals and by check, and consumed unchanged by the CLI's renderer, the fixture harness, the results file writer, the differential suite's adapter, and the wasm32 build's caller. No component below the CLI formats text for a terminal. A finding carries four fields, in this order of authority: the statement id it enforces, the source span it points at, the node path within the document to the node it concerns, and a message (decision 6).

<!-- req: R2.2 -->
### R2.2

The statement id is exactly one id of an active Loom 2.0.0 statement whose target is specification or processor (R6.1). A finding never cites a retired statement, a runtime or population statement, or an id language.yaml does not hold. All 69 static statements are MUST or MUST NOT, so a finding is always a breach and carries no severity. The model refuses only what a statement refuses: a form no statement refuses maps into the model and draws no finding, and a refusal with no statement behind it is a specification gap to file, not a finding (decisions 2 and 6).

<!-- req: R2.3 -->
### R2.3

The source span names the file, the resolved path of R1.3, and the start and end of the node in it, each a line and a column. Lines and columns count from 1, a column counts Unicode scalar values from the start of its line, and the end is the position just after the node's last character. The span is the one the syntax component recorded for the node and the model kept with the field (decision 2).

<!-- req: R2.4 -->
### R2.4

The node path is the sequence of steps from the document's root to the node the finding concerns. A mapping step is the keyname as its scalar text, a sequence step is the item's index counting from 0, and the root's path is empty. A finding about a missing keyname names the mapping that lacks it; a finding about a keyname itself spans the keyname and names the value it holds. A finding over composed or expanded structure (R-MODEL-005, R-MODEL-002) names the file and the node where that structure was written, not a position in the composed result. The node path is what ft001-the-verdict R1.4's differential adapter reads to compare caramel-oxide's findings with air-apparent's (decisions 2 and 6).

<!-- req: R2.5 -->
### R2.5

The message is English for a reader. It says what is wrong and names what the statement says to name, such as the file, the declared kind, and the expected kinds R-INTRO-004 asks for. Consumers identify a finding by its statement id, span, and node path, never by its message (decision 6).

<!-- req: R2.6 -->
### R2.6

A run yields every finding of the set, not the first. Each statement is checked over every document and closure it binds, and a finding equal in every field to another is reported once. A finding over a machine's graph, an unreachable state or a cycle, names the state or transition where the document declares it, because the searches run over the model's own state names and spans (decisions 5 and 6).

<!-- req: R3 -->
## R3 - Writing a run's findings

<!-- req: R3.1 -->
### R3.1

By default, and with `--format text`, the CLI renders each finding for a terminal with miette: its statement id, its file, line, and column, its message, and the source lines of its span. The text form adds nothing the finding does not carry, and its layout is not a contract (decision 6).

<!-- req: R3.2 -->
### R3.2

With `--format json` the CLI writes the findings to standard output as JSON Lines in UTF-8, one JSON object per finding on its own line, and writes nothing else there. Each object holds these fields, in this order: `statement`, the id; `file`; `start` and `end`, each an object holding `line` and `column`; `node`, a JSON array whose items are strings for keynames and non-negative integers for indices; and `message`. A run with no finding writes nothing to standard output. This is the machine-readable form of ft001-the-verdict R1.4, and the wasm32 build returns the same records as data (decision 6).

<!-- req: R3.3 -->
### R3.3

Findings come out in one stable order in both forms: by file in byte order of the path, then by start line, start column, end line, and end column, then by statement id in byte order, then by node path step by step, with an index before a keyname, indices by value, keynames in byte order, and a path before any longer path it begins, and last by message. The same set yields byte-identical output on every run and every host; no order depends on hash iteration or on the order the checks ran in (decision 6).

<!-- req: R3.4 -->
### R3.4

Usage errors, I/O errors, and unresolved references go to standard error as text in both formats, each naming the argument or path at fault. Standard output carries findings only (decision 1).

<!-- req: R4 -->
## R4 - Exit status

<!-- req: R4.1 -->
### R4.1

`caramel check` exits 0 when the set loaded completely and yielded no finding (decision 6).

<!-- req: R4.2 -->
### R4.2

It exits 1 when the set yielded at least one finding and no usage or I/O error occurred (decision 6).

<!-- req: R4.3 -->
### R4.3

It exits 2 on a usage error, such as no path, an unknown flag, an unknown `--format`, or a `--library` argument not of the form `<name>=<path>`, and on an I/O error, such as a named path that cannot be read, a directory that cannot be listed, an unresolved reference (R1.5), or standard output that cannot be written. The run still writes the findings it reached, and 2 takes precedence over 1, so the exit status tells a failing set apart from a check that could not finish. clap's own usage-error status is 2, and the CLI keeps it. The core decides none of this (decision 1).

<!-- req: R5 -->
## R5 - The core and the gate

<!-- req: R5.1 -->
### R5.1

The syntax, model, and check components live in the core crate, caramel-oxide, which performs no I/O. It opens no file, lists no directory, and reads no environment variable, clock, or process state, and its manifest names no tokio, reqwest, or file-system crate, so Cargo rather than review keeps I/O out of it (decisions 1 and 4).

<!-- req: R5.2 -->
### R5.2

The core builds for wasm32-unknown-unknown, with the loading exchange of R1.4 and check callable from that build and returning findings as the data R2 states, which the loom-dsl site's live checker consumes. A JavaScript binding is the site's, not the core's (decisions 1 and 4).

<!-- req: R5.3 -->
### R5.3

check consumes the loaded set and returns either its findings or a Checked value of it, never both. A set with any finding, or with any unresolved reference, yields no Checked value. Checked values, `Checked<Machine>` among them, have no constructor outside check, and the engine's constructors accept nothing else, so running an unchecked machine does not compile. A Checked set offers for each agent-profile in it what the engine runs, as Checked values: the machine composed, the tools it selects expanded, the types they name, and its rest-definitions expanded, with every parameter bound (R1.7) and every field a declaration carries, so the engine reads no document again (decision 3).

<!-- req: R5.4 -->
### R5.4

Each static statement is a pure function over the model, so the same set yields the same findings natively and on wasm32. The graph questions, reachability, orphan states, and cycles, are searches written against the model's own state names and spans, with no graph crate (decision 5).

<!-- req: R6 -->
## R6 - Coverage

<!-- req: R6.1 -->
### R6.1

The slice covers the 69 static statements of Loom 2.0.0: the active statements of v2.0/language.yaml at loom-specification/v2.0.0, active meaning they carry no `status: retired`, whose target is specification (46) or processor (23). The 8 retired statements, and the 11 runtime and 4 population statements, are outside it (decisions 3 and 6).

<!-- req: R6.2 -->
### R6.2

51 of the 69 carry `assertion: fixture` acceptance entries, 45 binding the specification and 6 the processor: R-INTRO-001, R-INTRO-003, R-INTRO-005, R-MODEL-001, R-APP-001, R-APP-002, R-APP-003, R-APP-004, R-APP-005, R-APP-007, R-APP-008, R-APP-010, R-APP-011, R-APP-015, R-APP-016, R-APP-017, R-PROF-001, R-PROF-005, R-MACH-001, R-MACH-004, R-MACH-008, R-MACH-011, R-MACH-012, R-MACH-013, R-MACH-014, R-MACH-015, R-MACH-016, R-MACH-018, R-MACH-019, R-MACH-020, R-MACH-021, R-MACH-022, R-MACH-024, R-MACH-025, R-TOOL-001, R-TOOL-002, R-TOOL-004, R-TOOL-005, R-TOOL-006, R-PROF-007, R-PROF-008, R-TOOL-007, R-TOOL-008, R-TOOL-009, R-TOOL-011, R-REST-001, R-REST-002, R-MODEL-007, R-MODEL-002, R-MODEL-004, and R-MODEL-005, of which R-MACH-013, R-MACH-015, R-TOOL-008, R-TOOL-009, R-TOOL-011, and R-MODEL-005 bind the processor. Their entries name 203 fixture files, 60 with verdict valid and 143 with verdict invalid. The conformance run loads each fixture as the entry of its own set and checks it. A valid fixture passes when its set yields no finding citing its statement, an invalid fixture passes when its set yields at least one finding citing its statement, and a statement passes when every fixture it names passes. We read the verdict against the owning statement's findings, not the whole set's, because the fixtures at the tag cannot all hold under a whole-set reading of R-CONF-001: root-mapping/valid.yaml, valid for R-INTRO-001, declares no `kind`, which R-INTRO-003's missing-kind.yaml holds invalid. A fixture's `check` name is not read, since language.yaml does not define it, and an unresolved reference in a fixture's set is reported for st005-the-fixture-sweep-spec to file (decision 6).

<!-- req: R6.3 -->
### R6.3

18 of the 69 carry no fixture, 1 binding the specification, R-MACH-007, and 17 the processor: R-INTRO-002, R-INTRO-004, R-APP-012, R-APP-018, R-APP-019, R-PROF-004, R-PROF-006, R-MACH-003, R-MACH-005, R-MACH-006, R-MACH-009, R-MACH-010, R-TOOL-003, R-PROF-009, R-TOOL-010, R-CONF-001, and R-MODEL-006. Their evidence at the tag is Go tests, `rig` and `go_test` entries, and for R-MACH-007 also a `pending` entry; the clean room forbids reading those tests. Each of the 18 is a specification gap, named and not skipped: the conformance run claims no verdict for it and reports it as pending in the specification, and st005-the-fixture-sweep-spec files each with loom-specification. check implements one of them where the statement's text alone decides its findings, and those findings cite it (decisions 3 and 6). The first is R-MACH-009, a selector that nothing can have published (srd023-the-run R2.5 says how it is read). It has no fixture still, so the conformance run reports it as pending in the specification as before.

<!-- req: R6.4 -->
### R6.4

The conformance run writes the results file from the same findings, in loom-specification's results format, its st005-the-results-format. That story is to_be_agreed at the tag and ships no schema or validator there, so until it does the file follows its R1.1: the specification release, 2.0.0 at loom-specification/v2.0.0; the engine and its release; and for each active statement a verdict, pass, fail, not implemented, or pending in the specification, with the fixtures behind it. Each of the 51 takes pass or fail by R6.2, or not implemented while check has no function for it; each of the 18 takes pending in the specification; and the 11 runtime and 4 population statements take not implemented until the engine's features bring them (decision 6).

<!-- req: R7 -->
## R7 - How loading grows

<!-- req: R7.1 -->
### R7.1

Loading and checking a set grows about in proportion to the number of its states and transitions. The checker builds one index of the set before any check runs (ARCHITECTURE decision 5), and no check searches every transition again for each state or transition it looks at. (caramel-oxide#298: on 2026-12-04 a generated chain of 1,000 states loaded with the release build in about 364 ms, and one of 5,000 states in about 9 s, 25 times the time for 5 times the states.)

It does so for a machine whose roads branch and meet again as for a chain, also where a read names a signal that the newest step to publish its label does not end with. No check keeps or works out again, at each place where roads meet or for each read, what every step before it published. (caramel-oxide#377: on 2026-12-06 taste-test's `branch`, whose roads part and meet at each of its N decisions, loaded in 4.5 s and 4.1 GB at N = 2,560, with time and memory growing as N², nearly all of it in the check of R-MACH-009.)

<!-- req: R7.2 -->
### R7.2

What loading keeps grows in proportion to the number of states and transitions too: the bytes a state stay about the same as the machine grows, and loading holds no second copy of the machine. A part of the declarations that few transitions or few nodes of the text have takes no room in those that lack it. (caramel-oxide#373: on 2026-12-06 a chain loaded with `--validate-config` kept about 37.5 KB a state, 3.0 GB at 81,920 states, most of it room for parts that the chain's transitions do not have and a second copy of the machine.)

<!-- field: non_goals -->
## Non-goals

- What each statement checks. The statements and fixtures of loom-specification at loom-specification/v2.0.0 specify it, and this SRD states only the tool around them.
- Running a machine and the runtime and population statements, which ft002-the-scripted-run and the features after it bring.
- The results file's schema and validator, which loom-specification's st005-the-results-format defines.
- Running the comparison with air-apparent, which the differential suite does once in020 R5.3 creates it.
- The terminal layout of a finding beyond the fields it carries, which miette renders.
- A JavaScript binding for the loom-dsl site's checker, which loom-specification's st006-the-loom-dsl-site brings.
- Filing the specification gaps, which st005-the-fixture-sweep-spec does.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

`caramel check` over files, directories, and both together loads the set R1 states: it follows references by the resolution rules, loads a document reached twice once, reports an unresolved reference without a finding, refuses unparsable text with an R-INTRO-001 finding, and judges a template and a fragment where they are used, while the core reads no file.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)

<!-- field: tests -->
#### Tests

- CLI tests over named files, a directory, a closure reached through references, a library root, a --library override, and a package and a standard library under --core-root (R1.1, R1.2, R1.3)
- core tests driving the loading exchange from text held in memory (R1.4)
- CLI tests over a missing named path, an unresolved reference, and a package the command line places nowhere (R1.5)
- negative-input tests over a YAML syntax error and a two-document stream (R1.6)
- core tests over composed machines and expanded units and rest-definitions, and a test that every profile vendored under .sprint-weaver/agents passes (R1.7)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

Every finding over the fixtures and over a generated declaration set cites one static statement, carries its span and node path, and points composed structure at the file it was written in, and a set with several faults yields all of them.

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)
- [R2.6](#r26)

<!-- field: tests -->
#### Tests

- negative-input tests asserting the statement id, span, and node path of each finding (R2.1, R2.3, R2.4)
- a property test that every finding cites one of the 69 static statements (R2.2)
- a test over a composed machine whose finding names the template's file (R2.4)
- snapshot tests of the findings, messages included, over the fixtures (R2.5)
- a test over a set with several faults asserting each is reported once (R2.6)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC3 -->
### AC3

On the specification's fixtures and on a declaration set no fixture covers, `caramel check --format json` writes one JSON object per finding with the fields R3.2 lists, in the order R3.3 states, byte-identical across runs, and nothing but findings on standard output.

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- field: tests -->
#### Tests

- snapshot tests of the machine-readable findings over the fixtures and a generated declaration set (R3.2, R3.3)
- a test running one set twice and comparing the output bytes (R3.3)
- CLI tests asserting the text form's fields and that errors go to standard error (R3.1, R3.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC4 -->
### AC4

`caramel check` exits 0 on a passing set, 1 on a failing set, and 2 on a usage error, a missing path, and a failing set with an unresolved reference.

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)

<!-- field: tests -->
#### Tests

- CLI tests over a passing set, a failing set, a usage error, a missing path, and a failing set with an unresolved reference (R4.1, R4.2, R4.3)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC5 -->
### AC5

The core builds for wasm32-unknown-unknown with no I/O dependency, a wasm32 call of the checker returns findings, and only a set with no finding and no unresolved reference yields a Checked value.

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- field: tests -->
#### Tests

- cargo build --target wasm32-unknown-unknown for the core (R5.1, R5.2)
- cargo tree over the core naming no tokio, reqwest, or file-system crate (R5.1)
- a wasm32 smoke test calling the checker (R5.2)
- unit tests constructing the Checked value from a clean set, with each profile's agent in it, and getting none from a failing set (R5.3)
- a proptest that the checker yields the same findings for the same set (R5.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC6 -->
### AC6

The coverage R6 states matches v2.0/language.yaml at loom-specification/v2.0.0, the fixture sweep matches every fixture's verdict as R6.2 reads it, and the results file names every active statement with the 18 fixtureless ones pending in the specification.

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)

<!-- field: tests -->
#### Tests

- yq over v2.0/language.yaml at loom-specification/v2.0.0 against R6's counts and ids (R6.1, R6.2, R6.3)
- the fixture sweep over the 203 fixtures (R6.2)
- validation of the results file against st005-the-results-format's R1.1 fields (R6.4)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC7 -->
### AC7

A generated chain machine of 5,000 states loads and checks in about five times the time of one of 1,000 states.

<!-- field: traces -->
#### Traces

- [R7.1](#r71)

<!-- field: tests -->
#### Tests

- a test that generates chain machines of 1,000 and 5,000 states, loads and checks each with the release build, and fails when the second takes far more than five times the first: a check of behaviour, not a deadline (R7.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC8 -->
### AC8

A generated machine whose roads part and meet at each of 400 decisions allocates, in all and at the most at once, about twice the bytes of one of 200 decisions, where each decision reads the label that the steps before it publish, and where it reads it with a signal that only an older step ends with.

<!-- field: traces -->
#### Traces

- [R7.1](#r71)

<!-- field: tests -->
#### Tests

- a test that generates branching machines of 200 and 400 decisions, in both forms, loads and checks each, counts the bytes with an allocator that counts, and fails when the larger allocates or keeps far more than twice the smaller's: a check of behaviour, not a deadline (R7.1)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC9 -->
### AC9

A generated chain of 2,000 states and one of 4,000 each keep under a bound of bytes a state at the largest point of loading, checking, and taking the agent of the profile, and the larger keeps about twice the bytes of the smaller.

<!-- field: traces -->
#### Traces

- [R7.2](#r72)

<!-- field: tests -->
#### Tests

- a test that generates chains of 2,000 and 4,000 states, loads and checks each and takes its agent, counts the bytes kept at the largest point with an allocator that counts, and fails when either keeps more bytes a state than the bound or the larger far more than twice the smaller's (R7.2)

<!-- field: applicability -->
#### Applicability

local
