---
id: rel00.9-uc001-checkpoint-state-persistence
title: Checkpoint and State Persistence (Save Timing, Resume, Persistent Adapter)
test_suite: test-rel00.9-checkpoint-state-persistence
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: summary -->
## Summary

The engine calls Checkpoint::save after each tool completes, persisting
the current position and execution record through an adapter supplied at
construction. A halted run resumes via load at the restored position
without re-executing recorded tools. The persistent adapter writes
schema-versioned envelopes through the get/put/scan storage contract,
isolates concurrent runs by key prefix, reassembles the execution from an
ordered scan on resume, and migrates old envelopes on read. This use case
verifies save timing, the resume contract, the key layout, the envelope,
and realization portability end-to-end. Rollback and undo are out of scope.

<!-- field: actor -->
## Actor

Developer running a state machine that must survive a process restart and audit each step

<!-- field: trigger -->
## Trigger

Running the engine with the persistent adapter supplied at construction and resuming after a halt

<!-- field: flow -->
## Flow

- F1: Construct an Engine with the persistent adapter, its storage binding supplied at adapter construction
- F2: Run the dispatch loop from the initial state
- F3: After each tool completes, the engine calls Checkpoint::save with the current Position and full Execution
- F4: The adapter wraps the position and the new execution entry in schema-versioned envelopes
- F5: The adapter puts each envelope under the run's key prefix: the position under its fixed key, the entry under a fixed-width step key
- F6: An equal snapshot writes nothing; an unequal one writes only the new step keys and the replaced position key
- F7: Halt the run (process restart, crash, scheduled suspend, or cancellation at a recorded boundary)
- F8: On resume, construct a new Engine with the same Machine and Registry loaded independently, and an adapter bound to the same store
- F9: Call Checkpoint::load, which gets the position key and scans the run's step-key range
- F10: The scan returns entries in ascending key order, which is dispatch order, and load reassembles the Execution from it
- F11: load unwraps each envelope, migrating any whose schema version predates the current one and failing on any newer, naming both versions
- F12: The engine re-enters the dispatch loop at the restored Position and continues forward without re-executing recorded tools
- F13: A concurrent run writes under its own run prefix, so the two runs' key ranges are disjoint and neither reads the other's state

<!-- field: touchpoints -->
## Touchpoints

| id | target | reason |
| --- | --- | --- |
| T1 | Checkpoint port: save persists Position and Execution after each tool, load restores them on resume (srd009-checkpoint-port R1, R2, R3) |  |
| T2 | Checkpoint wire format: Position serializes as {state, signal} with branches when unresolved, Execution as a JSON array of Entry, the result's output as a serde_json::Value, the receipt as an opaque JSON string (srd009-checkpoint-port R1, R8) |  |
| T3 | Adapter registration: the persistent adapter implements Checkpoint and is supplied through the Engine's constructor; the engine names no concrete adapter (srd009-checkpoint-port R5) |  |
| T4 | In-memory and no-op adapters: NoopCheckpoint is the default when none is supplied; InMemoryCheckpoint stores the last saved position and execution (srd009-checkpoint-port R6, R7) |  |
| T5 | Idempotent save: equal position and execution produce no new snapshot; equality is structural through PartialEq, excluding the result metadata field (srd009-checkpoint-port R8) |  |
| T6 | Storage contract: every adapter read and write goes through get, put, and ordered scan, and scan order is replay order (srd009-checkpoint-port R9) |  |
| T7 | Versioned envelope: every persisted value carries a schema version, old envelopes migrate on read, newer-than-engine envelopes fail naming both versions (srd009-checkpoint-port R10) |  |
| T8 | Adapter contract: the persistent adapter implements Checkpoint entirely through the storage contract, accepts its binding at construction, and propagates storage failures as run-ending errors (srd015-state-persistence R1) |  |
| T9 | Key layout: run-prefixed keys isolate concurrent runs, the position sits under a fixed replaced key, and fixed-width step keys sort in step order (srd015-state-persistence R2) |  |
| T10 | Envelope and migration in the adapter: defined version-to-version migrations applied in sequence on read, and an old-schema run resumes and continues under the current schema (srd015-state-persistence R3) |  |
| T11 | Idempotence at the key level: equal snapshots write nothing, unequal ones write only new step keys and the replaced position key (srd015-state-persistence R4) |  |
| T12 | Realizations: wasi:keyvalue and an embedded store or GlueSQL bind the same contract, and a snapshot written through one restores through the other (srd015-state-persistence R5) |  |

