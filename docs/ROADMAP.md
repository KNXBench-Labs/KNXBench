# Roadmap

What comes next: open work, Beta and Stable preparation, later scope and the
questions that are still open. This file orders work; it does not set status.
The status of each task is in [OPEN_WORK](OPEN_WORK.md) and its detail file;
the per-ID status of record is in the [ledger](status/LEDGER.md).

The former roadmap, with the delivery story of every alpha, work package,
session and cross-cutting topic up to 30 November 2026, is archived
unchanged in [ROADMAP_2026-11-30](history/ROADMAP_2026-11-30.md). All of its
old section links still work there.

## Stage

KNXBench is in alpha (`0.1.0-alpha.N`). The next stage is Beta
(`0.1.0-beta.N`, standard SemVer, REL-01 B-01), then Stable. Beta preparation
stays **paused until the owner explicitly releases it**
([REL-01](open-work/REL-01-beta-exit-criteria.md)). Recorded decisions do not
start Beta and authorise no bus or device write, release or deployment.

## Open work packages

Short summaries from [OPEN_WORK](OPEN_WORK.md); the detail files are binding.

### In progress

- [WP-05](open-work/WP-05-parameter-layout-fidelity.md) — parameter layout
  fidelity: module/Repeat, templates/text references, remaining layout and
  Button behaviour. The next steps need evidence.
- [WP-11](open-work/WP-11-native-linux-acceptance.md) — native Linux
  acceptance: per-slice cells against the target fixed 8 November; no
  whole-package closure. Orca, Firefox and the newer-Mesa AppImage are untested.

### Waiting for a Go or a machine

- [WP-50](open-work/WP-50-windows-desktop.md) — Windows 11 x64 desktop (Tauri
  with embedded server, KNXnet/IP only). ADR-0192 is Proposed; there is no
  Windows port. Porting waits for an owner-provided Windows 11 x64 machine or a
  new MSVC VM.

### Evidence-gated

Clean-room observation is admitted (OWN-01, 8 November); each step still
needs its own primary source or authorised observation.

- [PRG-01](open-work/PRG-01-programming-gaps.md) — non-Secure programming gaps.
  Functional reconstruction of ETS programming/download behaviour across the
  long-term non-Secure scope, including current refusals, with independent
  architecture. The 4 December N5 matrix/runbook is a documentation continuation
  for review; N4/N5/N6/N14 still need evidence. No experiment or implementation go.
- [WP-06](open-work/WP-06-communication-object-organisation.md) — broader
  captions, module placement and folder recomputation.
- [WP-07](open-work/WP-07-module-instance-authority.md) — per-instance image
  values (WP-48 F14): Software-scope acceptance (2 December 2026) for bounded
  offline per-instance image bytes only, not released-product, hardware or
  download acceptance; ADR-0189 acceptance, Repeat activation and module
  ComObjectRef remain open; no authority beyond the counted witness.
- [WP-08](open-work/WP-08-parameter-value-codecs.md) — Date, Colour and
  Picture codecs; no native picker or memory codec yet.
