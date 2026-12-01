# System-2 download limits

[Current summary](../KNOWN_LIMITATIONS.md#catalogue-system2-download-limits)

Recorded 1 December 2026 when [S2-05](../open-work/S2-05-result-and-settlement.md) closed software-side (owner decision). History: [S2-05 chronicle](../status/2026-12-01-s2-05-chronicle.md).

- **Clear time of the `Download_Flag` octet.** The firmware clears this hidden octet itself ([research](../research/2026-11-01-up258-post-load-flag-octet.md)). The only read-back follows Load Completed, so clearing at Load Completed versus at the following restart is not established. Settling it needs a hardware observation; it is parked as [WP-55](../open-work/WP-55-download-flag-clear-time.md) and nothing is built until the owner names device and operation.
- **Tolerance scope.** Exactly this one octet, for the UP258 preparation only; every other octet is verified strictly. Widening needs a second data point (#22, [WP-12](../open-work/WP-12-field-evidence-and-owner-acceptance.md)).
- **Source equivalence.** A verified run credits only parts the current project still states as written, plus the narrow caption-only rule ([acceptance](../status/2026-11-03-s2-caption-settlement-candidate.md)). General per-part source equivalence is not a product goal. An extension needs a concrete case with a primary source and its own WP.
- **Evidence.** One verified download of one device and configuration (reporter run, 8 November 2026); no general System-2 or recovery claim.
