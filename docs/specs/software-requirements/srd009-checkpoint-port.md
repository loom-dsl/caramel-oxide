---
id: srd009-checkpoint-port
title: Checkpoint Port (Serialize, Restore, Adapter Pattern)
---

<!-- field: problem -->
## Problem

The engine's position reduces to two values: the current state and the last
signal. After any tool completes, the engine can serialize that position
alongside the execution record and resume later from the restored snapshot.
Together these make a run replayable and auditable without re-executing
tools.

An earlier design coupled the persistence contract to one storage backend —
first as engine calls a versioned SQL database would re-implement, later as
an adapter specified against that one database. Both couplings die the same
way: the moment a second backend matters, the contract turns out to belong
to the first one.

We separate the port from the adapters and narrow what adapters must
provide. This SRD defines the Checkpoint trait — what gets persisted, when
the engine calls save, what the resume contract guarantees, the wire format
Position, Execution, and Result serialize to — and the storage contract
behind it: three key-value operations and a versioned envelope, per
ARCHITECTURE design decision 12. The in-memory and no-op adapters ship with
the engine; the persistent adapter is srd015-state-persistence.

<!-- field: goals -->
## Goals

- G1: Define a Checkpoint port that serializes engine position and execution and restores them on resume
- G2: Specify when the engine calls save so a snapshot exists after every tool completion
- G3: Specify the resume contract so the engine re-enters the dispatch loop at the restored position
- G4: Specify the wire format Position, Execution, and Result serialize to, so adapters share one encoding
- G5: Make the storage backend injectable so adapters arrive through the Engine's constructor
- G6: Ship an in-memory reference adapter and a no-op adapter alongside the port
- G7: Narrow the storage contract to get, put, and ordered scan so the least capable target satisfies it natively
- G8: Version every persisted envelope so state outlives any one schema and any one store

<!-- req: R1 -->
## R1 - Checkpoint Port Trait

<!-- req: R1.1 -->
### R1.1

The Checkpoint trait must declare an async save method accepting a Position, an Execution, and the engine's cancellation token (the construction-time binding of ARCHITECTURE design decision 9), returning Result<(), CheckpointError>.

<!-- req: R1.2 -->
### R1.2

The Checkpoint trait must declare an async load method accepting the engine's cancellation token and returning Result<(Position, Execution), CheckpointError>.

<!-- req: R1.3 -->
### R1.3

The Position type must hold a current_state (String), a last_signal (Signal), and — when serialized during a fan-out — the per-branch positions of srd016-parallel-machines R3.2, and nothing else. Outside a fan-out the branch collection is empty and the position reduces to the two scalar values.

<!-- req: R1.4 -->
### R1.4

The Execution type must be a list of Entry values, where each Entry holds the state (String), signal (Signal), tool (String), and result (Result) of one dispatch cycle.

<!-- req: R1.5 -->
### R1.5

The Entry, Position, Execution, and Checkpoint types must be defined in the engine crate so the engine, adapters, and tools share one set of declarations. The trait must be object-safe and require Send and Sync, since adapters are held as trait objects and the dispatch loop may move across tasks.

<!-- req: R1.6 -->
### R1.6

Position must serialize as a JSON object with fields state (string), signal (string), and, when branches are unresolved, branches (array of per-branch state and signal objects keyed by branch entry name per srd016-parallel-machines R3.2), through a serde implementation, so an adapter persists the position in one canonical encoding. The branches field is omitted when empty, so pre-parallel snapshots and sequential runs keep the two-field encoding.

<!-- req: R1.7 -->
### R1.7

Execution must serialize as a JSON array of Entry values, so an adapter persists the ordered execution record in one canonical encoding.

<!-- req: R1.8 -->
### R1.8

Each Entry must serialize as a JSON object with fields state (string), signal (string), tool (string), and result (the Result serialized per R1.9 and R1.10), so an adapter persists one dispatch cycle in one canonical encoding.

