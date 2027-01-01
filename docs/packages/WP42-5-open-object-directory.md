# WP-42.5: Open object-directory module and mapping contract

Status: slices 1 (format, engine, CLI, fixtures, tests) and 2 (stateless `POST /api/devconf/validate`,
read-only findings display in the device config panel, offline) and the read-only linked group
address display for resolved keys implemented; the differential test against the firmware validator
ran for the controls module (raw object numbers; key resolution not covered). Package not closed.
Contract: [object directory](../contracts/object-directory.md)
Decision: [ADR-0195](../adr/0195-open-object-directory-mapping-contract.md) (Accepted 2026-12-19; implementation needs an explicit Go)
Parent: [WP-42](../open-work/WP-42-device-configuration-modules.md)

## Objective

Define and implement an open, versioned `object-directory` package kind and
the binding reference by symbolic key, with size/direction/DPT validation,
backward compatible with explicit object numbers.

### SmartSensor fit

The [joint SmartSensor shared object model milestone](../open-work/WP-42-device-configuration-modules.md#joint-smartsensor-delivery),
after paired offline acceptance, will assess whether the directory fits the
paired object and binding contract.
It is a candidate for object metadata, not a decision about GA mapping or
feedback ownership. The differential evidence covers raw object numbers only;
it does not establish key resolution or pairing. WP-42.5 remains WAITING.

## Non-goals

- Downloading a profile to a device, any bus, USB, flash or hardware work.
- Group addresses in profiles.
- Using or imitating any closed vendor tool or data.
- Changing stored documents or the raw-number (Q14) path.

## Dependencies

- ADR-0195 accepted with owner decisions recorded (19 December 2026).
- A firmware-side directory example and validator for the differential test
  (private firmware repository; evidence summarised without local paths).
- WP-42.1-42.3 (delivered).

## Scope and owner approval

Owner go-ahead (“Go und merken”), following independent review, covers the partial offline slice 2:
stateless validation of supplied bytes and read-only findings for the stored device profile against
a supplied module and optional directory. This includes server/web tests and contract updates.
On 20 December 2026 the owner additionally authorised the read-only group-address display and the
firmware differential test. The display is implemented; the differential test ran offline (27556 cases, 0 disagreements).
It does not authorize project mutation by validation, bus, hardware, USB,
flash, release or deployment. Broader package closure remains open.

## Allowed files for the format and engine slice

- `docs/contracts/device-configuration-modules.md`, a new directory contract,
  the ADR and WP-42 status lines.
- Devconf engine/codec crate sources and tests, CLI `knx devconf validate`
  inputs, and golden vectors under the existing test fixtures.
- Nothing else; project schema changes only with a separate decision.

## Acceptance checks

- Golden vectors and negative cases from the ADR test plan pass.
- Keyed and raw-number bindings export identical bytes.
- Differential test against the firmware validator agrees on all vectors (**done for the controls module**: `test_devconf_parity.py` in the private firmware repository, 27556 cases, 2780 accepted with identical bytes, 24776 refused by both, 0 problems, seed 20261115; keyed rows are not covered because the firmware side has no directory).
- `python3 tools/run_package_gate.py --base origin/main` passes.
- `python3 tools/check_local_info.py` passes.

## Budget

Proposed, pending owner approval: one planning/contract package, then one
implementation package, then one review package.

## Reviewer

Pending owner assignment.
