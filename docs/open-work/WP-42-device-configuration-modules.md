# WP-42 — Device configuration modules

**Release:** the delivered parts of this package ship in Alpha 23 ([release notes](../releases/alpha23.md)).

Owner request: 14–15 November 2026 (configurable menus, keys and LEDs for a
device with own firmware; KNXBench configures the structure). Owner decisions
15 November 2026: KNXBench stays modular and simple to extend; module data is
kept separate from projects; a device's own configuration is stored in the
project where sensible; independent codec with differential evidence; bindings
only as explicitly entered object numbers; structured preview first.
Decision: [ADR-0175](../adr/0175-device-configuration-modules-are-declarative-data.md).
Contract: [device configuration modules](../contracts/device-configuration-modules.md).

**Status (22 November 2026): WP-42.1–42.3 delivered on main; no open implementation
item.** WP-42.1 `1110bd4ef`; WP-42.2 storage and WP-42.3 editor `df896afe1` with review
fixes `af51c2983`, merged 17 November 2026 as PR !57 (`3a72996b4`, schema 22); the
editor/document corrections of WP-48.4 are PR #131 (`971653dda`). Not delivered and not
planned here: downloading a configuration to a device (needs its own qualification and
authorisation; the former "WP-42.4" label is not a package of this file). The row left
[OPEN_WORK](../OPEN_WORK.md) on 20 November 2026; a stale-base merge re-added it with
the pre-delivery text. Its text now states the delivered scope (updated with the
stored-document export); it stays listed while that track records the physical download
as a separate follow-up.
The offline, project-read-only stored-document export (`knx devconf export-stored`,
PR #137 `1243d13ca`) is delivered as well; the physical download path stays a separate,
unqualified follow-up.

## Joint SmartSensor delivery

Owner priority accepted 2027-01-01, within SmartSensor only: one project with
separate D0 (bus coupler) and D1 (operating unit) applications, keeping both
original loaders and the mask BCU. Close D0 gaps before isolated D1 comfort work.

1. Audit the D0 gaps against its contract and the D1 integration boundary.
   Prepare only the minimal fixture bindings needed for paired offline
   acceptance; this does not define the shared object model.
2. Next observable acceptance: run the real D0 and D1 applications together
   offline with a simulated BCU. Trace a typed D1 command through D0 to the
   simulated BCU, then an independent incoming value back to D1's feedback
   display; transport acknowledgement alone must not update it. Use fixture
   bindings only; do not infer real device mappings from the result.
3. Only after paired acceptance, define the shared object model as a distinct
   milestone. D1 owns user interaction and feedback rendering; D0 owns bus-side
   mapping and transport. Define object ownership and how object identity, group
   address (GA), datapoint type (DPT), direction and feedback are represented and
   validated. Keep transport acknowledgements distinct from application feedback
   and leave unproven bindings unresolved.
   [WP-42.5](../packages/WP42-5-open-object-directory.md#smartsensor-fit) is only a
   candidate for object metadata and binding validation, not a settled paired
   contract or a source of group addresses.
4. Then validate and export the paired configuration in KNXBench and exercise
   a stored export end to end through that same offline path.
5. Separately qualify original-pair recovery before hardware qualification.
   Device identification, compare, download, verify and recovery workflows are
   future work, not capabilities delivered here.

Evidence is not interchangeable: the November 2026 D1 UI success is historical,
not a current device claim. D1 controls and the firmware-side end-to-end test of
stored KNXBench exports are offline only. D0 evidence covers the silent minimum,
not the paired application. WP-42.5 remains WAITING, the KNXBench consumer track
stays PAUSED, and hardware actions still need separate explicit owner Go.

### D0 firmware milestones

Firmware-side implementation lives in the private OpenFirmware repository; this
list tracks only the KNXBench-visible milestones and their acceptance evidence:

- **WP-42.SS-D0-1** — D0 gap audit and contract closure: every difference
  between the silent D0 minimum and a paired application is either implemented
  or explicitly out of scope, with the contract updated. Evidence: updated
  `BUS-COUPLER-CONTRACT.md` plus the firmware-side offline checks.
- **WP-42.SS-D0-2** — paired offline acceptance (step 2 above): real D0 and D1
  applications together against a simulated BCU, with the traced command and
  feedback path recorded. No real device mapping is inferred.
- **WP-42.SS-D0-3** — shared object model (step 3 above) reflected in KNXBench
  validation and export; WP-42.5 used only after its own package closes.
- **WP-42.SS-D0-4** — recovery qualification gate (step 5 above) remains a
  separate owner decision; no hardware action follows from the offline steps.

## Requested outcome

Edit, validate and export a device's own configuration (for the first device:
menu tree, key actions, LED policies) in KNXBench, from a declarative module
package instead of device-specific code. No bus, download or device action is
part of this work package.

## Bounded packages and actual status

1. **WP-42.1 — format, engine, CLI.** Crate `knx-devconf` (strict JSON,
   types, rules, exports), `knx devconf check|validate|export`, fictional demo
   module and tests. *Delivered* after independent review and the package gate;
   the first device module is differentially tested against its firmware
   outside this repository.
2. **WP-42.2 — storage.** Module packages installed with id, version and
   SHA-256 in the product-data layer; per-device configuration document in the
   project (native schema 22) with one undoable command per apply; a missing
   module keeps the stored document unchanged and read-only. *Delivered*
   (`df896afe1`, `af51c2983`; PR !57 `3a72996b4`). `knx devconf export-stored` exports a
   stored document through a project-read-only CLI path.
3. **WP-42.3 — editor.** Device panel section: attach a module explicitly,
   structured editor (tree tables as trees, other tables as lists, typed field
   editors, reference pickers), live validation with field focus, export
   download. Object numbers are typed by the user; nothing is suggested from
   project data. *Delivered* with 42.2 (server routes
   `apps/knx-server/src/devconf_routes.rs`, web `DeviceConfigPanel`); load/refresh/
   strict-admission corrections in WP-48.4. Module/rule validation is a separate level
   the project edit routes do not run (contract).

Outside this repository: the first device module and its differential tests
against the firmware's own validator are maintained with that firmware.

## Open decisions

- **Decided 22 November 2026 (WP-48.4):** device-configuration documents keep refusing
  the JSON number `-0` (strict parser, integers only); no behaviour change. The knx-app
  test `negative_zero_is_refused_as_a_non_integer_number` and the knx-devconf `-0` case
  pin it. Record: [OWN-01](OWN-01-owner-decisions.md#decision-recorded--22-november-2026-device-configuration--0).
- Pixel-accurate device preview (later, owner Q15).
- Downloading a configuration to a device: needs its own qualification and
  explicit authorisation; not planned here.
- WP-42.5 (accepted, slices 1 and 2 delivered 19 December 2026): open object-directory module and mapping
  contract, [ADR-0195](../adr/0195-open-object-directory-mapping-contract.md) (Accepted),
  [package brief](../packages/WP42-5-open-object-directory.md) (slice 1 implemented: format, engine,
  CLI, [contract](../contracts/object-directory.md); slice 2: stateless validate route and read-only findings display; linked group-address display for resolved keys
  delivered 20 December 2026; the differential test against the firmware validator done for the controls module, key resolution not covered).

## Follow-up WP-48.4 (F04–F06)

Delivered in PR #131 (merge `971653dda`): the
editor loads and edits the stored document through a bounded single-device read, tracks
snapshot revisions under an explicit dirty-draft policy, and new documents must be strict
JSON at the `knx-app` admission boundary while stored historical bytes stay opaque. See the
contract section "Project-stored documents". Module/rule validation remains a separate
level that the project edit routes do not run.
