---
id: test-rel00.9-checkpoint-state-persistence
title: Release 00.9 test suite
release: "00.9"
---
<!-- Copyright (c) 2026 Petar Djukic. All rights reserved. -->
<!-- SPDX-License-Identifier: MIT -->

<!-- field: note | form: "tree" -->
## Note

- tags:
  1. unit
  1. integration
- harness:
  Adapter cases run over in-memory storage bindings that record the get,
  put, and scan operations they receive, so every case is hermetic. Each
  case's test names the Rust function that implements it.

<!-- field: traces -->
## Traces

- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md)

<!-- field: integration_target | form: "tree" -->
## Integration target

- file: tests/rel00_9/uc001.rs
- suite_command: cargo test --test rel00_9
- case_command: cargo test rel00_9_uc001

<!-- field: preconditions -->
## Preconditions

- Cargo workspace initialized with the caramel-oxide crate
- The crate compiles with the 00.9 implementation (save timing, resume, InMemoryCheckpoint, idempotent save, the persistent adapter's key layout, envelope migration, and realization bindings per srd009 R1-R3, R5-R10, and srd015 R1-R5)
- The persistent adapter implemented behind the srd009 Checkpoint port
- No external database; storage bindings are in-memory doubles

<!-- field: test_cases -->
## Test cases

<!-- case: rel00.9-uc001-S1-save-timing-after-each-tool -->
### rel00.9-uc001-S1-save-timing-after-each-tool

S1: Save timing — the engine calls Checkpoint::save after each tool completes and before the next lookup (srd009 R2, AC2).

<!-- field: test -->
#### Test

rel00_9_uc001_s1_save_timing_after_each_tool

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two-cycle (Start -> Mid -> Done) with step1 and step2 tools
- checkpoint: a recording adapter that records every save call
- operation:
  let engine = Engine::with_checkpoint(machine, registry, Box::new(recorder.clone()))?;
  engine.run(&token).await?;

<!-- field: expected -->
#### Expected

- save is called at least twice, once after each tool
- each save receives the full execution accumulated so far
- save is called at the same recorded boundary the cancellation check uses, so the snapshot always reflects the last completed tool

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC2](../software-requirements/srd009-checkpoint-port.md#ac2)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S1](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s1)

<!-- case: rel00.9-uc001-S1-save-error-halts-run -->
### rel00.9-uc001-S1-save-error-halts-run

S1: Save timing — the engine calls Checkpoint::save after each tool completes and before the next lookup (srd009 R2, AC2).

<!-- field: test -->
#### Test

rel00_9_uc001_s1_save_error_halts_run

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: two-cycle
- checkpoint: an adapter returning Err from save
- operation:
  let engine = Engine::with_checkpoint(machine, registry, Box::new(failing))?;
  let err = engine.run(&token).await.unwrap_err();

<!-- field: expected -->
#### Expected

- run returns Err carrying the checkpoint failure as the source
- the dispatcher does not continue dispatching after a save failure

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC2](../software-requirements/srd009-checkpoint-port.md#ac2)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S1](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s1)

<!-- case: rel00.9-uc001-S2-resume-restores-position -->
### rel00.9-uc001-S2-resume-restores-position

S2: Resume — load returns the last persisted snapshot and the engine re-enters at the restored position without re-executing recorded tools (srd009 R3, AC3).

<!-- field: test -->
#### Test

rel00_9_uc001_s2_resume_restores_position

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: one-cycle (Start -> Done)
- checkpoint: InMemoryCheckpoint seeded with a terminal-state position
- operation:
  cp.save(&Position { current_state: "Done".into(), last_signal: tool_done() },
          &execution, &token).await?;
  let exec = engine.resume(&token).await?;

<!-- field: expected -->
#### Expected

- resume returns the restored execution
- no new entries are appended, because the dispatcher halts at the terminal state
- no recorded tool is executed a second time

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC3](../software-requirements/srd009-checkpoint-port.md#ac3)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S2](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s2)

<!-- case: rel00.9-uc001-S3-checkpoint-port-adapter-registration -->
### rel00.9-uc001-S3-checkpoint-port-adapter-registration

S3: Checkpoint port and adapter registration (srd009 AC1, AC5).

<!-- field: test -->
#### Test

rel00_9_uc001_s3_checkpoint_port_adapter_registration

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: one-cycle
- checkpoint: InMemoryCheckpoint
- operation:
  let with_adapter = Engine::with_checkpoint(machine.clone(), registry.clone(),
      Box::new(InMemoryCheckpoint::new()))?;
  let default_engine = Engine::new(machine, registry)?;

<!-- field: expected -->
#### Expected

- the adapter is supplied through the constructor and reached through an accessor, not assigned to a public field, because the constructor establishes that it is wired before the first dispatch
- the default adapter is NoopCheckpoint when none is supplied
- the Checkpoint trait is object-safe and requires Send plus Sync, so the adapter is held as a trait object

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC1](../software-requirements/srd009-checkpoint-port.md#ac1)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC5](../software-requirements/srd009-checkpoint-port.md#ac5)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S3](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s3)

<!-- case: rel00.9-uc001-S4-in-memory-store-and-restore -->
### rel00.9-uc001-S4-in-memory-store-and-restore

S4: InMemoryCheckpoint and NoopCheckpoint (srd009 AC6, AC7).

<!-- field: test -->
#### Test

rel00_9_uc001_s4_in_memory_store_and_restore

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: InMemoryCheckpoint
- position:
  - current_state: Mid
  - last_signal: ToolDone
- execution: one entry
- operation:
  cp.save(&pos, &exec, &token).await?;
  let (loaded_pos, loaded_exec) = cp.load(&token).await?;

<!-- field: expected -->
#### Expected

- load returns the saved Position and Execution
- the adapter holds its snapshot behind a std mutex and never holds the guard across an await

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC6](../software-requirements/srd009-checkpoint-port.md#ac6)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S4](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s4)

<!-- case: rel00.9-uc001-S4-in-memory-load-without-save -->
### rel00.9-uc001-S4-in-memory-load-without-save

S4: InMemoryCheckpoint and NoopCheckpoint (srd009 AC6, AC7).

<!-- field: test -->
#### Test

rel00_9_uc001_s4_in_memory_load_without_save

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: InMemoryCheckpoint with no save called
- operation: let err = cp.load(&token).await.unwrap_err();

<!-- field: expected -->
#### Expected

- load returns Err

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC6](../software-requirements/srd009-checkpoint-port.md#ac6)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S4](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s4)

<!-- case: rel00.9-uc001-S4-noop-load-error -->
### rel00.9-uc001-S4-noop-load-error

S4: InMemoryCheckpoint and NoopCheckpoint (srd009 AC6, AC7).

<!-- field: test -->
#### Test

rel00_9_uc001_s4_noop_load_error

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: NoopCheckpoint
- operation: let err = cp.load(&token).await.unwrap_err();

<!-- field: expected -->
#### Expected

- load returns Err indicating no snapshot exists
- load does not return an empty Position and Execution alongside the error, so a caller that ignores the error cannot resume from a fabricated position

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC7](../software-requirements/srd009-checkpoint-port.md#ac7)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S4](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s4)

<!-- case: rel00.9-uc001-S5-idempotent-save-skips-equal -->
### rel00.9-uc001-S5-idempotent-save-skips-equal

S5: Idempotent save (srd009 AC8).

<!-- field: test -->
#### Test

rel00_9_uc001_s5_idempotent_save_skips_equal

<!-- field: inputs | form: "tree" -->
#### Inputs

- backend: a counting adapter
- position:
  - current_state: Mid
  - last_signal: ToolDone
- execution: one entry
- operation:
  cp.save(&pos, &exec, &token).await?;
  cp.save(&pos, &exec, &token).await?;

<!-- field: expected -->
#### Expected

- the backend recorded exactly 1 save, because the equal save was skipped
- equality is structural through PartialEq rather than a hand-rolled traversal, and the result comparison skips the metadata field, which is not part of the wire format

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC8](../software-requirements/srd009-checkpoint-port.md#ac8)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S5](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s5)

<!-- case: rel00.9-uc001-S5-idempotent-save-delegates-diff -->
### rel00.9-uc001-S5-idempotent-save-delegates-diff

S5: Idempotent save (srd009 AC8).

<!-- field: test -->
#### Test

rel00_9_uc001_s5_idempotent_save_delegates_diff

<!-- field: inputs | form: "tree" -->
#### Inputs

- backend: a counting adapter
- operation:
  cp.save(&Position { current_state: "s1".into(), .. }, &exec, &token).await?;
  cp.save(&Position { current_state: "s2".into(), .. }, &exec, &token).await?;

<!-- field: expected -->
#### Expected

- the backend recorded exactly 2 saves, because each non-equal save reaches the backend

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC8](../software-requirements/srd009-checkpoint-port.md#ac8)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S5](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s5)

<!-- case: rel00.9-uc001-S6-adapter-implements-checkpoint-over-get-put-scan -->
### rel00.9-uc001-S6-adapter-implements-checkpoint-over-get-put-scan

S6: Adapter contract over the storage operations (srd015 AC1, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s6_adapter_implements_checkpoint_over_get_put_scan

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a recording in-memory store binding
- operation: run a two-cycle machine, then load

<!-- field: expected -->
#### Expected

- every operation the binding records is a get, a put, or a scan
- load returns the position and execution save persisted

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC1](../software-requirements/srd015-state-persistence.md#ac1)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC9](../software-requirements/srd009-checkpoint-port.md#ac9)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S6](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s6)

<!-- case: rel00.9-uc001-S6-load-errors-when-no-snapshot-exists -->
### rel00.9-uc001-S6-load-errors-when-no-snapshot-exists

S6: Adapter contract over the storage operations (srd015 AC1, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s6_load_errors_when_no_snapshot_exists

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over an empty store
- operation: call load before any save

<!-- field: expected -->
#### Expected

- load returns an error, not an empty snapshot

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC1](../software-requirements/srd015-state-persistence.md#ac1)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S6](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s6)

<!-- case: rel00.9-uc001-S6-storage-failure-ends-the-run -->
### rel00.9-uc001-S6-storage-failure-ends-the-run

S6: Adapter contract over the storage operations (srd015 AC1, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s6_storage_failure_ends_the_run

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a binding scripted to fail the second put
- operation: run a two-cycle machine

<!-- field: expected -->
#### Expected

- the run ends with the save error propagated per srd009 R2.3
- no torn write remains at the store; the first snapshot is intact

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC1](../software-requirements/srd015-state-persistence.md#ac1)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S6](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s6)

<!-- case: rel00.9-uc001-S7-keys-are-run-prefixed-and-machine-agnostic -->
### rel00.9-uc001-S7-keys-are-run-prefixed-and-machine-agnostic

S7-S8: Key layout and scan replay (srd015 AC2, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s7_keys_are_run_prefixed_and_machine_agnostic

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a recording binding
- operation: run the same machine under two run identifiers

<!-- field: expected -->
#### Expected

- every key of each run begins with that run's prefix
- the two runs' key sets are disjoint
- no key embeds the machine's name or state names

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S7](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s7)

<!-- case: rel00.9-uc001-S7-step-keys-sort-in-step-order-past-ten -->
### rel00.9-uc001-S7-step-keys-sort-in-step-order-past-ten

S7-S8: Key layout and scan replay (srd015 AC2, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s7_step_keys_sort_in_step_order_past_ten

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a recording binding
- operation: run a machine for twelve cycles

<!-- field: expected -->
#### Expected

- the twelve step keys sort ascending in step order, with step 10 after step 2

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S7](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s7)

<!-- case: rel00.9-uc001-S8-load-reassembles-execution-from-ordered-scan -->
### rel00.9-uc001-S8-load-reassembles-execution-from-ordered-scan

S7-S8: Key layout and scan replay (srd015 AC2, srd009 AC9).

<!-- field: test -->
#### Test

rel00_9_uc001_s8_load_reassembles_execution_from_ordered_scan

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a store holding five persisted steps
- operation: load

<!-- field: expected -->
#### Expected

- the returned execution lists the five entries in dispatch order
- the adapter issued one scan over the run's step range plus one get for the position

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC9](../software-requirements/srd009-checkpoint-port.md#ac9)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S8](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s8)

<!-- case: rel00.9-uc001-S9-every-persisted-value-carries-the-envelope -->
### rel00.9-uc001-S9-every-persisted-value-carries-the-envelope

S9-S10: Versioned envelope and migration (srd015 AC3, srd009 AC10).

<!-- field: test -->
#### Test

rel00_9_uc001_s9_every_persisted_value_carries_the_envelope

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a recording binding
- operation: run one cycle, inspect the stored bytes

<!-- field: expected -->
#### Expected

- the position value and the entry value each decode as an envelope with the current schema version and a payload

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC3](../software-requirements/srd015-state-persistence.md#ac3)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC10](../software-requirements/srd009-checkpoint-port.md#ac10)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S9](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s9)

<!-- case: rel00.9-uc001-S9-newer-envelope-fails-naming-both-versions -->
### rel00.9-uc001-S9-newer-envelope-fails-naming-both-versions

S9-S10: Versioned envelope and migration (srd015 AC3, srd009 AC10).

<!-- field: test -->
#### Test

rel00_9_uc001_s9_newer_envelope_fails_naming_both_versions

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a store holding an envelope one version ahead
- operation: load

<!-- field: expected -->
#### Expected

- load fails with an error naming the envelope's version and the engine's

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC3](../software-requirements/srd015-state-persistence.md#ac3)
- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC10](../software-requirements/srd009-checkpoint-port.md#ac10)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S9](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s9)

<!-- case: rel00.9-uc001-S10-old-schema-run-migrates-on-read-and-resumes -->
### rel00.9-uc001-S10-old-schema-run-migrates-on-read-and-resumes

S9-S10: Versioned envelope and migration (srd015 AC3, srd009 AC10).

<!-- field: test -->
#### Test

rel00_9_uc001_s10_old_schema_run_migrates_on_read_and_resumes

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a store holding a run persisted under the previous schema version
- operation: load, resume, run one further cycle

<!-- field: expected -->
#### Expected

- load returns the migrated execution intact without writing back
- the resumed run continues and the new step persists under the current schema
- the old entries' stored bytes are unchanged

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC3](../software-requirements/srd015-state-persistence.md#ac3)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S10](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s10)

<!-- case: rel00.9-uc001-S11-equal-snapshot-writes-nothing-unequal-writes-only-new-keys -->
### rel00.9-uc001-S11-equal-snapshot-writes-nothing-unequal-writes-only-new-keys

S11: Idempotence at the key level (srd015 AC4).

<!-- field: test -->
#### Test

rel00_9_uc001_s11_equal_snapshot_writes_nothing_unequal_writes_only_new_keys

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: the persistent adapter over a recording binding
- operation: save a snapshot, save it again unchanged, then save with one appended entry

<!-- field: expected -->
#### Expected

- the second save issues no put
- the third save puts exactly the new step key and the position key
- no existing step key is rewritten

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC4](../software-requirements/srd015-state-persistence.md#ac4)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S11](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s11)

<!-- case: rel00.9-uc001-S12-concurrent-runs-do-not-observe-each-other -->
### rel00.9-uc001-S12-concurrent-runs-do-not-observe-each-other

S12: Isolation and realization portability (srd015 AC2, AC5).

<!-- field: test -->
#### Test

rel00_9_uc001_s12_concurrent_runs_do_not_observe_each_other

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: two persistent adapters over one shared store, distinct run identifiers
- operation: run both machines, then load each

<!-- field: expected -->
#### Expected

- each load returns only its own run's position and execution

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC2](../software-requirements/srd015-state-persistence.md#ac2)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S12](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s12)

<!-- case: rel00.9-uc001-S12-snapshot-ports-across-bindings -->
### rel00.9-uc001-S12-snapshot-ports-across-bindings

S12: Isolation and realization portability (srd015 AC2, AC5).

<!-- field: test -->
#### Test

rel00_9_uc001_s12_snapshot_ports_across_bindings

<!-- field: inputs | form: "tree" -->
#### Inputs

- checkpoint: save through the embedded-store binding, copy the key range into a second binding of a different kind, load through it
- operation: save, copy, load

<!-- field: expected -->
#### Expected

- the loaded position and execution equal the saved ones, because the envelope, not the binding, defines the encoding

<!-- field: traces -->
#### Traces

- [srd015-state-persistence](../software-requirements/srd015-state-persistence.md) [AC5](../software-requirements/srd015-state-persistence.md#ac5)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S12](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s12)

<!-- case: rel00.9-uc001-S13-cancelled-run-resumes-from-last-snapshot -->
### rel00.9-uc001-S13-cancelled-run-resumes-from-last-snapshot

Cancellation leaves a resumable snapshot (srd009 AC2, srd003 AC8).

<!-- field: test -->
#### Test

rel00_9_uc001_s13_cancelled_run_resumes_from_last_snapshot

<!-- field: inputs | form: "tree" -->
#### Inputs

- machine: three-cycle (Start -> Mid -> Late -> Done)
- checkpoint: InMemoryCheckpoint
- operation:
  cancel the token after the second tool completes, await run, then
  construct a fresh engine over the same adapter and call resume

<!-- field: expected -->
#### Expected

- the cancelled run halts with two entries recorded
- the snapshot written before cancellation loads cleanly
- resume continues from the third cycle without re-executing the first two tools
- the adapter abandoned no save partway through, because cancellation is observed only between transactions

<!-- field: traces -->
#### Traces

- [srd009-checkpoint-port](../software-requirements/srd009-checkpoint-port.md) [AC2](../software-requirements/srd009-checkpoint-port.md#ac2)
- [srd003-async-dispatcher](../software-requirements/srd003-async-dispatcher.md) [AC8](../software-requirements/srd003-async-dispatcher.md#ac8)
- [rel00.9-uc001-checkpoint-state-persistence](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md) [S13](../use-cases/rel00.9-uc001-checkpoint-state-persistence.md#s13)
