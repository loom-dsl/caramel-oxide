---
id: st009-the-runner-on-one-host
title: "A trial command runs a workflow document on ows-rs, and resumes a stopped run"
status: retired
authors: petar-djukic
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: context | form: "tree" -->
## Context

- owner: Product Owner, Loom engines
- parent: https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/specs/epics/ep003-ows-rs-trial.md
- as_a: maintainer of caramel-oxide
- i_want: "a trial crate whose command runs a workflow document on ows-rs, unchanged, on one host and resumes a run that was stopped"
- so_that: the program has run ows-rs before anything depends on it, and the later steps of the trial have a runner to add to
- points: 3
- rank: 9
- architecture:
  1. https://github.com/mesh-intelligence/tpm/blob/corpus/v0.20261203.0/docs/ARCHITECTURE.md#caramel_oxide

<!-- field: problem -->
## Problem

Retired on 2026-12-05 (caramel-oxide#306): the workflow runner left caramel-oxide for kettle-corps, a repository of its own (mesh-intelligence/tpm#367), which takes the trial of ows-rs and srd019 to srd022 from this repository at commit b9598b1. This story keeps its path, because links pin it.

The runner of ep003-ows-rs-trial embeds ows-rs unchanged, and nobody in the program has built or run it. It is one author's code, and its lock file names 513 crates, whose build scripts run wherever it is built. `cargo xtask ci` builds every member of this repository's workspace on the host, where the GitHub and cargo tokens are, so the trial crate cannot be a member.

These facts were read in ows-rs at 3e62718 on 2026-12-02 and have not been run. The story's tests decide them.

- The runtime writes a checkpoint after each task of the document's top level and nowhere else. A task inside a `try`, a `do`, or a `for` has none, so a resumed run repeats the whole top-level task it stopped in.
- `Runtime::execute` answers a handle with one execution id and runs under another, which only the store records. A resume needs the id from the store.
- A resumed run has no `$workflow.input` and no workflow timeout. Both are there only in the first run.
- A failed write of a checkpoint is a log line, and the run goes on.
- A run that its workflow's timeout ended, or that was cancelled, can stay recorded as running, since the runtime drops it before it writes its last phase. A runner that resumes every running record would start it again.
- The HTTP call is refused until the runtime's policy allows the network, the scheme, and the host.

<!-- field: goals -->
## Goals

- G1: The program has seen ows-rs run a document to its end and resume one, on its own source at a pinned commit, and knows where each differs from what was read.

<!-- req: R1 -->
## R1 - Detail

<!-- req: R1.1 -->
### R1.1

The trial crate is in trials/ows-rs, a cargo workspace of its own that the repository's workspace excludes, so neither `cargo build` nor `cargo xtask ci` reads, fetches, or builds it. It names ows-rs by git URL and the full commit 3e62718bb250fe4b34f944f6337f385daf74bc5c, with a lock file that is committed, and no copy or patch of ows-rs is in this repository (ep003 R1.1).

<!-- req: R1.2 -->
### R1.2

One script fetches, builds, and tests the crate, and only in a container. The container mounts trials/ows-rs and a cache volume, and no home directory, no Docker socket, and no variable or file that holds a credential. The fetch has the network, and the build and the tests run without it. The crate's README says that cargo is not run on the crate outside the script (ep003 R1.1).

<!-- req: R1.3 -->
### R1.3

The command `ows-trial run <document> --input <file> --store <file>` loads a document of DSL 1.0.3, runs it to its end, and prints the workflow's output as JSON. The one-host document holds a `set`, a `switch` whose two branches are both run by a test, an HTTP call to a stub the test serves, and a `try` whose `catch` is taken when the stub answers an error (ep003 R1.2).

<!-- req: R1.4 -->
### R1.4

The store is the SQLite store ows-rs ships. When the command starts and the store holds an unfinished run of the document, it resumes that run in place of starting another. A run killed between two top-level tasks and started again does not repeat the task that finished. A run that its own timeout ended is not resumed (ep003 R1.2).

<!-- req: R1.5 -->
### R1.5

The trial's notes record what each fact of the problem was found to be when run.

<!-- field: non_goals -->
## Non-goals

- A change to ows-rs, or a copy of it in this repository.
- The agent step, which st010-the-agent-step brings, and anything on Kubernetes.
- A runner that stays up and takes requests. This command runs one document on one host and is the trial's first step, and st012-two-agents-on-kind runs the same crate as a service on the cluster.
- A store fit for production, which tpm's ep004-workflows-around-agents specifies.
- Any part of caramel-oxide's engine. The crate uses none of it, and a session that builds the trial does not write the engine, since the trial reads air-apparent's operator and the engine is built from loom-specification alone.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The command runs the one-host document to its end on the branches and the catch the tests choose, and a killed run resumes at the task after the last one that finished.

<!-- field: traces -->
#### Traces

- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- field: tests -->
#### Tests

- the crate's tests over the one-host document, in the container (R1.3)
- a test that kills the command between two top-level tasks, starts it again, and counts the stub's requests (R1.4)
- a test that starts the command again after the workflow's timeout ended a run (R1.4)
- owner review of the notes (R1.5)

<!-- field: applicability -->
#### Applicability

local

<!-- ac: AC2 -->
### AC2

ows-rs is as its author published it at the pinned commit, and it was built with no credential in reach and outside the repository's own gate.

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)

<!-- field: tests -->
#### Tests

- git diff of cargo's checkout of ows-rs against 3e62718, in the container, shows nothing (R1.1)
- cargo xtask ci passes and names no crate of ows-rs (R1.1)
- the script's own check that the container's environment and mounts hold no credential, which fails the build when one is there (R1.2)

<!-- field: applicability -->
#### Applicability

local
