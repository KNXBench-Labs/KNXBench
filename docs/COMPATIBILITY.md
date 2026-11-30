# Compatibility

## Current System-2 admission boundary — 23 October 2026

[ADR-0152](adr/0152-gated-hardware-system2-download.md) supersedes older blanket
hardware-refusal summaries for the separate experimental path. Existing source
contains consent-gated App/Net execution and explicit recovery plus a CLI gateway
adapter. That path requires its target-specific ordinary and best-effort risk
confirmations; it does not broaden the ordinary memory planner or prove firmware
compatibility, ETS equivalence or complete physical rollback. Masked/unwritten
regions and indirect effects remain disclosed risks, not resolved by consent.

[Project-configured preparation](contracts/project-system2-offline-preparation.md)
is separately delivered as offline/simulator-only. The adopted Alpha 16 plan now
requires a separate configured hardware admission and an actual
[UI workflow](contracts/alpha16-system2-ui.md). They are implementation work, not
accepted capability or grounds to relabel simulator bundles. No new hardware
trial was performed for this reconciliation. Earlier dated sections below retain
the scope and evidence available at their checkpoint.

## Regular-planner MergeId fragments (source delivered, 25 October 2026)

The [admission contract](contracts/regular-merge-fragment-admission.md) makes the
existing regular `ProductProcedure` planner refuse a program that declares any
`MergeId` load procedure beside its one regular procedure. This is a conservative
narrowing of an unsupported shape, not a format prohibition and not proof of a
wrong device effect. The meaning under `ProductProcedure` is unestablished and not invented; the
source file keeps every fragment. No hardware trial or device compatibility is
added.

## Monitoring snapshot profile (source delivered, 21 October 2026)

The [monitoring export contract](contracts/monitor-project-export.md) defines an
explicit `monitoring-sparse-v1` projection, not complete external-schema
conformance. Unknown security/flag fields are omitted with diagnostics, and
unrepresented engineering data remains in the native project, not in this ZIP.
Structural/hash/reference checks, native/CLI/HTTP/UI execution and actual
receiving-application import are distinct acceptance boundaries. No direct
JSON/ZIP ingress or interoperability in a receiving application is verified.
No ETS writer, backup format, model/product migration or bus support is added.

## UP258 System-2 candidate (20 October 2026)

The [bounded source-to-simulator path](contracts/up258-system2-validation.md)
prepares the exact `M-0001_A-9205-04-9270` complete-defaults/no-links candidate
and executes all source positions with durable same-shape recovery. Classify
it only as **STRONG HYPOTHESIS / SIMULATOR TESTED**. Historical original schema
prose and a revision-bound third-party schema mirror do not confirm namespace20
policy equivalence or device firmware behavior. No ETS-equivalence, ordinary
System-2 admission or physical programming support is added. 338 masked bytes
and unobserved allocator/task effects still prevent the real-device route;
operator consent cannot substitute for that missing technical contract.

<a id="corrective-catalogue-upgrade-v28-candidate-after-alpha-15"></a>
## Corrective catalogue upgrade (v28 source delivery)

