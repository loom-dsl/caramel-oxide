---
id: rel99.0-uc001-rollback-execution
title: Rollback Execution
test_suite: test-rel99.0-rollback-execution
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: summary -->
## Summary

Rollback walks the execution backward, calling undo on each tool with its
recorded result. Read-only tools make undo a no-op; stateful tools reverse
their mutations. The engine enforces reverse ordering.

<!-- field: actor -->
## Actor

Developer recovering from a failed agent run

<!-- field: trigger -->
## Trigger

Reversing the effects of a failed or divergent run

<!-- field: flow -->
## Flow

- F1: Start from the last recorded entry in the execution
- F2: Call undo on the tool with its recorded result
- F3: Move to the previous entry and repeat until the start
- F4: Report the rollback completion

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Tool: the undo method walks one recorded result backward (srd002-tool-contract R1, R5) |  |
| T2 | Checkpoint: the Execution record the walk reads (srd009-checkpoint-port R1, R3) |  |
| T3 | Receipt: the opaque JSON string each tool owns, which undo parses into its own type (srd002-tool-contract R2.5) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

After rollback, the environment matches its state before the run started

<!-- field: traces -->
#### Traces

- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC5](../software-requirements/srd002-tool-contract.md#ac5)

<!-- sc: S2 -->
### S2

Rollback walks the execution in reverse calling undo on each entry and halts on the first undo error with an identifying error

<!-- field: traces -->
#### Traces

- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC5](../software-requirements/srd002-tool-contract.md#ac5)

<!-- field: out_of_scope -->
## Out of scope

- Resume after rollback (specified in srd009-checkpoint-port R3)
- The boundary tool's own nested undo walk, which is best-effort rather than halt-on-first-error (srd014-boundary-tool R7)
