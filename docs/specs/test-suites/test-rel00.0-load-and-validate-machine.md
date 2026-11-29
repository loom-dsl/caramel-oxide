---
id: test-rel00.0-load-and-validate-machine
title: Release 00.0 test suite
release: "00.0"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Each case's test names the Rust function that implements it, per
  docs/constitutions/testing.yaml T1 and T3. The release directory carries a
  main.rs declaring `mod uc001;` so cargo compiles the directory as one
  integration test target.

<!-- field: traces -->
## Traces

- [rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_0/uc001.rs
- suite_command: cargo test --test rel00_0
- case_command: cargo test rel00_0_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.0 implementation (Machine, Registry, Validator, Tool trait, Engine::new, Engine::from_file, Engine::run)

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.0-uc001-S1-valid-machine-loads-and-validates -->
### rel00.0-uc001-S1-valid-machine-loads-and-validates

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_valid_machine_loads_and_validates

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: echo-machine
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- profile_yaml:
  tools: []
  trace:
    type: noop
- operation: let engine = Engine::from_file("machine.yaml", "profile.yaml")?;

<!-- field: expected -->
#### Expected

- the call returns Ok
- engine.machine().name() returns "echo-machine"
- engine.machine().initial_state() returns "Start"
- engine.machine().terminal_states() returns ["Done"]
- construction succeeded, so validation passed — no unresolved tools, no unhandled signals, terminal state reachable, initial state exists

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)
- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC6](../software-requirements/srd001-machine-core.md#ac6)
- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC3](../software-requirements/srd002-tool-contract.md#ac3)
- [srd010-engine](../software-requirements/srd010-engine.md) [AC3](../software-requirements/srd010-engine.md#ac3)
- [srd011-registry](../software-requirements/srd011-registry.md) [AC4](../software-requirements/srd011-registry.md#ac4)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-malformed-yaml-rejected-at-load -->
### rel00.0-uc001-S1-malformed-yaml-rejected-at-load

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_malformed_yaml_rejected_at_load

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: broken
  initial_state:
    : : :
  terminal_states: [Done]
  transitions: []
- operation: let err = Machine::from_path("machine.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error is the variant covering YAML deserialization, and its rendered message names the machine file

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)

<!-- case: rel00.0-uc001-S1-missing-initial-state-rejected-at-load -->
### rel00.0-uc001-S1-missing-initial-state-rejected-at-load

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_missing_initial_state_rejected_at_load

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: no-initial
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- operation: let err = Machine::from_path("machine.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error is the missing-initial-state variant and its rendered message names initial_state

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC5](../software-requirements/srd001-machine-core.md#ac5)

<!-- case: rel00.0-uc001-S1-machine-struct-holds-declared-fields -->
### rel00.0-uc001-S1-machine-struct-holds-declared-fields

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_machine_struct_holds_declared_fields

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: struct-check
  initial_state: Start
  terminal_states: [Done]
  states:
    - {name: Start, role: plain}
    - {name: Done, role: plain}
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- operation:
  let m = Machine::from_path("machine.yaml")?;
  let states = m.states();
  let terminals = m.terminal_states();

<!-- field: expected -->
#### Expected

- m.initial_state() returns "Start"
- m.terminal_states() returns ["Done"]
- states contains a State named "Start" with is_terminal() false and role() StateRole::Plain
- states contains a State named "Done" with is_terminal() true and role() StateRole::Plain
- StateRole has exactly the variants Composing, Validation, and Plain
- a State with no declared role takes StateRole::Plain from the Default implementation
- the machine holds one Transition with state() "Start", signal() "Seed", next() "Done", action() "$tool"

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC1](../software-requirements/srd001-machine-core.md#ac1)
- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC2](../software-requirements/srd001-machine-core.md#ac2)
- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC3](../software-requirements/srd001-machine-core.md#ac3)

<!-- case: rel00.0-uc001-S1-signal-type-and-lookup-map -->
### rel00.0-uc001-S1-signal-type-and-lookup-map

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_signal_type_and_lookup_map

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: lookup-check
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- operation:
  let m = Machine::from_path("machine.yaml")?;
  let found = m.lookup("Start", &Signal::from("Seed"));
  let missing = m.lookup("Start", &Signal::from("Missing"));

<!-- field: expected -->
#### Expected

- found is Some
- the found transition's next() returns "Done"
- missing is None
- Signal is a String newtype deriving PartialEq, Eq, and Hash, so it serves as part of a HashMap key

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC4](../software-requirements/srd001-machine-core.md#ac4)
- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC6](../software-requirements/srd001-machine-core.md#ac6)

<!-- case: rel00.0-uc001-S1-tool-action-stored-as-is-including-dollar-tool -->
### rel00.0-uc001-S1-tool-action-stored-as-is-including-dollar-tool

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_tool_action_stored_as_is_including_dollar_tool

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: dollar-tool-check
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Mid
      action: $tool
    - state: Mid
      signal: ToolDone
      next: Done
      action: read
- operation: let m = Machine::from_path("machine.yaml")?;

<!-- field: expected -->
#### Expected

- Machine::from_path does not error on the "$tool" action
- the first transition's action() returns "$tool" verbatim
- the second transition's action() returns "read" verbatim

<!-- field: traces -->
#### Traces

- [srd001-machine-core](../software-requirements/srd001-machine-core.md) [AC7](../software-requirements/srd001-machine-core.md#ac7)

<!-- case: rel00.0-uc001-S1-tool-trait-and-result-struct -->
### rel00.0-uc001-S1-tool-trait-and-result-struct

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_tool_trait_and_result_struct

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  // A minimal Tool implementation exercising the contract:
  struct FakeTool;

  impl Tool for FakeTool {
      async fn execute(
          &self,
          _params: HashMap<String, Value>,
          _token: &CancellationToken,
      ) -> Result<(ToolResult, Signal), ToolError> {
          Ok((
              ToolResult { tool_name: "fake".into(), output: json!("data"), ..Default::default() },
              SIGNAL_TOOL_DONE.clone(),
          ))
      }
      async fn undo(&self, _result: ToolResult) -> Result<(), ToolError> { Ok(()) }
      fn emits(&self) -> &[Signal] { &[SIGNAL_TOOL_DONE] }
      fn parameters(&self) -> &[Param] { &[Param { name: "path".into(), type_name: "string".into(), required: true }] }
      fn name(&self) -> &str { "fake" }
      fn reversibility(&self) -> Reversibility { Reversibility::NoOp }
  }

<!-- field: expected -->
#### Expected

- SIGNAL_TOOL_DONE and SIGNAL_TOOL_FAILED are defined signal constants
- Param holds name, type_name, and required, with the YAML key for type_name remaining `type` through a serde rename
- the result struct holds tool_name, output, error, metadata, and receipt
- Reversibility has exactly the variants NoOp, Reversible, and Irreversible
- the Tool trait declares execute, undo, emits, parameters, name, and reversibility, and is object-safe

<!-- field: traces -->
#### Traces

- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC1](../software-requirements/srd002-tool-contract.md#ac1)
- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC2](../software-requirements/srd002-tool-contract.md#ac2)
- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC4](../software-requirements/srd002-tool-contract.md#ac4)
- [srd002-tool-contract](../software-requirements/srd002-tool-contract.md) [AC5](../software-requirements/srd002-tool-contract.md#ac5)

<!-- case: rel00.0-uc001-S1-unresolved-tool-name-rejected-at-validation -->
### rel00.0-uc001-S1-unresolved-tool-name-rejected-at-validation

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_unresolved_tool_name_rejected_at_validation

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: unresolved-tool
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: read
- profile_yaml:
  tools: []
  trace:
    type: noop
- operation: let err = Engine::from_file("machine.yaml", "profile.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err — construction runs validation, so an invalid machine produces no Engine at all
- the error carries the tool-resolution variant
- the variant carries the transition (state "Start", signal "Seed") and the unregistered tool "read" as fields

<!-- field: traces -->
#### Traces

- [srd011-registry](../software-requirements/srd011-registry.md) [AC4](../software-requirements/srd011-registry.md#ac4)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC1](../software-requirements/srd012-validator.md#ac1)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-unhandled-signal-rejected-at-validation -->
### rel00.0-uc001-S1-unhandled-signal-rejected-at-validation

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_unhandled_signal_rejected_at_validation

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: unhandled-signal
  initial_state: Start
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: read
- profile_yaml:
  tools:
    - name: read
      type: builtin
      emits: [ToolDone, ToolFailed]
      reversibility: no-op
  trace:
    type: noop
- operation: let err = Engine::from_file("machine.yaml", "profile.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error carries the signal-coverage variant
- the variant carries state "Start", tool "read", and the unhandled signal "ToolFailed" as fields

<!-- field: traces -->
#### Traces

- [srd012-validator](../software-requirements/srd012-validator.md) [AC2](../software-requirements/srd012-validator.md#ac2)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-unreachable-terminal-state-rejected-at-validation -->
### rel00.0-uc001-S1-unreachable-terminal-state-rejected-at-validation

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_unreachable_terminal_state_rejected_at_validation

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: unreachable-terminal
  initial_state: Start
  terminal_states: [Done, Orphan]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- profile_yaml:
  tools: []
  trace:
    type: noop
- operation: let err = Engine::from_file("machine.yaml", "profile.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error carries the reachability variant
- the variant identifies terminal state "Orphan" as having no path from the initial state "Start"

<!-- field: traces -->
#### Traces

- [srd012-validator](../software-requirements/srd012-validator.md) [AC3](../software-requirements/srd012-validator.md#ac3)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-missing-initial-state-rejected-at-validation -->
### rel00.0-uc001-S1-missing-initial-state-rejected-at-validation

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_missing_initial_state_rejected_at_validation

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: missing-initial
  initial_state: Ghost
  terminal_states: [Done]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: $tool
- profile_yaml:
  tools: []
  trace:
    type: noop
- operation: let err = Engine::from_file("machine.yaml", "profile.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error carries the initial-state variant
- the variant identifies the declared initial state "Ghost" as not found in the machine state set

<!-- field: traces -->
#### Traces

- [srd012-validator](../software-requirements/srd012-validator.md) [AC4](../software-requirements/srd012-validator.md#ac4)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-validation-errors-collected-and-reported-together -->
### rel00.0-uc001-S1-validation-errors-collected-and-reported-together

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_validation_errors_collected_and_reported_together

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine_yaml:
  name: multiple-failures
  initial_state: Ghost
  terminal_states: [Done, Orphan]
  transitions:
    - state: Start
      signal: Seed
      next: Done
      action: read
- profile_yaml:
  tools: []
  trace:
    type: noop
- operation: let err = Engine::from_file("machine.yaml", "profile.yaml").unwrap_err();

<!-- field: expected -->
#### Expected

- the call returns Err
- the error carries more than one failure, and the initial-state, tool-resolution, and reachability variants are all present in the collected list
- the rendered Display output includes every collected failure, not just the first

<!-- field: traces -->
#### Traces

- [srd012-validator](../software-requirements/srd012-validator.md) [AC5](../software-requirements/srd012-validator.md#ac5)
- [srd012-validator](../software-requirements/srd012-validator.md) [AC6](../software-requirements/srd012-validator.md#ac6)

<!-- case: rel00.0-uc001-S1-registry-resolve-and-duplicate-detection -->
### rel00.0-uc001-S1-registry-resolve-and-duplicate-detection

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_registry_resolve_and_duplicate_detection

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  let mut r = Registry::new();
  r.register("read".into(), Box::new(FakeTool))?;
  let tool = r.resolve("read");
  let missing = r.resolve("absent");
  let dup = r.register("read".into(), Box::new(FakeTool));

<!-- field: expected -->
#### Expected

- tool is Some and its name() returns "read"
- missing is None
- dup is Err, and the variant carries "read" and the existing tool's type as fields

<!-- field: traces -->
#### Traces

- [srd011-registry](../software-requirements/srd011-registry.md) [AC1](../software-requirements/srd011-registry.md#ac1)
- [srd011-registry](../software-requirements/srd011-registry.md) [AC6](../software-requirements/srd011-registry.md#ac6)

<!-- case: rel00.0-uc001-S1-registry-visibility-preserves-order-and-skips-missing -->
### rel00.0-uc001-S1-registry-visibility-preserves-order-and-skips-missing

S1: Engine::from_file returns Ok with the machine loaded and validated.

<!-- field: use_case -->
#### Use case

[rel00.0-uc001-load-and-validate-machine](../use-cases/rel00.0-uc001-load-and-validate-machine.md)

<!-- field: test -->
#### Test

rel00_0_uc001_s1_registry_visibility_preserves_order_and_skips_missing

<!-- field: inputs | form: "tree" -->
#### Inputs

- operation:
  let mut r = Registry::new();
  r.register("read".into(), Box::new(FakeTool))?;
  r.register("write".into(), Box::new(FakeTool))?;
  let visible = r.visible_tools(&["read".into(), "absent".into(), "write".into()]);

<!-- field: expected -->
#### Expected

- visible has length 2
- visible[0].name() returns "read"
- visible[1].name() returns "write"
- r.names() returns a deterministic order across repeated runs

<!-- field: traces -->
#### Traces

- [srd011-registry](../software-requirements/srd011-registry.md) [AC1](../software-requirements/srd011-registry.md#ac1)
- [srd011-registry](../software-requirements/srd011-registry.md) [AC5](../software-requirements/srd011-registry.md#ac5)
