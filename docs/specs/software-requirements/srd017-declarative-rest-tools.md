---
id: srd017-declarative-rest-tools
title: Declarative REST Tools (HTTP Port, Load-Time Generation from Configuration)
---

<!-- field: problem -->
## Problem

Replaced by srd024-the-tool-kinds R5, which follows the REST definition of Loom 2.0 (R-REST-001). This document stays as the record of the design of 2025 and early 2026.

Every tool the engine can dispatch today is code: a Rust implementation
registered through the builtin factory, or a subprocess behind ExecTool.
Most of what an agent wants from the network is neither — it is an HTTP
endpoint with a known shape, and writing a Rust tool per endpoint turns a
configuration fact into a compilation unit. The registry's factory design
already anticipates a rest type; nothing specifies it.

We extend the profile document so a REST tool is declared as data: endpoint,
method, parameter schema, and a response-to-signal mapping. The registry
constructs the tool from the declaration at load time, the validator sees
its emittable signals exactly as it sees a coded tool's, and the tool
reaches the network through an HTTP capability port the host binds —
a native client on a developer machine, wasi:http in a wasmCloud component,
per ARCHITECTURE design decisions 9 and 11. Extending an agent's reach
becomes a YAML edit on every platform the engine targets, which is the
declarative bet applied to the tool layer.

<!-- field: goals -->
## Goals

- G1: Declare a REST tool entirely in the profile document, with no code per endpoint
- G2: Generate the tool at load time so validation, scoping, and dispatch treat it identically to a coded tool
- G3: Reach HTTP through a capability port with no ambient network authority, bindable natively and in a WASM component
- G4: Derive the tool's emittable signal set statically from its declaration, keeping load-time signal coverage whole
- G5: Map every failure mode — transport, unmapped status, schema mismatch, timeout — to a declared signal

<!-- req: R1 -->
## R1 - Declaration Schema

<!-- req: R1.1 -->
### R1.1

The rest ToolDef must extend the ToolDef schema of srd011-registry R2 with rest-specific fields: endpoint (URL template, required), method (one of GET, POST, PUT, PATCH, DELETE, required), response_mapping (required, per R4), timeout (duration, default 30 seconds), retry (count and backoff, default none), and headers (static name-value pairs, default empty).

<!-- req: R1.2 -->
### R1.2

Each parameter in the declaration's parameter list must carry a location: path, query, header, or body. Path parameters must each match a placeholder in the endpoint template, and every placeholder must have a declared parameter.

<!-- req: R1.3 -->
### R1.3

The declaration's emits list must equal the signal set derivable from its response_mapping per R4.4; a declaration whose emits list disagrees with its mapping is malformed.

<!-- req: R1.4 -->
### R1.4

Reversibility is declared, not inferred, per srd002-tool-contract R5; a rest declaration must state no-op, reversible, or irreversible, and undo delegates per R2.5.

<!-- req: R1.5 -->
### R1.5

srd011-registry R2.1 is amended to admit rest as a fourth ToolDef type alongside exec, boundary, and builtin.

<!-- req: R2 -->
## R2 - Load-Time Generation

<!-- req: R2.1 -->
### R2.1

The registry's factory dispatch per srd011-registry R3 must gain a rest arm that constructs a REST tool from the rest ToolDef fields before validation runs.

<!-- req: R2.2 -->
### R2.2

A malformed rest declaration — missing required field, unknown method, unmatched path placeholder, emits list disagreeing with the mapping — must fail registration at load time with an error naming the declaration and the field.

<!-- req: R2.3 -->
### R2.3

A generated tool must satisfy the whole tool contract of srd002-tool-contract — name, parameters, emits, reversibility, execute, undo — so the validator, prompt assembler, and dispatcher cannot distinguish it from a coded tool.

<!-- req: R2.4 -->
### R2.4

The generated tool's parameters method must report the declared parameter list with locations erased to the Param shape of srd002-tool-contract R4, so manifests and dispatch see ordinary parameters.

<!-- req: R2.5 -->
### R2.5

The generated tool's undo must act on the declared reversibility — nothing for no-op, an error for irreversible, and for reversible declarations the reversal request described by the declaration's undo fields, whose schema this SRD leaves to the release that implements the rollback walk.

<!-- req: R3 -->
## R3 - HTTP Port

<!-- req: R3.1 -->
### R3.1

The HTTP port must accept a request of method, absolute URL, header list, and optional body, and return a response of status code, header list, and body, or a transport error. This is the whole surface; cookies, redirects followed silently, and connection management are the binding's business.

<!-- req: R3.2 -->
### R3.2