<!-- req: R1.9 -->
### R1.9

The Result output field is already a serde_json::Value per srd002-tool-contract R2.2, so it is JSON-serializable by construction and save cannot receive a value it fails to encode. The reference implementation needed a runtime rejection path here because its output field held an arbitrary value; the type makes that path unreachable, and save must not carry a check for a condition the compiler prevents.

<!-- req: R1.10 -->
### R1.10

The Result error field must serialize as a string or null, following directly from its Option<String> type in srd002-tool-contract R2.3. The Result receipt field (srd002-tool-contract R2.5) must serialize as an opaque JSON string the adapter persists and load restores verbatim; the adapter never interprets the receipt. The Result metadata field (srd002-tool-contract R2.4) is not part of the wire format and is not serialized; the receipt field carries the rollback context that metadata held.

<!-- req: R2 -->
## R2 - Save Timing

<!-- req: R2.1 -->
### R2.1

The engine must call Checkpoint::save after each tool completes and before the next Machine::lookup, so a snapshot exists after every dispatch cycle.

<!-- req: R2.2 -->
### R2.2

The engine must pass the current Position and the full Execution (including the just-appended Entry) to save.

<!-- req: R2.3 -->
### R2.3

The engine must propagate a save error to the caller as a run-ending failure; it must not silently continue dispatching after a checkpoint failure.

<!-- req: R2.4 -->
### R2.4

The save call must happen at the same recorded boundary the cancellation check uses (srd003-async-dispatcher R8.2), so a cancelled run's last snapshot reflects the last completed tool.

<!-- req: R3 -->
## R3 - Resume Contract

<!-- req: R3.1 -->
### R3.1

load must return the Position and Execution persisted by the most recent successful save, or an error when no snapshot exists or the snapshot is unreadable.

<!-- req: R3.2 -->
### R3.2

On resume, the engine must re-enter the dispatch loop at the restored Position's current_state and last_signal and continue as if the run had never halted.

<!-- req: R3.3 -->
### R3.3

The engine must load the Machine and Registry independently before calling load, so the checkpoint stores only position and execution, not machine or tool definitions.

<!-- req: R3.4 -->
### R3.4

Resume must not re-execute tools whose Entries already appear in the restored Execution; the engine continues forward from the last recorded position.

<!-- req: R5 -->
## R5 - Adapter Registration

<!-- req: R5.1 -->
### R5.1

Every adapter must implement the Checkpoint trait; adapters implement no other engine-facing trait.

<!-- req: R5.2 -->
### R5.2

The engine must accept a Checkpoint through its constructors (Engine::new and Engine::from_file) and expose it through an accessor method rather than a public field, because the Engine's constructor establishes the invariant that the adapter is wired before the first dispatch.

<!-- req: R5.3 -->
### R5.3

The engine module must not name any concrete adapter; adapters depend on the engine crate's port, never the reverse.

<!-- req: R6 -->
## R6 - In-Memory Adapter

<!-- req: R6.1 -->
### R6.1

An InMemoryCheckpoint adapter must store the last saved Position and Execution in memory and return them from load.

<!-- req: R6.2 -->
### R6.2

InMemoryCheckpoint::save must replace the stored Position and Execution with the values passed in; it must not append to a log or grow unbounded.

<!-- req: R6.3 -->
### R6.3

InMemoryCheckpoint::load must return an error when save has never been called, because there is no snapshot to restore.

<!-- req: R6.4 -->
### R6.4

InMemoryCheckpoint must be Send and Sync, as R1.5 requires of every adapter. Because save takes a shared reference, the adapter holds its snapshot behind a std::sync::Mutex, and it must not hold the guard across an await, per docs/constitutions/rust-style.yaml.

<!-- req: R7 -->
## R7 - No-Op Adapter

<!-- req: R7.1 -->
### R7.1

A NoopCheckpoint adapter must implement the Checkpoint trait with a save method that returns Ok(()) without persisting anything.

