# WP-26b — Serial bus management, read-only

Origin: owner decisions of 30 November 2026 (WP-26 remainder). Status: CLOSED 1 December 2026 on owner decision, without hardware evidence. Slice 1 (simulator) delivered. Stage 2 was attempted once with owner-named role and operation: the adapter did not speak TP-UART (init answered with an unsupported service byte, silent when idle), nothing reached the bus. Reopening needs TP-UART firmware/wiring and a new owner decision.

Slice 1: `knx bus scan --serial <tty> --source <area.line.device>` runs the unchanged `scan_line` over `TpuartClient` in Active mode and disconnects on every normal and error return and on Ctrl-C (not on SIGKILL); simulator tests cover occupancy, mask-version reads, vacant addresses, timeouts and corrupt or partial frames. A negative L_Data.con (nobody acknowledged) is vacant evidence for a scan probe only; the write/send path still closes the link on it.

## Goal

Read-only bus management over a serial TP-UART-style adapter (ESP32-C6 style adapter, transparent NCN5130 firmware), using the existing serial `ScanTransport` (`impl ScanTransport for TpuartClient` in `crates/knx-net/src/tpuart.rs`). Today scans, downloads and device management are IP-only.

## Staging

1. **Simulator slice first.** Scan through the serial `ScanTransport` against the TP-UART simulator: occupancy and mask-version reads, timeouts, malformed and partial frames, bus-busy and ACK handling. No hardware.
2. **Exactly one live read** over the serial adapter, only after the owner has named the role and the operation beforehand. The target address and role come from private configuration or the environment, never from tracked files, commit messages or logs shared publicly. Record the result as evidence without addresses.
3. Anything beyond the one read needs a new owner decision.

## Forbidden without an owner naming device and operation

Every write: application download, individual-address assignment, device reset, memory or property writes, programming-mode changes. A read of a device on the exclusion list is not allowed either; that list is never contacted, not even by a scan range that would cover it.

## Acceptance

- Simulator tests pass first (unit and integration), including the refusal of any write path from this feature.
- The live read is a single, logged operation with the adapter's active/passive mode stated; how the bus code was tested is stated in the evidence.
- KNOWN_LIMITATIONS says what is verified (one adapter, one read) and what is not; no general serial-adapter compatibility claim.

## Out of scope

KNX USB HID ([WP-53](WP-53-knx-usb-hid-transport.md)), FT1.2 ([WP-54](WP-54-ft12-serial-transport.md)), serial downloads.
