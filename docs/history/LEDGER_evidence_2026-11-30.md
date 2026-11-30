# Source-ID ledger evidence sections before the 30 November 2026 cleanup

> **Archived 30 November 2026.** Lines 311 to the end of [LEDGER](../status/LEDGER.md), byte-exact
> from `d4d13c418`: the dated evidence sections, the reconciliation record and the history moved from
> alpha-release-goal §7. Only same-directory links gained a `../status/` prefix. History, not a
> status of record: current per-ID status lives in the ledger tables.

## WP-06 bounded runtime acceptance evidence (14 November 2026)

Package-level [WP-06](../open-work/WP-06-communication-object-organisation.md)
remains evidence-gated. The same-schema namespace/explicit-language caption
successor `9b0d937dc` has independent correction APPROVE (F1/F2/F3/F5 closed)
and retained filtered GREEN: captions 29, language 7, HTTP 12, server unit 5;
these overlapping counts are not additive. Published runtime `8de9487de` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `02cb3beca`) carries
main-first `789ab6143` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `a6b7fda7e`) on `041df68a0`. The parent verified Standards/Spec APPROVE,
complete selected gate 17/17, frozen inputs/fingerprint, checked user data untouched
and exact local/tracking/live readback; separate namespace corpus regression 97/97
is not full manufacturer/reference compatibility. This result-only docs successor
is published on main (`1dab91cfa`); a retrospective source review on 22 November 2026
([note](../status/2026-11-14-wp06-folder-caption-language.md#retrospective-source-review--22-november-2026))
found the claims consistent with source, with hash-identity and no-new-gate caveats.
[Epochs, amendments and limits](../status/2026-11-14-wp06-folder-caption-language.md) record
absent no-language provenance, whole-overlay resource refusal, unit-only A7 and
the installer-bypassing mixed-namespace HTTP fixture. No source-ID row or count
changes; broader captions, module placement and write/owner stops remain.

## WP-07 bounded integration-candidate evidence (14 November 2026)

Package-level [WP-07](../open-work/WP-07-module-instance-authority.md) remains
evidence-blocked; the full independently counted module mapping witness is not
yet accepted. The earlier reviewed source-only unresolved-owner integration
candidate (`8873e0150f`, main-first `1c8b146fb` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `1c5908bd5`)) carries retained focused
17 unit + 9 HTTP passes and F1 closed; those focused counts alone are not
fresh integrated acceptance.
**Publication update:** main-first `e31f0e062` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `da2b12808`) is software-accepted and published
with full selected gate14/14, Rust2090passed/73ignored, separate corpus51/51,
frozen inputs and checked user data untouched; no release/deployment/native UI
or whole-package closure. Earlier focused counts remain source-bound, not
retroactively refreshed. [Source/test epochs and
limits](../status/2026-11-14-wp07-unresolved-module-owner.md) preserve the initial RED,
corrected M3 discrimination and historical broader-suite deviation. No source-ID
row or count changes; KL-68/PDB-01 boundaries and module write stops remain.

## WP-07 mapping witness counted (17 November 2026)

The admitted module-mapping contract now has a real, independently counted
witness on the owner-admitted clean-room route (8 November 2026): eight ETS
exports of one fictional modular project plus the two modular corpus demo
projects — 42 + 32 + 75 module instances, 292 counted numeric argument values
all matching `Allocator/@Start + Argument/@Allocates·(k−1)`, RepeatIndex
positions counted 149/149, and 23 697/23 697 corpus-wide `BaseOffset`/
`BaseNumber` argument references resolving. The application-program XML is
byte-identical across all eight exports and its `ModuleDefs` section is
byte-identical to the signed manufacturer package. The KNX specification
corpus (179 volumes) contains no definition of these names, so the contract
rests on observed ETS exports, not on the specification. Details and limits —
download-image arithmetic and bus behavior out of scope — are in the
[witness](../research/2026-11-17-wp07-module-mapping-witness.md).

## WP-07 unblocked by owner decision (17 November 2026)

