---
id: rel00.0-uc001-load-and-validate-machine
title: Load and Validate Machine
test_suite: test-rel00.0-load-and-validate-machine
---

<!-- field: summary -->
## Summary

A consumer places machine.yaml and profile.yaml at configured paths and
calls Engine::from_file. The engine loads the machine, resolves tool names
through the registry, and validates that every emittable signal is handled
in every dispatching state before the first transition.

<!-- field: actor -->
## Actor

Developer integrating caramel-oxide into an agent harness

<!-- field: trigger -->
## Trigger

First-time setup of a declarative agent

<!-- field: flow -->
## Flow

- F1: Load machine.yaml and profile.yaml from configured paths
- F2: Resolve every tool name in the machine against the registry
- F3: Validate that every emittable signal is handled in every dispatching state
- F4: Reject the machine at load time on any validation failure

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Machine loader: reads transition table (srd001-machine-core R5) |  |
| T2 | Registry: resolves tool names (srd011-registry R4) |  |
| T3 | Validator: checks signal coverage, reachability, and initial state, returning a ValidatedMachine (srd012-validator R1, R2, R3, R6) |  |
| T4 | Engine: Engine::from_file constructs the Engine and wires runtime objects (srd010-engine R3) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

Engine::from_file returns Ok with the machine loaded and validated, and returns Err naming the offending transition when validation fails

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd010-engine](../software-requirements/srd010-engine.md) [AC3](../software-requirements/srd010-engine.md#ac3)
- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC6](../software-requirements/srd001-machine-core.md#ac6)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- field: out_of_scope -->
## Out of scope

- Running the dispatch loop (covered by rel00.1-uc001)
- Validating per-state visible_tools declarations (release 01.0, srd007-scoped-toolsets)
