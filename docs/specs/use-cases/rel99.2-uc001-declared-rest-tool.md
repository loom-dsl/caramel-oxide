---
id: rel99.2-uc001-declared-rest-tool
title: Declared REST Tool
test_suite: test-rel99.2-declared-rest-tool
---

<!-- field: summary -->
## Summary

A machine dispatches a tool that exists only as a declaration in the
profile document: an endpoint, a method, located parameters, and an
ordered response-to-signal mapping. The engine generates the tool at load
time, the validator checks its declared signal set like any coded tool's,
and dispatch reaches the network through the host-bound HTTP port against
a scripted stub. No Rust exists for the tool anywhere in the run.

<!-- field: actor -->
## Actor

Developer extending an agent's reach with a YAML declaration

<!-- field: trigger -->
## Trigger

A run dispatches a tool whose registry entry was generated from a rest declaration

<!-- field: flow -->
## Flow

- F1: Load a profile whose tool list carries a rest declaration: endpoint template, method, parameters with locations, response mapping, timeout
- F2: Generate the tool through the registry factory's rest arm; a malformed declaration fails here naming the field
- F3: Validate the machine against the generated tool's declared signal set — every mapped signal plus ToolFailed handled where the tool dispatches
- F4: Dispatch the tool; bind built parameters into path, query, header, and body locations with the binding doing the URL encoding
- F5: Issue the request through the HTTP port bound to a scripted stub; honour timeout and the cancellation token
- F6: Evaluate the response against the mapping rules in declaration order; emit the first match's signal with the parsed body as the Result output
- F7: Route onward on the emitted signal; on an unmapped response or transport failure, route on ToolFailed with the error captured
- F8: Feed the Result output to the next tool through the data-flow builder

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Declaration schema: the rest ToolDef fields and their validation (srd017-declarative-rest-tools R1) |  |
| T2 | Generation: the registry factory's rest arm producing a full Tool at load time (srd017-declarative-rest-tools R2; srd011-registry R3) |  |
| T3 | HTTP port: request-response through a host-bound capability with a stub double (srd017-declarative-rest-tools R3) |  |
| T4 | Signal mapping: ordered rules, first match wins, statically derivable emittable set (srd017-declarative-rest-tools R4) |  |
| T5 | Error taxonomy: transport, unmapped status, predicate mismatch, timeout (srd017-declarative-rest-tools R5) |  |
| T6 | Parameter binding: locations, required-parameter failure before any request (srd017-declarative-rest-tools R6) |  |
| T7 | Validation: signal coverage over the derived set (srd012-validator R2) |  |
| T8 | Data flow: the response body reaching the next tool's parameters (srd013-data-flow R2) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

A well-formed rest declaration loads, generates, and validates with no code, and each malformed-declaration class — missing field, unmatched placeholder, emits disagreeing with the mapping, two body parameters — fails at load time naming the declaration and field

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC1](../software-requirements/srd017-declarative-rest-tools.md#ac1)
- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC2](../software-requirements/srd017-declarative-rest-tools.md#ac2)

<!-- sc: S2 -->
### S2

Dispatch binds parameters into their declared locations, fails a missing required parameter before any request is issued, and the stub receives the encoded URL, headers, and body the declaration prescribes

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC6](../software-requirements/srd017-declarative-rest-tools.md#ac6)

<!-- sc: S3 -->
### S3

Each mapping outcome routes the machine as declared — first matching rule's signal on a mapped response, ToolFailed on an unmapped response, transport failure, or timeout — with the response body or error captured in the Result

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC4](../software-requirements/srd017-declarative-rest-tools.md#ac4)
- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC5](../software-requirements/srd017-declarative-rest-tools.md#ac5)

<!-- sc: S4 -->
### S4

The HTTP port is exercised only through its request-response surface, the stub double substitutes for the binding with no live network, and cancellation ends an in-flight request at the port

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC3](../software-requirements/srd017-declarative-rest-tools.md#ac3)

<!-- sc: S5 -->
### S5

The mapped response's parsed body flows through the data-flow builder into the next tool's parameters

<!-- field: traces -->
#### Traces

- [srd017-declarative-rest-tools](../software-requirements/srd017-declarative-rest-tools.md) [AC4](../software-requirements/srd017-declarative-rest-tools.md#ac4)

<!-- field: out_of_scope -->
## Out of scope

- OpenAPI ingestion, authentication flows beyond static headers, and streaming responses (srd017 non_goals)
- Undo semantics for reversible rest declarations (deferred with the rollback walk, srd002-tool-contract R5.6)
- Retry-policy exhaustion timing beyond the taxonomy's observable outcomes
- The boundary tool's model-call adapter (release 01.1, srd014-boundary-tool)