The owner accepted the counted witness above as the evidence for WP-07's first
deliverable and lifted the "Blocked: evidence" gate
([OWN-01](../open-work/OWN-01-owner-decisions.md#decision-recorded--17-november-2026)).
WP-07 is open implementation work again: next step is reuse of the accepted
mapping authority in evaluation, parameter writes and object reconciliation;
WP-37's module-scoped-parameters item can now build on it. Not claimed:
download-image arithmetic on the wire, bus behavior, device readback, and any
bus/device write, release or deployment authority.

## WP-07 authority wired into all consumers (17 November 2026)

ADR-0177's single reader `knx_core::ModuleInstance::instance_counter()` is
now used by evaluation (`resolve_mi_authority` + Pass-B), parameter writes
(the scoped-owner check) and object reconciliation (`owning_instance`),
plus identity-keyed module comparison (`<ets_id>#k=<n>`). When several
instances share the `RefId`, the program-side `Module/@Id`'s own `MI-<k>`
tail picks exactly that instance; missing/malformed/unmatched counters keep
the refuse/undetermined semantics. Branch `work/wp07-evidence-witness-20261117`,
pushed as `32c4b00d1`. Tests: knx-core 824, knx-productdb 941 lib + 1094 it,
knx-server 1076 lib + 950 it, knx-etsproj 78, knx-diff 57+17, knx-app
comparison 9/9; layering/headers/anchors/ledger/local-info all pass. Not
claimed: download-image arithmetic on the wire, bus behavior, device
readback, bus/device writes, release or deployment authority.

## WP-37 module-scoped baseline values land (17 November 2026)

First WP-07-authority consumer, on `work/wp37-module-scoped-20261117` off
main: `ParameterBaseline` gains `scoped_values: BTreeMap<(Module/@Id,
ParameterRef id), raw>` (native schema 22, pure addition
`device_parameter_baseline_scoped_value`, migration v21→v22, snapshot
admission extended). Settlement decomposes a written request's module-qualified
ids once via `resolve_scoped_values` (rightmost `_M-<m>_MI-<k>_` marker, never
guessed — ADR-0177), so a re-numbered instance is a new key. The
last-download comparison answers `scopedDiffering` beside `differing`
(`scoped_differences`, exact raw compare) and the web panel marks module-scoped
rows by their section's `moduleId`; a module-scoped write drops only its own
scoped pair. The image builder still refuses module instances (superseded: base-offset
module images are admitted since 18 November 2026, see the section below), so no module
download exists yet. ETS import is unchanged (module-qualified ids stay
verbatim in `values`). Not claimed: module downloads, image arithmetic on the
wire, bus behavior, device readback, bus/device writes.

## WP-37-Rest: image builder admits module-scoped parameters (18 November 2026)

On `work/wp37-modules-fix-20261118` (merged as PR !60, merge commit on main
18 November 2026): the product-db image builder now admits module-scoped
parameters — module instance objects contribute their scoped parameter values
to the offline image plan instead of refusing. Independent review caught that
the candidate's reworded ComObjectRef refusal string no longer ended with
`a module instance`, which would have made knx-app `image_category` classify
module-instance refusals as image-structure instead of modules; the fix commit
keeps the original suffix. Package gate green on the main-first integration
merge (receipt 1794975344416204325: rust-tests 6137 passed / 0 failed,
corpus 97/97, all 14 stages exit=0).


## WP-37 review follow-up: discriminating tests + scope-aware write dedup (18 November 2026)

On `work/wp37-review-followup-20261118` (merged as PR !62, merge commit on main
18 November 2026): the review of PR !60 asked for discriminating tests of the
module-scoped admission path. New `crates/knx-productdb/tests/it/module_scoped_image.rs`
(7 tests) pins per-instantiation BaseOffset resolution, every refusal branch
(unbound / non-numeric / >32-bit / checked_add overflow) and the unchanged
module-instance ComObjectRef refusal. The two-instantiation test exposed that
the write-dedup keyed by Parameter id alone silently skipped every module
instantiation after the first; the dedup is now scope-aware for scoped refs.
Package gate green change-scoped vs origin/main (receipt 1794983520177388417,
rust-tests 6144/0/24 binaries, corpus 97/97).

## REL-01 catalogue accepted; B-11 decided (20 November 2026)

Owner decisions recorded in
[OWN-01](../open-work/OWN-01-owner-decisions.md#decision-recorded--20-november-2026)
and [ADR-0178](../adr/0178-rel01-catalogue-defines-the-beta-exit.md): the
REL-01 beta-exit catalogue (B-01 to B-19) is accepted as the definition of
beta — [REL-01](../open-work/REL-01-beta-exit-criteria.md) stays the living
checklist — and B-11 is decided: ETS 5.7 (schema 20) is declared supported
for beta on the public-sample evidence (schema-20 import since 12 Oct 2026,
`f23be82cc`, KL-177; unknown schemas refused naming the supported list
11/20/21/23). Still pending: B-06, B-05/B-08, B-18, Docker signing, website
privacy copy, KL-186 and WP-12 consents. Not claimed: any bus/device write,
release or deployment authority; tagging `0.1.0-beta.1` additionally requires
the Must cells of REL-01 to hold.

## Owner grants no further consents; WP-12 stays blocked (20 November 2026, third round)

Owner decision recorded in
[OWN-01](../open-work/OWN-01-owner-decisions.md#decision-recorded--20-november-2026-third-round):
no further operation-specific hardware consents will be granted, so WP-12
stays blocked and all bus evidence remains simulator/loopback-only. This is
not a blanket release: per the 1 November 2026 decision a blanket "approve
everything" is not a consent for bus or device writes, and none is recorded.
Read-only access to the owner's own installation is unaffected. Still pending:
website privacy copy, KL-186, SmartSensor follow-up. Not claimed: any bus or
device write, release or deployment authority.

## PRG-01-N1: descriptor-qualified exact-0702 run-state observation (20 November 2026)

Bounded software increment on `work/prg01-n1-20261120` off `origin/main`
`0d9b3f399` (branch reset to the clean base; no foreign merge commits in the
PR range): exact `0702h` joins the admitted run-state masks with the same
descriptor-qualified shape as exact `0700h` (Resources footnote 94 grants
legacy `PDT_UNSIGNED_CHAR` only to `0020h`/`0701h`, so `0702h` is
`PDT_CONTROL`). Contract
[post-download-run-state-0702](../contracts/post-download-run-state-0702.md),
research
[2026-11-20-property-run-state-observation-0702](../research/2026-11-20-property-run-state-observation-0702.md),
[ADR-0180](../adr/0180-exact-0702h-run-state-observation.md), software acceptance
[2026-11-20-descriptor-qualified-0702-run-state](../status/2026-11-20-descriptor-qualified-0702-run-state.md).
Simulator/loopback evidence only per B-05/B-08; `0700h`/`0701h`/`0705h`
schedules, gates and serialized bytes unchanged; other `070nh` masks still
`UnsupportedMask`. No KL row is affected: KL-006/KL-007 already cover the
bounded-commissioning and vendor-plug-in residue, and this increment adds no
new limitation — it is KNX-compatible, hardware-untested. PRG-01 open list
updated (still open: other object layouts, memory encoding, physical
function).

## PRG-01-N13: run-state wire-vocabulary drift pin (21 November 2026)

Test-only pin on `work/prg01-n13-20261121` off `origin/main`: a shared
vocabulary file ties the Rust run-state serializer to the web admission and
EN/DE message tables ([acceptance](../status/2026-11-21-prg01-n13-run-state-vocabulary-pin.md)).
No behaviour, KL row or hardware claim changes; PRG-01 stays open.

## PRG-01-N14: whole-mutation recovery scope (21 November 2026)

Scoping slice on `work/prg01-n14-20261121` off `origin/main`: inventory of the recovery axis plus a test-only exhaustive restore-coverage pin ([acceptance](../status/2026-11-21-prg01-n14-recovery-scope.md), [ADR-0188](../adr/0188-prg01-whole-mutation-recovery-scope.md)). No behaviour, KL row or hardware claim changes; PRG-01 stays open.

## PRG-01-N15: evidence-wall consolidation (21 November 2026)

Docs-only: the PRG-01 [detail file](../open-work/PRG-01-programming-gaps.md#evidence-wall--prg-01-paused-21-november-2026) now tabulates the four open axes (N4/N5/N6/N14) with the evidence and consent each would need; OPEN_WORK row and restart snapshot refreshed. PRG-01 pauses until the owner supplies evidence or decides. No behaviour, KL row or hardware claim changes.

## REL-01 decisions complete; Docker signing approved (20 November 2026, second round)

Owner decisions recorded in
[OWN-01](../open-work/OWN-01-owner-decisions.md#decision-recorded--20-november-2026-second-round):
**B-06** System-2 ships in the beta as experimental with its own consent text;
**B-05/B-08** the declared family list may include simulator/loopback-only
evidence (evidence class named per family); **B-18** the Docker prerelease
channel is `next`, `latest` unchanged during beta. All five REL-01 owner
decisions are now recorded. The bounded Docker image-signing design
([2026-10-27](../research/2026-10-27-docker-image-signing-design.md)) is
approved for implementation before the first stable release. Kept pending:
website privacy copy, KL-186, SmartSensor bootloader follow-up. WP-12 stays
blocked: the owner's blanket answer "all devices that need a manufacturer
plugin, all actions" is not a named device-and-operation consent and grants no
bus/device write authority. Not claimed: any release or deployment authority.

## Reconciliation record (AR14D D2, 2026-10-04)

The ledger was built from the routing table in `alpha-release-goal.md` §7–§8
(statuses and routes), the per-ID tables in `ALPHA_READINESS` (evidence text)
and the disposition column of `COMMISSIONING_ALPHA_LEDGER`. Where the sources
disagreed, the goal table won when an owner checkpoint had written it; the
other cases were decided by the evidence named in the row. Every difference:

- `KL-79`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `DEBUG-01`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `SAFE-03`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `DATA-02`: ALPHA_READINESS `DONE`, goal `TODO` → ledger `DONE` (evidence correction, see the row).
- `DATA-03`: ALPHA_READINESS `WAITING_OWNER`, goal `DONE` → ledger `DONE` (owner checkpoint in the goal table).
- `AUDIT-01`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `KL-137`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `KL-36`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `KL-127`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `MODEL-01`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `MODEL-02`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `MODEL-03`: ALPHA_READINESS `WAITING_OWNER`, goal `DONE` → ledger `DONE` (owner checkpoint in the goal table).
- `KL-133`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `UI-03`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `UI-04`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `KL-130-ZOOM`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `KL-20`: ALPHA_READINESS `DONE`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `MODEL-04`: ALPHA_READINESS `WAITING_OWNER`, goal `DONE` → ledger `DONE` (owner checkpoint in the goal table).
- `KL-42`: ALPHA_READINESS `DONE`, goal `TODO` → ledger `DONE` (evidence correction, see the row).
- `KL-43`: ALPHA_READINESS `WAITING_OWNER`, goal `LATER` → ledger `LATER` (owner checkpoint in the goal table).
- `KL-97`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `KL-98`: ALPHA_READINESS `WAITING_OWNER`, goal `ACCEPTED_BOUNDARY` → ledger `ACCEPTED_BOUNDARY` (owner checkpoint in the goal table).
- `UX-01`: ALPHA_READINESS `WAITING_OWNER`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `KL-153`: ALPHA_READINESS `TODO`, goal `IN_PROGRESS` → ledger `IN_PROGRESS` (owner checkpoint in the goal table).
- `KL-150`: both tables `TODO` → ledger `DONE` (evidence correction, see the row).
- `KL-149`: both tables `TODO` → ledger `DONE` (evidence correction, see the row).
- `KL-151`: both tables `TODO` → ledger `IN_PROGRESS` (evidence correction, see the row).
- `KL-152`: both tables `TODO` → ledger `DONE` (evidence correction, see the row).
- `MODEL-01` route: “`goal-ui.md` backend done — web half: Web-lock holder (commissioning session)” → “`goal-ui.md` — owner (web half under the Web lock, user decision 2026-10-04 15:41)”.
- `MODEL-02` route: “`goal-ui.md` backend done — web half: Web-lock holder (commissioning session)” → “`goal-ui.md` — owner (web half under the Web lock, user decision 2026-10-04 15:41)”.
- `UX-01` route: “`goal-ui.md` backend done — web half: Web-lock holder (commissioning session)” → “`goal-ui.md` — owner (web half under the Web lock, user decision 2026-10-04 15:41)”.

Earlier status counts, kept as history (they no longer match the rows):

- AR00 snapshot in ALPHA_READINESS: ACCEPTED_BOUNDARY=24, BLOCKED_EXTERNAL=3, DONE=6, LATER=20, TODO=54, WAITING_DECISION=6, WAITING_OWNER=67; total=180.
- Post-snapshot table in ALPHA_READINESS: P1=1, P2=4; TODO=5; total=5.

Package-level status (for example AR06 `DONE_SCOPED`) stays in the goal file.
AR06's scoped delivery mapped no individual row, so its rows stay `TODO` until
their owner records per-ID dispositions.

## History moved from alpha-release-goal §7

Moved verbatim on 2026-10-04; links adjusted. Superseded by the tables above.

The following table is the authoritative one-primary-route map for the 180 main-table entries in `OFFENE_PUNKTE.md`. Priority is copied from that inventory, not recomputed. The inventory contains the corresponding descriptions and exact source paths. Preserve IDs when updating status; new post-snapshot findings receive their own documented identity and do not silently change the input count.

**Current execution state:** AR00 reconciliation on baseline `307a5970`;
[ALPHA_READINESS](https://github.com/KNXBench-Labs/KNXBench/blob/6222e17754f3/docs/archive/alpha-0.1/ALPHA_READINESS.md) records each row's evidence and
unblock contract. Owner references and accepted/later entries are not unchecked
implementation jobs here. U13/ISSUE-12's dated tasks are done, while their
native/accessibility/multicast and optional boundaries remain disclosed.
Technical rulings for KL-70/88/134 are not silently upgraded to user release
waivers; FUTURE-05 is delivered on main (`c079ec8d6`, 16 November 2026), not in
Alpha 22, and remains outside the accepted release scope.

**Commissioning session checkpoint — 2026-10-04 11:13 CEST:** the commissioning
owner updates its rows here at meaningful intermediate checkpoints, not only
after final delivery. `IN_PROGRESS` below means active owner implementation,
not whole-feature acceptance. Keep published work, local changes and pending
verification separate; do not change another session's rows.

| Commissioning work in this session | Status | Verified intermediate result | Still required |
| --- | --- | --- | --- |
| Remove new hardware/power-loss/vendor/ETS validation from the completion goal; retain user warnings | ACCEPTED_BOUNDARY | Scope and user notices published in `5d0271c1`; actual-root documentation gate: 388 links / 254 Markdown files / no dead anchors | Keep absent guarantees visible; no pending operator experiment and no relaxation of runtime safety gates |
*(Rows naming source IDs were carried into the ledger rows above, prefixed with this checkpoint's name.)*

The other commissioning rows retain their existing owner dispositions pending
their exact scoped acceptance. The complete per-ID fallback/evidence inventory
is in [COMMISSIONING_ALPHA_LEDGER](https://github.com/KNXBench-Labs/KNXBench/blob/6222e17754f3/docs/archive/alpha-0.1/COMMISSIONING_ALPHA_LEDGER.md); this newer
checkpoint supersedes its older statements that Web adoption has not started.
Excluded external validation is a user-visible boundary, not a renewed request
for unavailable hardware evidence. No Alpha release, real bus contact or new
write permission follows from this update.

**UI owner checkpoint — 2026-10-04 10:00 CEST (Claude, `goal-ui.md` owner
session):** the 24 `goal-ui.md` rows below now carry their owner status instead
of the generic `WAITING_OWNER`. Per-row evidence stays in
[UI_ALPHA_READINESS](https://github.com/KNXBench-Labs/KNXBench/blob/6222e17754f3/docs/archive/alpha-0.1/UI_ALPHA_READINESS.md).

*(Rows naming source IDs were carried into the ledger rows above, prefixed with this checkpoint's name.)*

This checkpoint changes only the 24 UI rows and adds no ID. It is no Alpha
release, no hardware permission and no native-acceptance claim.