<!-- req: R7.2 -->
### R7.2

NoopCheckpoint::load must return an error indicating no snapshot exists, so callers can detect that persistence was disabled. It must not return an empty Position and Execution paired with an error, because a caller that ignores the error would then resume from a fabricated position.

<!-- req: R7.3 -->
### R7.3

NoopCheckpoint must be the default adapter when the caller does not supply one, so runs that do not need persistence pay no overhead.

<!-- req: R8 -->
## R8 - Idempotent Save

<!-- req: R8.1 -->
### R8.1

A save where the incoming Position and Execution compare equal to the last saved values must be a no-op and must not write a new snapshot to the backend.

<!-- req: R8.2 -->
### R8.2

A non-no-op save must persist exactly one new snapshot; the adapter must not produce duplicate snapshots for a single save call.

<!-- req: R8.3 -->
### R8.3

Equality for R8.1 must be structural equality derived on Position and Execution. Position, Entry, Result, and Signal all derive PartialEq, so the comparison is the derived one and needs no hand-written traversal.

<!-- req: R8.4 -->
### R8.4

Each Entry comparison compares state, signal, tool, and result field by field through the derived implementation. The result output field is a serde_json::Value, whose PartialEq is already structural, so no JSON round-trip is needed to compare it. The error and receipt fields compare as Option<String> and String. The metadata field is not part of the wire format and must be excluded from the comparison, so the derived PartialEq cannot be used on Result directly and a hand-written implementation must skip that one field.

<!-- req: R9 -->
## R9 - Storage Contract

<!-- req: R9.1 -->
### R9.1

The storage contract every persistent adapter implements must be three operations over binary keys and values: get by key, put by key, and scan over a key range returning entries in ascending key order.

<!-- req: R9.2 -->
### R9.2

The port's save and load must be expressible entirely in those three operations, so any store providing ordered key access can be an adapter and none is asked for SQL, transactions, or history.

<!-- req: R9.3 -->
### R9.3

Scan order must be the replay order — an adapter that returns a run's step keys in ascending order has returned its execution in dispatch order, with no sort step in the port.

<!-- req: R9.4 -->
### R9.4

The storage contract is realized natively by an embedded store or an SQL store behind the three operations, and in a wasmCloud component by wasi:keyvalue; realizations are bindings per ARCHITECTURE design decision 9 and appear in no contract language.

<!-- req: R10 -->
## R10 - Versioned Envelope

<!-- req: R10.1 -->
### R10.1

Every value persisted through the storage contract must be wrapped in an envelope carrying a schema version (integer) and the payload, so a reader knows the shape before decoding it.

<!-- req: R10.2 -->
### R10.2

Adapters must migrate on read — a load that encounters an envelope older than the current schema converts it forward before returning, and never writes the migrated form back unless a subsequent save occurs.

<!-- req: R10.3 -->
### R10.3

A load that encounters an envelope newer than the engine's schema must fail with an error naming both versions, never guess at a forward-compatible reading.

<!-- req: R10.4 -->
### R10.4

The envelope, not the store, owns versioning; a snapshot written under an old schema through one adapter must restore under a new engine through another adapter, so persisted state is portable across backends by copy.

<!-- field: non_goals -->
## Non-goals

- We do not implement the Engine, the dispatch loop, or the run entry point. That is srd010-engine and srd003-async-dispatcher.
- We do not implement the Tool trait, the Result struct, or undo semantics. That is srd002-tool-contract.
- We do not implement the Registry or tool name resolution. That is srd011-registry.
- We do not implement a persistent adapter. The versioned key-value adapter, its key layout, and its migration cases are srd015-state-persistence.
- We do not implement the outcome classifier. That is srd008-outcome-classifier.
- We do not implement cross-process resume orchestration, scheduling, or transport. This SRD defines the in-process contract that a transport layer would call.
- We do not implement rollback, the rollback walk over Execution calling Tool::undo, selective undo, or compensation transactions. Rollback is not planned in any 00.x release; the Tool::undo method on the Tool trait stays (existing tools implement it), but the engine's rollback walk that consumes undo is not specified here. A later release may specify that walk; this SRD does not.

