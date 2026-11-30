# LS-09 — Simulator System-2 task records, subtypes 3 and 4 (parked branch)

**Status:** Later scope. Parked on 30 November 2026 during a branch cleanup
(owner: keep and document). Listed in [OPEN_WORK](../OPEN_WORK.md). Not on
`main`, no implementation claim.

## Origin

One commit (`b2deae6db`, 29 October 2026) on the local, unpublished branch
`feat/simulator-control-records-20261029` extends the KNXnet/IP simulator in
`knx-net` (`commissioning/simulator.rs`). It was never reviewed, gated or
merged, and no pull request exists. The branch sits on pre-rewrite history
(merge base with `main` is from 2 September 2026), so the commit has to be
ported onto `origin/main`, not merged.

## What the branch adds beyond `main`

- Subtype 3 `SimulatedTaskPointers` (init, save and PEI-handler addresses) and
  subtype 4 `SimulatedTaskControl1` (interface-object address and count),
  stored as raw offsets without inferred execution semantics.
- `SimulatedSystem2TaskMetadata` per task owner 1 to 3, the additive
  `SimulatedSystem2ExtendedSnapshot` and `preset_system2_task_metadata`, with
  the old public struct literals staying source-compatible.
- Validation of load-control envelopes before any mutation, and completion
  polls scoped to their load cycle.
- About 820 lines of tests in `simulator_system2_state.rs`: independent
  retention per owner, malformed records at every reserved offset, zero
  values as present records, dropped or failed writes, and a roundtrip through
  the real cEMI codec.

## What `main` already has

The subtype 2 `SimulatedTaskSegment`, the subtype 5 `SimulatedTaskControl2`,
the `SimulatedSystem2ObjectState` and `SimulatedSystem2Snapshot` oracles and
`apply_system2_task_control`. `simulator.rs` has grown to about 3200 lines
since the branch was cut, so a cherry-pick is expected to conflict.

## Not established

- Whether subtypes 3 and 4 are needed by any consumer; no open ID names one.
- Why the commit was never submitted. No licence or rights reason is recorded
  in the repository; the commit message gives none.

## Before work resumes

1. Name a consumer that needs subtype 3 or 4 state, or close this item.
2. Port the commit onto fresh `origin/main` and resolve drift in
   `simulator.rs` and the System-2 state tests.
3. Independent review and the change-scoped package gate. The simulator
   stays a test fixture; this adds no bus behaviour.

The local branch is kept as it is. If the local checkout is ever retired,
first secure the branch as a `git bundle` in the backup.
