# Implementation status

This page lists only work that is still open, partial or planned, grouped by
area. Each item links its detail file. The task list is
[open work](OPEN_WORK.md); the per-ID status of record is the
[ledger](status/LEDGER.md). If this page and the ledger disagree, the ledger
wins.

Delivered work is not repeated here. The dated delivery log with its gate
results (October to November 2026) is archived as
[JOURNAL_2026-10_to_2026-11](history/implementation/JOURNAL_2026-10_to_2026-11.md);
older weeks and the original fragment index are reached from
[the implementation history](history/implementation/README.md), and September
2026 from [its own archive](history/IMPLEMENTATION_STATUS_2026-09.md).
Behaviour boundaries are in [known limitations](KNOWN_LIMITATIONS.md).

## Project editing and engineering views

| ID | Status | Still open |
| --- | --- | --- |
| [WP-51](open-work/WP-51-empty-project-object-name-wizard.md) | Done with boundaries | Real desktop file chooser and Tauri webview unverified; project/installation names stay manual; lint is Oxlint, not ESLint |
| [WP-31](open-work/WP-31-device-editor-unavailable-after-save.md) | Partial | Issue #36 is closed; broader runtime/locking limits and non-exhaustive route coverage remain; programming-state settlement waits for a save without holding the project lock |
| [WP-42](open-work/WP-42-device-configuration-modules.md) | Partial | Format, storage, editor and offline export ship in Alpha 23; no physical device, bus or download path |

## Parameters, objects and modules

| ID | Status | Still open |
| --- | --- | --- |
| [WP-05](open-work/WP-05-parameter-layout-fidelity.md) | In progress | Module/Repeat, templates/text references, remaining layout and Button behaviour |
| [WP-06](open-work/WP-06-communication-object-organisation.md) | Partial, evidence-gated | Broader captions, module placement and folder recomputation |
| [WP-07](open-work/WP-07-module-instance-authority.md) | Partial | No instance/number/write authority beyond the witness; per-instance image values (WP-48 F14): Software-scope acceptance (2 December 2026) for bounded offline per-instance image bytes only; static modules get their `_MI-1` instance and `BaseNumber` + local `Number` objects from the program (ADR-0196, Proposed); ADR-0189 acceptance, Repeat-driven activation and module objects in download images remain open |
| [WP-08](open-work/WP-08-parameter-value-codecs.md) | Evidence-gated | Date, Colour and Picture codecs; today only a bounded Color/Time successor and a checked Date text editor, no native picker or memory codec |

## Programming, download and bus access