The port is a capability the host binds at engine construction per ARCHITECTURE design decision 11; a generated tool holds no network authority beyond it. Native realization is an HTTP client library; component realization is wasi:http.

<!-- req: R3.3 -->
### R3.3

Every request through the port must honour the engine's cancellation token and the declaration's timeout; whichever fires first ends the request.

<!-- req: R3.4 -->
### R3.4

The port binding must be substitutable by a test double, so generated tools are testable with a scripted stub and no live network.

<!-- req: R4 -->
## R4 - Response-to-Signal Mapping

<!-- req: R4.1 -->
### R4.1

The response_mapping must be an ordered list of rules, each with a match clause and a signal. A match clause names a status range (a single code or an inclusive span) and optionally a body predicate (a field path and expected value over a JSON body).

<!-- req: R4.2 -->
### R4.2

Rules must be evaluated in declaration order against the response; the first matching rule's signal is the tool's emitted signal, and its Result output is the response body parsed as JSON, or the raw text when the body is not JSON.

<!-- req: R4.3 -->
### R4.3

A response matching no rule must emit ToolFailed with the status and body captured in the Result's error field.

<!-- req: R4.4 -->
### R4.4

The declaration's derivable signal set is: every signal named by a mapping rule, plus ToolFailed. The validator checks coverage against this set per srd012-validator, which is what keeps a declared tool checkable with no code.

<!-- req: R5 -->
## R5 - Error Taxonomy

<!-- req: R5.1 -->
### R5.1

A transport failure — the port returns no response — must emit ToolFailed with the transport error's rendering in the Result's error field, after the declared retries are exhausted.

<!-- req: R5.2 -->
### R5.2

A response outside every mapping rule is the R4.3 case and must not be retried; only transport failures and responses to idempotent methods within the retry declaration are retried.

<!-- req: R5.3 -->
### R5.3

A schema mismatch — a mapping rule's body predicate names a field path the body does not contain — must be treated as a non-match for that rule, so evaluation falls through to later rules and ultimately to R4.3. A predicate over a non-JSON body is a non-match, not an error.

<!-- req: R5.4 -->
### R5.4

A timeout per R3.3 must emit ToolFailed with a timeout rendering in the error field, distinguishable from a transport failure.

<!-- req: R6 -->
## R6 - Parameter Binding

<!-- req: R6.1 -->
### R6.1

At dispatch, the parameter map built by the data-flow builder must bind into the declaration's locations — path parameters substitute into the endpoint template, query parameters append to the URL, header parameters join the static headers, and the body parameter serializes as the request body.

<!-- req: R6.2 -->
### R6.2

A missing required parameter must fail the dispatch as a tool error before any request is issued, naming the parameter and its location.

<!-- req: R6.3 -->
### R6.3

At most one parameter may declare the body location; a declaration with two is malformed per R2.2.

<!-- req: R6.4 -->
### R6.4

Path and query values must be encoded per URL rules by the binding, never by the declaration author.

<!-- field: non_goals -->
## Non-goals

- We do not import OpenAPI documents. The declaration format above is the contract; an ingestion step that compiles OpenAPI into these declarations can come later without changing the engine.
- We do not specify authentication flows. Static headers carry what a fixed credential needs; token refresh, OAuth, and signing are outside this SRD.
- We do not support streaming responses. A response is complete before mapping runs.
- We do not transform response bodies beyond the mapping. What happens to the Result's output is the data-flow builder's contract in srd013-data-flow.
- We do not name an HTTP client library in contract language. Bindings are realizations per ARCHITECTURE design decision 9.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The rest ToolDef carries endpoint, method, response_mapping, timeout, retry, headers, and located parameters, validates placeholder and emits-list agreement, declares reversibility, and joins srd011's type list as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)

<!-- ac: AC2 -->
### AC2

The registry factory's rest arm generates a tool satisfying the full tool contract at load time, failing malformed declarations with the declaration and field named, as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

The HTTP port exposes request-response with status, headers, and body, is bound by the host with no ambient authority, honours cancellation and timeout, and substitutes with a scripted stub as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

Response mapping evaluates ordered rules of status ranges and body predicates, emits the first match's signal with the parsed body as output, falls to ToolFailed on no match, and yields a statically derivable signal set as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)
- [R4.3](#r43)
- [R4.4](#r44)

<!-- ac: AC5 -->
### AC5

Transport failures, unmapped responses, predicate mismatches, and timeouts each resolve to a declared signal or ToolFailed per the taxonomy, with retries confined to transport failures and idempotent methods as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
- [R5.4](#r54)

<!-- ac: AC6 -->
### AC6

Dispatch parameters bind into path, query, header, and body locations with URL encoding owned by the binding, a missing required parameter fails before any request, and a second body parameter is malformed as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)
