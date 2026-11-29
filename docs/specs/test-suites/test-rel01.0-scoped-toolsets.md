---
id: test-rel01.0-scoped-toolsets
title: Release 01.0 test suite
release: "01.0"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- cases: "Placeholder: test cases will be added as the 01.0 use case is implemented."
- tags:
  1. unit
  1. integration

<!-- field: traces -->
## Traces

- [rel01.0-uc001-scoped-toolsets](../use-cases/rel01.0-uc001-scoped-toolsets.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel01_0/uc001.rs
- suite_command: cargo test --test rel01_0
- case_command: cargo test rel01_0_uc001

<!-- field: preconditions -->
## Preconditions

- Release 01.0 complete
- The machine declares visible_tools per state
- The PromptAssembler builds a filtered ToolManifest
- The Dispatcher rejects hallucinated tool names before Registry resolution

<!-- field: test_cases -->
## Test cases
