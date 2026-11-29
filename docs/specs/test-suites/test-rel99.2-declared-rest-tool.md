---
id: test-rel99.2-declared-rest-tool
title: Release 99.2 test suite
release: "99.2"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Cases that drive the dispatch loop are async and carry #[tokio::test],
  the native test harness's async entry point. Each case's test names
  the Rust function that implements it, per docs/constitutions/testing.yaml
  T1 and T3. The HTTP port binds to a scripted stub double per srd017 R3.4:
  each case declares the stub's response inline, and no case touches a live
  network.

<!-- field: traces -->
## Traces

- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel99_2/uc001.rs
- suite_command: cargo test --test rel99_2
- case_command: cargo test rel99_2_uc001

<!-- field: preconditions -->
## Preconditions

- Clean git repository on main branch
- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the rest tool implementation (declaration parsing, factory generation, HTTP port, mapping evaluation)
- The sequential dispatch loop and validator from releases 00.0 and 00.1 pass their suites

<!-- field: test_cases -->
## Test cases

<!-- case: rel99.2-uc001-S1-well-formed-declaration-generates-and-validates -->
### rel99.2-uc001-S1-well-formed-declaration-generates-and-validates

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_well_formed_declaration_generates_and_validates

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile:
  a rest declaration "lookup" with endpoint /items/{id}, method GET,
  parameters id (path, required) and verbose (query, optional),
  mapping [200 -> ToolDone, 404 -> NotFound], timeout 5s
- machine: handles ToolDone, NotFound, and ToolFailed wherever lookup dispatches
- operation: load profile and machine, validate

<!-- field: expected -->
#### Expected

