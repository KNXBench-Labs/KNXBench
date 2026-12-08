# WP-12 — Field evidence and owner acceptance (incl. issue #22)

**Status:** Open: external field evidence — **owner decision 8 December 2026:**
WP-12 is reopened for tester-owned hardware. The earlier owner-consent block
(20 and 29 November 2026, Q8) covers the maintainer's own installation and is
unchanged. Listed in [OPEN_WORK](../OPEN_WORK.md); per-ID status of record is
the [ledger](../status/LEDGER.md).

## Task

Separate cases, not one generic hardware test:

- Issue #22: the hardware outcome of the experimental configured System-2
  download for the exact UP 258D12 application (software-tested only), and
  the reporter's consented `system2-declared-segments-v1` run with its offline
  comparison.
- KL-184: a fully silent device during identity reads, and firmware
  responses.
- KL-186: acceptance of adopted plug-in bytes by the originating plug-in
  (only the owner can check it).
- KL-170: probe output from ETS-programmed LittleEndian devices, and review
  of the first real tester download report.
- Device comparison: hardware acceptance of *project → device* and live
  *device → project* adoption.
- A first live legacy (`.vd3`–`.vd5`) download.
- Optional: custom multicast, bridge Route-Back tunnel, other specifically
  identified live gaps.

## Prerequisite

- **Tester-owned hardware is welcome.** Any new device that is writable and
  not installed anywhere can be taken in: a tester offers it, or reports it
  after the fact, with the exact device (manufacturer, article number,
  firmware/application version), the KNXBench build and what was run.
  Read-only runs (`knx device diagnostics … --confirm-read`) come first.
- Writes happen only on the tester's own table hardware, and only for the
  device and operation the tester names and consents to. Reports come through
  the *Device support report*, *Download report* and *Debug report* flows;
  synthetic projects only.
- Devices of the maintainer's own installation stay behind an operation-specific
  owner consent naming device and operation.
- No vendor or KNX Association contact.

## Done when (per case)

The exact build/device/application/operation and original evidence are
verified, outcomes include refusal/unknown, and only the witnessed boundary
is narrowed. Private projects, identity ZIPs and raw device evidence stay out
of Git.

## References

[UP258 goal](../goals/up258-programming-2026-10-18.md) ·
[detector diagnostics](../research/2026-10-18-up258-device-diagnostics.md) ·
[eleven devices](../research/2026-10-18-device-diagnostics-eleven-devices.md) ·
[house run](../research/2026-10-18-house-device-diagnostics.md) ·
[plug-in contract](../contracts/plugin-data-adoption.md) ·
[comparison adoption](../contracts/alpha16-comparison-adoption.md) ·
[ADR-0121](../adr/0121-tester-download-reports.md) ·
[history](../history/OPEN_WORK_2026-10-25.md#wp-12--field-evidence-and-owner-acceptance)
