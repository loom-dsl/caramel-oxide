<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# The Loom language specification

This directory is the official specification of Loom, the language the
engine in this repository runs. `language.yaml` holds every normative
statement; `fixtures/` holds the example specifications that check them.
The agent-dsl paper in petar-djukic/autogenic-systems vendors this
directory at a pinned release and adds exposition; edits happen here.

## How to read a statement

Each entry in `language.yaml` carries a stable `id` (`R-<FAMILY>-<NNN>`,
never renumbered or reused), a `target`, an RFC 2119 `level`, the
normative `statement` text, and `acceptance`, the evidence that the
statement is checked. The four conformance targets split the obligations:
a `specification` statement binds the YAML an author writes, a `processor`
statement binds whatever loads and checks specifications, a `runtime`
statement binds the engine while an agent runs, and a `population`
statement binds the set of running instances as a whole.

## Evidence

An acceptance entry is one of three assertions. A `fixture` names a file
under `fixtures/` with a check applied and the verdict it must produce;
every specification statement owns at least one valid and one invalid
fixture, and every fixture belongs to exactly one statement. A `rig` or
`go_test` entry names a Go test in this repository, path relative to the
repository root. A `pending` entry records evidence a statement lacks;
it is a known gap, not a check. The conformance checker under
`agent-core/internal/langspec` holds the database to all of this and runs
every fixture verdict through the engine's own loaders, so a change that
moves the engine away from a statement fails the gate.

## Retirement

A statement the language no longer makes keeps its id and text, gains
`status: retired` and a note naming the release and its replacement, and
its fixtures move to `fixtures/retired/`, which the checker resolves but
does not judge. `fixtures/units/` holds the templates and fragments the
fixtures include; units are scaffolding, owned by no statement.

The kind vocabulary covers documents an author writes. A document the
toolchain generates, such as the channel-bindings written at deployment
and consumed via `--bindings`, or a role manifest, is held to its own
kind outside the vocabulary; no statement here describes it and none
joins R-INTRO-003.

## Changing the language

A change that alters what a conforming specification, processor, runtime,
or population must do lands its statement and fixture edits here in the
same pull request as the engine change (eng10). `spec/COVERAGE.md` maps
the config-format references onto statement ids and names the gaps.
