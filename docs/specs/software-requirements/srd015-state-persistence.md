---
id: srd015-state-persistence
title: State Persistence Adapter (Versioned Key-Value)
---

<!-- field: problem -->
## Problem

The engine's position and execution record survive a process exit only if
an adapter persists them. srd009-checkpoint-port ships in-memory and no-op
adapters, and both vanish with the process; a run that spans a restart, a
crash, or a scheduled suspend needs a snapshot in durable storage.

An earlier revision of this SRD specified that adapter against Dolt, a
versioned SQL database: commit per step, branch per run, a four-table
relational schema. Dolt does not run in a WASM host, and every one of its
load-bearing properties couples the design to one backend — versioning to
its commits, run isolation to its branches, layout to its tables. The
design of record replaces each property with one the storage contract of
srd009-checkpoint-port R9 can carry: versioning moves into the envelope of
R10, run isolation moves into the key layout, and the relational schema
becomes a key scheme over the three operations. What Dolt gave up that
nothing here replaces is branch and merge history over snapshots;
content-addressed snapshots over the same key-value contract are the
route to it if a later release wants branching back.

This SRD defines the persistent adapter: the key layout for positions and
executions, the scan ordering replay depends on, the schema-version
migration cases, and the two named realizations — wasi:keyvalue in a
wasmCloud component, an embedded store or GlueSQL natively.

<!-- field: goals -->
## Goals

- G1: Implement a persistent adapter satisfying the Checkpoint trait and the storage contract of srd009-checkpoint-port R9
- G2: Define a key layout that isolates concurrent runs by prefix and orders a run's steps for scan replay
- G3: Persist every envelope under the versioning rules of srd009-checkpoint-port R10 and migrate old envelopes on read
- G4: Keep the adapter identical in contract across both realizations, so a snapshot written natively restores in a component and back

<!-- req: R1 -->
## R1 - Adapter Contract

<!-- req: R1.1 -->
### R1.1

The persistent adapter must implement the Checkpoint trait from srd009-checkpoint-port, and every read and write it performs must go through the get, put, and scan operations of srd009-checkpoint-port R9 — no operation outside the storage contract.

<!-- req: R1.2 -->
### R1.2

The adapter must accept its storage binding at construction time; the engine names neither the binding nor the adapter, per srd009-checkpoint-port R5.

<!-- req: R1.3 -->
### R1.3

The adapter must return an error from save when a put fails and from load when the store is unreachable or no snapshot exists, propagating per srd009-checkpoint-port R2.3 and R3.1.

<!-- req: R1.4 -->
### R1.4

The adapter must observe the cancellation token between storage operations and never abandon a put partway, so a cancelled save leaves either the prior snapshot or the new one, never a torn write.

<!-- req: R2 -->
## R2 - Key Layout

<!-- req: R2.1 -->
### R2.1

Every key the adapter writes must begin with the run identifier as its prefix, so concurrent runs occupy disjoint key ranges and isolation is a property of the layout, not of the backend.

<!-- req: R2.2 -->
### R2.2

The adapter must write the position under a fixed key within the run prefix, replaced on each save, and each execution entry under a step key within the run prefix whose encoding makes ascending key order equal ascending step order.

<!-- req: R2.3 -->
### R2.3

A scan over a run's step-key range must therefore return the execution in dispatch order per srd009-checkpoint-port R9.3, and load must reassemble the execution from that scan plus the position key.

<!-- req: R2.4 -->
### R2.4

The step-key encoding must order correctly for any step count the budget allows — a fixed-width numeric encoding, so step 10 does not sort before step 2.

<!-- req: R2.5 -->
### R2.5

Keys must not encode the machine's name or structure; the layout is generic across machines, and the run identifier alone distinguishes runs.

<!-- req: R3 -->
## R3 - Envelope and Migration

<!-- req: R3.1 -->
### R3.1

Every value written must carry the envelope of srd009-checkpoint-port R10 — schema version and payload — including the position value and each execution entry.

<!-- req: R3.2 -->
### R3.2

load must migrate any envelope whose version predates the current schema before returning, per srd009-checkpoint-port R10.2, and each supported migration must be a defined mapping from version N to N+1 applied in sequence.

<!-- req: R3.3 -->
### R3.3

load must fail on an envelope newer than the engine's schema, naming both versions, per srd009-checkpoint-port R10.3.

<!-- req: R3.4 -->
### R3.4

A run persisted entirely under an older schema must resume under the current engine with its execution intact, and continue saving under the current schema without rewriting the old entries.

<!-- req: R4 -->
## R4 - Idempotence and Replacement

<!-- req: R4.1 -->
### R4.1

The adapter must honour the idempotent-save contract of srd009-checkpoint-port R8 — an equal snapshot writes nothing, an unequal one writes exactly the changed keys.

<!-- req: R4.2 -->
### R4.2

Because the execution is append-only, a non-no-op save must write only the new step keys and the replaced position key, never rewrite existing step keys.

<!-- req: R5 -->
## R5 - Realizations

<!-- req: R5.1 -->
### R5.1

The component realization must bind the storage contract to wasi:keyvalue, whose get, set, and ordered listing satisfy R9 natively; the adapter adds nothing above the binding.

<!-- req: R5.2 -->
### R5.2

The native realization must bind to an embedded key-value store, or to GlueSQL behind the three operations where a SQL surface is wanted for inspection; either way the contract stays the three operations and the binding is a construction-time choice per ARCHITECTURE design decision 9.

<!-- req: R5.3 -->
### R5.3

A snapshot written through one realization must restore through the other, which follows from R3.1 — the envelope, not the binding, defines the encoding — and must be preserved by every future binding.

<!-- field: non_goals -->
## Non-goals

- We do not implement branch or merge history over snapshots. Dolt provided it; nothing replaces it. Content-addressed snapshots over the same storage contract are the named route if a later release wants branching, and they would be a new SRD.
- We do not implement the storage backends themselves, their durability guarantees, or their deployment. The adapter binds what the host provides.
- We do not define the Checkpoint trait, save timing, the resume contract, the wire format, or the storage contract. All of that is srd009-checkpoint-port; this SRD is one adapter behind it.
- We do not implement cross-process transport, scheduling, or discovery of runs to resume. The run identifier arrives from the caller.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The adapter implements Checkpoint entirely through get, put, and scan, accepts its binding at construction, propagates storage failures, and never tears a write under cancellation as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)

<!-- ac: AC2 -->
### AC2

Keys are run-prefixed for isolation, the position sits under a fixed replaced key, step keys sort in step order under a fixed-width encoding, and load reassembles the execution from an ordered scan as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)
- [R2.5](#r25)

<!-- ac: AC3 -->
### AC3

Every value carries the versioned envelope, old envelopes migrate forward in defined steps on read, newer-than-engine envelopes fail naming both versions, and an old-schema run resumes and continues under the current schema as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC4 -->
### AC4

Equal snapshots write nothing and unequal ones write only new step keys and the replaced position key as specified in R4

<!-- field: traces -->
#### Traces

- [R4.1](#r41)
- [R4.2](#r42)

<!-- ac: AC5 -->
### AC5

wasi:keyvalue and an embedded store or GlueSQL realize the same contract, and a snapshot written through either restores through the other as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)
