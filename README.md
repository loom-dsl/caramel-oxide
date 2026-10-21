# agent-machine

A state machine engine for agentic loops: it interprets a declarative transition table, enforces scoped toolsets per state, and classifies how each run converged.

## Why this exists

Every agent runs the same loop — observe, decide, act, validate — and when that loop is imperative code, the control flow scatters across callbacks and conditionals that branch on every tool outcome, including outcomes from a language model. A reviewer cannot trace all the paths, and changing the agent's behaviour means changing code. This engine makes the control flow data: a YAML transition table maps each (state, signal) pair to a next state and a tool, and a fixed engine interprets it. Before the first transition the engine proves the table is complete — every referenced tool resolves, every signal a tool can emit is handled in every state that dispatches it, every terminal state is reachable — so an unhandled signal is a load-time error rather than a dead end discovered in production.

The second reason is an experiment. Specification-driven development claims specifications are the source of truth and code serves them, but the claim is rarely tested, because implementers write code while looking at earlier code. These specifications are written to be complete enough that a coding agent produces the implementation from them alone. [Spindle](https://github.com/mesh-intelligence/coding-agent-demo/tree/archive/spindle), the Go engine they came from (parked on coding-agent-demo's archive/spindle branch), is the control: both engines run the same machine definitions, and their transition sequences are compared. A release that cannot be built from its specification is recorded as a specification defect and repaired.

## Architecture

```mermaid
graph TD
    subgraph artifacts["YAML artifacts"]
        M[machine.yaml<br/>transition table]
        P[profile.yaml<br/>tool declarations]
    end

    subgraph crate["agent-machine crate"]
        E[engine<br/>composition root]
        MA[machine<br/>Machine, ValidatedMachine]
        R[registry<br/>name to tool]
        V[validator<br/>load-time checks]
        D[dispatcher<br/>fixed loop, builders, manifest]
        T[tools<br/>Tool trait, exec, file, boundary]
        C[classifier<br/>convergence type]
        TR[tracer<br/>OTel spans]
        CP[checkpoint<br/>save, resume]
    end

    M --> MA
    P --> R
    E --> MA
    E --> R
    E --> V
    E --> D
    V -->|ValidatedMachine| D
    D --> T
    D --> TR
    D --> CP
    D -->|Execution| C

    style V fill:#e8e8e8
    style D fill:#e8e8e8
```

The Validator consumes a `Machine` and returns a `ValidatedMachine`, and the dispatch loop accepts only the latter. Dispatching an unvalidated machine does not compile, so the load-time guarantee is enforced by the type system rather than by a convention a caller can forget.

## Scope and status

None of the engine exists yet. What the repository holds is the specification set and the build automation that checks it; the first implementation target is release 00.0.

Table 1. Specification and implementation counts

| Artifact | Count |
|----------|-------|
| Software requirements documents | 15 |
| Use cases (one per release) | 12 |
| Test suites | 12 |
| Specified test cases | 126 |
| Audit checks over the specification graph | 9 |
| Releases implemented | 0 of 12 |

Releases 00.0 through 00.4 build the core: machine loader, registry, validator, dispatch loop, file and exec tools, the data-flow builder, and dynamic tool resolution. Releases 00.5 and 00.6 add budget control and fault routing, 00.7 and 00.8 add trace instrumentation, 00.9 adds checkpointing and Dolt-backed persistence, and 01.0 adds scoped toolsets. Rollback is deferred to 99.0. See [docs/road-map.yaml](docs/road-map.yaml) for the release list and [docs/SPECIFICATIONS.yaml](docs/SPECIFICATIONS.yaml) for the traceability index.

## How this gets built

Each release is specified end to end before any Rust is written. A software requirements document states numbered requirements and acceptance criteria; a use case describes one end-to-end path through the system and traces its success criteria to those acceptance criteria; a test suite states inputs and expected outputs for every case and traces back to both. Only then does implementation start, and it works from those documents rather than from the reference engine's source.

The chain is checkable in both directions. Every requirement item appears in at least one acceptance criterion, every use-case touchpoint that cites a requirements document names the requirement groups it exercises, and every test case traces to an acceptance criterion or success criterion that exists. Where a document and its source disagreed during the port, the disagreement was recorded rather than smoothed over.

Differential testing closes the loop. Given the same machine definition and inputs, this engine and the Go engine must produce the same sequence of (state, tool, signal) transitions and the same convergence type. Divergence is either a defect in one engine or an ambiguity the specification permitted both readings of, and both are findings.

## Repository layout

```
docs/
  VISION.yaml            goals, success criteria, non-goals
  ARCHITECTURE.yaml      components, interfaces, design decisions
  SPECIFICATIONS.yaml    traceability index across every artifact
  road-map.yaml          releases and the use case each delivers
  constitutions/         rules governing documents, code, tests, interfaces
  engineering/           practices above the code and architecture
  specs/
    software-requirements/  numbered requirements per component
    use-cases/              one tracer bullet per release
    test-suites/            inputs and expected outputs per release
xtask/                   build automation: audit, test-release, ci
```

## Technology choices

Rust, because sum types make the signal taxonomy and the four convergence types exhaustive: adding a variant fails compilation at every match rather than falling through a default branch. Ownership removes the aliasing bugs a concurrent dispatcher would otherwise carry, and the absence of a runtime lets a consuming binary embed the library without inheriting a scheduler.

State persistence through a key-value storage port with schema-versioned envelopes, because get/put/scan is the contract every target satisfies — wasi:keyvalue in a WASM component, an embedded store natively — and versioning carried by the envelope outlives any one backend. Tokio for async, with cancellation carried explicitly through a token rather than left to future-drop, so a cancelled run halts at a recorded boundary and stays resumable. The rest of the stack and the reasoning behind each choice is in [docs/ARCHITECTURE.yaml](docs/ARCHITECTURE.yaml).

## Build and test

The engine does not exist yet; what builds today is the build automation and the specification audit. One command runs everything:

```bash
cargo xtask ci
```

That chains formatting, lints, tests, the specification audit, and a dependency advisory check, stopping at the first failure. The advisory stage runs [cargo-audit](https://github.com/rustsec/rustsec) against the RustSec database when it is installed (`cargo install cargo-audit`) and skips with a printed notice when it is not, so the gate needs no tool beyond cargo to pass. The audit runs on its own too, and reports every problem it finds in one pass rather than the first:

```bash
cargo xtask audit
```

It validates the docs tree against the formats [docs/constitutions/design.yaml](docs/constitutions/design.yaml) defines — requirement id shapes, acceptance criterion coverage, the traceability chain from requirements through use cases to test suites, index resolution, filename conventions, and test function naming. Individual checks stay plain cargo:

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Integration tests are organized per release, one directory per release and one file per use case, so any scope runs on its own. Until a release is implemented there is nothing for these to run:

```bash
cargo xtask test-release --rel 00.0
cargo test --test rel00_0
cargo test rel00_0_uc001
```
