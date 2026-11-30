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
| [WP-51](open-work/WP-51-empty-project-object-name-wizard.md) | Partial, in progress | Rest of 51.3 and 51.4; ESLint is not runnable (web uses only `tsc`); preview editing is only mocked per target class; user docs |
| [WP-31](open-work/WP-31-device-editor-unavailable-after-save.md) | Partial | Issue #36 is closed; broader runtime/locking limits and non-exhaustive route coverage remain; programming-state settlement still waits during a save |
| [WP-42](open-work/WP-42-device-configuration-modules.md) | Partial | Format, storage, editor and offline export ship in Alpha 23; no physical device, bus or download path |

## Parameters, objects and modules

| ID | Status | Still open |
| --- | --- | --- |
| [WP-05](open-work/WP-05-parameter-layout-fidelity.md) | In progress | Module/Repeat, templates/text references, remaining layout and Button behaviour |
| [WP-06](open-work/WP-06-communication-object-organisation.md) | Partial, evidence-gated | Broader captions, module placement and folder recomputation |
| [WP-07](open-work/WP-07-module-instance-authority.md) | Partial | No instance/number/write authority beyond the witness; per-instance image values (devices with module-qualified stored values refuse download) |
| [WP-08](open-work/WP-08-parameter-value-codecs.md) | Evidence-gated | Date, Colour and Picture codecs; today only a bounded Color/Time successor and a checked Date text editor, no native picker or memory codec |

## Programming, download and bus access

| ID | Status | Still open |
| --- | --- | --- |
| [PRG-01](open-work/PRG-01-programming-gaps.md) | In progress, paused at evidence wall | Remaining non-Secure programming gaps need primary-source rules or authorised device observation (KNX-compatible, hardware-untested) |
| [S2-05](open-work/S2-05-result-and-settlement.md) | Partial | When the firmware clears the `Download_Flag` octet, and general source equivalence |
| [WP-09](open-work/WP-09-offline-image-evidence.md) | Evidence-gated | Offline image evidence gates |
| [WP-14](open-work/WP-14-offline-family-outcomes.md) | Evidence-gated | Complete offline family outcomes (System 1/B/300) |
| [WP-26](open-work/WP-26-status-bar-bus-connection.md) | Partial | Wider hardware and protocol limits; the USB-serial listing is not a complete census or compatibility check |
| [WP-29](open-work/WP-29-knxnet-ip-tcp-tunnelling.md) | Partial, experimental | No real-gateway interoperability verified (loopback/simulator only); other device workflows stay UDP-only |

## Import and model evidence

| ID | Status | Still open |
| --- | --- | --- |
| [WP-10](open-work/WP-10-import-and-model-evidence.md) | Input-gated | Import and model evidence including issue #7; MODEL-05 explicitly deferred |

## Platforms and acceptance

| ID | Status | Still open |
| --- | --- | --- |
| [WP-11](open-work/WP-11-native-linux-acceptance.md) | In progress | Native Linux acceptance has no whole-package closure; Orca, Firefox and the newer-Mesa AppImage stay untested |
| [WP-50](open-work/WP-50-windows-desktop.md) | Planned, docs-only | ADR-0192 Proposed; porting waits for an owner-provided Windows 11 x64 machine; no Windows support today |
| [WP-52](open-work/WP-52-windows-docker-storage-guidance.md) | Planned | Awaiting the implementation go-ahead |
| [WP-12](open-work/WP-12-field-evidence-and-owner-acceptance.md) | Blocked | Field evidence needs owner consent; none given (29 Nov) |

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

## Moved fragments

These two old fragments are still linked from the roadmap; they now live in the archive.

<a id="monitoring-snapshot-export--source-delivery"></a>
- [Monitoring snapshot export: source delivery](history/implementation/JOURNAL_2026-10_to_2026-11.md#monitoring-snapshot-export--source-delivery)
<a id="product-column-promotion-repair--source-delivery"></a>
- [Product column promotion repair: source delivery](history/implementation/JOURNAL_2026-10_to_2026-11.md#product-column-promotion-repair--source-delivery)