- [WP-09](open-work/WP-09-offline-image-evidence.md) — offline image evidence.
- [WP-10](open-work/WP-10-import-and-model-evidence.md) — import and model
  evidence (incl. issue #7); input-gated, MODEL-05 explicitly deferred.
- [WP-14](open-work/WP-14-offline-family-outcomes.md) — offline family
  outcomes for System 1, B and 300.
- [WP-55](open-work/WP-55-download-flag-clear-time.md) — System-2: when the
  firmware clears the `Download_Flag` octet (parked, hardware-gated). S2-05 is
  closed software-side; general source equivalence is not a goal.

### Transport, hardware and runtime limits

- [WP-26b](open-work/WP-26b-serial-bus-management-readonly.md) — read-only
  bus management over the serial adapter: simulator slice delivered; closed 1 December 2026 without hardware evidence (the one live read attempt did not reach the bus).
- [WP-53](open-work/WP-53-knx-usb-hid-transport.md) — KNX USB HID transport;
  research only, no hardware.
- [WP-54](open-work/WP-54-ft12-serial-transport.md) — FT1.2 serial transport;
  research only.
- [WP-29](open-work/WP-29-knxnet-ip-tcp-tunnelling.md) — TCP tunnelling:
  real-gateway interoperability (loopback/simulator evidence only) and TCP for
  the other device workflows. UDP stays the default, without fallback.
- [WP-31](open-work/WP-31-device-editor-unavailable-after-save.md) —
  programming-state settlement still waits during a save; broader
  runtime/locking limits and route coverage remain.

### Blocked or later items

- [WP-12](open-work/WP-12-field-evidence-and-owner-acceptance.md) — field
  evidence and owner acceptance. Open for tester-owned writable hardware
  (owner, 8 December); the maintainer's own installation stays consent-gated.
- [WP-56](open-work/WP-56-home-assistant-export.md) — Home Assistant export
  (#156). Planned: research note first, no code.
- [WP-42](open-work/WP-42-device-configuration-modules.md) — pixel-accurate
  device preview (owner Q15). Downloading a configuration to a device needs
  its own qualification and authorisation and is not planned.
  The [joint SmartSensor sequence](open-work/WP-42-device-configuration-modules.md#joint-smartsensor-delivery)
  puts D0 gaps and paired offline firmware ahead of isolated D1 comfort features
  within SmartSensor. It does not reorder the KNXBench roadmap.
- [OWN-01](open-work/OWN-01-owner-decisions.md) — the SmartSensor bootloader
  follow-up is still open.

## Beta preparation

Beta starts only after explicit owner release. The 19-criterion catalogue in
[REL-01](open-work/REL-01-beta-exit-criteria.md) is accepted (ADR-0178,
amended by ADR-0193); its Must cells are not met. REL-01 is the living
checklist; the current state of each criterion is there, not here.

Order once Beta preparation is released:

1. [GATE-01](open-work/GATE-01-test-gate-follow-ups.md) is the first package
   (owner, 29 November, Q9): B-16 needs two green `run_package_gate.py --full`
   runs in a row without a historical timeout.
2. The remaining Must criteria by group:
   - data integrity and file formats: B-02 written compatibility promise,
     B-03 upgrade test from pinned release fixtures, B-04 no open data-loss
     defect;
   - declared programming scope: B-05 declared family list, B-06 System-2,
     B-07 recovery-gated address writes stay gated;
   - core workflows: B-10 device editor does not hang, B-11 ETS import scope
     is declared;
   - platforms and release mechanics: B-14 transport scope, B-17 stage-aware
     texts, B-18 Docker channel.
3. The Should criteria (B-08, B-09, B-12, B-13, B-15, B-19), or a recorded
   owner waiver for each.

Decisions already recorded for these criteria (OWN-01, ADR-0193):

- B-05/B-08: simulator-only families may be declared, each visibly labelled
  with its evidence class; everything outside the list stays refused with a
  reason. The list itself is not yet written.
- B-06: System-2 ships as experimental with its own consent text.
- B-11: the public samples suffice; ETS 5.7 is declared supported for Beta.
  The supported ETS versions still have to go into the release notes.
- B-18: prerelease channel `next`; `latest` follows only the newest verified
  Stable from the first Stable on; during Beta the Alpha rule applies.
- Q7: a website / Evolution Story privacy review copy is its own package
  (Should, no Beta blocker).

Not required for Beta (REL-01): KNX Secure, `.knxproj` export,
multi-installation projects (MODEL-05), lifting the recovery-gated address
writes, full parameter-layout fidelity, module authority and codecs (WP-05 to
WP-09, WP-14, provided B-13 holds), Docker image signing and later scope.

## Stable preparation

No Stable catalogue exists yet. Recorded so far: Docker image signing is
required before the first Stable release, and from the first Stable on
`latest` follows only the newest verified Stable (ADR-0193, Q5).

## Docker signing design before the first stable release

The [bounded proposal](research/2026-10-27-docker-image-signing-design.md)
records exact release-workflow identity, signed-index verification, staged
promotion and recovery requirements. It recommends keyless Cosign signing of
the final multi-architecture image-index digest with the release workflow's
identity. The owner accepted the design on 29 November 2026
([OWN-01 Q6](open-work/OWN-01-owner-decisions.md#decisions-recorded---29-november-2026));
implementation waits for Stable preparation, and registry acceptance needs its
own authorisation. No keys, logins or publication now; images remain unsigned.

## Later scope

Each item needs a named requirement and its own architecture or evidence
contract before it is assigned.

- [LS-01](open-work/LS-01-automation.md) — automation and agent writes beyond
  the rename recipe.
- [LS-03](open-work/LS-03-media-and-procedures.md) — further media,
  procedures and differential download.
- [LS-04](open-work/LS-04-statistics-tooling.md) — statistics tooling.
- [LS-05](open-work/LS-05-humour-copy.md) — optional humour copy.
- [LS-06](open-work/LS-06-wider-product-scope.md) — wider product scope.
- [LS-07](open-work/LS-07-optional-hardening.md) — wider hardening and
  catalogue-cleanup extensions.
- [LS-08](open-work/LS-08-knxproj-writer.md) — unsigned `.knxproj` writer
- [LS-09](open-work/LS-09-simulator-task-records.md) — simulator System-2 task records, subtypes 3 and 4
  (parked prototype branch, not reviewed or merged). ADR-0028 (no `.knxproj`
  writer) still holds.

## Open questions

- Independent `.knxproj` samples, especially a module-using schema-23
  project, and an AES-protected ETS6 sample are prerequisites for broader
  import claims ([WP-10](open-work/WP-10-import-and-model-evidence.md)).
- KNX Secure, legacy download and the oversized VD5 case, the KNX `Functions`
  project entity, multi-user support and RF hardware each need their own
  evidence and scope decision. None is scheduled.
- A mutation-capable LLM or MCP surface is not scheduled. It needs a mature
  command, authorisation and revision-bound audit contract; bus and device
  writes stay excluded.
- A generic macro or script API is not scheduled. A future operation template
  needs a deterministic revision-bound preview and one atomic, undoable
  command batch.
- No plugin API is planned (ADR-0025). Extension stays data: product data,
  language packs, CSV and the CLI.
- ADR-0039 phases 3–5 (public mutation invariant) stay deferred
  ([KL-129](KNOWN_LIMITATIONS.md#catalogue-kl-129)).
