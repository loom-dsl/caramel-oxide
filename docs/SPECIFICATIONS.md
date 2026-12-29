---
id: program-specifications
title: caramel-oxide Specification Index
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: GPL-3.0-only -->

<!-- field: overview -->
## Overview

We build a Rust library that interprets declarative agent control flow: a machine holds the transition table, and a fixed engine loads it with the tools its profile declares, checks that every signal each tool can emit is handled, and runs the dispatch loop. This document indexes every SRD and test suite of caramel-oxide and the release they belong to. For goals and boundaries see docs/VISION.md; for components and interfaces see docs/ARCHITECTURE.md; for the releases see docs/road-map.yaml.

The engine is built: the features ft001-the-verdict to ft006-the-served-endpoint under ep001-loom-2-engine record the tracer use cases that build it, and docs/ARCHITECTURE.md's Implementation status says how far each has come. The spindle-era SRDs, use cases, and test suites left on 2026-12-05 (caramel-oxide#307), and ep003-runs-sdlc-manager-words records what replaced each SRD. Release 99.0 holds what is specified and not planned into a numbered release.

The corpus is Markdown in the program's format (GH-141): the foundation documents, the SRDs, the test suite, and the planning hierarchy, which the program's check reads and gates. docs/road-map.yaml stays YAML as tracking data. The constitutions rust-style.yaml and testing.yaml are YAML, a kind the format does not declare. The indexes below name each document where it lives.

<!-- field: roadmap_summary | form: "typed table" -->
## Roadmap summary

| version | name | use_cases_done | use_cases_total | status |
| --- | --- | --- | --- | --- |
| "99.0" | Unscheduled | 0 | 0 | specified |

<!-- field: foundation_document_index -->
## Foundation document index

| path | id |
| --- | --- |
| docs/VISION.md | [program-vision](VISION.md) |
| docs/ARCHITECTURE.md | [program-architecture](ARCHITECTURE.md) |
| docs/constitutions/design.md | [design](constitutions/design.md) |
| docs/road-map.yaml | program-roadmap |

<!-- field: srd_index -->
## SRD index

| id | path | title | release |
| --- | --- | --- | --- |
| [srd001-subsystem](specs/software-requirements/srd001-subsystem.md) | docs/specs/software-requirements/srd001-subsystem.md | Subsystem: caramel-oxide checks and runs Loom 2.0 | 99.0 |
| [srd018-the-verdict](specs/software-requirements/srd018-the-verdict.md) | docs/specs/software-requirements/srd018-the-verdict.md | The verdict: the contract of caramel check | 99.0 |
| [srd023-the-run](specs/software-requirements/srd023-the-run.md) | docs/specs/software-requirements/srd023-the-run.md | The run of a word: its command, its loop, and its report | 99.0 |
| [srd024-the-tool-kinds](specs/software-requirements/srd024-the-tool-kinds.md) | docs/specs/software-requirements/srd024-the-tool-kinds.md | The kinds of tool that a word without a model uses | 99.0 |

<!-- field: config_format_index -->
## Config format index

<!-- field: semantic_model_index -->
## Semantic model index

<!-- field: use_case_index -->
## Use case index

<!-- field: test_suite_index | form: "typed table" -->
## Test suite index

| id | title | release | test_case_count | traces | path |
| --- | --- | --- | --- | --- | --- |
| [test-rel99.0-fixture-sweep](specs/test-suites/test-rel99.0-fixture-sweep.md) | The fixture sweep over Loom 2.0.0's static statements | "99.0" | 52 | [] | docs/specs/test-suites/test-rel99.0-fixture-sweep.md |

<!-- field: coverage_gaps -->
## Coverage gaps

| id | gap |
| --- | --- |
| GAP4 | srd001-subsystem's requirements, the Loom 2.0 processor and runtime, the conformance harness, and the differential runner against declarative-agents' engine, have no use case or test suite and no numbered release; they sit in 99.0 until ep001-loom-2-engine is agreed and planned. |
| GAP5 | ep001-loom-2-engine R1.2 is done for every kind the program's format declares (GH-141). Still YAML: the constitutions rust-style.yaml and testing.yaml, which mage markdown does not convert. |
