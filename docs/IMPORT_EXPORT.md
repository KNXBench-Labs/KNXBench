# Import and export

## Monitoring snapshot profile (implementation in progress)

The separately admitted [monitoring export](contracts/monitor-project-export.md)
projects one current normalized installation into plain JSON plus a hash-bound
loss report in one deterministic ZIP. `monitoring-sparse-v1` omits and reports
unknown security/flag fields rather than inventing false values. It is not a
complete external schema, native backup or ETS writer. File adapters select the
recoverable working snapshot; HTTP adapters use the open snapshot. No native or
product schema change is introduced. [Source delivery and internal runtime checks](history/implementation/JOURNAL_2026-10_to_2026-11.md#monitoring-snapshot-export--source-delivery)
are complete; receiving-application integration remains separately unverified.

<a id="earlier-promotion-repair-v28-candidate-after-alpha-15"></a>
## Earlier promotion repair (v28 source delivery)

The delivered v28 source migration repairs derived catalogue metadata affected by the released
v23–v25 column promotions, rather than changing the product import grammar.
The first declaration of the stored program source supplies object-caption
references, parameter placements and enumeration presentation fields; unsupported
constructs outside promoted parser contexts remain reported. Targeted measured
report evidence may be reconciled, but non-unknown historical outcomes and
master-provenance snapshots must not be re-invented. Missing or unavailable
reports remain so. [Source acceptance and publication](history/implementation/JOURNAL_2026-10_to_2026-11.md#product-column-promotion-repair--source-delivery)
are recorded for `8fa0d76b9fd41f81c4e135c29e54f2a98d516b38`; failed source reconstruction
requires preservation and explicit diagnostics, not a guessed partial result.
No ETS export, native format, device programming or compatibility expansion.
[Contract](contracts/product-promotion-repair.md).

Product writable opens advance to 28; read-only readers migrate a copy only.
This does not recover historical encounters or make unavailable reports measured.

## Stream-integrity source follow-ups (20 October 2026)

Product directory and ordinary-file repairs are delivered (`9c79634b`,
`29b69f36`): admitted DEFLATE payloads must consume their checked compressed
extent, while valid alternative blocks/descriptors remain. Raw product package
retention is distinct from normalized member bytes and reported-only wrapper
extras. No product/native schema or supported codec change.
[Product contract](contracts/product-file-stream-integrity.md).

Project outer/nested/legacy-ZipCrypto stream admission is delivered as `8ccb99b3`
under the [project contract](contracts/project-file-stream-integrity.md): exact
plaintext compressed extents, existing password/size/lazy semantics preserved.
Scoped application refusal/native-reopen/selective-history/restore-continuation
tests pass; this is not general cross-database atomicity, live-WAL/crash proof
or exhaustive real-project compatibility. Full project imports return decoded
members; selective imports additionally retain an original source archive and
scoped report. Historical records remain evidence of their original import,
not a fresh measurement under a later policy. New AES support and directory
encryption-header validity remain excluded from that delivered package.

The subsequent [encrypted-directory contract](contracts/project-encrypted-directory-admission.md)
is delivered on `main` as `cf5b0fb0`: bit-0 directories refuse with their decoded
path and an explicit unsupported reason, before raw payload/CRC probing and after
structural validation. This changes fourteen characterized nested admissions
and 48 existing refusal diagnostics; it does not add decryption. Ordinary encrypted
files and product-package refusal remain unchanged. Independent review accepted
with zero Critical/Important findings; maintained scoped gate 14/14 GREEN,
2,638 Rust passes and 149/149 selected corpus cases, valid proofs, frozen inputs
and clear user-data guards verified. No real encrypted-project compatibility,
full-workspace/browser or new release claim.

## Master identity evidence (source builds after Alpha 15)

Product database **26 → 27** adds declaration provenance for master DPTs,
function types, function points and space usages. It preserves the existing
normalized winner policy and exact retained master bytes. New collisions and
missing-Id/orphan declarations are reported through existing install/import/CLI
diagnostic channels. Deterministic replay derives source declarations without
rewriting normalized data or historical package reports; earlier encounter/write
and winning-source history remains explicitly unavailable when not observed.
This is evidence handling, not a new master grammar, ETS schema, native-project
schema or programming admission. Older builds refuse product27.
[Contract](adr/0147-master-identity-provenance.md).

The release-boundary sections below retain their original version and evidence scope;
they do not describe the newer v28 source build.

## Alpha 15 persistence boundary

Native/model **16** stays; the core/store diff introduces no new persisted project
kind. Product databases migrate **24 → 26 on writable open**: typed placement and
enumeration columns (v25), then identity/repair of repeated per-blob unknown rows
and parameter/reference `SuffixText` (v26). The identity repair alone leaves
package-report totals unchanged; promoting `SuffixText` separately retires its
supported-host report rows. Earlier v23–v25 promotion residues remain open; this
is not a blanket migrated-equals-fresh guarantee for every historical database.
Read-only CLI catalogue/documentation readers no longer create or migrate the
on-disk product database; older catalogues are copied/migrated only in memory.
An unavailable catalogue keeps its actual open error.

[ADR-0142](adr/0142-file-size-limits-follow-the-storage-ceiling.md) raises a
retained file/member to **1,000,000,000 bytes**, standard expanded archives to
**4 GiB**, and the CLI large-product profile to **16 GiB**. Browser project upload
remains **1024 MiB**. These distinct bounds do not imply unlimited input, wider
ETS semantics or new device admission. Uppercase legacy table names no longer
make evidenced `.vd5` files look empty. Project ZIP directory records must have
CRC 0 and a complete empty stream where compressed; inconsistent records refuse
before changing existing project/catalogue data. Remaining trailing-stream and
product-reader directory cases are not claimed fixed.

No `.knxproj` export or programming expansion is added. Older builds refuse
product26 by their source version checks; opening Alpha 15 project saves in
Alpha 14 has not been verified, particularly at the larger bounds. Back up closed
project files, the catalogue and all Docker data independently before upgrading.
[Release scope](releases/alpha15.md).

## Alpha 14 persistence boundary

No native schema change and no ETS format-support expansion relative to Alpha 13; there is still no `.knxproj` export. Product packages gain one input shape: a manufacturer ZIP without its own `knx_master.xml` that holds `.knxprod` members installs every inner package byte-exact in one transaction, or none ([ADR-0140](adr/0140-vendor-zips-of-product-packages-install-as-a-whole.md)); other members are listed, never stored. Plug-in data adoption copies one device's opaque bytes verbatim from a same-lineage `.knxproj` ([ADR-0136](adr/0136-plugin-data-adoption-is-audited-opaque-replacement.md)). Product database v24 on first open. [Release limits](releases/alpha14.md).

## Alpha 13 persistence boundary

No native/product schema or ETS format-support expansion relative to Alpha 12. Relative source views retain metadata, while image assembly refuses unresolved transformations rather than omitting data. New edits reuse existing durable storage; [release limits](releases/alpha13.md) remain explicit.

## Alpha 12 persistence boundary

The candidate advances native/model14 → 16 and product22 → 23. Native saves and
reviewed project downloads can retain exact manufacturer source files and restore
missing catalogue data on application open; legacy files cannot recover bytes
that were never retained. Matching original sources remain necessary for that
case. Import remains one-way; no ETS writer, manufacturer executable host or
complete format compatibility is added. Independently back up closed project and
catalogue files before upgrade; Alpha 11 and earlier refuse native16.
[Release scope](releases/alpha12.md), [ADR-0128](adr/0128-native-project-files-carry-their-manufacturer-files.md).

## Product-corpus prerequisites — 15 October 2026

The v23 positional-text change (ADR-0126, `9d097e9c`) models
`TextParameterRefId` on Channel, ParameterBlock, ParameterSeparator and
ComObjectRef, including ModuleDef scope. The matrix still pinned v22's unknown
rows. An actual v22/current pair over the same 115 instances / 113 unique
packages changes exactly five aggregate leaves: isolated and successful-attempt
unknown totals 24,639 → 24,174; unique-install unknown totals 24,513 → 24,050;
`ingest_unknown` 24,911 → 24,448; `package_install_unknown` 10,023 → 9,866.
All other **41** table counts, package outcomes, feature and catalogue totals
are equal. An independent raw XML census, including bundled packages and
program versus ModuleDef paths, predicts the 465 / 463 / 463 / 157 removals
at their respective aggregation granularities. Pins now represent that already
implemented modelling; original sources and other unknown attributes stay intact.

The separate loose-package nesting census uses STANDARD admission and reports
every discovered archive, including independently explained typed size refusals.
It never opts into LARGE, treats other errors as success, or discards refused
inputs. Current measurement: **105 discovered = 103 installs + 1 duplicate +
1 expanded-total size refusal**; 1,678 Module rows / zero nested Module rows
apply **only to standard-admitted inputs**, not the refused archive. An independent
ZIP central-directory census predicts 104 within-size inputs / one total refusal.
The size refusal must leave the connection's total row-change counter untouched;
malformed archives and unexplained metadata/structural limits still fail.

Both formerly red cases and all **16** explicit product opt-ins pass in the
isolated correction tree. Ordinary synthetic classifier tests and Clippy pass;
all seven semantic mutants fail their named regressions and restored-source
ordinary product887 tests pass. Final P4-integrated full51/51, isolated regular
corpus152/152 and explicit product16/16 pass on `facdd62e`; publication is
recorded [separately](evidence/p4-device-comparison-parameters-2026-10-15.json).
There is no production importer, safety-bound, database-schema or compatibility
change in this test-only prerequisite correction.


## Universal support ZIP (15 October 2026 source)

[The support envelope](contracts/universal-device-support.md) is a separate,
versioned investigation report with fixed `report.json`/`README.txt` paths. It
is not project export, ETS format conversion or a raw product/specification
attachment. Unsupported/unknown/withheld/truncated evidence is explicit;
optional reviewed numeric context requires rights confirmation. Original native
source retention and the older ended-download report's disclosure rules remain
unchanged. No receiving/upload backend or format-compatibility claim is added.

## System-2 TaskCtrl2 source projection (14 October 2026)

The on-demand product-code reader now types the exact five-attribute
`LdCtrlTaskCtrl2` shape, preserving every pointer and its LSM index in order.
Unknown/missing/extra/nested shapes stay `Unmodelled`; original source blobs and
stored diagnostics are unchanged. No database migration or compatibility-report
rewrite is needed. This is not download support or an ETS exporter;
[contract and remaining boundaries](contracts/system2-download-prerequisites.md).

## Native import evidence on main (12 October 2026)

The 2026-10-11 sections below on durable import reports, the reviewed native export
and retained project payloads are integrated on main ([evidence](evidence/native-evidence-port-2026-10-12.json)). Native files
keep the complete original import report; nothing is reconstructed for older files.

## Alpha9 release persistence boundary (11 October 2026)

[Alpha9](releases/alpha9.md) packages native/model13 and bounded large-history
repairs from frozen `5b21323e`. Back up native projects and Docker data before
upgrading: Alpha8 and earlier refuse upgraded files. Exact imported originals
remain distinct from native instruction overlays; no `.knxproj` exporter or
new manufacturer/hardware support is introduced. The instruction editor is not
mounted in the production workbench. [The release receipt](evidence/release-alpha9-2026-10-11.json)
records fresh local preservation gates and actual published-image predecessor12
open/save/reopen to13, with projected working content and both history stacks
available. The original synthetic fixture stayed unchanged; this does not
convert an old release into a downgrade reader.


## Native instruction persistence foundation (2026-10-11)

Native project storage13 persists normalized device instruction overrides
separately from exact imported logical text and original XML. This is not an
ETS exporter or broader format compatibility claim. Authentic native12
predecessor fixtures were created before the migration; exact old image hashes
and retained contexts remain immutable while admitted images are upgraded only
in owned memory for normalized reads. Empty instruction collections preserve
predecessor12 semantic identity; an explicit empty override is present13 state.
Unknown/future/corrupt/orphan/noncanonical data is refused rather than repaired.
Selective import explicitly remaps selected overrides and discloses their count;
existing target instructions remain unchanged. Older embedded-history versions
are not newly certified. API/browser editing remains outside this foundation's
[acceptance](evidence/instruction-native-foundation-2026-10-11.json).

## Local reviewed native export (2026-10-11)

[Native export privacy](contracts/native-export-privacy.md) adds cancellation-first
DE/EN consent before the File-menu download. Native snapshots can include original
private source, reports and attachment/extension data; renamed labels/compression
are not anonymization. Current server/load/revision binding refuses stale exports,
while existing direct query-free reads remain supported. Actual streaming and
source preservation are unchanged. This is not a scrubber, complete independent
backup, edited `.knxproj` writer or new hardware/signature support.


## Local retained project payload access (2026-10-11)

[Read-only catalogue and explicit downloads](contracts/project-payload-catalogue.md)
expose preserved project attachment/add-in bytes without rendering or execution.
Numeric catalogue selectors are bound to the current server/project/revision;
source paths never select filesystem destinations. Verified selected bytes stream
as inert local attachments. Catalogue metadata/count and 64-MiB download budgets
refuse explicitly, not by discarding source context. Manufacturer product-database
baggage remains separate. This is neither an attachment writer, ETS-App runtime,
trusted-content verifier nor anonymized project export.


## Local source preservation and reporting (2026-10-10)

[IMPORT_INTEGRITY](IMPORT_INTEGRITY.md) adds physical ZIP member lookup, recursive object-node lists, modern unassigned devices, original XML/metadata retention and exact member provenance. Lexical observations include retained subtrees and are not semantic acceptance. Manufacturer diagnostics replay from persisted source evidence; opaque media descriptions are not plugin claims. New completion vocabulary uses native/model12. No ETS exporter or signature/hardware claim; no private measurements in shared docs.

## Selective import into the open project (2026-10-10 source integration)

[Separate integration verification](status/2026-10-10-import-expansion-integration.md) supersedes the local-only delivery status, not its historical test results. This is source integration, not a new release or deployment.

[SELECTIVE_IMPORT](SELECTIVE_IMPORT.md) documents the File-menu device/line
selector and `knx import-selection`. Source inspection and preview are read-only;
confirmed merge adds explicit dependencies without silently replacing existing
project data. Complete retained archives may contain unselected private data,
which is disclosed before consent; Undo does not erase retained source evidence.

## Plug-in data adoption (2026-10-17)

[Plug-in data adoption](contracts/plugin-data-adoption.md) (`knx adopt-plugin-data`)
replaces one device's retained plug-in `BinaryData`/`ExtraData` bytes with those
of a source archive of the same lineage. Bytes stay opaque and are never executed
([ADR-0136](adr/0136-plugin-data-adoption-is-audited-opaque-replacement.md)); the
operation refuses unless product, application, blob/table references and
group-address links match, retains the superseded bytes, and is rolled back
through the saved version, not Undo ([KL-186](KNOWN_LIMITATIONS.md#catalogue-kl-186)).
The full-project import/replacement path remains available and unchanged.
[Authorized revision-export regressions](AUTHORIZED_RESTORE_EXPORTS.md) accept
only supplied authorized `.knxproj` files, not ETS internal restore points.
One fictional ETS6 6.4.1 revision set has passed
([run record](AUTHORIZED_RESTORE_EXPORTS.md#run-record-8-november-2026)); other
versions are untested. [cvexc analysis](research/cvexc.md)
is read-only observation, not executable comparison/download policy.
[Verification](status/2026-10-10-import-expansion-verification.md).

## Native working-state recovery and versions (2026-10-09)

Native schema v11 carries the clean saved root separately from the most recent
acknowledged working state and its undo/redo stacks. Application native opens and
project-aware readers recover that working state; a raw `load_project` call remains
a saved-root reader. Ordinary native writers preserve a differing recovered
workspace as a version before invalidating history. Named/save/pre-restore versions
preserve modelled data, opaque bytes and manufacturer references using bounded,
nonrecursive native snapshots. Browser export still serializes the current project;
it is not an export of the complete source file's version history. New Save As
copies the current undo/redo state, not another file's version list. See
[PROJECT_HISTORY](PROJECT_HISTORY.md) and [ADR-0100](adr/0100-persistent-native-project-history.md).
No ETS restore-point parser, `.knxproj` writer or manufacturer catalogue backup is
introduced. Copy closed `.knxdb` files independently for disaster recovery.


## Community evidence export, not project export (2026-10-08)

[COMMUNITY_EVIDENCE.md](COMMUNITY_EVIDENCE.md) defines read-only own-instance
analysis of `.knxproj`/`.knxprod` and version-1 evidence ZIPs. Reduced findings
omit source values and identity; explicitly selected context and separately
consented private originals are unmodified and source-bearing. Preview hashes
bind the reviewed export, and no original or persistent user data changes.
This is neither an ETS project exporter nor an automatic submission.

## Bounded exact23 standalone product-package import (2026-10-04)

The package adapter admits only `http://knx.org/xml/project/23`, reusing the
strict21 typed-member namespace/qualified-attribute boundary. Existing known
fields are queryable; opaque attributes stay in the measured encounter ledger
with exact paths/samples/counts. Entire original archives and member bytes are
retained; reopen/replay facts remain deterministic. CLI and HTTP expose the
existing measured-facts contract without host source names. Nonempty seeded
stores remain unchanged after foreign-member or valid late-depth refusal.

No schema/budget/DTO dependency change, vendor execution or new generic/project
scan admission. Source713 Full853690/161/2 stays its historical producer-bound
private receipt; current source770 public22 and unchanged importer-write inputs
are separately recorded in [the research](PRODUCT_SCHEME_23_RESEARCH.md) and
[ADR-0072](adr/0072-product-scheme23-namespace-gate.md). This is not complete
manufacturer grammar,signature verification,ETS parity or runtime support.
Scheme10 remains refused; existing unresearched namespace gates stay closed.

## PDB-3 product-install evidence projection (schema v12)

Product-package installs expose the core encounter ledger through the server and
CLI. A measured report contains deterministic count rows for every encountered
category/disposition (including `read`, `stored`, `deduplicated`,
`retained-but-uninterpreted`, `unsupported`, and `dropped`), distinct unknown
constructs with occurrence totals, and bounded unsupported diagnostics. The
report preserves relative archive/XML paths only; it never exposes the host
`source_name`.

`facts: null` means the package was installed before schema v12 recorded the
ledger and is therefore historical/unavailable. It is not the same as measured
zero. The projection is reporting only: signature members are stored but not
verified, and no ETS parity claim is made. PDB-8 is the future typed master-data
coverage slice. PDB-10 (schema v16, ADR-0042) inventories baggage: every `Baggages.xml` declaration typed as raw lexemes and resolved exactly to its member, every payload classified by content, nested ZIPs measured from their directory only. The `baggage_index` count is `stored`, and
`unsupported-baggage-index` gave way to `unresolved-baggage-declaration`
(per index and reason) and `undeclared-baggage-payload` (per member).
PDB-11 (schema v17, ADR-0043): every name a package's bytes arrive under is
recorded (`package_source_name`; a byte-identical retry writes only that
row), and `InstallReport::source_names` lists them. The name never decides
identity: packages and members stay keyed by SHA-256 of their bytes. Each
parsed catalogue/hardware/program member gets a `source_identity_scan` row
(`measured` or `unavailable` with a reason) and one `source_identity` row per
candidate element (table, id, per-file occurrence, element digest). Every
ingest checks the scan against what the parser stored and conflicted; a
mismatch fails and rolls back the ingest. `KNX/@CreatedBy`, `@ToolVersion`
and the root namespace are stored per blob (`source_producer`) as source
strings, never compared.

**Space types (T13, 2026-09-22).** Import preserves `Stairway`, `RoomPart`,
`Area`, `Ground` and `Segment` alongside the six previously supported types.
Schema23 §1.1.2.3 omits `RoomPart`, while §1.2.6.4 lists both `RoomPart` and
`Segment`; see [DATA_MODEL §5](DATA_MODEL.md#5-two-orthogonal-hierarchies).
Synthetic schema-23 tests prove mapping, not real-project compatibility for
these five values. Unknown ETS values remain reported mapping errors.
Native schema-v9 save/load/re-save preserves exact kinds; unknown stored kinds
fail with `StoreError::UnknownBuildingPartType`, preventing silent rewriting.
There is no ETS project exporter (ADR-0028).

The contract Session 3 implements. Evidence markers follow
[RESEARCH.md](RESEARCH.md): **[V]** verified against the reference project or
against source code, **[D]** documented elsewhere but not verified here, **[A]**
assumption.

**`.knxproj` is read-only.** KNXBench imports it and never writes it
([ADR-0028](adr/0028-no-knxproj-export.md), 2026-09-20); the project then
lives in KNXBench's own `.knxdb` store. The "export" in this document's
title is the group-address CSV (section 11) and the project documentation
(section 12), neither of which is an ETS format. Being able to read a
`.knxproj` is not the same as being able to replace ETS, and nothing here
claims otherwise.

## 1. Pipeline

Six stages. Each has its own error type, and no stage knows the next one.

```text
.knxproj (ZIP)
  → Container    unpack, entry inventory (decrypts ZipCrypto < 21 when the caller passes a password; AES ≥ 21 refused)
  → Detect       schema version from the default namespace, never assumed
  → Parse        tolerant XML reader per schema version → SourceDocument
  → Validate     structural checks, reference resolution, conflicts
  → Map          SourceDocument → knx-core Project (with provenance)
  → Report       ImportReport
```

The separation matters in both directions. `Parse` produces a `SourceDocument`
that is still shaped like the source, so that parsing can be tested against raw
XML without a domain model. `Map` is the only stage that knows `knx-core`, so
that a schema change stops there instead of reaching the model.

Parsing streams; there is no DOM. One application program file reaches 5.7 MB,
and a project unpacks to about 22 MB (RESEARCH §4.1) [V].

## 2. Container handling

A `.knxproj` is a plain ZIP archive. The observed layout (RESEARCH §2.1) [V]:

```text
knx_master.xml                  KNX master data: DPTs, manufacturers, mask versions, media
<M-xxxx>.signature              one per referenced manufacturer
<P-xxxx>.signature              one for the project
<M-xxxx>/Catalog.xml            manufacturer product catalogue tree
<M-xxxx>/Hardware.xml           hardware, products, hardware-to-program mapping
<M-xxxx>/Baggages.xml           optional, references binary baggage
<M-xxxx>/<M-xxxx>_A-<app>.xml   application programs, one file each
<M-xxxx>/Baggages/*.dll         opaque manufacturer binaries
<P-xxxx>/Project.xml            project metadata only
<P-xxxx>/0.xml                  installation 0: topology, buildings, group addresses
<P-xxxx>/BinaryData/<guid>.dat  opaque per-device blobs
<P-xxxx>/ExtraData/*.azp, *.rbg opaque legacy ETS3-era plug-in data
```

The project identifier is recovered from the `P-*.signature` filename [V].
An archive that carries a further `P-xxxx` part (by signature, nested
payload or folder) imports only the first one. Since 2026-10-06 each further
part gets its own line in the import report ("additional project part
P-0002"). Its files are still kept unchanged as retained original files (AR18
review M3; test `crates/knx-etsproj/tests/second_project_part.rs`). Whether
ETS ever writes such an archive is not known.

**Filename case differs by generation.** ETS4 writes `Project.xml`; ETS5 and
ETS6 write `project.xml` [V]. Entry lookup is therefore case-insensitive over
the inventory, not a hard-coded name.

**Member identity** (KNOWN_LIMITATIONS §159). Because lookup ignores case,
two members whose names differ only in case are refused. The same holds for
two members that the `zip` reader decodes to one name: CP437 against UTF-8,
or an Info-ZIP Unicode Path field. Such archives are refused rather than
letting one member's bytes stand in for another's. The check runs on the raw
central directory *and* on the decoded names, in the outer archive and in a
protected project's nested payload.

**Record agreement** (KNOWN_LIMITATIONS §159, AR18 re-check rounds 2–3).
Each record's local header must agree with its central record: name, flags,
method, CRC, sizes (zip64 resolved), the data descriptor when bit 3 is set,
and the Unicode Path field. The records must also follow each other without
a gap up to the central directory, and a directory record may carry no data
(an empty deflate stream, as Java tools write it, counts as none). The `zip`
reader reads sizes from the central record alone, so any disagreement would
let one archive mean two things to two readers.

**Password protection** (RESEARCH §2.3): a protected project nests the
payload as `<P-xxxx>.zip`.

- Schema < 21 (ETS4, ETS5): standard ZipCrypto (PKWARE APPNOTE.TXT
  §6.0/§6.1 [D]), password taken as UTF-8 bytes — `[A]`, inferred from
  `xknxproject`'s source, which is evidence about `xknxproject`, not
  about ETS. APPNOTE itself leaves the password's byte encoding
  unspecified, and no real protected ETS export has been available to
  settle it. An ASCII password cannot tell the two readings apart, so the
  inference is untested where it matters.
- Schema ≥ 21 (ETS6): AES ZIP, with the password derived as
  `base64(PBKDF2-HMAC-SHA256(password = utf-16-le(user_password), salt =
  "21.project.ets.knx.org", iterations = 65536, dklen = 32))` — specified
  and verified against the KNX Standard's own test vectors (`knx-secure`).

The reference project is unprotected, so **neither path has been run
against a real protected project**. `Container::open` (no password) still
refuses a nested `<P-xxxx>.zip` payload by name
(`ContainerError::PasswordProtected`) — unchanged. Given a password,
`Container::open_with_password` now decrypts the ZipCrypto (schema < 21)
case, tested against synthetic fixtures built with an independent ZIP
tool (KNOWN_LIMITATIONS.md §13); ZipCrypto is not real security and this
exists only to read a file the caller already has the password to
(`knx_secure::zipcrypto`). The AES (schema ≥ 21) case is still refused by
name (`ContainerError::UnsupportedEncryption`), not attempted — neither
scheme may be described as *verified* before it has been tested against a
real protected project.

*Update 2026-10-14 (Goal B8):* the ZipCrypto half has since run against real
exports: the public protected ETS4 and ETS 5.7 samples (xknxproject test
resources) decrypt since 2026-10-12 and agree with xknxproject, in an opt-in test
([KL-013](limitations/KL-013-protected-project-import.md)). Their password is
ASCII, so the UTF-8 reading above is still untested where it matters. AES is
still refused, as above.

**Password entry paths (AR08, 2026-10-04).** A password reaches stage 1
through `knx_etsproj::import_knxproj_with`/`import_knxproj_bytes_with`
(`Option<&ProjectPassword>`), `knx_app::import_ets_project_with_password`,
`knx import --password-stdin` (first stdin line; `--password <value>` is
refused because an argument vector is visible to every local process) and
`POST /api/project/import` (optional `password` in the JSON body). Without
a password the old entry points behave exactly as before. A protected
project imported without a password, or with a wrong one, fails before
anything is written; the server answers `422` with
`kind: "projectPasswordRequired"` or `"projectPasswordWrong"`.
`ProjectPassword` has a redacting `Debug`, no `Display`, `Clone` or
serialization, and container errors name the nested entry, never the
password. Tests assert that the password is absent from the report,
`Debug` output, errors, CLI output, the `.knxdb` and product database
files, `/api/log`, the load-progress record and the project tree.

A ZipCrypto false accept that decrypts to an invalid deflate stream is
reported as `WrongPassword` like a CRC mismatch is. A damaged encrypted
entry under the right password reads the same way, and the message says so.

**A decrypted import reports its own loss.** Downstream code keeps
plaintext and the ciphertext is gone, so the import report gains an
`unsupported` entry `project password protection (<P-xxxx>.zip, ZipCrypto)`
saying the protection is not preserved (KNOWN_LIMITATIONS.md §13).
Verified with a synthetic Info-ZIP fixture
(`crates/knx-testsupport/fixtures/zipcrypto-minimal.knxproj`), not a real
ETS4/ETS5 export.

**Current size policy (20 October 2026 reconciliation):** the reader now uses
1,000,000,000 bytes per member and 4 GiB expanded payload in total (ADR-0142);
the smaller figures in the dated hardening accounts below are historical.
Declared-size, cumulative nested-payload and duplicate-name checks remain; none
of these is a peak-process-memory guarantee.
[Current archive boundary](limitations/KL-159-project-archive-budgets-and-duplicate-names.md).

**Container entry size guard (Session 3, malformed-input hardening):** an
entry whose declared uncompressed size exceeds 64 MB is refused before any
allocation for it, not after. Measured justification: the largest single
entry in either reference project is 5.7 MB (RESEARCH §4.1), and the whole
uncompressed reference container is 22 MB — 64 MB leaves ample headroom for
a legitimate project while refusing a zip-bomb-shaped entry that declares
gigabytes it does not contain. Without this guard, `Vec::with_capacity`
allocating a declared multi-gigabyte size can abort the process outright
(an allocation failure that large calls Rust's global allocator error
handler, not a recoverable `Result::Err`) rather than fail cleanly.

**Actual size, total budget and member identity (2026-10-06, AR18 review
F2/F3):** the declared-size guard alone covered only members that declare
their size honestly. Every member is now read with at most its declared size
(one byte more only to detect a lie, then refused by name); the members
together may declare at most 1024 MiB (`MAX_ARCHIVE_UNCOMPRESSED`,
`ContainerError::TooLarge`); and two file members whose names are equal, or
equal ignoring ASCII case, are refused (`ContainerError::DuplicateEntry`)
instead of one being collapsed into or read in place of the other. Checked on
the raw central directory, because the `zip` reader keys members by name.
See KNOWN_LIMITATIONS §159. The total was raised from 512 MiB to 1024 MiB
on 2026-10-10 at the owner's request; all other archive guards are unchanged.
This is an expanded-payload budget, not a guarantee of peak memory use or
successful import of every archive below the limit.

**Size-refusal presentation (2026-10-10 local source):** error toasts and the
persistent load-failure banner share a narrowly scoped EN/DE presenter for the
exact verified `ContainerError::TooLarge` message. It uses the server's actual
expanded-byte total and limit, so older 512 MiB servers remain intelligible.
The size is rounded up to two decimal MiB places to keep a one-byte excess
visible; the underlying rejection, Error/body, progress snapshot and session
log are unchanged. Unrecognized or unsafe numeric messages remain verbatim.
No new structured API fields, compressed-upload policy or CLI localization.

## 3. Schema detection

The schema version is the trailing integer of the default XML namespace, for
example `http://knx.org/xml/project/11`. It is **read from the file, never
assumed** — including never inferred from a filename or a ZIP entry layout.

| Namespace version | ETS generation | Evidence |
| --- | --- | --- |
| 11 | ETS 4.1 / 4.2 | **[V]** imported |
| 12 | ETS 4 | **[D]** refused |
| 13, 14 | ETS 5 up to 5.6 | **[D]** refused |
| 20 | ETS 5.7 | **[V]** imported (public samples, RESEARCH project-format §3.6) |
| 21 | ETS 6.0 | **[V]** imported |
| 22 | ETS 6.1 | **[V]** seen, refused (samples without devices) |
| 23 | ETS 6.3 | **[V]** imported |

A version without a known-element table is refused with a message that names
it and the supported versions (`ImportFailure::NoKnownSchemaTable`); within a
supported version, the tolerant parser turns unmeasured constructs into report
entries instead of failures.

The version is read from `P-*/0.xml` rather than from `knx_master.xml`, which
avoids a dependency on where master data sits [A]. `xknxproject` reads it from
`knx_master.xml` instead [V]; the two are expected to agree, and a disagreement
is a report entry.

## 4. Tolerant parsing

No authoritative XSD is publicly available. The official schemas ship with the
Manufacturer Tool via the KNX GitLab account, which requires membership
(RESEARCH §2.2, risk R2) [D]. We therefore cannot validate against an
authoritative schema, and pretending otherwise would only move the failure
later.

The parser works against an **explicit list of known elements and attributes
per schema version**. Anything outside that list is not an error. It is:

1. stored verbatim in the opaque store, and
2. counted in the import report with its source path and XPath.

This is what makes the first ETS5 or ETS6 import produce a concrete list of
unknown constructs instead of a crash. It is the mitigation for the
single-sample bias of risk R1: we have one ETS 4.1 project and no ETS5/ETS6
sample, so the parser is built to report its own ignorance rather than to
assume it has none.

Streaming rather than DOM is forced by the same numbers as above: 5.7 MB in one
file, 22 MB unpacked, 5919 translation elements in a single application program
(RESEARCH §4.1) [V].

**Nesting depth is bounded by design, not by an explicit limit (Session 3,
malformed-input hardening).** The parser holds its own path/frame stacks on
the heap rather than recursing per element, so it cannot overflow the Rust
call stack regardless of document depth — verified with a 10,000-level
`<GroupRange>` document, which the existing truncation handling already
turns into a clean `ParseError::Xml`, not a crash, with no depth-specific
code added.

### 4.1 Structural validation (stage 4)

Tolerant parsing is not the same as unchecked import. `knx_etsproj::validate`
runs between parse and mapping — the position `CLAUDE.md`'s data flow
prescribes — and classifies structural problems without ever modifying the
document or aborting the import. An **error** is data the mapper cannot use;
a **warning** is data it can use but should not trust. Both reach the user
through `ImportReport::errors`, tagged `stage: "validate"`.

| Check | Severity | Scope |
| --- | --- | --- |
| Duplicate `@Id` (`Area`, `Line`, `DeviceInstance`, `BinaryData`, `GroupRange`, `GroupAddress`, `BuildingPart`) | Error | Document-wide — ETS ids embed their installation |
| Dangling `Connectors/Send\|Receive/@GroupAddressRefId` (schema 11) | Error | Document-wide, same reason |
| Dangling `Links` target (schema ≥21, short ids such as `GA-3`) | Error | Per installation — a short id embeds no installation |

Mapping follows the same scopes (ADR-0073): every element keeps its own
internal id even when its `@Id` repeats, a reference to a repeated `@Id`
is reported as `AmbiguousReference` (`stage: "map"`, error) instead of being
resolved, and a schema ≥21 short id resolves only against the device's own
installation.
| Two devices on one individual address | Warning | Per installation |
| Two group addresses on one address | Warning | Per installation |
| Group address outside its enclosing `GroupRange`'s bounds | Warning | Per range |

The set is bounded by what the corpus can attest rather than by an
authoritative schema, because there is none
([KNOWN_LIMITATIONS §2](KNOWN_LIMITATIONS.md#2-no-authoritative-xsd-is-publicly-available)).
Two things follow, both documented in `validate.rs`'s own header with the
measurement behind them: `ModuleInstance/@Id` is not checked for uniqueness
(it is device-scoped — the KV schema-21 project repeats 16 of its 32 ids
across devices sharing one application program), and the reference checks
that need either the mapper's id tables (`@DefaultLine`, `DeviceInstanceRef`)
or the product database (`ProductRefId`) stay with those stages, so each
class of problem has exactly one reporting channel.

## 5. Opaque store

A table in the project file (`opaque_entry`, `knx-store` schema version 2):

```text
(source_path, xpath, kind, name, bytes, sha256)
```

`xpath`/`name` extend the four-column shape this section originally
sketched: an opaque entry is not always a whole file — a retained attribute
needs to say which element it belongs to and what it was called, so the
import report can name *where in the source file* the preserved value was
found rather than just pointing at the archive. Both are empty for a whole
container entry. (The keys were written for a writer that replayed them;
the writer is gone since [ADR-0028](adr/0028-no-knxproj-export.md), the
keys are not — locating the evidence is the point now.)

Contents (RESEARCH §7) [V], now with `OpaqueKind`, since the code exists:

| Item | Content | `OpaqueKind` |
| --- | --- | --- |
| `<M>/Baggages/*.dll` | Windows PE binaries — ETS plug-ins, e.g. `econEts3.dll` (641 KB), `FastDownload.dll` (160 KB) | `Baggage` |
| `<M>/*` (everything else under a manufacturer directory) | Catalog, hardware, application program XML — Session 3 arrangement, moves to the product database in Session 4 | `ManufacturerData` |
| `<P>/BinaryData/<guid>.dat` | 8-byte header, `<BlobInfo>`, CSV payload; keyed by `BinaryData/@Id` on `DeviceInstance` | `BinaryData` |
| `<P>/ExtraData/*.rbg`, `*.azp` | ISO-8859 CSV with CRLF, legacy ETS3-era plug-in data | `ExtraData` |
| `*.signature` | RSA signatures over manufacturer and project data | `Signature` |
| `knx_master.xml` | DPT/product master catalogue | `MasterData` |
| Any other container entry | Copied through unchanged | `ContainerEntry` |
| A known-but-not-modelled attribute (`Installation/@BCUKey`, `@SplitType`, `ProjectInformation`'s tool-state attributes; `DeviceInstance`'s `LoadedImage`/`CheckSums`/`DownloadCounter`, ETS's differential-download state, `Project Schema23 v01.00.00.pdf` p. 44) | Name and value, keyed by the element's own ETS id (`knx_etsproj::xpath`), one key per source element instance, so the report can say which element the value came from | `RetainedAttribute` |
| An unrecognized element, or a known-but-not-modelled element (`BusAccess`) | Raw bytes, tag included | `RetainedElement` |

**Fidelity by construct**, the promised column — modeled in the domain
model, retained opaquely, or a documented unsupported feature — measured
against the reference project, not intentions:

| Construct | Status |
| --- | --- |
| `Project`, `Installation`, `Area`, `Line`, `DeviceInstance`, `ComObjectInstanceRef`, `GroupRange`, `GroupAddress`, `BuildingPart`, `DeviceInstanceRef`, `Connectors/Send`/`Receive` | Modeled |
| `ParameterInstanceRef` | Modeled, retained uninterpreted (section 4/§10 of DATA_MODEL.md) |
| `Installation/@BCUKey`, `@SplitType`, `ProjectInformation`'s tool-state attributes (`ProjectTracingLevel`, `Hide16BitGroupsFromLegacyPlugins`) | Retained opaque (`RetainedAttribute`) |
| `BusAccess` | Retained opaque (`RetainedElement`); shown read-only since Goal B3 ([stored bus access](contracts/stored-bus-access.md)) |
| `BinaryData` blobs, `ExtraData`, `*.signature`, `knx_master.xml` | Retained opaque (whole-file `OpaqueEntry`) |
| Manufacturer application program data (`<M-xxxx>/*`) | Retained opaque this session (`ManufacturerData`); moves to the shared product database in Session 4 |
| Vendor plug-in DLLs (`<M-xxxx>/Baggages/*`) | Retained opaque, never executed; reported as `UnsupportedFeature` — the device is read-only here |
| Any element or attribute outside the known-element table for the detected schema version | Retained opaque, reported in `unknown` |
| Schema versions other than 11 | Not read — `NoKnownSchemaTable`, a named import failure, not silent wrong data |

Three rules, without exception:

1. **Never execute.** Vendor DLLs are bytes we copy. They are never loaded.
2. **Never interpret.** Opaque content has no meaning inside our model.
3. **Never alter.** The stored bytes are the source's bytes, and the
   SHA-256 proves it. Nothing in KNXBench rewrites them — since
   [ADR-0028](adr/0028-no-knxproj-export.md) nothing writes them back out
   at all, so they are evidence of what the source file said and nothing
   else.

The vendor plug-in binaries are the concrete reason full ETS compatibility is
not achievable and is never claimed: part of some devices' configuration
behaviour lives inside a vendor DLL, and no independent tool can reproduce it.

See [ADR-0006](adr/0006-opaque-passthrough-store.md).

## 6. The import report

The report is a deliverable, not a log. It is structured, persisted in the
project file, displayed in both the UI and the CLI, and exportable as JSON.

```rust
pub struct ImportReport {
    pub source: SourceInfo,                   // file, size, schema version, ETS version
    pub counts: EntityCounts,                 // per entity type: read / mapped
    pub unknown: Vec<UnknownConstruct>,       // element/attribute, path, frequency
    pub opaque: Vec<OpaqueSummary>,           // what was preserved verbatim, and why — no bytes
    pub inferred: Vec<InferredValue>,         // e.g. DPT from linked objects
    pub conflicts: Vec<Conflict>,             // e.g. divergent DPTs on one GA
    pub unsupported: Vec<UnsupportedFeature>, // e.g. baggage DLL → device read-only
    pub errors: Vec<ImportError>,             // validation and mapping problems, tagged by stage and severity
}
```

**Amendment (Session 3): `opaque` holds `OpaqueSummary`, not `OpaqueEntry`.**
This section originally sketched the raw entry type directly in the report;
the implemented type omits `bytes` (`OpaqueSummary` carries `source_path`,
`kind`, `size`, `sha256`, `reason` instead) specifically so that importing
a project with 22 MB of manufacturer data does not produce a multi-megabyte
JSON report — the store holds the bytes, the report only says they exist
and why. `errors` is likewise not the raw `SourceProblem`/`MapProblem` enums
Stage 4/5 use internally: each is flattened to `{stage, severity, xpath,
detail}` so the report stays trivially serializable without coupling its
JSON shape to those enums' exact variants.

**Amendment (C14): `OpaqueSummary` also carries `xpath` and `name`.**
Without them, every `RetainedAttribute`/`RetainedElement` row reads
`reason: "known or unknown attribute the model does not carry"` and nothing
else — a preserved `LoadedImage` is indistinguishable from a preserved
`Comment`. Both are cheap (short strings, not the bytes the Session 3
amendment above was written to keep out) and both were already on the
underlying `OpaqueEntry`; they were just not copied into the summary. Empty
for a whole-file entry or a manufacturer file, same as on `OpaqueEntry`
itself.

`counts` carries read and mapped figures per entity type, so that a discrepancy
is visible as a number rather than as a suspicion.

**Rule:** if the importer drops information for which there is neither a model
representation nor an opaque entry, that is a bug in the importer — not a
report entry, and not an acceptable outcome. Silent discarding is not permitted
anywhere in this pipeline.

**Unparsable values.** A present attribute whose value the importer cannot
parse is kept, not dropped. On a field modelled as `Override<T>` the raw
text is held in `Override::Malformed` (ADR-0010's amendment), so the exact
text the file carried stays visible in the project and in diagnostics
instead of being replaced by a guess. A field modelled as a bare value or
an `Option` has nowhere to keep the raw text, so it falls back to the
type's default with the problem reported — the loss is visible in the
report, never silent.

### 6.1 CLI exit codes

`knx import` distinguishes three outcomes, so a script does not have to
parse the JSON report to learn which one it got:

| Code | Meaning |
| --- | --- |
| 0 | A project was produced and its report contains no `Severity::Error` entries. Warnings and unknown constructs do not change this. |
| 1 | No project was produced: bad usage, an unreadable file, an unsupported schema, or a store that could not be opened. |
| 2 | A project was produced, but the report contains at least one `Severity::Error` entry — data the mapper could not use, such as a dangling reference or a duplicate id. |

Code 2 exists because 0 and 1 alone force a choice between hiding real
structural errors and failing an import that did in fact produce a usable
project.

## 7. Inference and conflicts

A group address may carry no datapoint type of its own — 194 of 514 in the
reference project (RESEARCH §6.1) [V]. Where one can be derived from the
communication objects linked to it, the derived value is used for display and
is marked `Layer::Inferred`. Inferred values are shown as inferred in the UI
and stay distinguishable from what the file actually said: a guess is never
allowed to lose its label and pass itself off as the user's own data.

Where several linked objects declare **different** datapoint types on one group
address, that is a `Conflict`. The group address keeps no datapoint type, the
conflict appears in the report, and the UI shows it. There is no silent
majority vote and no first-wins rule — the disagreement is information, and
resolving it is the user's decision.

## 8. Writing `.knxproj` — withdrawn 2026-09-20

KNXBench reads `.knxproj` and does not write one. A project is imported
once and lives in KNXBench's own `.knxdb` store (ADR-0003) from then on.

The writer existed: `knx-etsproj::export` produced schema-11 and schema-21
documents, replayed retained attributes and elements from the opaque store,
and reported through `ExportWarning` what it could not put back. It was
deleted on 2026-09-20 by [ADR-0028](adr/0028-no-knxproj-export.md), with the
CLI subcommand, the HTTP route and the toolbar button that reached it. No
library function, no CLI subcommand, no HTTP route and no UI control writes
a `.knxproj` any more.

Import is unaffected — nothing about what KNXBench *understands* when it
reads a file changed. The opaque store, the retained keys, the schema-≥21
communication-object flag resolution and every import report entry stay
exactly as they were.

The other exports are not `.knxproj` writing and are untouched: group-address
CSV exchange (section 11), project documentation export (section 12), the
debug report and the project diff.

**Consequence for the user.** There is no supported path from KNXBench back
into ETS. Anyone who needs one keeps their original `.knxproj` — KNXBench
reads it without consuming or modifying it.

## 9. Import fidelity — what reading a file has to preserve

Round-trip fidelity as ADR-0007 defined it (import → export → import,
opaque hashes equal across a write, every export unsigned) described an
operation that no longer exists. What survives is the half that was always
about reading:

| # | Guarantee | Where it is tested |
| --- | --- | --- |
| 1 | **Nothing is silently discarded.** Anything the model cannot represent is either an opaque entry or a report entry, and a value that is neither is a bug in the importer | the import test suites in `crates/knx-etsproj/tests/` |
| 2 | **Opaque bytes are the source's bytes.** Every opaque entry is stored with the SHA-256 it arrived with, whole-file or retained attribute | the `opaque` unit tests in `crates/knx-etsproj/src/opaque.rs`, plus `crates/knx-etsproj/tests/download_state.rs` |
| 3 | **Retained values keep their address.** Each retained attribute is keyed to the single source element instance it came from (`knx_etsproj::xpath`), so the report can say where it was | `download_state_attributes_are_preserved_and_reported_by_name` |

Byte equality of anything KNXBench produces is not attempted and is never
claimed (risk R4), which is now trivially true: KNXBench produces no
`.knxproj` at all. Risk R9 — whether ETS re-imports an unsigned
third-party file — is closed as not applicable for the same reason.

`SemanticProject` in `knx-etsproj/src/compare.rs` (`semantic_view`,
`describe_difference`) still declares what "these two imports produced the
same project" means. It has no caller since the round-trip test was deleted;
it is kept because the relation is about the model, not about the writer.

See [ADR-0028](adr/0028-no-knxproj-export.md), which supersedes
[ADR-0007](adr/0007-roundtrip-fidelity.md).

### 9.1 Attribute-level fidelity, as last measured

Until 2026-09-20 `crates/knx-etsproj/tests/retained_v21_measurement.rs`
imported each corpus project, exported it, and compared both documents
element by element, counting attributes that went in and did not come out.
The test went with the exporter. Its final result is recorded here because
it is the sharpest statement of how much of a source file the importer
actually holds on to:

> ETS4 (schema 11) lost nothing. KV (schema 21) and ETS 6.3.0 (schema 23)
> lost only `Installation/@Name` and `@DefaultLine`, both empty strings in
> the source, which the domain model cannot tell apart from absent.

That is a measurement of the import side seen through a writer, not a
promise about any file KNXBench produces, and no equivalent measurement
exists now that there is no second document to compare against. The
empty-string gap is a real import-side limitation and is recorded as such
in `KNOWN_LIMITATIONS.md`.

### 9.2 Communication-object `RefId` shapes, and which one a schema writes

A `ComObjectInstanceRef/@RefId` — and, at schema ≥21, every id in
`GroupObjectTree/@GroupObjectInstances` — comes in three shapes. The
importer reads all three, and reads nothing else.

| Shape | Example | Where seen | How the object number is obtained |
| --- | --- | --- | --- |
| Fully qualified | `M-006A_A-0001-22-26C0-O0079_O-0_R-10001` | ETS4, schema 11 | `values::com_object_number` — the `O-<n>` of the final two segments |
| Module-based | `MD-2_M-1_MI-1_O-2-0_R-4` | KV demo, schema 21 | `values::module_com_object_ref` — the *second* numeral of `O-<a>-<b>` |
| Device-local | `O-3_R-10005` | ETS 6.3.0, schema 23 | `values::device_local_com_object_number` — the `O-<n>` head |

The device-local shape carries no application-program prefix because it does
not need one: the `DeviceInstance` that holds it already names its own
`Hardware2ProgramRefId`, and the container's own `M-<n>/Hardware.xml`
resolves that to exactly one `ApplicationProgramRef`. The prefix is implied
by position, not missing. Measured over the whole ETS 6.3.0 reference
project: all 867 of its `GroupObjectTree` ids and all 691 of its
`ComObjectInstanceRef/@RefId`s are two-segment, and reattaching each one's
own device program names an existing `ComObjectRef/@Id` 867 times out of
867, with the `ComObject/@Number` behind it equal to the id's own `O-<n>`
digits every time.

**Where the reconstruction happens, and where it does not.** The project
model keeps the id exactly as the file wrote it
(`ComObjectInstance::source::ets_id`); nothing is rewritten on the way in.
The fully-qualified form is rebuilt only at the moment of a product-database
lookup (`knx_productdb::com_object_lookup_id`), using the program *that
device* resolved to. An id whose shape is none of the three above is
reported as `MalformedRefId` and mapped to object number `0`; a rebuilt id
the database does not know is reported as
`EnrichmentIssue::ComObjectRefMissing`. Neither is ever attached to a
different device's object — the same rule `KNOWN_LIMITATIONS.md` §34 sets,
applied on the read side. Evidence base and its limits:
`KNOWN_LIMITATIONS.md` §125.

### 9.3 A communication object's active state

**Schema 11** reads `ComObjectInstanceRef/@IsActive` exactly as the file
states it. The ETS4 reference project states it on all 907 of its
overrides.

**Schema ≥ 21** reads activity from `GroupObjectTree` membership
([ADR-0014](adr/0014-group-object-tree-authoritative-source.md)). Every
enumerated id is active unless its override *states* otherwise. Project
Schema23 §1.2.5.13 (`ComObjectInstanceRef_t`) declares no `IsActive`
attribute at all, and neither schema-≥21 sample writes one: 0 of 691
overrides in the ETS 6.3.0 project and 0 of 26 in the KV schema-21 demo.

- A stated `IsActive` is still honoured, and a malformed one is reported as
  a value problem and imported as inactive rather than guessed active.
- **Fixed 2026-09-29 (ISSUE-08).** Until then the schema-≥21 path read the
  absent attribute as `false`. It imported 691 of the ETS 6.3.0 project's
  867 objects, and 26 of the KV demo's 75, as inactive, without a report.
- The fix changes only what KNXBench's own model and HTML report say. No
  exporter writes `IsActive` back, and the download planner evaluates the
  product's `Dynamic` tree itself.
- Pinned by `crates/knx-etsproj/tests/com_object_activity.rs`
  (867/867, 75/75, and the schema-11 control 907/907).

**Evaluated activation is a separate field.** `is_active` stays what the
file states. The device detail adds `activation`: the product `Dynamic`
tree evaluated with the device's current values. Its states are `Active`,
`Inactive`, `Undetermined` and `NotEvaluated`. The detail also adds the
owning `channel`
([ADR-0050](adr/0050-com-object-activation-is-evaluated-and-four-valued.md)).
Nothing is written back into the model, and no exporter reads either
field.

**Display-only DPT and function text (ISSUE-08 P3).** The device detail
also shows `program_dpt` beside a `DatapointType` stated empty, the DPT's
display text (`dpt_text`) and the product's `FunctionText`. They are
projection fields only: an empty slot stays empty in the model, and no
exporter writes any of the three.

## 10. Product database ingest

**Implemented (Session 4).** `<M-xxxx>/*` container entries (catalog,
hardware, application program XML, and `Baggages/*` — everything except
`.signature` entries) are no longer copied into the project's own opaque
store. `knx-etsproj`'s `collect_container_entries` hands them out
separately as `ManufacturerFile` values (`ImportOutcome.manufacturer`);
`knx-app`, the one crate that sees both `knx-etsproj` and `knx-store`,
routes them into `knx-productdb` and writes a manifest naming what the
project was imported with.

**Ingest.** Each file's SHA-256 is the identity ([ADR-0011](adr/0011-product-database-storage.md)).
A hash already present in `source_file` is skipped without being parsed at
all — measured directly by
`a_second_ingest_of_the_same_files_stores_nothing_new`
(`crates/knx-productdb/tests/golden_reference_products.rs`) and by
`a_second_import_into_the_same_product_db_skips_every_file`
(`crates/knx-app/tests/product_db.rs`). Otherwise the file is classified
by its first recognized element (`Catalog`, `Hardware`,
`ApplicationPrograms`, `Baggages`, or a non-XML blob), stored as a blob and
parsed into entity tables inside one transaction, so a failure partway
through leaves the database exactly as it was
(`a_failing_parse_leaves_no_partial_rows_and_no_blob`). `knx_master.xml`
contributes `Manufacturers` and `DatapointTypes` only
(`knx_productdb::ingest_master_data`); the file itself stays in the
project's own opaque store as `OpaqueKind::MasterData`.

Standalone-package ZIP names are decoded before any path decision
([ADR-0034](adr/0034-zip-member-names-follow-declared-encoding.md)): bit-11
names must be valid UTF-8; unflagged names use the ZIP-defined CP437 path. A
version-1 Unicode-path field overrides that path only when its raw-name CRC and
UTF-8 are valid; stale CRCs/unknown versions fall back, while duplicate or
conflicting declarations fail. Local and central names, flags and compression
methods, CRCs and sizes must agree; local ranges may not alias or overlap, data
descriptors are verified, and ZIP64 member metadata is rejected in this bounded
slice. Parser-effective offsets, CRCs and sizes must still match that preflight
record, so an earlier EOCD cannot become an unchecked fallback. The
resulting name is then checked for traversal, absolute/drive-like paths,
NUL/backslash, symlinks and normalized file/prefix collisions, and that exact
checked value becomes `PackageMember.path`. This admits the measured
eleven-package legacy-name aggregate without publishing its composition,
relaxing the archive boundary or implying broader ETS compatibility.

The opt-in compatibility-matrix regression
(`crates/knx-productdb/tests/corpus_compatibility_matrix.rs`) measures a
configured private product corpus in two modes: each package against an empty
isolated database, then all packages against one shared database in stable hash
order. `KNXBENCH_PRODUCT_CORPUS` is the mandatory read-only confinement root;
`KNXBENCH_PRODUCT_CORPUS_SCOPES` is a mandatory OS path list selecting exact
directories below it. `KNXBENCH_PRODUCT_MATRIX_OUTPUT` must be outside that
root (both paths are compared resolved, so neither side can hide inside the
other behind a symlink) and receives JSON containing only ordinals, scheme numbers, per-instance
`{status}` outcomes for success/deduplication and `{status, category}` for
rejection, aggregate report totals, final table counts, and one
aggregate identity/outcome commitment. Detailed per-instance report counts stay
inside that commitment because their stable vectors can fingerprint individual
packages; the JSON never publishes those vectors, individual hashes, source
paths, filenames, or manufacturer labels. The gated implementation is Linux-only: descriptor confinement uses
`openat2`, and descriptor-backed directory enumeration requires mounted
`/proc`. PDB-8 (schema v14) re-pinned the aggregate commitment after a
main-vs-branch run showed exactly two of 31 final table counts changed,
`package_install_count` 3,277 → 3,390 and `package_install_diagnostic`
645 → 880, both now pinned explicitly; outcomes and report totals were equal.
PDB-9 (schema v15) re-pinned it again: exactly two of 31 final table counts
changed, `ingest_unknown` 23,040 → 23,051 and `package_install_unknown`
9,245 → 9,251, because 75 `Element TypeColor`/`TypeTime` report rows became
86 unread-attribute rows (26 → 32 distinct per package). The unknown report
totals moved by the same +11 (22,758 → 22,769 per instance, 22,642 →
22,653 shared); an independent Python recount of the same package instances
predicts every one of these deltas, and no product table changed.
PDB-10 (schema v16) re-pinned it a third time: the new
`package_baggage_inventory`/`_payload`/`_declaration` tables hold 113 / 789 /
776 rows, and the only existing count that moved is
`package_install_diagnostic` 880 → 859 — 34 `unsupported-baggage-index` rows
(one per non-empty index; 3 of 37 indexes are empty) replaced by 13
`undeclared-baggage-payload` rows and no unresolved declaration. Outcomes and
report totals were equal, and an independent Python recount predicts each
number.
PDB-11 (schema v17) re-pinned it a fourth time. The four new tables hold
`package_source_name` 115, `source_identity` 1,972, `source_identity_scan`
528 and `source_producer` 629 rows, and the matrix publishes per-kind identity
aggregates (candidate rows, distinct ids, ids in several blobs, ids with
differing digests) plus scan status counts. The test recomputes the v16
projection without the new tables and asserts it still equals the PDB-10
commitment, so no existing outcome, report total or table count moved *in that
v17 release*. Schema v18 (ADR-0052) intentionally changes that v16-shaped
projection: unqualified `Channel/@Number` is now modelled, not unknown.
A read-only main-vs-branch run on the exact 115-instance / 113-unique-package
scope found identical public outcomes and all other tables and report totals
unchanged; isolated unknown count 22,769 → 22,488 (−281), shared installed
22,653 → 22,373 (−280), `ingest_unknown` 23,051 → 22,771 (−280) and
`package_install_unknown` 9,251 → 9,156 (−95). An independent read-only XML
probe of the same instance scope predicts 281 / 280 / 280 / 95: the 280
per-blob rows comprise 274 distinct blob/path keys and six recorded duplicates
from reused blobs. Both row counts are explicitly pinned alongside the current
v18 aggregate commitment; no raw product values or paths are published.
Schema v20 ([ADR-0080](adr/0080-parameter-write-authority.md)) re-pinned it
again: the v16-shaped projection, which now also leaves out the new
`parameter_calculation_ref` table, stayed equal (no outcome, report total
or pre-existing table count moved), and the new table holds 4,849 rows,
exactly the number of distinct (program, calculation, side, ref) tuples an
independent Python recount of the same scope predicts.
Schema v21 ([ADR-0081](adr/0081-parameter-attributes-are-reported.md))
re-pinned both commitments: `Parameter`/`ParameterRef` now report every
attribute they do not store, which moved exactly five aggregates — isolated
and shared-successful unknown totals 22,718 → 24,639 (+1,921), shared
installed 22,599 → 24,513 (+1,914), `ingest_unknown` 22,997 → 24,911
(+1,914) and `package_install_unknown` 9,382 → 10,023 (+641). An independent
instance-level Python recount of the same 115 instances / 113 unique packages
predicts all five deltas and the new rows' 247,734 occurrences exactly.
Schema v22 ([ADR-0094](adr/0094-legacy-exim-product-files.md)) re-pinned
the aggregate commitment only: it now counts the four legacy provenance
tables, all empty in this `.knxprod` corpus (pinned at 0). With them left
out, the v16-shaped projection stayed equal, so no outcome, report total or
other table count moved.
Schema v24 ([ADR-0139](adr/0139-block-access-and-separators-reach-the-parameter-tab.md))
re-pinned both commitments during the Alpha 14 release gate (the change itself
had not run this opt-in test): `Access` on `ParameterBlock`/`ParameterSeparator`
is modelled, so an Alpha 13 / current pair on the same 115 instances changes
exactly six of 102 projection leaves — unknown report totals 24,174 → 23,999
(isolation and shared-successful), 24,050 → 23,875 (unique installs),
`ingest_unknown` 24,448 → 24,273, `package_install_unknown` 9,866 → 9,791 and
the scheme-12/14 `separator_access` evidence 2 → 0. An independent XML census of
the (blob, host xpath, `Access`) keys predicts −175 / −175 / −175 / −75 and the
two scheme-12 separator occurrences exactly. The collection gained one vendor
ZIP with two inner packages in a pinned scope after Alpha 13 (117 instances;
Alpha 13's own test counts 117 too), so the pins keep describing the
115-instance composition, measured from a copy of the scopes without that file.
Schema v25 ([ADR-0141](adr/0141-placements-and-enumeration-attributes-reach-columns.md))
re-pinned both commitments again: a parameter's own `Offset`/`BitOffset` and a
placing `Property` reach columns, so a v24 / v25 pair on the same 115 instances
changes exactly six of 102 projection leaves. Unknown report totals move
23,999 → 22,900 (isolation and shared-successful) and 23,875 → 22,778 (unique
installs); `ingest_unknown` 24,273 → 23,176; `package_install_unknown`
9,791 → 9,361; the scheme-12/14 `occurrence` evidence 5 → 0 (all five sit on
placing properties). The independent XML census predicts −1,099 / −1,097 / −430
exactly and finds no `Enumeration` attribute outside the stored set in these
scopes. Classifying the retired kinds in a v24 database gives the −1,097
`ingest_unknown` rows directly (768 own offsets, 264 placement attributes,
65 `Property` elements). The ADR-0081 parameter-attribute pins lose exactly
the own-offset rows: `ingest_unknown` (1,914, 290, 247,734) → (1,146, 288,
73,548) and `package_install_unknown` (641, 103, 247,734) → (385, 101, 73,548)
as (rows, owners, occurrences). The −1,097 is 12 more than the census's distinct keys,
because v24 already stores duplicate `ingest_unknown` rows for some shared
sources (OPEN_WORK, census 3 item 5).
Schema v26 ([ADR-0146](adr/0146-unknown-evidence-rows-have-an-identity.md))
removed those copies and re-pinned both commitments: an `ingest_unknown` row
now has an identity (one per blob, construct and name; an `IdConflict` row per
everything it carries), so a member several packages carry is recorded once. A
v25 / v26 pair on the same 115 instances changes exactly one published count,
`ingest_unknown` 23,176 → 22,327; outcomes, report totals and every other
table are equal. A census of the v25 shared database predicted the −849
exactly: 843 construct rows repeating another in 505 identity groups (24
sources: 18 master files, 6 programs) and 6 repeated `IdConflict` rows, with
no group whose copies differ. The ADR-0081 pin moves `ingest_unknown`
(1,146, 288, 73,548) → (1,128, 288, 71,634) and the master-language
`RefId`/`Version` pins (113, 67, 3,125) → (67, 67, 1,870), both as predicted;
`package_install_unknown` does not move. Migrating the v25 shared database to
v26 gives a database equal to a fresh v26 install, table by table.

| Moved leaf (v25 → v26) | v25 | Predicted | Measured |
|---|---:|---:|---:|
| `ingest_unknown` rows | 23,176 | 22,327 | 22,327 |
| ADR-0081 pin, `ingest_unknown` (rows, blobs, occurrences) | (1,146, 288, 73,548) | (1,128, 288, 71,634) | (1,128, 288, 71,634) |
| Master `RefId` source rows (rows, sources, occurrences) | (113, 67, 3,125) | (67, 67, 1,870) | (67, 67, 1,870) |
| Master `Version` source rows (rows, sources, occurrences) | (113, 67, 3,125) | (67, 67, 1,870) | (67, 67, 1,870) |

The same schema v26 then stores `SuffixText` on `Parameter` and
`ParameterRef` (ADR-0146 part 2, WP-02) and re-pinned both commitments again.
Against the part-1 pin exactly five published counts move; outcomes and every
other count are equal. An independent XML census of the same 115 instances
(113 packages, 302 program blobs) predicted each at its own granularity
before the run, and reproduces the part-1 parameter-attribute pins exactly:

| Moved leaf (WP-02) | Before | Predicted | Measured |
|---|---:|---:|---:|
| Unknown report total, isolation and successful attempts (per program member) | 22,900 | 22,265 | 22,265 |
| Unknown report total, unique installs | 22,778 | 22,145 | 22,145 |
| `ingest_unknown` rows (per unique blob) | 22,327 | 21,700 | 21,700 |
| `package_install_unknown` rows (per package) | 9,361 | 9,144 | 9,144 |
| ADR-0081 pin, `ingest_unknown` (rows, blobs, occurrences) | (1,128, 288, 71,634) | (501, 252, 14,851) | (501, 252, 14,851) |
| ADR-0081 pin, `package_install_unknown` (rows, packages, occurrences) | (385, 101, 73,548) | (168, 79, 14,995) | (168, 79, 14,995) |

The v25 shared database migrated to this v26 again equals a fresh v26
install in all 43 tables.

The 2026-09-24
gate bound 115 instances / 113 unique hashes: isolated 104 installed and 11
unsupported; shared 102 installed, 2 already present, and 11 unsupported.
`isolation_report_totals` sums only the 104 successful isolated installs.
`shared_installed_report_totals` sums only the 102 attempts that inserted new
rows; `shared_successful_attempt_report_totals` additionally includes both
deduplicated attempts, whose installer reports replay the already stored
package's report even though they add no rows. Final table counts remain a
fourth, distinct measurement. The output directory is held by descriptor for
the full run and must be on a different filesystem from the corpus, preventing
a concurrent rename from turning publication into a corpus write.
This is a repeatable compatibility baseline, not a claim that preserved unknown
XML is understood or that ETS would produce the same database.

**The project manifest.** `knx-store` schema v3 adds `manufacturer_ref`
(`source_path`, `sha256`, `len`, `kind`) — what a project was imported
with, independent of whether the product database that supplied the bytes
is still around. `M-xxxx.signature` entries are the one exception and stay
in the project's own opaque store: they sign a container state, not a
product, so they are kept with the project rather than with the products.

**Resolving the manifest.** The manifest is what makes the split
recoverable: each entry's SHA-256 fetches the original bytes back out of
the product database (`knx_productdb::load_source_file`), so a project can
still say what it was imported with. A manifest entry the database cannot
supply is a named gap, not a silent one — the project still opens and the
missing file is reported by `source_path` and `sha256`
(`a_project_names_its_manufacturer_gap_when_the_product_database_is_gone`,
`crates/knx-app/tests/product_db.rs`). Before 2026-09-20 this path also fed
the `.knxproj` writer; the writer is gone (ADR-0028) and the manifest is
not, because knowing the provenance of a device's application program is an
import property.

**Carrying the manifest's files (schema 16, GitHub #21).** A manifest alone left a
`.knxdb` unusable next to an empty product database: a rebuilt Docker container
or another computer resolved no application program. Since
[ADR-0128](adr/0128-native-project-files-carry-their-manufacturer-files.md) the
file also carries the files' bytes (`manufacturer_file`, zlib, keyed and
re-checked by SHA-256):

- Save, Save As, the browser download and `knx import --store` fill them in from
  the product database or the project's previous file. A file nobody can supply
  is logged by `source_path`.
- Server/desktop open reinstalls missing manifest files from carried bytes;
  read-only CLI readers do not perform installation.
- This is manifest-scoped, not a universal self-contained-save guarantee. A Save
  can succeed while named bytes remain unavailable, with a logged warning.
  A catalogue-added application absent from that manifest is an additional
  source-traced portability candidate, not runtime-reproduced: require the
  catalogue-create → Save → empty-product-DB-reopen regression before confirming
  that scenario. See [KL-183](limitations/KL-183-knxdb-manufacturer-files.md).
- A file saved before schema 16 has nothing to install from. Its devices report
  `unresolvedProgram` on the parameter panel, and
  `POST /api/project/manufacturer-files/restore` installs, from the original
  `.knxproj`, exactly the outer members whose SHA-256 matches the manifest. A
  protected project needs no password. Members with other bytes are named and
  skipped, and the project is not changed.

**Degradation.** `--no-product-db` (or `ImportOptions { product_db: None
}`) runs the Session 3 path unchanged: manufacturer bytes go into the
project's own opaque store, no ingest, no enrichment — a tested fallback,
not an assertion. Without any product database at all, a project still
opens; communication objects show the `Instance` layer only, and the
degradation is reported once per affected device rather than failing the
import (`EnrichmentReport`, [ADR-0012](adr/0012-enrichment-into-absent-slots.md)).
A project must never depend on the presence of manufacturer data.

**Enrichment.** `knx_productdb::enrich` resolves each device's
`Hardware2ProgramRefId` to an application program and each communication
object's `ComObjectInstanceRef` source id to a `ComObjectRef`/`ComObject`
pair, then fills `Override::Absent` slots only — see ADR-0012 for why
`Empty`, `Malformed` and instance-level `Value`s are never touched, and why
an ambiguous, space-separated `DatapointType` list fills nothing and is
reported (`EnrichmentIssue::AmbiguousDpt`) instead of guessed.

**Not part of this session's delivery**, carried forward: parameter
*interpretation* (evaluating the `Dynamic` tree — its `when/@test` value
grammar is now documented, RESEARCH §4.3/R3, and its structural grammar is
corpus-observed; `knx-productdb` evaluates it headlessly as of T18 slice 1
(2026-09-11), but nothing outside that crate calls it — the raw bytes are
retained regardless, per ADR-0011); a layer stack in
`Override<T>` that would make an `Empty`-slot program value visible without
risking the export change ADR-0012 rules out; `.knxprod` direct ingest for
master data scheme ≥ 12 (KNOWN_LIMITATIONS §11); schema 23 manufacturer
data (same blocker as schema 23 project data).

### 10.x Legacy EX-IM product files (`.vd3`–`.vd5`): inspection and import (ADR-0094)

```text
.vd*/.pr* bytes ──► package ZIP validator (one member, ets.vd_/ets2.vd_/ets.pr_)
                ──► layout check (offset 0, contiguous) ──► ZipCrypto with the user's password
                ──► bounded inflate + CRC-32 ──► EX-IM grammar (strict, by column count)
                ──► inspection report (identity, tables, products, diagnostics)
```

- **Entry points:** `knx_productdb::legacy::{detect_legacy_container,
  read_legacy_member, parse_exim, inspect_payload}` (no decryption),
  `knx_app::legacy::{open_legacy_file, inspect_legacy_file}` (decrypts with
  the user's password through `knx-secure`) and the CLI command
  `knx products inspect-legacy <file> [--password-stdin | --password-file <path>]`.
  A password on the command line is refused without echoing it. Source builds
  after Alpha 15 name `.vd1` in inspection usage (the observed EX-IM 3.19 form,
  [census G16](research/2026-10-18-product-database-programmability-census.md#g16-diagnostic-follow-up-20-october-2026));
  this is not VD1 import support. The import command keeps its own `.vd3`–`.vd5`
  missing-file hint rather than inheriting inspection's formats.
- **Writes nothing.** Neither a product database nor a file is created
  (asserted by `cli_legacy_inspect.rs`).
- **Refusals** are typed `LegacyError`s that name the format:
  `NotLegacyContainer`, `InvalidContainer`, `UnsupportedEncryption`,
  `UnsupportedCompression`, `PasswordRequired`, `WrongPassword`,
  `WrongPasswordOrCorrupt` (a check byte passed but the data did not
  inflate or failed its CRC), `Corrupt`, `SizeLimit` and
  `Syntax { line }`.
- **Diagnostics are reported, never dropped:** unknown header keys,
  unknown type codes, empty values in non-nullable columns, and bytes in
  `0x80`–`0x9F`. The text decodes as Windows-1252, which is an assumption.
- **Renamed files:** `install_package` refuses a legacy container under any
  name as `PackageError::LegacyExIm` before any transaction. The modern XML
  parser and the `.knxproj` importer never see its bytes.
- **Import (L2, 2026-10-08):** `knx_app::legacy::import_legacy_file` →
  `knx_productdb::legacy::{map_legacy_database, publish_legacy}` and the
  CLI command `knx products import-legacy <file> [--product-db <path>]
  [--password-stdin | --password-file <path>]`. Mapping and identifiers:
  ADR-0094 *Amendment: L2* and
  [legacy-vd-mapping.md](research/legacy-vd-mapping.md). One transaction,
  idempotent per payload digest. The CLI decrypts before it opens the
  product database, so a wrong or missing password writes nothing, not
  even a new database file. The report lists the programs, counts and every
  `unmapped-table`, `skipped-rows`, `orphan-translation` or other mapping
  diagnostic; diagnostics are also stored (`legacy_diagnostic`).
- **Secret-class values** (`*PASSWORD*` columns) are blanked in the stored
  payload, which is also the copy that is parsed and keyed, and reported as
  `secret-withheld` by count. See ADR-0094 *Amendment: L2* and
  KNOWN_LIMITATIONS §128 for the unencrypted-original caveat.
- **Upload (L3, 2026-10-08):** `POST /api/catalog/install-legacy` and the
  web file pickers, with a password dialog and one remembered password
  (ADR-0094 *Amendment: L3*). The CLI gained `knx products legacy-password
  set|forget|status` and `import-legacy --remember`.
- **Download (L4, 2026-10-09):** `load_program_code` reads a legacy
  program's code from its stored payload's `s19_block` rows (ADR-0094
  *Amendment: L4*); the image builder and planner treat it like an XML
  program. Graded untested until a live run.

## 11. Group-address CSV exchange

**The native export is "KNXBench group-address CSV v1", a format KNXBench owns.**
The importer also accepts eight bounded, fixed column profiles with separate
name/address components. Their [address-only contract](contracts/group-address-csv-profiles.md)
reports omitted range rows, applies descriptions, gives addresses it creates their
datapoint type, keeps the type of existing addresses read-only, and refuses unsupported
metadata atomically. This is not a hierarchy-preserving exchange or a claim that native
exports can be imported by ETS. ESF/OPC, XML exchange and other profile variants
remain outside this adapter.

Implemented in `crates/knx-csv`, a pure crate depending only on `knx-core`,
`csv`, and `serde` — it knows nothing of SQLite, HTTP, or the CLI. Its three
entry points: `export_group_addresses(&Project) -> CsvExport`,
`parse_group_addresses(text, style) -> ParsedCsv`, and
`plan_import(&Project, &ParsedCsv) -> ImportPlan`. Orchestration (reading a
path, applying the resulting command, saving the store) lives in
`apps/knx-server` and `apps/knx-cli`, both calling the same three functions.

**Encoding and framing.** Written UTF-8 with a leading BOM (Excel opens
BOM-less UTF-8 as the system code page and mangles non-ASCII names), read
with or without one. Written with CRLF line endings, read with either CRLF
or LF, including a file that mixes the two. Written with `,` as the
separator; read with `,`, `;` or tab, auto-detected per file from the header
line — a German-locale Excel writes `;` and reads `,` depending on the OS list
separator, so both are accepted rather than picking one, and tab is one of the
separators ETS6 offers for its group-address export. Import decodes the bytes in
the encoding the user chose, UTF-8 (default) or Windows-1252
([ADR-0164](adr/0164-group-address-description-and-csv-encoding.md)); nothing is
detected or guessed. Under UTF-8 a file that is not UTF-8 is refused with the
offset of its first invalid byte. Under Windows-1252 every defined byte is mapped
by the complete `CP1252.TXT` table and the five undefined bytes (`0x81`, `0x8D`,
`0x8F`, `0x90`, `0x9D`) are refused with their offset; a leading UTF-8 BOM is
refused as a contradicting choice. Export always writes UTF-8. Quoting follows RFC 4180: a field
containing the separator, a quote character, or a line break is
double-quote-quoted, with embedded quotes doubled.

**Header row.** Required. Columns are matched by name, case-insensitively,
with surrounding whitespace ignored; column order does not matter.

| Column | Written on export | Read on import |
| --- | --- | --- |
| `Address` | the address in the project's own group-address style (`Free`, `TwoLevel`, or `ThreeLevel` — a project-wide setting, never per-address) | **required**; this is the row's identity, matched against existing entries |
| `Action` | `upsert` | optional; empty/`upsert` creates or updates, `readdress` moves the existing entry named by `Address`, and `delete` removes that existing entry |
| `NewAddress` | empty | required and non-zero for `readdress`; forbidden for `upsert` and `delete` |
| `Name` | the entry's name | **required**, must be non-empty |
| `Central` | `true`/`false` | optional; accepted spellings (case-insensitive): `true`/`false`/`1`/`0`/`yes`/`no`; empty means "false" when creating a new address and "leave unchanged" when updating an existing one |
| `Unfiltered` | `true`/`false` | same rules as `Central` |
| `Description` | the address's description, byte-exact; empty when it has none (or an empty one) | optional; kept byte-exact; non-blank sets the description on create and update; blank (empty after trimming) means none on create and "leave unchanged" on update; only the explicit *clear blank descriptions* option makes it remove an existing description, as a confirmed destructive change |
| `DatapointType (read-only)` | the address's effective DPT ([ADR 0078](adr/0078-group-address-declared-dpt.md)): its own declaration where it applies, otherwise the linked communication objects' DPTs (unanimous → that DPT, none → empty, disagreement → empty plus one export warning naming the address); a declaration whose width differs from a linked object's → empty plus a warning naming the size difference | recognized and validated against the project, but **never applied**; changing the cell is an explicit row error rather than a silently ignored edit. The legacy `DatapointType` header remains accepted with the same semantics |
| `MainGroup (read-only)` | the name of the containing main group range, if any | recognized and validated, never applied; legacy `MainGroup` remains accepted |
| `MiddleGroup (read-only)` | the name of the containing middle group range, if any | recognized and validated, never applied; legacy `MiddleGroup` remains accepted |

Unknown columns (anything not in the table above) are collected and
reported by name once per file, never silently ignored.

**Per row, import produces one of six outcomes:** *create* (no existing entry
has that address), *update* (an entry has that address and at least one
applied column differs), *readdress*, *delete*, *unchanged*, or *error*. A
row is an error when: the address column is missing, unparseable, out of
range for the project's address style, or is `0` (reserved for broadcast,
never a valid group address); the name is missing or blank; a `Central`/
`Unfiltered` cell is present but not a recognized boolean spelling; or an
address appears more than once in the same file. Unknown actions, malformed
shapes, duplicate target claims and targets that already
exist are also errors. Duplicate recognized headers are file-level errors;
the first value is retained for diagnostics, never silently overwritten.
Readdress swaps and moves into an address another row
deletes are intentionally rejected: targets must be free in the project being
previewed, independent of CSV row order.

**All-or-nothing.** If any row in the file is an error, nothing from the
file is applied — the report names every offending row (1-based, counting
the header, so it matches what a spreadsheet shows) so the user can fix the
file and retry. A hand-edited spreadsheet that is half-good and half-broken
either applies in full or not at all; there is no partial apply.

**Destructive operations are explicit and two-phase.** Omitting a project
address from the file still never deletes it, and changing only `Address`
still creates a new entry. Readdressing requires `Action=readdress` with the
old `Address` and a separate `NewAddress`; deletion requires
`Action=delete`. The plan lists every move/delete and the communication-object
ids linked to its stable group-address id. Readdress preserves that id, so
all links remain attached. Delete is rejected while any link still refers to
the id.

Server and web return this plan without applying it and issue an opaque
confirmation token bound to the exact CSV bytes, server incarnation and
project revision. Only a second request with that token applies the batch;
a changed CSV or project is rejected and must be previewed again. CLI prints
a SHA-256 token bound to the exact CSV and semantic project snapshot and
requires a second `--confirm <token>` invocation; it reloads and rechecks the
project after acquiring SQLite's write lock, then saves in that same
transaction. Both
paths remain all-or-nothing, and the server records the applied batch as one
undo step.

**What import still never does**, stated as plainly as what it does:

- **It never applies the native `DatapointType (read-only)`, `MainGroup`, or
  `MiddleGroup` columns.** These three read-only columns show derived context.
  Their values are validated; edits are rejected instead of ignored or silently
  dropped. Only the fixed profiles' own `DatapointType` column declares a type,
  and only for an address the import creates.
- **It never creates or renames group ranges.** A newly created address is
  placed into the innermost existing group range whose bounds already
  contain it, if any; if none contains it, the address is created without a
  range and the report says so. No range is ever created by a CSV import.
- **It clears a description only when asked, and never applies `Comment`.**
  A blank `Description` cell leaves an existing description alone. With the
  explicit option *clear blank descriptions* (`knx ga-import
  --clear-blank-descriptions`, server `clearBlankDescriptions`, a toggle beside
  the CSV import in the web group-address view) a
  blank cell removes it instead; each removal is a destructive change
  (`ClearDescription`) that needs the preview's confirmation token, and a file
  without a `Description` column is refused with the option set
  ([ADR-0164 amendment](adr/0164-group-address-description-and-csv-encoding.md#amendment--9-november-2026-editor-csv-removal-mcp)).
  There is no `Comment` column or group-address comment field. A description on
  a range row of a profile file is reported and not imported.

**One server undo step.** A successful server/web import applies as one
`Command::Batch`, so the whole import is one undo. The standalone CLI writes
the resulting project file and has no cross-process undo history.

**Surfaces.** Server: `POST /api/group-addresses/csv-export` and
`POST /api/group-addresses/csv-import` (`apps/knx-server`), both path-based
like the project import route, and both logging to the
T11 session log. CLI: `knx ga-export <store.knxdb> <out.csv>` and
`knx ga-import <store.knxdb> <in.csv> [--dry-run] [--confirm <token>]
[--encoding utf-8|windows-1252]` (`apps/knx-cli`) —
`--dry-run` runs the identical plan and prints a byte-identical report body
to a real import, then a trailing `store written: yes`/`no (…)` line makes
explicit whether anything was actually saved. Web: two toolbar buttons in
the group-address view (`GroupAddressCsvButtons.tsx`) and an encoding select next
to the import button. The server route takes the encoding as the optional body
field `encoding` (`utf-8` or `windows-1252`; anything else is a `400`). Every
confirmation token binds the raw bytes and the encoding: a preview under one
encoding cannot confirm an apply under the other. A CLI token without
`--encoding` (UTF-8) is unchanged from before the option existed.

**Installation scope (MODEL-01).** Both server routes accept an optional
`installationId`; without it the first installation is read and written, as
before. Rows are matched, group ranges looked up and new addresses created
only in that installation — the same address may legitimately exist in
another installation (ADR-0038). An unknown installation is refused without
writing a file or changing the project. A destructive preview's
confirmation token binds the installation together with the file and the
project revision, so a preview for one installation cannot confirm an apply
into another. The CLI offers the same as `--installation <id>` on `knx
ga-export`/`ga-import` (its token is unchanged when the flag is absent). The
web buttons still use the first installation.

**Format version (8 November 2026).** Adding `Description` keeps the native
format at v1: the column is optional on import, column order never mattered,
and an older KNXBench reading a newer export reports `Description` as an
unknown column and imports everything else unchanged. Nothing an older file
said changes meaning, so no version bump is needed to read either direction
safely; the older reader simply does not apply descriptions.

**Group-address description in `.knxproj` imports.** Schema 20–23 files carry
`GroupAddress/@Description`; it is now mapped into the address's description
(byte-exact, an empty attribute stays an empty description) and no longer kept
as a retained opaque attribute. Schema 11 does not list the attribute, so there
it stays an unknown retained attribute, as before. A `.knxdb` saved before
native schema 19 keeps such descriptions only as retained attributes: the 18 → 19
migration does not lift them, so the field stays empty there until the project
is imported again from its `.knxproj`
([ADR-0164](adr/0164-group-address-description-and-csv-encoding.md)).

Design record: `docs/superpowers/specs/2026-09-10-csv-group-address-exchange-design.md`.

## 12. Project documentation export

**This is KNXBench's own document, not an ETS report.** ETS can print
topology, building, device, and group-address reports to paper or PDF, but
no ETS-produced report sample — no PDF, no printout, no exported document
of any kind — exists anywhere in this repository, and `docs/RESEARCH.md`
has no section on ETS's report layout. So this feature is never called an
"ETS report" or a replacement for one, in code, docs, UI text, or CLI
output, and its content is chosen from what this domain model actually
holds, not from a remembered ETS layout. The same rule §11 states for the
CSV format applies here.

Implemented in `crates/knx-report`, a pure crate depending only on
`knx-core`, `knx-projection`, and `chrono` — no filesystem, HTTP, SQLite,
or system-clock access. Its one entry point:

```rust
pub fn render_html(project: &Project, options: &ReportOptions) -> HtmlReport;
```

`ReportOptions::generated_at` is the only source of "now" — server, CLI,
and tests each supply their own, so the same project and timestamp always
render to byte-identical HTML. `HtmlReport` carries the rendered `html`
`String` plus `warnings: Vec<ReportWarning>` — one entry per structural
oddity the walk finds (a device in no line, a group address in no range, a
building part with a dangling parent, an orphaned communication object, a
link to a group address that does not exist, or a malformed
`Override::Malformed` field) and per caller-supplied product projection that
cannot be rendered faithfully. `render_html` cannot fail: a non-empty
`warnings` list describes source/project/product-data limitations, never an
I/O error in rendering, and every warning is rendered inline in the document
itself as well as returned to the caller — CLAUDE.md's "never silently discard
information" applied to an artifact that must carry its own caveats even
if a caller discards `warnings`.

**The document is one self-contained UTF-8 HTML file.** No JavaScript, no
external assets (no images, no web fonts, no network URLs of any kind),
one inline `<style>` block. It survives being emailed, copied to a USB
stick, or opened on a machine with no network. It contains no animation or
transition — a printed page cannot offer a toggle, so it has nothing that
would need one.

**Sections, in order:** Header (project name/number, group-address style,
completion, last modified, project start, ETS/domain schema versions, plus
the generation timestamp) — Contents (an anchor list) — Summary (counts:
installations, areas, lines, devices, communication objects, group ranges,
group addresses, building parts, parameter values) — Topology (area → line
→ device, plus devices assigned to no line) — Buildings (the flat
parent/children list resolved into its real nesting, each part's devices,
plus any part whose parent does not resolve) — Group addresses (ranges
nested main → middle, each address with its formatted form, name,
`Central`/`Unfiltered`, and every linked communication object's device,
object number, name, DPT and direction; plus addresses inside no range) —
Devices (name, individual address, description, commissioning state, raw
`product_ref`/`program_ref` identifiers, hardware-consistent resolved
manufacturer/product/program names, stored parameters and module arguments,
each device's
communication objects with number, name, description, DPT, the resolved
layer, the six flags, active state, links and (main only) the captured saved
project priority as declared in the imported file, plus any orphaned
communication object) — "Limits and warnings". Header, contents, and this
last section remain mandatory even when an API caller selects only a subset
of the five content sections.

**A group address has no datapoint type of its own.** The DPT belongs to
its linked communication objects, which may disagree, so the document
lists each linked object's own DPT rather than printing one derived
consensus value — a deliberately different computation from `knx-csv`'s
`derive_dpt` (§11), answering a different question, so no logic is shared
between the two crates.

**The document states its own limits**, in its own last section, not only
in this file. `knx-app` resolves display-only product data outside the pure
renderer. A product/program pair must share hardware; mismatches retain both
raw references, attach no foreign program metadata, and warn. Missing or
whitespace-only identity/field names fall back to raw identifiers and warn.
Restriction enum labels are formatted when declared; unknown restriction
values and every parameter kind without a report formatter remain raw and
warn. Module arguments remain raw bindings: `AllocatorRef`, unknown kinds,
allocation metadata and repeat semantics are not interpreted. Binary data is
referenced by name and id only, and the document says plainly that it is not
an ETS report and has not been compared to one. The saved-priority column is
stated to be neither effective priority, a product default nor wire priority.

**PDF is produced by the browser's own print dialog**, not by KNXBench —
the document ships `@media print` rules (no page breaks inside a table
row, each top-level section starts a new page) for exactly that. There is
no Rust PDF renderer in this workspace and none is planned; a browser
already has one.

**Surfaces.** Server: `POST /api/project/documentation-export` accepts `path`
plus optional `language` and `sections`, returning `{warnings}`
(`apps/knx-server/src/routes.rs`), writing through the same
`resolve_new_project_path` helper the CSV export uses, and
logging one T11 session-log entry per warning under `source: "doc-export"`
without resetting the log. `POST /api/project/documentation-preview` accepts
the same language/section selection and returns `{html, warnings}` without
creating a file or changing the session log. CLI:
`knx doc-export <store.knxdb> <out.html>`
(`apps/knx-cli`), printing a summary and every warning, exiting `1` only
when no file could be produced at all (a report with warnings is still a
complete, correct report, so there is no separate warning exit code). Web:
an "Export documentation…" button (`DocumentationExportButton.tsx`) in the
same toolbar row as the CSV export controls.

Not implemented, and recorded here rather than only in
`KNOWN_LIMITATIONS.md`: PDF generation without a browser; a frontend
preview/print action or section/language controls; multiple languages in one
document; a third/report-pack language; formatters for non-restriction
parameter kinds; and interpretation of the unsupported module semantics named
above.

Design record: `docs/superpowers/specs/2026-09-10-project-documentation-export-design.md`.


## Bounded opaque payload descriptions (2026-10-10)

Fresh application project imports separately describe retained project UserFiles/
AddinData and manufacturer baggage by byte-sniffed content and explicitly
unverified name/location candidate roles. Unknown bytes, original paths/owners
and existing native/product destinations stay exact; no nested unpack/render/
execution or App/manifest validity. Parser-only reports and historical persisted
reports are not silently rewritten. See [ADR-0109](adr/0109-opaque-payload-content-and-candidate-roles.md).

<a id="authored-note-boundary-native14-candidate-2026-10-11"></a>

## Authored note boundary (current reconciliation, 20 October 2026)

Project notes are native-only typed plain-text authored data, separate from
retained ETS sources and device instruction overlays. ETS imports create none;
KNXBench still does not write `.knxproj`. Native save/reopen/history preserves
notes/identity/order/inclusion. The independent note allocator is persisted even
after notes are removed. Any future whole-project converter lacking notes must
identify unsupported notes before conversion; no inferred external notes mapping.
The existing selected GA CSV exchange is a group-address subset, not complete
project conversion. Report exports include only opted-in notes.

The foundation, service and web editor are delivered. Deleting an entity with
notes requires explicit disposition in the web workflow; unsupported delete
callers refuse with the affected notes instead of stranding them. In the
normalized selective-import service, destination notes stay intact and source
notes follow imported/reused targets under fresh note IDs. Notes outside the
selection require an explicit skip-with-report or attach-to-project choice;
absence of that choice refuses the merge. The ETS source workflow does not
invent notes. See the [current selective-import boundary](SELECTIVE_IMPORT.md)
and [note/disposition contract](contracts/project-note-admission.md#delete-disposition-and-selective-import-notes-17-october-2026-adr-0138).
The earlier native14-candidate/no-editor wording is superseded, not a new
runtime or release acceptance claim.