<!-- field: acceptance_criteria -->
## Acceptance criteria

<!-- ac: AC1 -->
### AC1

The Checkpoint trait, Position, Execution, and Entry types are defined with async save and load methods and the fields specified in R1, the trait is object-safe and Send plus Sync, and the wire format for Position, Execution, Entry, and the Result output, error, and receipt fields is as specified in R1

<!-- field: traces -->
#### Traces

- [R1.1](#r11)
- [R1.2](#r12)
- [R1.3](#r13)
- [R1.4](#r14)
- [R1.5](#r15)
- [R1.6](#r16)
- [R1.7](#r17)
- [R1.8](#r18)
- [R1.9](#r19)
- [R1.10](#r110)

<!-- ac: AC2 -->
### AC2

The engine calls save after each tool completes and before the next lookup at the same recorded boundary the cancellation check uses, passing the current position and full execution, and propagates save errors as run-ending failures as specified in R2

<!-- field: traces -->
#### Traces

- [R2.1](#r21)
- [R2.2](#r22)
- [R2.3](#r23)
- [R2.4](#r24)

<!-- ac: AC3 -->
### AC3

load returns the last persisted snapshot and the engine re-enters the dispatch loop at the restored position with machine and registry loaded independently, without re-executing recorded tools, as specified in R3

<!-- field: traces -->
#### Traces

- [R3.1](#r31)
- [R3.2](#r32)
- [R3.3](#r33)
- [R3.4](#r34)

<!-- ac: AC5 -->
### AC5

Adapters implement Checkpoint and the engine accepts one through its constructors, exposing it through an accessor without naming any concrete adapter, as specified in R5

<!-- field: traces -->
#### Traces

- [R5.1](#r51)
- [R5.2](#r52)
- [R5.3](#r53)

<!-- ac: AC6 -->
### AC6

InMemoryCheckpoint stores the last saved position and execution, replaces them on save, errors from load when save was never called, and is Send plus Sync with no mutex guard held across an await as specified in R6

<!-- field: traces -->
#### Traces

- [R6.1](#r61)
- [R6.2](#r62)
- [R6.3](#r63)
- [R6.4](#r64)

<!-- ac: AC7 -->
### AC7

NoopCheckpoint implements save as a no-op, returns an error from load rather than an empty snapshot, and is the default adapter when none is supplied as specified in R7

<!-- field: traces -->
#### Traces

- [R7.1](#r71)
- [R7.2](#r72)
- [R7.3](#r73)

<!-- ac: AC8 -->
### AC8

save is idempotent — equal position and execution produce no new snapshot, non-no-op saves produce exactly one new snapshot, equality is structural through PartialEq, and the Result comparison excludes the metadata field via a hand-written implementation as specified in R8

<!-- field: traces -->
#### Traces

- [R8.1](#r81)
- [R8.2](#r82)
- [R8.3](#r83)
- [R8.4](#r84)

<!-- ac: AC9 -->
### AC9

The storage contract is get, put, and ordered scan, save and load are expressible in those three operations, scan order is replay order, and realizations appear only as bindings as specified in R9

<!-- field: traces -->
#### Traces

- [R9.1](#r91)
- [R9.2](#r92)
- [R9.3](#r93)
- [R9.4](#r94)

<!-- ac: AC10 -->
### AC10

Every persisted value carries a schema-versioned envelope, adapters migrate old envelopes on read, refuse newer-than-engine envelopes naming both versions, and persisted state ports across backends by copy as specified in R10

<!-- field: traces -->
#### Traces

- [R10.1](#r101)
- [R10.2](#r102)
- [R10.3](#r103)
- [R10.4](#r104)