<!-- field: success_criteria -->
## Success criteria

<!-- sc: S1 -->
### S1

The engine calls Checkpoint::save after each tool completes and before the next lookup, passing the current position and full execution, and propagates save errors as run-ending failures

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC2](../software-requirements/srd009-checkpoint-port.md#ac2)

<!-- sc: S2 -->
### S2

load returns the last persisted snapshot and the engine re-enters the dispatch loop at the restored position with machine and registry loaded independently, without re-executing recorded tools

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC3](../software-requirements/srd009-checkpoint-port.md#ac3)

<!-- sc: S3 -->
### S3

The Checkpoint trait, Position, Execution, and Entry types are defined with the wire format specified in R1, and adapters implement Checkpoint and are supplied through the Engine's constructor without the engine naming any concrete adapter

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC1](../software-requirements/srd009-checkpoint-port.md#ac1)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC5](../software-requirements/srd009-checkpoint-port.md#ac5)

<!-- sc: S4 -->
### S4

InMemoryCheckpoint stores the last saved position and execution and errors from load when save was never called, and NoopCheckpoint is the default adapter when none is supplied

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC6](../software-requirements/srd009-checkpoint-port.md#ac6)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC7](../software-requirements/srd009-checkpoint-port.md#ac7)

<!-- sc: S5 -->
### S5

save is idempotent, with equality structural through PartialEq over Position and Execution and a Result comparison that excludes the metadata field

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC8](../software-requirements/srd009-checkpoint-port.md#ac8)

<!-- sc: S6 -->
### S6

The persistent adapter implements Checkpoint entirely through get, put, and ordered scan, accepts its storage binding at construction, propagates storage failures as run-ending errors, errors from load when no snapshot exists, and never tears a write under cancellation

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC1](../software-requirements/srd015-state-persistence.md#ac1)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC9](../software-requirements/srd009-checkpoint-port.md#ac9)

<!-- sc: S7 -->
### S7

Every key is run-prefixed, the position sits under a fixed replaced key, step keys use a fixed-width encoding that sorts in step order for any step count, and keys encode nothing of the machine's name or structure

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)

<!-- sc: S8 -->
### S8

load reassembles the execution from an ordered scan of the run's step-key range plus the position key, and the scan's ascending key order is dispatch order

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC9](../software-requirements/srd009-checkpoint-port.md#ac9)

<!-- sc: S9 -->
### S9

Every persisted value carries the schema-versioned envelope, old envelopes migrate forward in defined version-to-version steps on read, and a load meeting an envelope newer than the engine fails naming both versions

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC3](../software-requirements/srd015-state-persistence.md#ac3)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC10](../software-requirements/srd009-checkpoint-port.md#ac10)

<!-- sc: S10 -->
### S10

A run persisted entirely under an older schema resumes under the current engine with its execution intact and continues saving under the current schema without rewriting old entries

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC3](../software-requirements/srd015-state-persistence.md#ac3)

<!-- sc: S11 -->
### S11

Equal snapshots write nothing at the store, and unequal ones write only the new step keys and the replaced position key, never rewriting existing step keys

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC4](../software-requirements/srd015-state-persistence.md#ac4)

<!-- sc: S12 -->
### S12

Concurrent runs write under disjoint run prefixes and neither observes the other's keys, and a snapshot written through one realization's binding restores through the other

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC5](../software-requirements/srd015-state-persistence.md#ac5)

<!-- sc: S13 -->
### S13

A run cancelled at a recorded boundary leaves a snapshot that resumes cleanly, because the save call and the cancellation check share the same boundary

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC2](../software-requirements/srd009-checkpoint-port.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC8](../software-requirements/srd003-async-dispatcher.md#ac8)

<!-- field: out_of_scope -->
## Out of scope

- Rollback, the rollback walk over Execution calling Tool::undo, and any engine-level rollback semantics (not planned in 00.x; the Tool::undo method stays on the Tool trait but the engine's rollback walk that consumes undo is not specified in srd009 or srd015)
- Undo semantics, reversibility enforcement, and the rollback walk (deferred to a later release)
- Cross-process resume orchestration, scheduling, or transport (srd009 and srd015 define the in-process contract a transport layer would call)
- Branch and merge history over snapshots (removed with the Dolt adapter; content-addressed snapshots are the named route back if a later release wants it)
- Partial rollback, selective undo, or compensation transactions