The delivered v28 source repair addresses the earlier v23–v25 migration residues, not a new
KNX/ETS format or device-support claim. Source reconstruction is conditional on
authentic retained data; missing/corrupt or resource-refused reconstruction must
retain original affected values/evidence and explicitly downgrade affected
measured reports rather than invent history. Native/model16 and master
provenance semantics are unchanged. [Accepted source delivery](history/implementation/JOURNAL_2026-10_to_2026-11.md#product-column-promotion-repair--source-delivery)
is published as `8fa0d76b9fd41f81c4e135c29e54f2a98d516b38`; this is not an Alpha 15 artifact
upgrade or new release. Alpha 16 and Alpha 17 use product28/native-model16.
Alpha 18 keeps native-model16 and moves to product30 through data-only migrations
(v29 `TypeDate` re-kinding, v30 legacy long-enum binary backfill); Alpha 17 refuses
product30 by its version check, which is source-established and not an executed
downgrade test ([Alpha 18 upgrade notes](releases/alpha18.md#upgrade)).
Alpha 19 keeps native-model16 and moves to product31 through one data-only step: it
moves the master declaration byte ranges of BOM-prefixed masters, and the
install diagnostics quoting them, onto the retained bytes
([ADR-0147 amendment](adr/0147-master-identity-provenance.md#amendment-utf-8-bom-byte-ranges-product-database-30--31-31-october-2026)).
Alpha 18 refuses product31 by its version check (source-established, not an
executed downgrade test; [Alpha 19 upgrade notes](releases/alpha19.md#upgrade)).
Alpha 20 moves native/model from 16 to 19 (17 saved-instance priority, 18 priority
edits, 19 group-address description) and the product database to product32 through
one data-only Color/Time repair ([contract](contracts/color-time-successor-repair.md)).
Alpha 19 refuses native-model19 with `FutureSchemaVersion` and product32 with
`FutureVersion` (source-established, not an executed downgrade test;
[Alpha 20 upgrade notes](releases/alpha20.md#upgrade)).
Alpha 21 moves native/model 19 → 21 (independent last-download values, links and flags)
and product32 → product33 (conditional block captions, data-only). Alpha 20 refuses
both newer versions. Restore closed pre-upgrade copies to return.
[Alpha 21 upgrade notes](releases/alpha21.md#upgrade).
Alpha 22 keeps native/model21 and product33: no migration from Alpha 21.
An Alpha 22 technical-theme selection is unknown to Alpha 21, whose source uses
System presentation and reports an unavailable selection without overwriting the
saved identity. This is source-established fallback, not an executed downgrade
probe. Whole-data downgrade compatibility remains untested.
[Alpha 22 upgrade notes](releases/alpha22.md#upgrade).
Alpha 23 moves native/model 21 → 22 (module-scoped last-download values and one stored
device-configuration document per device; additive) and product33 → product34 (one typed
inline-section column; products already stored keep their earlier layout data). Alpha 22
and older refuse both newer versions by their version checks (source-established, not an
executed downgrade test). Restore closed pre-upgrade copies to return; no downgrade path
is provided. [Alpha 23 upgrade notes](releases/alpha23.md#upgrade).
Alpha 15 supports product26, and the preceding master-provenance source
supports product27; builds with either older maximum refuse product28 by
their version check. This is source-established refusal, not an executed
old-binary downgrade test. Keep a separate closed-catalogue backup before
writable upgrade; rollback requires the older catalogue copy.
Missing or partial aggregates shared by multiple program members cannot prove
which historical counter units earlier migrations removed. Such packages keep
their original counter and an explicitly unavailable report; replay is not
historical attribution. Opaque members remain opaque even when their bytes
match a program, and inconsistent semantic non-program evidence cannot support
a measured rewrite. The fixed 16 MiB evidence allowance is a conservative
repair policy, not a format limit or process-memory guarantee.
[ADR-0148](adr/0148-repair-product-column-promotions.md).

## Project encrypted-directory admission (20 October 2026)

The [new refusal contract](contracts/project-encrypted-directory-admission.md)
explicitly treats bit-0 ZIP directory records as unsupported in outer and direct
nested project containers. Local implementation no longer skips short-header
inner directories or interprets directory ciphertext as plaintext DEFLATE.
Fourteen original nested acceptance cases deliberately become refusals; 48
already-refused shapes gain an explicit decoded-path diagnostic. This is a
stricter KNXBench admission policy, not a claim that genuine encrypted empty
directories are universally invalid ZIPs. No new cipher, real encrypted-project
compatibility census, product-package support or strong-encryption metadata
semantics. Delivered on `main` as `cf5b0fb0` after independent full-diff review
and maintained scoped 14/14 GREEN, including 2,638 Rust passes and 149/149
selected corpus cases. Valid proofs, frozen inputs and clear user-data guards
verified. This is source delivery, not a new release or universal ZIP compatibility.

## System-2 explicit inactive-policy integrity (20 October 2026 source)

The offline System2 image entry now refuses an explicit
`DownloadInvisibleParameters` option rather than silently ignoring it. This
narrows accepted source artifacts; it does not implement invisible-parameter or
LegacyPatchAlways policy. Existing System1/Easy3 policies, source preservation,
public mask admission and executable loading/recovery are unchanged. Literal
integrated regressions pin sparse object slots, remapped sorted group addresses,
duplicate active-reference refusal and reference/project bitfield values.
[Evidence and remaining contracts](research/2026-10-20-system2-download-integrity.md).
No ETS byte-equivalence, complete System-2 product support or hardware claim.

<a id="master-provenance-source-builds-after-alpha-15"></a>

## Master provenance (since Alpha 16)

WP-17 adds source evidence, not new ETS/master grammar compatibility. Product
DB v27 preserves normalized master winners; old winner/encounter history is
unavailable where it was never recorded. Replayed declarations are current
byte-derived evidence, not recovered installation events. Alpha 15 supports
product26 and refuses product27; native/model16 is unchanged. Keep a separate
pre-upgrade catalogue copy. [ADR-0147](adr/0147-master-identity-provenance.md).

## Exact UP258 vertical recheck (16 October 2026)

[Fresh source/configured regressions](research/2026-10-16-up258-vertical-path-audit.md)
account for all 21 positions and four source regions. Both selected P903
configurations retain the current LegacyPatchAlways refusal, before the
historical P-901/default-bit check below. No complete source image/plan,
whole-mutation recovery, public programming admission or device verification
is added; issue #22 remains open.

## Manufacturer-independent parameter/object refresh (after Alpha 12 source)

[The offline editing contract](contracts/parameter-object-refresh.md) applies
through the shared catalogue evaluator, not an MDT-specific mapping. Supported
parameter choices append missing positively active unscoped objects and preserve
existing links/overrides; unsupported module synthesis refuses the whole edit.
Literal catalogue IDs and project-local aliases are checked against actual
declarations; ambiguous identity is reported and refuses the whole write. Raw
instance references are preserved. DPT alternatives are not inferred. Group captions are optional presentation,
not write authority. This neither establishes universal catalogue/script support
nor changes import schemas, ETS export, executable download or real-device
compatibility.

## Explicit parameter bits: source representation, not device support (16 October 2026)

[Direct single-octet Memory fields](contracts/offline-explicit-parameter-bits.md)
may replace differing template defaults in offline System1/System2 image assembly.
The default still must fit its field. Union/cross-octet/multibyte corroboration,
FixupList refusal and public admission are unchanged. The initial two related candidate returns/four byte comparisons are withdrawn
from current artifact acceptance: the strict System1/System2 image entries refuse
unhandled LegacyPatchAlways declarations, including inactive parameters. Easy3
keeps its pre-existing source/inference policy; its directive semantics remain
unresolved, and existing golden outputs are not proof of that missing rule. The configured
thirteen-source outcomes are7FixupList/2legacy-patch/3inferred-default/1Union
refusals. No complete semantic image, executable or hardware support is inferred.
Earlier counts below remain historical package acceptance, not current outcomes.

## System-300 property images are not download admission (16 October 2026 source)

[The offline S-mode table adapter](contracts/offline-system300-property-tables.md)
separates property-array length from elements and reuses the explicit Type6
association grammar. Published as `af9431cb` after19actual merged stages pass,
including Rust4701/0, Web3626 and isolated corpus152/152. Earlier branch runtime
acceptance is separately reconciled after generated-whitespace restoration.
Twelve focused tests/862Core tests and Clippy pass. Counts and literal bytes do not prove
source/target/format discovery, property-service capacity, executable loading,
recovery or real-device support. Empty tables retain acceptance/default mappings,
not disabled communication. No mask, schema or public write route changes.

## Shared FixupList integrity boundary (16 October 2026 source)

P6, published as `39c88aba`, corrects a sibling image-boundary omission: Easy3 and System-2 now
join System-1 in refusing direct FixupList declarations, including empty ones.
Previously returned images with these uninterpreted declarations are no longer
accepted. Ordinary supported source paths without that declaration retain their
behavior; nineteen branch and twenty actual merged stages pass, including
isolated corpus152/152. This is not
actual product fixup support or a new device admission.
[Evidence boundary](contracts/source-fixup-integrity.md).

## System-1 source-image boundary (16 October 2026 source)

[The explicit offline Type-1 entry](contracts/offline-download-system1-image.md)
is bounded to0012/DefaultProcedure source interpretation. Nine targeted tests and
a private thirteen-source/two-package refusal regression pass; zero complete
real-source images are accepted. Seven first refusals concern FixupList, five
source-default bits and one mid-octet Union. A prior partial image success is
withdrawn after an omission regression, not counted as compatibility evidence.
Public download/planner admission, existing routes and storage schemas do not
change. Procedure translation, full recovery and field validation remain open.

## Complete descriptor-table boundary (16 October 2026 source)

The [System-B object codec](contracts/offline-systemb-object-table.md#p4d-explicit-complete-construction-16-october-2026)
can construct a count-prefixed table without a template only when every
descriptor is explicit. It refuses sparse indices rather than inventing inactive
slots. Capacity is not a device-support claim; product/ASAP mapping, relative
placement, property framing, complete recovery and hardware validation remain
separate. No public mask, existing image route or schema is changed.

## System-B link-table boundary (16 October 2026 source)

[The explicit table builder](contracts/offline-systemb-link-tables.md) is a pure
byte prerequisite, not System-B product/download support. The caller selects
association format0/1 and supplies one-based object bounds/capacity. Missing
sender, ambiguous links, broadcast engineering links and unrepresentable indices
are explicit refusals; no receive link is silently made the sender. Empty tables
retain their server-default caveat. No mask, source translator or field evidence
is promoted; existing Easy-3/legacy paths and native/product schemas are unchanged.

## Relative source-view boundary (16 October 2026 source)

[Relative source segments](contracts/offline-relative-source-segments.md) are now
retained separately by the product-code reader. This is not an executable image.
Both absolute-image entry points explicitly refuse any relative source segment,
including mixed input previously liable to omission. Duplicate known segment IDs
now refuse instead of choosing a winner. Unknown relative attributes are retained;
unsupported children or fields outside this reader's explicit bounds refuse the
view while the verbatim original blob remains stored. Schemas, transport and
mask admission are unchanged; valid absolute-only sources keep their path.

## Normalized property simulation (16 October 2026 source)

[The P3a offline executor](contracts/offline-property-plan-simulation.md) accepts
explicit normalized0025 operations only against the concrete simulator. Focused
software tests do not establish real product-step mapping, complete images,
resource-specific profile support or durable recovery. Restart is not in this
bounded plan grammar. No HTTP/CLI/UI route, schema, supported-device inventory,
public admission gate or field-verification status changes.

## Offline source-image assembly (15 October 2026 source)

[The System2 source-image API](contracts/offline-download-system2-image.md) reuses
actual product evaluation with explicit legacy table formats and always records
an offline inference. Supported synthetic shapes can assemble; the real Siemens
witness still refuses an uncorroborated16-bit source/default encoding. This is
not a complete Siemens image, a new executable plan, physical verification or
hardware admission. Overflowing union offsets now return a typed image refusal
rather than panicking/wrapping; ordinary valid070nh inputs keep their behaviour.

## Offline download codec prerequisites (15 October 2026 source)

[Legacy table, property-record and System2 metadata codecs](contracts/offline-download-codecs.md)
are hardware-free implementation prerequisites, not a new executable download
path. No source/release/field verification promotion follows. `MV-0025` remains
refused, and the current `070nh`/ProductProcedure admission, project/product schemas
and unknown-source preservation rules are unchanged. Type1 descriptor bit7 is distinct from Type2 Update Enable. Property-allocation
checksum bit7=0 disables control (the earlier inverted interpretation is corrected
in the [exact UP258 continuation](research/2026-10-16-up258-production-decision.md#2-property-checksum-bit-a-source-reading-correction));
this does not define modern XML SegFlags or grant admission. Full family-specific image/planner/recovery work remains
open under [the expansion contract](contracts/offline-download-expansion.md).

## Alpha 12 candidate compatibility boundary

Native/model schema is **16**, dedicated product schema **23**. Independent
pre-upgrade project/catalogue backups are required; Alpha 11 and earlier refuse
upgraded native files. New Functions, product-source portability, P3 marks,
read-only comparison and support evidence do not imply new physical-device
verification. System-2/MV-0025 and little-endian downloads remain refused;
ETS schema22, nested sub-module object IDs, Secure and ETS export are not solved.
[Release scope and upgrade](releases/alpha12.md).

## Universal support evidence (15 October 2026 source)

[The universal reporter](contracts/universal-device-support.md) admits unknown
and unresolved devices for offline evidence collection, **not programming**.
Fixed optional read-only recipes cover mask0025 status and mask0012 programming
mode; all other/unspecified masks remain descriptor-only, without borrowing a
similar family's resource mapping. This introduces no hardware verification,
Secure commissioning, ETS compatibility or download/recovery admission. The
System-2/issue22 programming gate remains unchanged.

## System-2 product-data prerequisite (14 October 2026 source)

[Typed TaskCtrl2 parsing and property payloads](contracts/system2-download-prerequisites.md)
are offline prerequisites, **not new device-programming support**. `MV-0025`
remains refused; no public planner/executor admission or hardware evidence is
added. Unknown step shapes remain preserved and refused. No schema/version,
ETS-export, certification or executable-dependency claim changes.

## Device programming support guidance (14 October 2026 source)

[Support/refusal guidance](contracts/device-programming-support-guidance.md)
explains the existing supported-but-untested path and actual technical refusals
before a plan/report exists. It changes neither encoders/procedures nor hardware
evidence, import admission or native schema. Missing/unresolved application data
is identified as product-data rather than a device-family incompatibility.
No executable-dependency scanner is introduced: an uninspected package is not
called DLL-free. Server/transport errors are not compatibility verdicts; all
write safety checks and the extra exact untested acknowledgement remain.

## Schema-23 Functions (13 October 2026, Goal A4)

A `Function` with its `GroupAddressRef`s in a schema-23 project now imports
into the model ([ADR-0124](adr/0124-project-functions.md)). Evidence: *Project
Schema23* §1.2.6.4/.9/.10 and synthetic tests shaped after the one real
instance found, an ETS 6.1 schema-22 file KNXBench does not import. No
supported-schema ETS file with Functions has been seen, so this is a
spec-backed mapping, not a verified ETS round trip. Schemas 20/21 keep
`Function` as a reported, retained unknown element. The whole source element
stays in the opaque store; there is no export.

## ETS 5.7 projects and real protected exports (12 October 2026, issue #7)

`.knxproj` schema 20 (ETS 5.7) now imports, read with the schema-23 element
table minus the `Segment` level. Evidence: three public ETS 5.7.1428 projects
agree with xknxproject's expected output on group addresses, device addresses
and links (opt-in test); a hand-written synthetic project pins the shape in
the always-on tests. Real ZipCrypto exports (ETS4 and ETS 5.7) store bare
member names in the nested archive, which every real protected file tripped
over before; both now decrypt. Not claimed: schema 20 beyond those samples,
nested sub-module object ids (reported, number 0), schema 22 (no device evidence),
AES (ETS6) decryption. KNOWN_LIMITATIONS §177, research project-format §3.6.

## Alpha9 snapshot and native13 barrier (11 October 2026)

The [Alpha9 release](releases/alpha9.md) freezes `5b21323e`, not moving main.
Native/model13 adds instruction overlay tables separately from imported
originals; Alpha8 and earlier refuse upgraded files. Independent project/Docker
backups are required before upgrade, and rollback needs those backups.
[Published artifact verification](evidence/release-alpha9-2026-10-11.json)
includes an actual public native12 predecessor through the published Docker
image: open/save/reopen yields13 and preserves the projected working model and
both history-stack availability flags. It is one synthetic migration witness,
not universal older-history, ETS, hardware or production-shell certification.
Instruction/parameter editors are not mounted production workbench features in
this tag. Later parallel source does not change the released-artifact boundary.


## Payload evidence is not ETS-App compatibility (2026-10-10)

Application import `41b3d6267731` separately reports existing byte-sniffed content
and unverified `.etsapp`/AddinData role candidates for retained project/manufacturer
payloads. Unknown and misleading content remains exact source evidence; native
storage and product schemas, source ownership and admission are unchanged.
No manifest/authenticity/licensing validation, unpacking, rendering, execution,
Add-in-state semantics or ETS/hardware compatibility is claimed. Fresh imports,
not silent historical-report rewrites, provide these descriptions.
[ADR-0109](adr/0109-opaque-payload-content-and-candidate-roles.md).

## Independent schema-23 source reconciliation (2026-10-10)

The opt-in `private_original_unknown_report_is_backed_by_exact_retained_sources`
(`6f8ac4332c79`) exercises the unchanged source through the real project and
embedded-product import. Independent original XML inventory matches retained
native/product source bytes and source ownership; native reopen/resave and the
separate production RefId gate pass. The owner accepts explicitly reported
retained-uninterpreted bytes as **preservation-only reconciliation** for KL-1.
Unknown entries remain visible and `ImportReport.has_losses()` remains true;
that conservative semantic-loss signal is not a failed byte-preservation proof.
This narrows the independent module-using schema-23 evidence gap only. It does
not certify all schema-23 semantics, Repeat evaluation, manufacturer programs,
ETS export, Secure or hardware behavior. Schemas 12/13/14/22 remain outside
this evidence; schema 20 has its own public-sample evidence (§2). [Receipt](evidence/kl1-source-reconciliation-2026-10-10.json).


Final source acceptance `382ab577` includes full corpus, private production
reconciliation/native/RefId and synthetic browser gates; additional upstream
regression tests pass on `dd4b8165`. This is source-preservation evidence, not
ETS semantic or hardware certification.

## Local bounded import-integrity changes (2026-10-10)

[IMPORT_INTEGRITY](IMPORT_INTEGRITY.md) distinguishes byte retention, lexical observation, typed mapping and hardware support. Object-tree and unassigned-device repairs do not certify complete manufacturer/runtime semantics. Native12 prevents old decoders from erasing the expanded completion vocabulary; back up before upgrading and do not expect downgrade. New local sources are not changes to published alpha.7 artifacts.

## Selective import does not widen ETS admission (2026-10-10 source integration)

[Separate integration verification](status/2026-10-10-import-expansion-integration.md) supersedes the local-only delivery status, not its historical test results. This is source integration, not a new release or deployment.

The [selective importer](SELECTIVE_IMPORT.md) reuses the existing complete
ETS reader, then remaps a frozen normalized-model-v12 dependency closure.
The v11→v12 vocabulary-only change adds no reference/entity fields.
It refuses source mapping errors, incompatible destination configurations,
ambiguous identities and future model versions rather than inventing mappings.
Existing native snapshot/history size and representability limits still apply.
Original archive and opaque-byte retention do not imply semantic understanding
or ETS export compatibility. Selected source attributes cannot become unscoped
destination access keys; serial metadata needs exact source/device identity.
Synthetic HTTP/CLI/Chromium evidence is not real ETS/hardware/native acceptance.
The [authorized revision-export harness](AUTHORIZED_RESTORE_EXPORTS.md) has
passed on one fictional ETS6 6.4.1 / schema-23 set only;
[cvexc observations](research/cvexc.md) do not verify signatures,
option defaults or executable device rules. Source integration does not add released-artifact acceptance.

## Offline AP1 reconstruction is not executable compatibility (2026-10-09)

The local [AP1 resolver](OFFLINE_PROCEDURE_RESOLUTION.md) combines uniquely
associated package sources only for explicit `MV-07B0` `Load/ap1` declarations.
`expanded` describes declaration order, not validated control values, parameter
or image materialization, ETS equivalence or physical-device behavior.
Unresolved/conditional/nested information stays visible and non-executable.
No importer namespace admission, native/product schema version, download
executor, eligibility or hardware evidence changes. Existing contribution
preview/permission/manual handoff provides the reporting path; publication
of this extension is separate.

## Native schema v11 history boundary (2026-10-09)

Persistent undo/redo and project versions use native schema v11 and snapshot
envelope v1 ([ADR-0100](adr/0100-persistent-native-project-history.md)). Older native
stores migrate forward without inventing earlier edits or versions. Older builds
refuse the newer schema; no downgrade is supplied. Unknown native extension tables
that cannot be faithfully preserved by the snapshot format are refused before a
history edit/save rather than silently discarded. SHA-256 detects image corruption,
not malicious forgery or authentic signatures. This native history does not expand
ETS import, commissioning, manufacturer semantics or hardware recovery support.


## Contribution evidence is not compatibility admission (2026-10-08)

The [community analyzer](COMMUNITY_EVIDENCE.md) can inventory an unfamiliar XML
namespace without admitting it to production import. Reports distinguish actual
parser counts, unknown/unsupported/conflict/inference findings, partial scans,
unavailable XSD and unexecuted hardware stages. A complete analysis is not full
format support; offline plans are not hardware Verified. No namespace gate or
native/product model version changed. Contribution samples need maintainer
validation and regression-driven adapter changes before any support claim.

## DPT format coverage is not complete subtype conformance (2026-10-07)

The [document-wide DPT inventory/review](spec-audits/2026-10-07-dpt-document-audit.md)
maps 454 numbered DPT-AS IDs: 305 within implemented format families, 149
explicitly unsupported. Inventory regressions cover format specimens/widths
and unsupported refusals, not all enum tables, narrowed ranges, units or FB
semantics (Known Limitations §61). Three numeric edge defects are fixed.
Generic HTTP/CLI group writes refuse nine explicit parameter-only subtypes,
also when resolved from a project and in legacy input-format mode; pure
parameter/diagnostic codecs remain usable. FB exceptions are not guessed.
No new structured-DPT, hardware or ETS compatibility claim follows.

## PDB-3 product-install report surface

Schema v12 records measured installation facts and projects them losslessly to
HTTP, CLI, and web UI. Closed category, disposition, unknown-kind, and
diagnostic-kind strings are deterministic. Historical rows with no v12 ledger
return `facts: null`, while a measured zero remains a non-null facts object.
Unknowns show distinct rows and total occurrences. Unsupported diagnostics keep
relative archive/XML paths and never reveal host `source_name`. This is honest
import evidence, not ETS parity or signature verification. Since schema v14
(PDB-8) uninterpreted element subtrees (not attributes) inside the supported
master sections are reported too (`master_subtree` / `unsupported-master-subtree`, synthetic and
v13→v14 backfill tests); they are reported, not typed. Since schema v15
(PDB-9, ADR-0041) all ten corpus-observed `ParameterType` kinds are typed
(`Color`/`Time` added), unmodelled type attributes are reported with samples,
and a reference below a Dynamic node the evaluator skips is named by
`RefBelowSkippedNode` instead of vanishing. PDB-10 (schema v16, ADR-0042) inventories baggage: every `Baggages.xml` declaration typed as raw lexemes and resolved exactly to its member, every payload classified by content, nested ZIPs measured from their directory only. Declared attributes such as `InstallOnImport` are carried, not acted on. PDB-11 (schema v17, ADR-0043) records, for every catalogue section/item, hardware, product, `Hardware2Program` and application-program element in every parsed member, an element digest (canonical content, not bytes), so identical and differing copies of one id across packages are told apart; the stored row is still the first installed one (KNOWN_LIMITATIONS §135). `ApplicationNumber`/`ApplicationVersion`/`ReplacesVersions` are read by the lexical rules of an unofficial public schema copy; values that do not fit are shown raw, never guessed. Schema v18 (ADR-0052) stores a `Channel`'s `@Name` and `@Number` verbatim, so `Channel/@Number` is no longer reported as an unknown attribute; its meaning is not documented in the schema text available here, so it is shown as written.

**Building-space vocabulary (T13, 2026-09-22).** All eleven types documented
across Schema23 §§1.1.2.3 and 1.2.6.4 are represented end-to-end. The added
`Stairway`, `RoomPart`, `Area`, `Ground` and `Segment` are covered by
synthetic import, native save/load/re-save and API/UI tests; none occurs in the
three local reference projects. §1.2.6.4 includes both `RoomPart` and `Segment`;
only `RoomPart` is missing from §1.1.2.3's enumeration. This discrepancy limits
claims about XSD acceptance. Native schema remains v9 with strict unknown-kind
load errors. Older binaries with the six-kind decoder cannot faithfully reopen
native files containing these new kinds: that decoder substitutes `Building`
for unknown stored values. No ETS project export compatibility is claimed
(ADR-0028).

What this application can read, write and talk to — and, in every case, on what
evidence.

The table structure here matters more than today's contents. This document is
expected to change every time a new sample project is imported or a new gateway
is tested; a row moves from "expected but unverified" to "verified" only when
someone has actually run it.

## 1. Wording policy

User-facing text says **"KNX-compatible"**. Never "KNX certified", never "full
ETS compatibility".

Two independent reasons:

- **Trademark.** "KNX" is a registered trademark. An independent tool may
  interoperate, but cannot call itself KNX-certified without membership and
  conformance testing (RESEARCH §10) [D].
- **Vendor plug-in binaries.** Part of some devices' configuration behaviour
  lives inside vendor plug-in DLLs shipped in the project file (RESEARCH §7)
  [V]. No independent tool can reproduce that behaviour, so full ETS
  compatibility is not achievable and must not be claimed.

This applies to the UI, the CLI, the README, error messages and release notes
alike.

A third reason since 2026-09-20: **KNXBench reads `.knxproj` and does not
write one** ([ADR-0028](adr/0028-no-knxproj-export.md)). Being able to read
an ETS project is not being able to replace ETS, and no sentence anywhere
may imply that a one-way importer is a two-way tool.

## 2. Verified today

Every row below names the test that verifies it — CLAUDE.md forbids a
compatibility claim with no test behind it.

| Capability | Scope | Evidence | Test |
| --- | --- | --- | --- |
| Reading `.knxproj` schema 11 | One real ETS 4.1.8 project: 36 devices (35 addressed + 1 unassigned), 514 group addresses, 907 communication object instances, 569 send / 27 receive links, 1390 parameter values (1174 plain + 216 union), 22 building parts, 3 binary data references | RESEARCH §3 [V] | `the_reference_project_imports_with_the_measured_counts`, `nothing_in_the_reference_project_is_unknown_or_lost` (`knx-etsproj/tests/golden_reference_project.rs`) |
| Reading `.knxproj` schema 20 | Three public ETS 5.7.1428 projects (xknxproject test resources, GPL-2.0, not vendored): plain, ZipCrypto-protected and module-based, 9 devices together; agree with xknxproject on every group address, device address and object link. Objects in nested sub-modules (8, one device) keep their links but are reported as `MalformedRefId` (number 0, no module); one instance DPT list is kept verbatim and reported. Plus a hand-written synthetic schema-20 project for the always-on tests. Read with the schema-23 table minus `Segment` | RESEARCH project-format §3.6; KNOWN_LIMITATIONS §177 | `the_public_ets57_samples_agree_with_xknxproject` (opt-in, `KNXBENCH_XKNXPROJECT_RESOURCES`), `a_schema_20_project_imports_with_its_topology_devices_and_links` and five more (`crates/knx-etsproj/tests/schema20_import.rs`); `schema_20_is_schema_23_without_the_segment_level` (`known.rs`) |
| Reading `.knxproj` schema 21 | KNX Association `KV v2.5` demo project (ETS 6.0.5030), 4 devices, module-based application programs (ADR-0013), zero unknown-construct entries | this plan's spec + ADR-0013/ADR-0014 | `importing_the_kv_schema_21_project_succeeds_with_zero_unknown_constructs` (`crates/knx-etsproj/src/lib.rs`) |
| Reading `.knxproj` schema 23 | The ETS6 re-export of the reference project — module-based application-program handling was *inferred* from the schema-21 sample; since 2026-10-10 its object/module id rules are confirmed on a privately supplied, independent schema-23 project (KNOWN_LIMITATIONS §1/§125), whose `Node`-style trees and unassigned devices the current importer still skips — no round-trip claim | RESEARCH §2.4/§3.3 + this plan's scope decision | `importing_the_ets6_schema_23_project_succeeds_but_carries_no_round_trip_claim` |
| Detecting a password-protected container and refusing it by name when no password is given | A hand-built container shaped like a protected project (nested `<P-xxxx>.zip`) | IMPORT_EXPORT §2 [V] | `a_password_protected_project_is_detected_and_named` (`knx-etsproj/src/container.rs`) |
| Decrypting a schema < 21 (ETS4/ETS5) password-protected `.knxproj`'s ZipCrypto-encrypted nested payload with its password — a wrong password is reported as a typed error, never a panic or silently wrong bytes; an AES-protected (schema ≥ 21 / ETS6) nested payload is still refused by name, not attempted | ZipCrypto is a 1990s stream cipher with no real security margin — this is read-only support for opening a file the caller already has the password to, not a security feature (see `knx_secure::zipcrypto`'s module docs). Tested against synthetic fixtures built with the independent Info-ZIP `zip` CLI, never by any code path in this repository — the algorithm is fully specified by APPNOTE.TXT and does not vary by writer, so this verifies the algorithm, not one vendor's export quirks. Two caveats on the coverage: both container-level fixtures carry the **Info-ZIP DOS-time** check-byte convention, so the PKZIP CRC-high-byte convention is exercised only at the `knx-secure` unit level, never end to end through a container; and the cipher was first run against real exports on 2026-10-12: the public ETS4 and ETS 5.7 protected samples decrypt and agree with xknxproject (`the_public_protected_ets4_sample_decrypts_and_agrees_with_xknxproject`, `the_public_ets57_samples_agree_with_xknxproject`, opt-in). Real exports name nested members bare (`0.xml`); they are rooted under the project part (`the_real_ets_nested_layout_with_bare_names_imports`, Info-ZIP fixture `zipcrypto-flat.knxproj`). A decrypted entry's decompressed bytes are additionally checked against the entry's declared size and CRC-32, so a wrong password that slips past the one-byte check (about 1 in 128) is still reported as `WrongPassword` rather than handed on as plaintext. The AES refusal reads the entry's **raw on-disk** compression-method field, not the `zip` crate's parsed method, which that crate overwrites with the entry's real underlying method as soon as it parses a WinZip AES extra field (0x9901) | PKWARE APPNOTE.TXT v6.3.3 §6.1.3-§6.1.7 [D]; `knx_secure::zipcrypto` module docs | `the_right_password_decrypts_the_zipcrypto_fixture`, `the_stored_fixture_decrypts_with_the_right_password`, `a_wrong_password_is_a_typed_error_not_a_panic_or_garbage`, `a_wrong_password_that_survives_the_check_byte_is_caught_by_the_entrys_crc`, `an_aes_payload_is_refused_by_name_and_never_blamed_on_the_password`, `a_nested_entry_colliding_with_an_outer_path_is_refused_not_shadowed`, `open_with_password_on_an_unprotected_project_behaves_like_open` (`knx-etsproj/src/container.rs`); `decrypts_the_fixture_with_the_right_password`, `a_wrong_password_is_a_typed_error_not_garbage`, and 5 more (`knx-secure/src/zipcrypto.rs`) |
| Importing a ZipCrypto-protected (schema < 21) `.knxproj` end to end with its password: library, application service, `knx import --password-stdin` and `POST /api/project/import` (`password` field); missing and wrong passwords are typed refusals (`422` `projectPasswordRequired`/`projectPasswordWrong` on the server) that write nothing; the import report names the lost protection | Synthetic fixture built with Info-ZIP `zip -P`, not a real ETS4/ETS5 export (§3). No Web password dialog yet (UI owner). `knx diff`, `POST /api/project/diff` and `knx products ingest` take no password. Redaction is tested: the password is absent from report, errors, `Debug`, CLI output, `.knxdb`/product-database files, session log, load progress and project tree | IMPORT_EXPORT §2; KNOWN_LIMITATIONS §13 | `crates/knx-etsproj/tests/password_import.rs`, `crates/knx-app/tests/password_import.rs`, `apps/knx-cli/tests/cli_password_import.rs`, `apps/knx-server/tests/http_password_import.rs` |
| Native `.knxdb` save and reopen of an imported project giving a semantically equal `Project` (ADR-0028 sense: model equality, not bytes, not ETS re-import) | All three corpus projects: ETS 4.1.8 (schema 11), KV demo (schema 21), ETS 6.3.0 (schema 23) | ADR-0074 (save is exact or refused) | `the_reference_project_round_trips_through_save_and_load`, `the_schema_21_and_23_reference_projects_round_trip_through_save_and_load` (`knx-store/tests/reference_project.rs`) |
| Every opaque byte being stored with the hash it arrived with | The reference project's 38 container entries | IMPORT_EXPORT §5 | `the_reference_project_imports_with_the_measured_counts` (`knx-etsproj/tests/golden_reference_project.rs`), `download_state_attributes_are_preserved_and_reported_by_name` (`knx-etsproj/tests/download_state.rs`) |
| Cross-checking the import against `xknxproject`'s own reading, on the parts it is not known to lose | The reference project | RESEARCH §7.1 | `group_addresses_agree_with_the_oracle_by_address_and_name`, `devices_agree_with_the_oracle_except_for_the_one_it_loses`, `the_project_metadata_agrees_with_the_oracle`, `our_linked_communication_objects_match_the_oracle_count` (`knx-etsproj/tests/oracle_xknxproject.rs`) |
| Bad input (empty file, missing project part, truncated XML, no namespace, unsupported schema version, invalid address, duplicate id, dangling reference, an oversized declared entry size, 10000 levels of nesting) never panics and always produces a named error or a report entry | Ten hand-built malformed containers | CLAUDE.md's malformed-input testing rule | `knx-etsproj/tests/malformed_input.rs` (10 tests) |
| KNXnet/IP tunnelling | One gateway at `192.0.2.1:3671`, 280 telegrams captured in a 300 s window; `GroupValueWrite`, `GroupValueRead` (30), `GroupValueResponse` (30); all 280 resolved to a named group address from the project | RESEARCH §8.1 [V] | none — a Session 0 research script, not an automated test; Session 6 builds the tested `BusConnection` |
| Ingesting the reference project's manufacturer data completely: 4 manufacturers, 24 source files, 12 application programs, 5,630 `ComObjectRef` rows, 11,311 parameters, 3,846 enumeration values, 48,190 translations (48,057 program-scope, plus 109 catalog and 24 hardware since T32, 2026-09-12) | The same ETS 4.1.8 reference project's `<M-xxxx>/*` entries | IMPORT_EXPORT §10, RESEARCH §4 [V] | `the_reference_projects_manufacturer_data_ingests_completely` (`knx-productdb/tests/golden_reference_products.rs`) |
| Every ingested manufacturer blob verifying against its own content hash | The same manufacturer data | ADR-0011 | `every_blob_verifies_against_its_own_hash` (`knx-productdb/tests/golden_reference_products.rs`) |
| A second ingest of already-known manufacturer files parsing nothing new | The same manufacturer data, ingested twice | ADR-0011, ROADMAP's "skipping existing entries" | `a_second_ingest_of_the_same_files_stores_nothing_new` (`knx-productdb/tests/golden_reference_products.rs`), `a_second_import_into_the_same_product_db_skips_every_file` (`knx-app/tests/product_db.rs`) |
| A project opening and naming its gap when the product database is missing, rather than failing to open or guessing | The reference project, its product database deleted after import | ADR-0005, ADR-0011 | `a_project_names_its_manufacturer_gap_when_the_product_database_is_gone` (`knx-app/tests/product_db.rs`) |
| Enriching communication objects from the application program into `Override::Absent` slots only, never into `Empty`/`Malformed`/instance-level values | Hand-built fixtures pinning each of the four `Override` states | ADR-0012, DATA_MODEL §3 | `an_absent_text_is_filled_at_the_program_layer`, `an_empty_instance_attribute_is_never_overwritten`, `an_instance_value_is_never_overwritten` (`knx-productdb/src/enrich.rs`) |
| An ambiguous, space-separated `DatapointType` list filling nothing and being reported rather than guessed | A `ComObjectRef` carrying two alternatives | RESEARCH §4.2, ADR-0012 | `a_datapoint_type_list_fills_nothing_and_is_reported` (`knx-productdb/src/enrich.rs`) |
| Installing a standalone `.knxprod` product package (no accompanying `.knxproj`) at master data scheme 11, 12, 13, 14, 20, exact-namespace 21/23 or exact-namespace 10 (ADR-0083: observed vocabulary a subset of scheme 11, strict namespace validation), atomically, with content-addressed storage and idempotent re-install; packages beyond 64 MiB per member or 256 MiB expanded only through the command-line opt-in `--allow-large-package` (256 MiB / 4 GiB, ADR-0082) | Synthetic scheme-12/13/14/21 success/rollback fixtures plus the passing read-only 115-instance matrix (115 isolated installs; 113 shared installs; 2 exact-byte deduplications). A wider, unpinned one-off run over 853 public manufacturer downloads installed 644 (KNOWN_LIMITATIONS §149–§153 for the refusals). Exact23 adds original producer-bound Full853690/161/2 plus current native6/CLI-HTTP4 and public22/source770 acceptance (Rust3089/0/176,Web1739,Chromium82); importer-write inputs are unchanged apart from an owner read-only query addition. The original private comparison is not a new current-source private matrix. Scheme acceptance records parser/persistence behavior and unknown-data evidence; it is not a claim of complete manufacturer semantics or ETS parity. | PRODUCT_DATABASE_CORPUS §Current KNXBench result [V] | `schemes_12_and_14_install_with_explicit_loss_accounting`, `schemes_12_and_14_roll_back_after_prior_member_writes`, `lookalike_and_unapproved_namespaces_remain_rejected_without_rows` (`knx-productdb/tests/scheme12_14.rs`); scheme23 native/caller tests (`scheme23.rs`, `cli_product_extension_case.rs`, `http_product_install.rs`); scheme-13/21 tests in `knx-productdb/tests/scheme13.rs` and `knx-productdb/tests/scheme21.rs`; `product_corpus_is_measured_in_isolation_and_shared_order` (`knx-productdb/tests/corpus_compatibility_matrix.rs`) |
| Rejecting a malformed or unsafe standalone package (invalid ZIP, encrypted member, path traversal, duplicate member, oversized member, missing `knx_master.xml`, unsupported namespace, a full `.knxproj` project archive, or a legacy `.vd2` file) as a typed error with no rows published | Hand-built malformed archives plus the real `Weinzierl_730_KNX_IP_Interface_ETS2-3.vd2` (a pre-2013 ETS2-era SFX/`.vd_` container, not the same ZIP/XML family). Reverified 2026-09-17 against the restored local 77,265-byte fixture; the focused rejection test and complete `knx-productdb` suite passed. | This plan's spec | `malformed_and_unsupported_packages_leave_no_rows`, `rejects_the_real_legacy_vd2_corpus_file_with_its_hash_and_size` (`knx-productdb/tests/standalone_packages.rs`), `malformed_and_legacy_product_uploads_are_typed_bad_requests` (`knx-server/tests/http_product_install.rs`) |
| Deterministically measuring standalone-package compatibility in isolated and shared-database modes | Passing read-only corpus gate: 115 instances / 113 unique hashes. Aggregate scheme distribution: 11 (48), 12 (1), 13 (4), 14 (3), 20 (56), 21 (3). Observed result: 115 isolated installs; 113 shared installs; 2 exact-byte deduplications; 22,758 isolated unknown rows after PDB-7 recognized 589 program attributes. JSON excludes paths, filenames, hashes, and manufacturer identities. This measures importer behavior, not semantic completeness or ETS parity. | `KNXBENCH_PRODUCT_CORPUS` gate run, 2026-09-25 [V] | `product_corpus_is_measured_in_isolation_and_shared_order` (`knx-productdb/tests/corpus_compatibility_matrix.rs`) |
| Querying eight source-value application-program catalogue attributes, with first-winner conflict handling and a v12→v13 backfill of retained winning source bytes | Synthetic ingest/migration/namespace/rollback and CLI tests plus anonymized read-only corpus counts. `IsSecureEnabled` is a source string, not a validated security capability; capacity/version strings are not interpreted. Historical encounter reports remain historical. | [ADR-0037](adr/0037-product-program-catalog-metadata.md) and PRODUCT_DATABASE_CORPUS §Secure-capable application data [V] | `catalogue_exposes_source_lexemes_without_inventing_secure_capability`, `qualified_lookalikes_remain_unknown_and_cannot_supply_catalogue_values`, `v12_catalogue_backfill_uses_winning_source_and_rejects_truncated_blob`, `post_write_evidence_failure_rolls_back_catalogue_metadata_with_the_program`, `products_show_displays_source_catalogue_metadata_without_secure_claim`, `product_corpus_is_measured_in_isolation_and_shared_order` |
| Exporting "KNXBench group-address CSV v1" and re-parsing/re-planning it against the same project yields every group address as `unchanged` with no problems, including names containing commas, quotes, and umlauts — this proves the writer and the reader agree with each other, **not** interoperability with ETS's own CSV export (see §4) | The reference project, every one of its group addresses | IMPORT_EXPORT §11 | `exporting_and_replanning_the_reference_project_is_entirely_unchanged` (`knx-app/tests/csv_roundtrip.rs`) |
| Decoding and encoding DPT main types 1, 2, 3, 4, 5, 6 (except `6.020`), 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19 against their wire form, including both sentinel-collision rulings (`8.010`'s printed 327.67% maximum vs. its identical invalid-data code; main type 9's arithmetic maximum at `M=2047,E=15` vs. the same collision) and resolving a group address's DPT by inference over its linked communication objects, conflicts reported not guessed | `03_07_02 Datapoint Types v02.02.01 AS` §§3.1-3.20, excluding the sections in that range for the main types this codec does not implement (20 and above); `docs/RESEARCH.md` §6.1 (194/514 group addresses resolve to no DPT, 110/514 have no linked communication object) | `u32_round_trips_min_max_zero_and_interior`, `v16_percent_maximum_collides_with_the_invalid_sentinel`, `f16_encode_rejects_the_value_that_would_collide_with_the_sentinel`, `a14_worked_example_round_trips_byte_for_byte`, `scene_control_round_trips_min_max_zero_and_interior`, `access_data_matches_example_6`, `date_century_encoding_matches_example_5`, `datetime_round_trips_a_fully_valid_value` (`knx-core/src/dpt/codec.rs`); `one_linked_object_stating_a_dpt_resolves_to_single`, `two_linked_objects_stating_different_dpts_resolve_to_a_sorted_deduplicated_conflict` (`knx-core/src/dpt/resolve.rs`); `dry_run_with_a_project_resolving_to_a_single_dpt_encodes_using_it`, `a_group_address_with_conflicting_dpts_fails_naming_both_and_exits_nonzero` (`apps/knx-cli/tests/cli_bus_dpt.rs`); `encode_promotes_out_of_range_short_instead_of_corrupting_apci` (`knx-net/src/cemi.rs`) |

This application writes no `.knxproj` at all — see §4, "Writing a
`.knxproj` in any schema version".

**Added 2026-10-08 (ADR-0094):** *Reading* legacy ETS3 EX-IM files with a
user-supplied password, for inspection only (nothing is imported). Scope:
`.vd3` (`V 5.10`), `.vd4` (`V 6.2`) and `.pr5` (`V 6.3`). Evidence: all
three real corpus files decrypt and parse with zero diagnostics, and their
pinned source/payload hashes and table/row counts match. Synthetic
fixtures, built with Info-ZIP `zip`/`zipcloak`, cover the grammar, the
limits and the container refusals. Tests:
`the_real_legacy_files_inspect_with_their_pinned_identity_and_counts`,
`no_tracked_file_contains_the_real_legacy_password`
(`knx-app/tests/legacy_corpus.rs`, ignored corpus tests),
`knx-productdb/tests/legacy_exim.rs`, `knx-productdb/tests/legacy_container.rs`,
`knx-app/tests/legacy_files.rs` and
`apps/knx-cli/tests/cli_legacy_inspect.rs`. `.vd5` is accepted by content;
its one measured sample is covered since 2026-10-09 (below).

**Added 2026-10-08 (ADR-0094, L2):** *Importing* `.vd3`/`.vd4` application
programs into the product database for offline engineering (catalog,
parameters, communication objects, visibility, translations; no DPTs).
**Update 2026-10-09 (L4):** download plans from the programs' `s19_block`
rows. Evidence: the house's nine N000520 presence detectors plan as with
ETS 6.3's conversion except one named two-octet deviation, and nine Siemens
`070nh` programs yield ETS4's code
(`knx-app/tests/legacy_download_oracle.rs`, ignored). No legacy download has
run on a device (untested). Evidence: N000520 from the real `.vd4` compared with ETS 6.3's
conversion through KNXBench's evaluator covers 260 parameter refs, 28 object
refs, 3,535 translations and 36 visibility cases, with three named
deviations (`n000520_evaluates_like_the_ets_conversion`,
`knx-app/tests/legacy_oracle.rs`, ignored). Both real files publish
with pinned counts (`the_real_databases_publish_completely_and_evaluate`).
Synthetic coverage: `knx-productdb/tests/legacy_mapping.rs`,
`legacy_publish.rs`, `knx-app/tests/legacy_files.rs`,
`apps/knx-cli/tests/cli_legacy_import.rs` and
`apps/knx-server/tests/http_legacy_device.rs` (placement, parameter edit
with visibility, group link). **Update 2026-10-09 (ADR-0094, VD5):** the one real `.vd5` (Siemens,
installer tree of four members, 173 MB payload) inspects and publishes with
pinned identity, counts and diagnostics; all 88 programs evaluate under their
defaults (`legacy_corpus.rs`, ignored). Its 1,515 `string`/`long enum`
parameters are mapped since 2026-10-13 and compared with ETS4's conversion
of the same database: 49 types and 1,490 parameters equal
(`legacy_atomic_types_oracle.rs`, ignored; ADR-0094 *Amendment: KL-128*).
Their binary enumeration values are reported, not modeled. Synthetic
installer-tree coverage: `marvin-installer.vd5` in `legacy_files.rs` and
`http_legacy_install.rs`. The `.vd3` sample is BCU1;
its programs import, but their behaviour beyond the evaluator is not
compared with an oracle.

**Added 2026-10-08 (ADR-0094, L3):** *Uploading* `.vd3`–`.vd5` through the
server and the web app, with a password dialog and one remembered password.
Evidence: `apps/knx-server/tests/http_legacy_install.rs`,
`crates/knx-app/tests/legacy_remembered.rs`,
`apps/knx-cli/tests/cli_legacy_import.rs`, the web component tests and
`apps/knx-web/e2e/legacy-install.e2e.ts`, all synthetic. One documented run
with real data: the real `.vd4` uploaded to a locally started `knx-server`
asked for its password, then published 2 programs, 334 parameters, 520
parameter refs, 56 object refs and 10,428 translations (the corpus pins). A
second upload used the remembered password. N000520 was then placed in the
web app with 28 objects; switching "Objekttyp für Ausgang - Licht" to
"Dimmen absolut" swapped the on/off values for percentage fields.

## 3. Expected but unverified

| Item | Status | What would move it to verified |
| --- | --- | --- |
| Schema 12 (ETS 4) | Documented only [D] | Import a real ETS 4 project of that schema and reconcile the unknown-construct report to empty |
| Schema 13, 14 (ETS 5 up to 5.6) | Documented only [D] | Same, with an ETS 5 sample |
| Schema 20 (ETS 5.7) beyond the three public samples | Imports since 2026-10-12 (§2); nested sub-module object ids not decoded; no private or large ETS 5.7 project imported yet | Import a real ETS 5.7 installation and reconcile its report |
| Schema 22 (ETS 6.1) | Refused (no table). Three public ETS 6.1.5686 samples measured, none containing a device, so the device vocabulary is unknown | An ETS 6.1 sample with devices |
| Schema 23 (ETS 6.3.7959.0) | Container and content model diffed against schema 11 [V] (RESEARCH §2.4/§3.3); importer built; module/object id rules confirmed on a private independent sample (2026-10-10), element table incomplete there | Import that sample end to end and reconcile its unknown-construct report to empty (KNOWN_LIMITATIONS §1) |
| Password-protected projects, schema < 21 (ZipCrypto), beyond the public samples | Real public ETS4 and ETS 5.7 exports decrypt (§2, since 2026-10-12); before that the importer failed every real export on its bare nested names | More real exports, including ones whose payload holds more than `0.xml`/`project.xml` |
| Password-protected projects, schema ≥ 21 (AES, PBKDF2) | PBKDF2 key derivation verified against the KNX Standard's own test vectors (`knx-secure/src/lib.rs`); container decryption not implemented — `Container::open_with_password` refuses an AES-protected nested payload by name (`ContainerError::UnsupportedEncryption`) rather than attempting it | Verify AES container decryption against a real protected ETS6 project with its password, then implement it the same way ZipCrypto was |
| KNXnet/IP against other gateway models | One model tested | Test discovery, tunnelling and routing against further gateways |
| Group Monitor GUI (T15) — tunnelling receive, project-name resolution, and DPT decode | Verified [V] on 2026-09-16 against one real gateway and the real schema-23 `Unser Zuhause` project: a 107-second passive session received 65 telegrams, resolved 65/65 destination names, decoded 10 values, and reported zero drops. A preceding 133-second empty-project session received 52 telegrams with zero drops. Re-verified [V] again 2026-09-19 against the same gateway and project: a session already running roughly 30 minutes before this task picked it up, polled it, and stopped it, for a total of 2040 seconds (34 minutes) from first telegram to stop — 1299 telegrams from 20 sources to 61 destinations, 100% names resolved, 209 of 1098 value-bearing telegrams decoded through their DPT (the remaining 889 carry no declared DPT in the project, not a main-type gap), zero drops. That run also confirmed the app's own single-session `409` live (not just against the fake tunnel) and found that the physical gateway itself accepts only one concurrent tunnel connection, ahead of and independent from that guard. No group read/write/response, management request, scan, or `/api/bus/write` call occurred in either run (`KNOWN_LIMITATIONS.md` §62). | Repeat on other gateway models and for sessions longer than 34 minutes. Transmit behavior requires separate explicit hardware authorization and remains unverified. |

An unverified row is not a promise. Until it is verified, the honest statement
is that we expect it to work and have not shown that it does.

## 4. Not supported

| Item | Reason |
| --- | --- |
| Devices whose configuration depends on a vendor plug-in DLL | The behaviour lives in the binary; it is preserved and reported, never executed (RESEARCH §7, risk R5) |
| Commissioning and device download | **Update 2026-10-06 (AR15):** no longer absent. Download along the verified `070nh` memory path (`knx device download`, Web download tab; ADR-0048/0049) ran with read-back on one device; other devices, masks and procedures are refused by name, address programming/reset fail closed until durable recovery exists (ADR-0057/0058). The text that follows is the 2026-09-11 state: not implemented yet, and — per the user's 2026-09-11 ruling — not permanently excluded either: required, blocked. The generic load/unload/reset/memory-write procedures are documented in the KNX Standard (RESEARCH §8.4, R5 spike); a product-specific `Legacy*` compatibility-flag matrix and vendor DLLs remain undocumented outside ETS tooling and are why it hasn't started, alongside bricking risk on real hardware (RESEARCH §8.3/§8.4) ([KNOWN_LIMITATIONS.md §7](KNOWN_LIMITATIONS.md#7-commissioning-and-device-download-are-required-but-blocked)) |
| Importing legacy ETS3 `.vd3`–`.vd5` product databases into the product database | **Update 2026-10-08:** the import (L2) is verified for one `.vd4` program against ETS's conversion and for both real files by pinned counts (§2). **Update 2026-10-09:** the real `.vd5` publishes with pinned counts, minus its `string`/`long enum` parameters. Still expected but unverified: an oracle for a `.vd5` program, an oracle for a `.vd3`/BCU1 program, DPTs and download (L4). Earlier: inspection works (§2, ADR-0094); publishing parameters, communication objects and visibility is L2 and is accepted only against ETS's own conversion ([KNOWN_LIMITATIONS §128](KNOWN_LIMITATIONS.md#128-legacy-vd3vd5-and-pr3pr5-files-are-refused-and-the-refusal-misnames-the-format)). `.pr*` project exports and `.vd2` stay out of scope |
| KNX Secure | No sample key material to verify against; the subsystem exists but stays empty (RESEARCH §9) |
| Direct `.knxprod` import outside master schemes 10 (exact, ADR-0083), 11, 12, 13, 14, 20 and exact-namespace 21/23 (§2, standalone packages only) | Scheme21 retains its115-instance matrix evidence; exact23 has bounded import/storage/report/replay acceptance (PRODUCT_SCHEME_23_RESEARCH, ADR-0072). Typed21/23 members fail closed on foreign elements and qualified attributes. Scheme 10 is admitted since 2026-10-05 on corpus vocabulary evidence (ADR-0083); 15–19/22/24 unmeasured and refused; the original2026-10-03 refusal census is historical,not current exact23 behavior. Unknown manufacturer semantics,signature verification and runtime/commissioning remain unverified. `.vd2` remains a distinct permanently unsupported legacy container. |
| Device parameter editing outside the evaluated subset | Editing exists for active fields with a single write target ([KNOWN_LIMITATIONS §3](KNOWN_LIMITATIONS.md#3-device-parameters-are-preserved-but-not-interpreted)); the `Dynamic` structural grammar stays corpus-observed. Not supported, by design: writing a field whose effective `Access` is not `ReadWrite`, or either side of a `ParameterCalculation` — vendor scripts are never run ([ADR-0080](adr/0080-parameter-write-authority.md)). *Corrected 2026-10-05: this row said no parameter value is ever written, which has been false since T18 slice 3.* |
| ETS's own "Export Group Addresses" CSV/Excel format, `.esf` (OPC export) | Neither is a KNX Association standard. KNXBench defines and documents its own format, "KNXBench group-address CSV v1" (IMPORT_EXPORT §11) — never presented as ETS-compatible. Since Alpha 20, ETS6 6.4.1 CSV exports with a header line import through the fixed import profiles (full columns and the name/address-only "CSV (ETS3 Format)" shapes) with an explicit UTF-8 or Windows-1252 choice ([ADR-0164](adr/0164-group-address-description-and-csv-encoding.md)); headerless files, other encodings, Excel and `.esf` remain unsupported |
| Writing a `.knxproj` in any schema version, protected or not | Withdrawn by product decision on 2026-09-20 ([ADR-0028](adr/0028-no-knxproj-export.md)): a project is imported once and then lives in KNXBench's own `.knxdb` store. Nothing in the workspace writes a `.knxproj` — no library function, no CLI subcommand, no HTTP route, no UI control. This also settles the older, narrower ruling that a ZipCrypto-protected container would never be produced: `knx_secure::zipcrypto` exposes decryption only, and no encrypt function exists anywhere in the workspace |

Each row here has a matching entry in
[KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) stating what it costs the user and
what would lift it.

## 5. How compatibility is reported to the user

Compatibility is not a document the user has to find. Every import produces an
`ImportReport` with three sections that answer it directly
([IMPORT_EXPORT.md](IMPORT_EXPORT.md)):

- **`unknown`** — elements and attributes outside the known-element list for
  the detected schema version, with source path, XPath and frequency. A
  non-empty list on a new schema version is expected, and is the work item for
  supporting it.
- **`unsupported`** — features present in the project that this application
  will not act on, such as a device carrying a plug-in DLL, with the
  consequence stated (that device is read-only).
- **`conflicts`** — contradictions in the source data, such as linked objects
  declaring different datapoint types on one group address. Reported, never
  silently resolved.

Nothing is dropped without appearing in one of these three lists or in the
opaque store. If it is, that is an importer bug.

## 6. Specification questions resolved against the Standard, not errata

Findings that settle an apparent gap or contradiction by reading further in
the Standard, rather than by concluding the printed text is wrong and
choosing not to follow it — the opposite of §7's list below, which is why
these live here instead of there.

**Q1 (task C18, blocks task C13). Must a System B device implement
`PID_DOWNLOAD_COUNTER` at all before a Partial Download is attempted?** No.
RES §4.2.30, p. 41, defines `PID_DOWNLOAD_COUNTER` (`DPT_Value_2_Ucount`,
7.010) as *"a global, Interface Object Type independent read-only
Property"* — a definition that is not coupler-specific — and §4.2.30.1
makes having one conditional rather than required: *"A device that has a
Download Counter shall at least have PID_DOWNLOAD_COUNTER in the Device
Object and may have additional further Interface Objects with
PID_DOWNLOAD_COUNTER."* Volume 6 Profiles Annex A §A.1.1, p. 133 supplies
the rest:
*"any Interface Object or any Property in an Interface Object that is not
listed is optional"*, and Annex A's S-Mode End-device Device Object table
(A.2.3, pp. 138-140) does not list PID 30 for any profile, masks `07B0h` and
`17B0h` included. So a System B device without a Download Counter is
conformant, and must never be reported as faulty for lacking one.

**What the Standard does *not* say, and this project's ruling on the gap.**
The one sentence in RES that commands a refusal — *"If PID_DOWNLOAD_COUNTER
is not available for the part to be downloaded, then the MaC shall not
perform a Partial Download."* — is RES §5.3.2.2, p. 320, and clause 5 is
*"Resources for Couplers"*, §5.3 *"Resources for Coupler Model 2.0"*. It
binds couplers; there is no equivalent System B clause, and a full-text
sweep of RES finds that sentence exactly once. KNXBench nevertheless refuses
a partial download for any device whose counter is absent, because without
one the Management Client cannot establish that the device is unchanged
since the last configuration, and this project ranks data integrity above
convenience. **That refusal is our ruling, not a Standard obligation for
System B** — and its cost is concrete: a conformant System B device with no
Download Counter will be refused every partial download and always receive a
complete one. See `KNOWN_LIMITATIONS.md` §114 (task C13).

**Q2 (task C18, settles task C1's tolerant branch). Is CP §3.5.3's
`PID_PROGRAM_VERSION` write to the Group Address/Association/Group Object
Table objects errata, or Standard-permitted?** Permitted, not errata. CP
§3.5.3's Group Address Table variant Nr. 06, p. 54, and Association Table
variant Nr. 06, p. 56 (the Group Object Table variant likewise, pp. 51-52),
each instruct `PropertyWrite(..., PID_PROGRAM_VERSION)` on the table object
itself, while CP §3.5.2's own table steps 08/09/10, pp. 43-44, list no such
write for the same objects, and RES's own per-object property tables are
silent on it too: Table 77 (Group Address Table, p. 238), Table 80
(Association Table, p. 249) and Table 85 (Group Object Table, p. 270) do not
list `PID_PROGRAM_VERSION` among the object's properties; only Table 90
(Application Program 1, p. 288) and Table 91 (Application Program 2, p. 290)
do. That silence is not a prohibition: RES §4.2.13.1.3, p. 34, says outright
that *"the use of Program Version is Profile dependent"* and its *"mandatory
- or optional access rights"* are *"specified in [17]"* (Volume 6 Profiles)
— RES's own Realisation-Type tables were never meant to be the last word on
this Property. Volume 6 Profiles Annex A §A.1.1, p. 133, states the general
rule: *"any Interface Object or any Property in an Interface Object that is
not listed is optional."* Annex A's own per-object tables (A.2.4 Group
Address Table Object, p. 143; A.2.5 Association Table Object, p. 145; A.2.8
Group Object Table Object, p. 149) also do not list PID 13 for any Profile,
System B (masks 07B0h/17B0h) included — so under Annex A's own rule,
`PID_PROGRAM_VERSION` is *optional* on these three object types, not
forbidden. CP §3.5.3's writes are therefore a legitimate use of an optional
Property, and CP §3.5.2's silence is simply the minimal (mandatory-only)
path. The code's behaviour already matches this finding without needing a
change: the write is attempted and a device-side refusal is recorded as an
expected outcome, not a procedure failure (`VersionOutcome::Refused`,
`crates/knx-net/src/commissioning/download.rs`) — see task C1, confirmed by
task C18's audit of `06 Profiles v02.01.01.pdf`
([spec-audits/2026-09-19-cp-3_5_3-partial-download.md](spec-audits/2026-09-19-cp-3_5_3-partial-download.md)).

## 7. KNX Standard errata — printed text this project deliberately does not follow

A specification is not automatically self-consistent just because it is
official. Reading the commissioning procedures of `03_05_03 Configuration
Procedures` ("CP") and `03_05_01 Resources` ("RES") against the code in
`crates/knx-core/src/commissioning` and `crates/knx-net/src/commissioning`
turned up six places where the printed text is internally inconsistent, or
says something the code deliberately does not do — a seventh candidate
(CP §3.5.2/§3.5.3's apparent disagreement on `PID_PROGRAM_VERSION`) turned
out to be Standard-permitted rather than errata and lives in §6 above
instead. None of the six below is a defect report against the KNX
Association — a published standard this size having a handful of
transcription slips is unremarkable. What would be a defect is leaving them
unwritten: an undocumented divergence from a published specification reads
exactly like a bug to the next person who opens the PDF beside this code and
finds a difference. This list is that person's answer.

All page numbers below are PDF page numbers of the cited document, offset
zero — verified per document by its own footer, not assumed.

1. **The three table-variant load procedures read AP2's Memory Control Block,
   not their own.** CP §3.5.3's Group Object Table variant (pp. 51-52), Group
   Address Table variant (pp. 54-55) and Association Table variant (p. 56) all
   print `PropertyRead(ID_ApplicationProgram_2, PID_MCB)` in a row that
   otherwise addresses the part being loaded — every surrounding row in the
   same procedure reads or writes *that part's own* object, not Application
   Program 2's. The code reads each loaded part's own MCB instead
   (`load_one_part`, `crates/knx-net/src/commissioning/download.rs:788` and
   `:817`) — the sensible reading of "read back what you just loaded", and,
   absent this note, an undocumented divergence from the printed text.
2. **AP2 Nr. 11 files a Group Object Table step under the Address Table's own
   row.** "Loading the Address Table" (CP §3.5.3 AP2 Nr. 11, p. 47) reads *"Get
   Group Object Table base pointer"* and *"Set Group Object Table to the
   LoadState 'Loaded'"* — both plainly about the Group Object Table — inside
   the row that loads the Address Table. The same misplacement repeats at AP1
   Nr. 10 (p. 50) and GOT Nr. 09 (p. 52). The code treats each table as its
   own segment and does not carry this cross-wiring into the load order.
3. **Group Address Table Nr. 05 lists `LoadCompleted` as an event inside an
   unload wait.** CP §3.5.3, p. 53: the row waits for the *previous* Group
   Address Table to leave its old state and names `LoadCompleted` among the
   events that wait tolerates. But `LoadCompleted` received while a Load State
   Machine is `Unloaded` is, per RES Table 94, p. 296, `R: Unloaded /
   O: Error` — not a step of unloading anything. The code's unload wait does
   not treat an incoming `LoadCompleted` as expected input.
4. **CP §3.5.4 step 05's cross-reference points at nothing.** CP §3.5.4, p. 57,
   step 05 reads *"refer to the routines of 'Unload Device' in 3.5.1.3"* — but
   CP §3.5.1.3, p. 40, is titled *"Memory architecture"*, and the
   capitalized string `Unload Device` occurs exactly once in the entire
   document, case-sensitive: inside this same dangling reference. A
   case-insensitive search for `unload device` instead matches exactly two
   places, neither of them the reference itself: CP §3.5.2 Nr. 05, p. 42,
   whose row label is the unrelated, lowercase `Unload device` — that
   procedure's own unload step — and CP §3.5.4 Nr. 05, p. 57, whose own row
   label is likewise the lowercase `Unload device`, on the very page that
   carries the dangling reference, naming step 05 itself rather than
   referencing anything. The quoted capitalized reference does not turn up
   in a naive text extraction at all: the source PDF's two-column table
   layout wraps the cell across a line break as `'Unload` / *(other
   columns' text)* / `Device' in 3.5.1.3)`, so `Unload Device` never appears
   as a contiguous string to grep for — confirmed against
   `03_05_03 Configuration Procedures v02.01.01 AS.pdf` with
   `pdftotext -layout`. Recorded here so a future check does not rediscover
   either lowercase occurrence, or the invisible-to-grep reference itself,
   and "correct" this entry.
5. **RES §4.23.2.4.1, p. 297, names a Load Control value as if it were a Load
   State.** It reads *"continue with further access only after load state has
   changed to LoadCompleted"*, but Table 92 (the Load State Machine's state
   list) names the terminal state `Loaded`; `LoadCompleting` is the
   intermediate state on the way there, and `LoadCompleted` (`02h`) is a Load
   Control *value* a client writes to request the transition, never a state a
   device reports back. The code polls for `Loaded`, matching Table 92, not
   the clause's own wording.
6. **CP §3.5.2, §3.5.3 and §3.5.4 each unload and load the five parts in a
   different order, and cannot all three be matched by one implementation.**
   CP §3.5.2 step 05, p. 42, unloads Application Program 2, Application
   Program 1, Group Object Table, Association Table, Address Table. CP §3.5.4
   step 05, p. 57, unloads Address Table, Association Table, Object Table,
   Application Program 2, Application Program 1. CP §3.5.2's own *load* order,
   steps 06-10, pp. 43-44, is Application Program 2, Application Program 1,
   Group Object Table, Address Table, Association Table — a third ordering,
   distinct from both unload orders above. Freeing (and loading) memory is
   order-independent
   as far as the Load State Machine cares, so this is a trace-fidelity
   observation, not a defect, and is explicitly not something the code
   changes iteration order to "fix": the code iterates `plan.parts` in one
   fixed order for all three procedures.

Nothing above authorises implementing or claiming behaviour the KNX Standard
does not specify — see §1's wording policy. It records six places where
following the printed text *literally* would either duplicate a transcription
error or contradict another clause of the same Standard, and where the actual
behaviour was chosen instead.
[KNOWN_LIMITATIONS.md §95](KNOWN_LIMITATIONS.md#95-six-places-where-the-knx-standards-printed-text-must-not-be-followed-literally)
points here.


### Rich-looking raw attributes (KL175, ADR-0110)

Retained UTF-8 attribute values with the project-defined common header hint may
receive a literal bounded report/log preview. Full source/native evidence stays
unchanged; this is not field/RTF validation, plain extraction, rendering or ETS
editing compatibility. Modeled/whole-XML/file values and alternative headers are
not reclassified. Absence of a marker is not a plain-text result. Raw previews may
contain user text, identities/network values; existing pattern-redaction remains
bounded, not general content anonymization (KL106).