| ID | Status | Still open |
| --- | --- | --- |
| [PRG-01](open-work/PRG-01-programming-gaps.md) | In progress; N5 matrix reviewed, first simulator differential recorded | 4 December matrix/runbook independently reviewed; 17 December record covers cells I-N and I-B (hidden slot gets template T, not C); 18 December public-source token census: real product XMLs use `Background` or omit the attribute, explicit `None`/`DefaultValue` only in synthetic fixtures (docs only). `DefaultValue`/absent, physical axis and N4/N5/N6/N14 stay open. No new runtime or hardware acceptance (KNX-compatible, hardware-untested) |
| [S2-05](open-work/S2-05-result-and-settlement.md) | Done with boundaries | Software-complete (1 December 2026); the `Download_Flag` clear time is parked as [WP-55](open-work/WP-55-download-flag-clear-time.md); general source equivalence is not a goal ([limits](KNOWN_LIMITATIONS.md#catalogue-system2-download-limits)) |
| [WP-09](open-work/WP-09-offline-image-evidence.md) | Evidence-gated | Offline image evidence gates |
| [WP-14](open-work/WP-14-offline-family-outcomes.md) | Evidence-gated | Complete offline family outcomes (System 1/B/300). System B: an offline image builder ships (relative segments, generated tables, module objects, object numbers up to 65535; table span is inference `systemb-object-table-span`); nothing plans or downloads it yet |
| [WP-26](open-work/WP-26-status-bar-bus-connection.md) | Done with boundaries | IP controller/footer, Linux TP-UART connect and passive USB-serial candidates ship; no physical-compatibility claim beyond the recorded evidence; USB HID ([WP-53](open-work/WP-53-knx-usb-hid-transport.md)), FT1.2 ([WP-54](open-work/WP-54-ft12-serial-transport.md)) and serial device management ([WP-26b](open-work/WP-26b-serial-bus-management-readonly.md): slice 1, a simulator-tested serial line scan, delivered and closed without hardware evidence) are separate |
| [WP-29](open-work/WP-29-knxnet-ip-tcp-tunnelling.md) | Partial, experimental | No real-gateway interoperability verified (loopback/simulator only); other device workflows stay UDP-only |

## Import and model evidence

| ID | Status | Still open |
| --- | --- | --- |
| [WP-10](open-work/WP-10-import-and-model-evidence.md) | Input-gated | Import and model evidence including issue #7; MODEL-05 explicitly deferred |

## Platforms and acceptance

| ID | Status | Still open |
| --- | --- | --- |
| [WP-11](open-work/WP-11-native-linux-acceptance.md) | In progress | Native Linux acceptance has no whole-package closure; the 2026-12-02 Slice 1/2 published receipts are withdrawn (no executable result files; re-check 0/9 cells, Q12 untested) — Slice 1 unverified/blocked, Slice 2 blocked. Orca, Firefox and the newer-Mesa AppImage stay untested |
| [WP-50](open-work/WP-50-windows-desktop.md) | Planned, docs-only | ADR-0192 Proposed; porting waits for an owner-provided Windows 11 x64 machine; no Windows support today |
| [WP-52](open-work/WP-52-windows-docker-storage-guidance.md) | Delivered with bounded evidence | Guide text (52.1, 52.2); procedure run once on Windows 11 with Docker Desktop 29.10.1 and fictional data (52.3); no performance measurement, Windows Home untested |
| [WP-12](open-work/WP-12-field-evidence-and-owner-acceptance.md) | Open | Tester-owned writable hardware welcome (owner 8 Dec); own installation stays consent-gated |
| [WP-56](open-work/WP-56-home-assistant-export.md) | Planned | Home Assistant export (#156): research note first; no code |

## Release, gates and decisions

| ID | Status | Still open |
| --- | --- | --- |
| [REL-01](open-work/REL-01-beta-exit-criteria.md) | Paused | Beta exit criteria accepted; Must criteria not met; waits for an explicit owner release |
| [GATE-01](open-work/GATE-01-test-gate-follow-ups.md) | Parked | Scheduler and three historical timeouts; first package of Beta preparation |
| [OWN-01](open-work/OWN-01-owner-decisions.md) | Open follow-up | SmartSensor follow-up |

## Later scope

| ID | Status | Scope |
| --- | --- | --- |
| [LS-01](open-work/LS-01-automation.md) | Later | Automation and agent writes beyond the rename recipe |
| [LS-03](open-work/LS-03-media-and-procedures.md) | Later | Further media, procedures and differential download |
| [LS-04](open-work/LS-04-statistics-tooling.md) | Later | Statistics tooling |
| [LS-05](open-work/LS-05-humour-copy.md) | Later | Optional humour copy |
| [LS-06](open-work/LS-06-wider-product-scope.md) | Later | Wider product scope |
| [LS-07](open-work/LS-07-optional-hardening.md) | Later | Wider hardening and catalogue cleanup beyond the delivered JSON writers |
| [LS-08](open-work/LS-08-knxproj-writer.md) | Later | Unsigned `.knxproj` writer prototype, not merged; ADR-0028 still holds |
| [LS-09](open-work/LS-09-simulator-task-records.md) | Later | Simulator task records for subtypes 3 and 4, parked branch, not merged |
