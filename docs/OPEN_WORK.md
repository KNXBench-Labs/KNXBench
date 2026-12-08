# Open work

Current open tasks only; each detail file holds the exact description. Per-ID
status of record stays in the [ledger](status/LEDGER.md); delivered work and
the former dated sections are in the [archive](history/OPEN_WORK_2026-10-25.md).
Status cells hold only what is open; the full cells as of 30 November 2026,
including the delivered WP-37 and WP-49, are in the
[row history](history/OPEN_WORK_2026-11-30.md).

| ID | Task | Status | Details |
| --- | --- | --- | --- |
| WP-56 | Home Assistant: export of group addresses, names and DPTs, plus a possible add-on (#156) | Planned: research note first (what Home Assistant and xknx accept); no code yet | [WP-56](open-work/WP-56-home-assistant-export.md) |
| WP-53 | KNX USB HID transport (research only) | Open, evidence-gated: primary-source research only; no code and no support claim. No HID adapter is available. | [WP-53](open-work/WP-53-knx-usb-hid-transport.md) |
| WP-55 | Download_Flag octet clear time | Parked, hardware-gated (owner decision 1 December 2026): read-only observation only; nothing is built until the owner names device and operation. S2-05 closed software-side; limits in [KNOWN_LIMITATIONS](KNOWN_LIMITATIONS.md#catalogue-system2-download-limits). | [WP-55](open-work/WP-55-download-flag-clear-time.md) |
| WP-54 | FT1.2 serial transport (research only) | Open, evidence-gated: primary-source research only; no code and no support claim. | [WP-54](open-work/WP-54-ft12-serial-transport.md) |
| WP-50 | Windows 11 x64 desktop: native Tauri app with embedded server, KNXnet/IP only (no USB/serial) | Waiting: ADR-0192 is Proposed; there is no Windows port, native proof or Windows support (cargo-xwin closed, llvm-mingw stopped). Porting waits for an owner-provided Windows 11 x64 machine or new MSVC VM. | [WP-50](open-work/WP-50-windows-desktop.md) |
| WP-42 | Device configuration modules: declarative data packages for own-firmware device configuration | Later items only: pixel-accurate device preview (owner Q15); downloading a configuration to a device needs its own qualification and authorisation and is not planned. WP-42.1–42.3 and the stored export ship in Alpha 23. | [WP-42](open-work/WP-42-device-configuration-modules.md) |
| WP-29 | Optional KNXnet/IP TCP tunnelling alongside UDP | Bounded TCP tunnelling ships for the workflows listed in the detail file; UDP stays the default with no fallback. Open: real-gateway interoperability (loopback/simulator evidence only) and TCP for the other device workflows. | [WP-29](open-work/WP-29-knxnet-ip-tcp-tunnelling.md) |
| WP-31 | Device editor unavailable after saving the project (#36) | Open: broader runtime/locking limits and non-exhaustive route coverage remain; programming-state settlement waits for a running save without holding the project lock since 30 Nov 2026 (#36 closed). | [WP-31](open-work/WP-31-device-editor-unavailable-after-save.md) |
| PRG-01 | Close non-Secure programming gaps | 4 December: N5 investigation matrix/runbook drafted for review; four evidence axes remain open. No experiment or implementation approval. | [PRG-01](open-work/PRG-01-programming-gaps.md#confirmed-owner-direction--4-december-2026) |
| WP-05 | Parameter layout fidelity: remaining features | In progress: module/Repeat, templates/text references, remaining layout and Button behaviour stay open. The next carries need evidence. | [WP-05](open-work/WP-05-parameter-layout-fidelity.md) |
| WP-06 | Communication-object organisation: remaining slices | Open: broader captions, module placement and folder recomputation, evidence-gated (clean-room observation admitted 8 Nov). | [WP-06](open-work/WP-06-communication-object-organisation.md) |
| WP-07 | Module-instance authority | Unblocked by owner decision 17 November 2026 ([OWN-01](open-work/OWN-01-owner-decisions.md#decision-recorded--17-november-2026)); the authority ships in Alpha 23 within the counted witness. Software-scope acceptance (2 December 2026), WP-48 F14: bounded offline per-instance image bytes only. Still open: ADR-0189 owner acceptance, Repeat-driven activation, module ComObjectRef; no authority beyond the witness. | [WP-07](open-work/WP-07-module-instance-authority.md) |
| WP-08 | Parameter value codecs (Date, Colour, Picture) | Codec evidence-gated (clean-room observation admitted 8 Nov); bounded Color/Time successor and source-bound checked Date text editor, not a native picker or memory codec | [WP-08](open-work/WP-08-parameter-value-codecs.md) |
| WP-09 | Offline image evidence gates | Evidence-gated; clean-room observation admitted 8 Nov (OWN-01) | [WP-09](open-work/WP-09-offline-image-evidence.md) |
| WP-10 | Import and model evidence (incl. issue #7) | Input-gated; IMPORT-02 first real run 8 Nov (own fictional ETS6 export set, schema 23); MODEL-05 explicitly deferred | [WP-10](open-work/WP-10-import-and-model-evidence.md) |
| WP-11 | Native Linux acceptance | In progress: Slice 1 (binding 2026-12-01, Q1–Q15) retracted 2026-12-02 — published 9-cell/Q12/pure-`wtype` claims withdrawn (no executable result files); parent-verified re-check measured 0/9 cells, Q12 untested; only a narrow single-cell Notes probe is measured (no physical-key attribution). Slice 1 unverified/blocked pending a fresh 9-cell + focus run; Slice 2 withdrawn and blocked. Slices 3–6 pending. Orca, Firefox and the newer-Mesa AppImage stay untested boundaries. | [WP-11](open-work/WP-11-native-linux-acceptance.md) |
| WP-12 | Field evidence and owner acceptance (incl. issue #22) | Open: tester-owned, writable hardware is welcome (owner 8 Dec); the maintainer's own installation stays consent-gated (Q8) | [WP-12](open-work/WP-12-field-evidence-and-owner-acceptance.md) |
| WP-14 | Complete offline family outcomes (System 1/B/300) | Evidence-gated; clean-room observation admitted 8 Nov (OWN-01) | [WP-14](open-work/WP-14-offline-family-outcomes.md) |
| REL-01 | Beta exit criteria: what has to hold before KNXBench leaves alpha | Paused until explicit owner release: 19 criteria accepted (ADR-0178, amended by ADR-0193); Must cells not met. | [REL-01](open-work/REL-01-beta-exit-criteria.md) |
| GATE-01 | Test-gate speed and stability follow-ups | Parked until release preparation (owner 29 Nov, Q9: first beta-preparation package). The scheduler and three historical timeouts are unresolved. | [GATE-01](open-work/GATE-01-test-gate-follow-ups.md) |
| OWN-01 | Recorded owner decisions, deferred items and remaining review | Decisions recorded (latest 29 Nov, grilling round 1). The SmartSensor follow-up is still open. | [OWN-01](open-work/OWN-01-owner-decisions.md) |
| LS-01 | Automation and agent writes beyond the rename recipe | Later scope | [LS-01](open-work/LS-01-automation.md) |
| LS-03 | Further media, procedures and differential download | Later scope | [LS-03](open-work/LS-03-media-and-procedures.md) |
| LS-04 | Statistics tooling | Later scope | [LS-04](open-work/LS-04-statistics-tooling.md) |
| LS-05 | Optional humour copy | Later scope | [LS-05](open-work/LS-05-humour-copy.md) |
| LS-06 | Wider product scope | Later scope | [LS-06](open-work/LS-06-wider-product-scope.md) |
| LS-07 | Optional hardening and catalogue-cleanup extensions | Bounded descriptor-pinned JSON writers delivered; wider hardening and catalogue scope remains later | [LS-07](open-work/LS-07-optional-hardening.md) |
| LS-08 | Unsigned `.knxproj` writer (parked prototype branch) | Later scope (owner 21 Nov): unpublished branch `work/knxproj-writer-20261114`, 11 commits, not reviewed or merged; ADR-0028 (no `.knxproj` writer) still holds; ETS 6.4.1 refuses unsigned archives | [LS-08](open-work/LS-08-knxproj-writer.md) |
| LS-09 | Simulator System-2 task records, subtypes 3 and 4 (parked branch) | Later scope (owner 30 Nov): unpublished branch `feat/simulator-control-records-20261029`, 1 commit on pre-rewrite history, not reviewed or merged; no consumer named | [LS-09](open-work/LS-09-simulator-task-records.md) |
