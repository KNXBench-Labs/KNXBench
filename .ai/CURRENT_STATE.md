# Restart snapshot — open tracks (observed 2026-11-30)
## WP-52 Windows Docker storage guidance (DONE; owner WebUI main session; observed 2026-12-01)
- Stages 52.1/52.2 delivered as docs only (guide storage advice, guarded migration, `docs/research/wp52-docker-storage-sqlite.md`); 52.3 run once on 2026-12-01 (Windows 11, Docker Desktop 29.10.1, fictional data); status recorded in the WP-52 detail file. Not covered: performance, Windows Home, Docker updates. No bus/hardware/release/deploy.
## WP-05 parameter layout fidelity (PARKED; owner WebUI; observed 2026-11-30 08:41)
- Owner decisions of 29 November 2026 are delivered (translated Button template fill, owner axis-tooltip wording). `CollapseIfEmpty` stays unchanged until a primary source gives its value type.
- Next: Repeat-scoped Button coverage, historical Button rows without `element_id` and axis-query budget reuse need evidence; WP-06 open items wait for owner decisions. No bus/hardware/release/deploy.
## WP-50 Windows desktop feasibility (WAITING; owner Windows coordinator; observed 2026-11-30 08:41)
- ADR-0192 is Proposed (docs-only Slice 3a); no port, native proof or Windows support. cargo-xwin/SDK route CLOSED (cache and tools deleted at owner request); llvm-mingw STOPPED at the pinned Cephes FIXME (upstream #64 open).
- Next: owner-provided Windows 11 x64 machine or NEW VM (MSVC), not the existing analysis VM; no VM creation/install authority. Publication needs independent review plus package gate. No bus/hardware/release/deploy.
## WP-55 Download_Flag clear time (PARKED, hardware-gated; observed 2026-12-01)
- S2-05 closed software-side by owner decisions Q1–Q5 of 1 December 2026: status page shrunk, chronicle in `docs/status/2026-12-01-s2-05-chronicle.md`, limits in `docs/limitations/system2-download-limits.md`, parked hardware-gated WP-55 (Download_Flag clear time). Closeout branch docs/s2-05-closeout-20261201 is not merged or pushed. Next: owner names device and operation for a read-only observation. No bus/hardware/VM/release/deploy.
## Release and beta holds (PAUSED; owner decisions; observed 2026-11-30 08:41)
- REL-01/beta PAUSED until explicit owner release; Alpha 23 is released and `main` is open. Owner round 1 (29 November 2026, ADR-0193) recorded Q1–Q10; follow-ups GATE-01 (Q9, first beta-preparation package), website/story privacy copy (Q7), LS-02 branch check (Q10).
- WP-52 (Windows Docker storage guidance) is delivered with bounded evidence. No bus, hardware, release or deployment authority.
## Stored device-profile consumer (PAUSED; owner WebUI profile integration; observed 2026-11-30 08:41)
- The stored-profile export is merged. Owner boundary: pause BEFORE the offline firmware-simulator consumer; it has not started and needs explicit owner Go.
- No device, bus, USB, VM, flash or physical-download authority; concurrent writer/path-swap races remain unproven. Evidence `<profile-scratch>/smartsensor-e2e-20261122/`.
## PRG-01 (PARKED at evidence wall; N1–N14 on origin/main; observed 2026-11-30 08:41)
- All four open axes (run-state N4, parameter policies N5, mutation effects N6, recovery N14) end at the evidence wall recorded in `docs/open-work/PRG-01-programming-gaps.md`. Simulator/loopback only; KNX-compatible, hardware-untested.
- Next step needs owner evidence (primary-source rules or authorised device observation) or a decision; no further increment authorised.
## Retained boundaries (STANDING; observed 2026-11-30 08:41)
- Long-standing STANDING acceptance/reference sections and finished tracks live in `.ai/archive/` per `.ai/archive/README.md`; root intentionally stale/dirty, foreign tracks preserved, private bytes stay private.
