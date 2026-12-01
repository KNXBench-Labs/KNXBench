# Restart snapshot — open tracks (observed 2026-11-30)
## WP-26b serial read-only bus management (ACTIVE; owner WebUI main session; observed 2026-11-30 23:50)
Slice 1 on origin/main: `knx bus scan --serial <tty> --source <addr>` over TP-UART, simulator-tested only (read-only, exclusion list enforced). Live read attempted once (owner-named role+target, read-only, nothing reached the bus): the ESP32-C6 USB-serial-JTAG port answered the TP-UART init with an unknown service byte and is silent when idle, so it does not currently speak TP-UART (no TP-UART firmware or transceiver wired). Open: flash/wire TP-UART firmware, then retry; no writes.
## WP-52 Windows Docker storage guidance (PARKED; owner WebUI main session; observed 2026-11-30 14:40)
- Stages 52.1/52.2 delivered as docs only (guide storage advice, guarded migration, `docs/research/wp52-docker-storage-sqlite.md`); 52.3 Windows runtime validation NOT run, procedure unverified. Next: owner authorises a Windows/Docker validation environment. No bus/hardware/release/deploy.
## WP-05 parameter layout fidelity (PARKED; owner WebUI; observed 2026-11-30 08:41)
- Owner decisions of 29 November 2026 are delivered (translated Button template fill, owner axis-tooltip wording). `CollapseIfEmpty` stays unchanged until a primary source gives its value type.
- Next: Repeat-scoped Button coverage, historical Button rows without `element_id` and axis-query budget reuse need evidence; WP-06 open items wait for owner decisions. No bus/hardware/release/deploy.
## WP-50 Windows desktop feasibility (WAITING; owner Windows coordinator; observed 2026-11-30 08:41)
- ADR-0192 is Proposed (docs-only Slice 3a); no port, native proof or Windows support. cargo-xwin/SDK route CLOSED (cache and tools deleted at owner request); llvm-mingw STOPPED at the pinned Cephes FIXME (upstream #64 open).
- Next: owner-provided Windows 11 x64 machine or NEW VM (MSVC), not the existing analysis VM; no VM creation/install authority. Publication needs independent review plus package gate. No bus/hardware/release/deploy.
## Release and beta holds (PAUSED; owner decisions; observed 2026-11-30 08:41)
- REL-01/beta PAUSED until explicit owner release; Alpha 23 is released and `main` is open. Owner round 1 (29 November 2026, ADR-0193) recorded Q1–Q10; follow-ups GATE-01 (Q9, first beta-preparation package), website/story privacy copy (Q7), LS-02 branch check (Q10).
- WP-52 (Windows Docker storage guidance) is a recorded plan awaiting implementation Go. No bus, hardware, VM, release or deployment authority.
## Stored device-profile consumer (PAUSED; owner WebUI profile integration; observed 2026-11-30 08:41)
- The stored-profile export is merged. Owner boundary: pause BEFORE the offline firmware-simulator consumer; it has not started and needs explicit owner Go.
- No device, bus, USB, VM, flash or physical-download authority; concurrent writer/path-swap races remain unproven. Evidence `<profile-scratch>/smartsensor-e2e-20261122/`.
## PRG-01 (PARKED at evidence wall; N1–N14 on origin/main; observed 2026-11-30 08:41)
- All four open axes (run-state N4, parameter policies N5, mutation effects N6, recovery N14) end at the evidence wall recorded in `docs/open-work/PRG-01-programming-gaps.md`. Simulator/loopback only; KNX-compatible, hardware-untested.
- Next step needs owner evidence (primary-source rules or authorised device observation) or a decision; no further increment authorised.
## Retained boundaries (STANDING; observed 2026-11-30 08:41)
- Long-standing STANDING acceptance/reference sections and finished tracks live in `.ai/archive/` per `.ai/archive/README.md`; root intentionally stale/dirty, foreign tracks preserved, private bytes stay private.
