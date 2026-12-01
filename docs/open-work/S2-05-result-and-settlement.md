# S2-05 — System-2: result in the device list, report, project settlement

**Priority:** P1. **Status:** closed software-side on 1 December 2026 (owner decision). Origin: GitHub issue #31. No open work remains here; the two leftovers are documented limits.

## State

- Result, report and project settlement ship: bounded result/report, automatic project-belief integration, supervised terminal settlement, the narrow caption-only settlement rule and the finite E1–E17 software matrix consolidation. Contract: [system2-download-result](../contracts/system2-download-result.md).
- #30's allocation mismatch is the firmware clearing the hidden `Download_Flag` octet itself ([research](../research/2026-11-01-up258-post-load-flag-octet.md)). That one octet is tolerated, every other octet is verified strictly. The reporter run of 8 November 2026 finished verified; #30 and #31 are closed. One device, one configuration; System-2 stays experimental.
- No hardware run beyond the reporter's, no bus, hardware, VM, release or deploy authority is granted by this closure.

## Limits

Both are recorded in [System-2 download limits](../limitations/system2-download-limits.md):

1. **Octet clear time unknown.** Whether the firmware clears the `Download_Flag` octet at Load Completed or at the following restart is not established. Parked as [WP-55](WP-55-download-flag-clear-time.md), hardware-gated.
2. **Tolerance is exactly one octet, UP258 only.** Widening needs a second data point ([#22](https://github.com/KNXBench-Labs/KNXBench/issues/22), [WP-12](WP-12-field-evidence-and-owner-acceptance.md)). General per-part source equivalence is struck as a product goal; the [caption-only rule](../status/2026-11-03-s2-caption-settlement-candidate.md) is the end state. An extension needs a concrete case with a primary source and its own WP.

<a id="field-run-8-november-2026"></a>
## References

The field run of 8 November 2026 moved to the chronicle; this anchor keeps old links valid.

- [Chronicle](../status/2026-12-01-s2-05-chronicle.md): software consolidation, former open bullets, [field run of 8 November 2026](../status/2026-12-01-s2-05-chronicle.md#field-run-8-november-2026), [final-step failure update of 28 October 2026](../status/2026-12-01-s2-05-chronicle.md#update-28-october-2026-final-step-failure-category-source-focused-proof).
- [Acceptance, counts and boundaries](../status/2026-10-28-system2-result-integration.md).
- [Software matrix](../status/2026-11-04-s2-05-software-matrix.md), [settlement design](../design/system2-settlement-source-equivalence.md).