- generation registers "lookup"; resolution and the manifest see it
- validation passes against the derived set [ToolDone, NotFound, ToolFailed]

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC1](../software-requirements/srd017-declarative-rest-tools.md#ac1)
- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC2](../software-requirements/srd017-declarative-rest-tools.md#ac2)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S1-missing-endpoint-rejected-naming-field -->
### rel99.2-uc001-S1-missing-endpoint-rejected-naming-field

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_missing_endpoint_rejected_naming_field

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: a rest declaration with no endpoint field
- operation: load profile

<!-- field: expected -->
#### Expected

- registration fails at load time naming the declaration and the endpoint field (srd017 R2.2)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC2](../software-requirements/srd017-declarative-rest-tools.md#ac2)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S1-unmatched-path-placeholder-rejected -->
### rel99.2-uc001-S1-unmatched-path-placeholder-rejected

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_unmatched_path_placeholder_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: endpoint /items/{id} with no declared path parameter id
- operation: load profile

<!-- field: expected -->
#### Expected

- registration fails naming the placeholder (srd017 R1.2)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC1](../software-requirements/srd017-declarative-rest-tools.md#ac1)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S1-emits-disagreeing-with-mapping-rejected -->
### rel99.2-uc001-S1-emits-disagreeing-with-mapping-rejected

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_emits_disagreeing_with_mapping_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: mapping deriving [ToolDone, NotFound, ToolFailed] but emits listing only [ToolDone, ToolFailed]
- operation: load profile

<!-- field: expected -->
#### Expected

- registration fails naming the disagreement (srd017 R1.3)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC1](../software-requirements/srd017-declarative-rest-tools.md#ac1)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S1-unhandled-mapped-signal-fails-validation -->
### rel99.2-uc001-S1-unhandled-mapped-signal-fails-validation

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_unhandled_mapped_signal_fails_validation

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: mapping includes 404 -> NotFound
- machine: the dispatching state handles ToolDone and ToolFailed but not NotFound
- operation: load, then validate

<!-- field: expected -->
#### Expected

- validation fails naming the state and the uncovered NotFound signal (srd017 R4.4; srd012 R2)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC4](../software-requirements/srd017-declarative-rest-tools.md#ac4)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S1-two-body-parameters-rejected -->
### rel99.2-uc001-S1-two-body-parameters-rejected

S1: load, generation, and validation with no code

<!-- field: use_case -->
#### Use case

[rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md)

<!-- field: test -->
#### Test

rel99_2_uc001_s1_two_body_parameters_rejected

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: a rest declaration with two parameters declaring the body location
- operation: load profile

<!-- field: expected -->
#### Expected

- registration fails per srd017 R6.3

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC6](../software-requirements/srd017-declarative-rest-tools.md#ac6)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S1](../use-cases/rel99.2-uc001-declared-rest-tool.md#s1)

<!-- case: rel99.2-uc001-S2-parameters-bind-into-declared-locations -->
### rel99.2-uc001-S2-parameters-bind-into-declared-locations

S2: parameter binding

<!-- field: test -->
#### Test

rel99_2_uc001_s2_parameters_bind_into_declared_locations

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile:
  endpoint /items/{id}, method POST, parameters id (path), filter
  (query), auth (header), payload (body); static header x-source: agent
- stub: records the request it receives, answers 200
- operation: "dispatch with id \"a b\", filter \"x\u0026y\", auth \"token\", payload {\"k\": 1}"

<!-- field: expected -->
#### Expected

- the stub receives path /items/a%20b, query filter=x%26y, both headers, and the JSON body (srd017 R6.1, R6.4)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC6](../software-requirements/srd017-declarative-rest-tools.md#ac6)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S2](../use-cases/rel99.2-uc001-declared-rest-tool.md#s2)

<!-- case: rel99.2-uc001-S2-missing-required-parameter-fails-before-request -->
### rel99.2-uc001-S2-missing-required-parameter-fails-before-request

S2: parameter binding

<!-- field: test -->
#### Test

rel99_2_uc001_s2_missing_required_parameter_fails_before_request

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: parameter id (path, required)
- stub: counts requests
- operation: dispatch with an empty parameter map

<!-- field: expected -->
#### Expected

- the dispatch fails naming id and its path location (srd017 R6.2)
- the stub receives zero requests

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC6](../software-requirements/srd017-declarative-rest-tools.md#ac6)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S2](../use-cases/rel99.2-uc001-declared-rest-tool.md#s2)

<!-- case: rel99.2-uc001-S3-first-matching-rule-wins-in-declaration-order -->
### rel99.2-uc001-S3-first-matching-rule-wins-in-declaration-order

S3: mapping and error taxonomy

<!-- field: test -->
#### Test

rel99_2_uc001_s3_first_matching_rule_wins_in_declaration_order

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile:
  mapping [200..299 with body predicate status=ok -> ToolDone,
  200..299 -> Partial], machine handles both
- stub: "answers 200 with body {\"status\": \"ok\"}"
- operation: dispatch

<!-- field: expected -->
#### Expected

- the emitted signal is ToolDone, not Partial (srd017 R4.2)
- the Result output is the parsed body

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC4](../software-requirements/srd017-declarative-rest-tools.md#ac4)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S3](../use-cases/rel99.2-uc001-declared-rest-tool.md#s3)

<!-- case: rel99.2-uc001-S3-predicate-miss-falls-through-to-later-rule -->
### rel99.2-uc001-S3-predicate-miss-falls-through-to-later-rule

S3: mapping and error taxonomy

<!-- field: test -->
#### Test

rel99_2_uc001_s3_predicate_miss_falls_through_to_later_rule

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: same mapping as the previous case
- stub: "answers 200 with body {\"status\": \"partial\"}"
- operation: dispatch

<!-- field: expected -->
#### Expected

- the first rule's predicate misses, the second rule matches, Partial is emitted (srd017 R5.3)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC5](../software-requirements/srd017-declarative-rest-tools.md#ac5)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S3](../use-cases/rel99.2-uc001-declared-rest-tool.md#s3)

<!-- case: rel99.2-uc001-S3-unmapped-status-emits-tool-failed -->
### rel99.2-uc001-S3-unmapped-status-emits-tool-failed

S3: mapping and error taxonomy

<!-- field: test -->
#### Test

rel99_2_uc001_s3_unmapped_status_emits_tool_failed

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: mapping [200 -> ToolDone]
- stub: answers 503 with a body
- operation: dispatch

<!-- field: expected -->
#### Expected

- ToolFailed is emitted with the status and body in the Result error field (srd017 R4.3)
- no retry is attempted (srd017 R5.2)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC5](../software-requirements/srd017-declarative-rest-tools.md#ac5)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S3](../use-cases/rel99.2-uc001-declared-rest-tool.md#s3)

<!-- case: rel99.2-uc001-S3-transport-failure-emits-tool-failed-after-retries -->
### rel99.2-uc001-S3-transport-failure-emits-tool-failed-after-retries

S3: mapping and error taxonomy

<!-- field: test -->
#### Test

rel99_2_uc001_s3_transport_failure_emits_tool_failed_after_retries

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: retry count 2
- stub: refuses the connection every time, counting attempts
- operation: dispatch

<!-- field: expected -->
#### Expected

- the stub counts the initial attempt plus two retries (srd017 R5.1)
- ToolFailed carries the transport error rendering

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC5](../software-requirements/srd017-declarative-rest-tools.md#ac5)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S3](../use-cases/rel99.2-uc001-declared-rest-tool.md#s3)

<!-- case: rel99.2-uc001-S3-timeout-distinguishable-from-transport-failure -->
### rel99.2-uc001-S3-timeout-distinguishable-from-transport-failure

S3: mapping and error taxonomy

<!-- field: test -->
#### Test

rel99_2_uc001_s3_timeout_distinguishable_from_transport_failure

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: timeout shorter than the stub's gated delay
- stub: holds the response behind a test-controlled gate
- operation: dispatch

<!-- field: expected -->
#### Expected

- ToolFailed carries a timeout rendering distinct from a transport failure (srd017 R5.4)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC5](../software-requirements/srd017-declarative-rest-tools.md#ac5)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S3](../use-cases/rel99.2-uc001-declared-rest-tool.md#s3)

<!-- case: rel99.2-uc001-S4-cancellation-ends-an-in-flight-request -->
### rel99.2-uc001-S4-cancellation-ends-an-in-flight-request

S4: the port surface and cancellation

<!-- field: test -->
#### Test

rel99_2_uc001_s4_cancellation_ends_an_in_flight_request

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: a generous timeout
- stub: holds the response behind a gate
- operation: cancel the engine's token while the request is in flight

<!-- field: expected -->
#### Expected

- the request ends at the port on cancellation, before the timeout (srd017 R3.3)
- the run halts at a recorded boundary per the dispatch contract

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC3](../software-requirements/srd017-declarative-rest-tools.md#ac3)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S4](../use-cases/rel99.2-uc001-declared-rest-tool.md#s4)

<!-- case: rel99.2-uc001-S5-mapped-body-reaches-the-next-tool -->
### rel99.2-uc001-S5-mapped-body-reaches-the-next-tool

S5: the result flows onward

<!-- field: test -->
#### Test

rel99_2_uc001_s5_mapped_body_reaches_the_next_tool

<!-- field: inputs | form: "tree" -->
#### Inputs

- profile: mapping [200 -> ToolDone]; a recording tool follows in the machine
- stub: "answers 200 with body {\"value\": 42}"
- operation: run the two-step machine

<!-- field: expected -->
#### Expected

- the recording tool receives the parsed body through the default builder (srd013 R2)

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC4](../software-requirements/srd017-declarative-rest-tools.md#ac4)
- [rel99.2-uc001-declared-rest-tool](../use-cases/rel99.2-uc001-declared-rest-tool.md) [S5](../use-cases/rel99.2-uc001-declared-rest-tool.md#s5)
