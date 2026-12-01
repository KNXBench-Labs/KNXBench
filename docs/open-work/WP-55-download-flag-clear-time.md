# WP-55 — Download_Flag octet clear time

Origin: owner decision of 1 December 2026 (S2-05 closure). Status: **parked, hardware-gated**. No code, no bus, hardware, VM, release or deploy authority.

## Question

When does the firmware clear the hidden `Download_Flag` octet after a System-2 download: at Load Completed, or at the following restart? The reporter run reads the octet back only after Load Completed, so it does not settle this. Evidence so far: [research](../research/2026-11-01-up258-post-load-flag-octet.md).

## Constraints

- Read-only minimal protocol only. Any write needs the owner to name device and operation.
- Nothing is built until the owner names device and operation.
- The tolerance stays as is: exactly this octet, UP258 only, all others strict. Widening needs a second data point (#22, [WP-12](WP-12-field-evidence-and-owner-acceptance.md)).

## Exit

A research note stating the observed clear time with device, firmware and read-back points; then the owner decides whether the tolerance wording or the report needs to change.

Limit: [System-2 download limits](../limitations/system2-download-limits.md). Closed predecessor: [S2-05](S2-05-result-and-settlement.md).
