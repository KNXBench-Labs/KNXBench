# Data model

## Monitoring projection boundary (implementation in progress)

The [monitoring export](contracts/monitor-project-export.md) adds no persisted
Core fields, allocator, native migration or product schema. Unknown object flags
remain unknown and group-level security is not inferred from retained sources.
The reduced wire profile omits those fields with explicit diagnostics; stable
project-local IDs serve relationships, not universal identities. It is not a
roundtrip model or a backup. [Source export acceptance](history/implementation/JOURNAL_2026-10_to_2026-11.md#monitoring-snapshot-export--source-delivery)
is complete; receiver interoperability is not established.

<a id="corrective-product-migration-v28-candidate-after-alpha-15"></a>
## Corrective product migration (v28 source delivery)

Product DB **27 → 28** is a data-repair step, not new schema objects or a native
model change. It corrects the named v23–v25 promoted columns from authentic
retained source facts, including replacing a losing declaration's non-NULL
value or restoring NULL when the winning declaration omitted it. Targeted
unsupported evidence is restored separately from historical install outcomes;
master provenance and unrelated values remain outside the correction scope.
The v28 source correction is delivered as `8fa0d76b9fd41f81c4e135c29e54f2a98d516b38`;
[acceptance scope](history/implementation/JOURNAL_2026-10_to_2026-11.md#product-column-promotion-repair--source-delivery)
is not a blanket historical-database equality guarantee. Current source uses
product **28** and unchanged native/model **16**. Writable catalogue open
applies pending migrations; read-only catalogue readers migrate only an
in-memory copy, not the original file. Builds supporting at most product27
refuse product28 through their existing version check; this is source-established,
not an executed old-binary downgrade test. No downgrade is supplied. Keep an
independent pre-upgrade catalogue backup. [ADR-0148](adr/0148-repair-product-column-promotions.md).

## Master provenance (source builds after Alpha 15)

Product database **27**, independent of native/model **16**, adds
`master_source`, `master_declaration` and `master_winner`
([ADR-0147](adr/0147-master-identity-provenance.md)). Each declaration has a
source SHA-256, ordinal and exact start-tag byte range. Fresh normalized writes
record the winning declaration; migration preserves normalized values and marks
historical winners/outcomes unavailable rather than guessing. Missing Id and
missing parent are explicit flags, not collisions; an empty Id retains its
existing distinct meaning. Historical package reports are unchanged. Builds
supporting only product26 refuse product27; keep independent pre-upgrade copies.
The v28 correction above supersedes the earlier column-promotion residue;
unavailable historical master winner/encounter facts remain a boundary.

The release-boundary sections below retain their original version and evidence scope;
they do not describe the newer v28 source build.

## Alpha 15 model and storage boundary

Alpha 15 keeps native/model **16**. The core/store diff adds diagnostic plan and
system-family types and raises existing storage/history byte budgets, without a
new persisted project kind or a native migration. An unchanged version is not a
downgrade guarantee: opening Alpha-15-saved projects in Alpha 14 is **not verified**,
particularly above the older size bounds.

The dedicated product database migrates **24 → 25 → 26 on writable open**.
[ADR-0141](adr/0141-placements-and-enumeration-attributes-reach-columns.md) stores
parameter offsets/property placements and enumeration attributes;
[ADR-0146](adr/0146-unknown-evidence-rows-have-an-identity.md) adds unknown-row
identity/repair and separate parameter/reference `SuffixText` columns. Unit text
is translated display metadata, never part of the parameter value or image.
Read-only catalogue CLI opens leave the on-disk file unchanged, migrating an
older copy only in memory. Older builds refuse product26 by
their version check; that refusal is source-established, not an executed downgrade
test. V23–v25 promotion residues remain open: some repeated program declarations
can backfill a losing declaration, and some evidence retires where fresh ingest
keeps it. V26 corrects these patterns for its own suffix promotion only. Keep
independent pre-upgrade project/catalogue copies.
[Upgrade boundary](releases/alpha15.md#upgrade-independent-backups-first).

## Alpha 14 model and storage boundary

Alpha 14 retains native/model **16**: note-aware deletes add command/error types and plug-in data adoption reuses existing opaque entries, without a new persisted kind. The dedicated product database moves **23 → 24** on first open (ADR-0139: typed `access` on parameter blocks/separators and `ui_hint` on separators, backfilled by re-parsing retained source bytes). Vendor ZIP install (ADR-0140), row indentation and object size add no column. Previous-reader compatibility is not verified; Alpha 13 refuses a v24 product database by its version check. [Upgrade boundary](releases/alpha14.md#upgrade-independent-backups-first).

## Alpha 13 model and storage boundary

Alpha 13 retains native/model **16** and product **23** from Alpha 12. Parameter-driven object creation uses existing object/command/history types; no migration is introduced. Previous-reader compatibility for newly saved files is not verified. [Upgrade boundary](releases/alpha13.md#upgrade-independent-backups-first).

## Alpha 12 model and storage boundary

The release candidate uses **model/native schema 16**: ordered room-owned
Functions (15) and file-owned, compressed/hash-checked manufacturer sources (16).
Manufacturer bytes are retained context, not copied into every history snapshot;
notes/instructions and undo retain their existing semantics. Product data remains
in its dedicated database, now schema **23** for verified text-parameter references.
The P3 marks reuse existing commissioning flags, not another persisted state model.
Alpha 11 and earlier refuse upgraded native files; keep independent pre-upgrade
project and catalogue copies. [Release upgrade](releases/alpha12.md#upgrade-independent-backups-first).
Older dated foundation sections below describe their original delivery boundary.

## Pending-programming belief (P3)

[ADR-0129](adr/0129-per-part-pending-programming.md) activates the existing
`CommissioningState` loaded flags: Address/Application/Parameters/Communication
part map to Adr/App/Par/GA. Pending is the inverse of its stored loaded boolean;
MediumConfig remains untouched. Core commands and App settlement change those
same fields; no second dirty-state model, native version bump or migration.
Original imported XML and optional observed `DeviceLoadStates` remain separate.

## Native project notes, model/storage14 candidate (2026-10-11)

[ADR-0031](adr/0031-project-notes-are-a-project-owned-collection.md) is implemented
locally at the Core/store Foundation scope: ordered `Project.notes` with
`ProjectNoteId`, exact typed targets, literal title/body and explicit report
inclusion default false. Limits:4096notes,512-byte nonblank title,64KiB body and
4MiB total UTF8. Invalid/duplicate IDs and missing/ambiguous targets refuse.
Controls other than tab/CR/LF refuse; valid whitespace/linebreaks stay exact.

Reversible note Insert/Remove/Replace/Move commands use private validated
candidates whenever notes are affected; target deletion requires explicit note
disposition in the same Batch or refuses without changing IDs/history/content.
No-op Replace/Move preserves redo. The independent note allocator high-water
never rewinds on remove/undo; exhaustion refuses. Strict native14 note/state
tables preserve order, target, text and inclusion; authentic13root/working/both
stacks migrate with no notes and unchanged readonly originals. Zero notes/counter
retain12/13semantic baseline identities; note state uses14identity, not downgrade.
Stale note counters use existing explicitly reported repair; malformed native
note content never gets silently repaired. Native diff sees the typed collection;
report includes only opted-in notes as escaped literal text. Selective14 keeps
destination notes and explicitly refuses source-authored notes pending mapping.
[Admission and exact scope](contracts/project-note-admission.md).

Foundation full-workspace/source-bound acceptance is pending; local code is not
published or full AP4. No note Application/HTTP/editor integration yet. Existing
static HelpPanel remains separate and is reused, not stored in note rows.

## Native instruction overlays, model/storage13 (2026-10-11)

[ADR-0112](adr/0112-native-instruction-overlays.md) introduces
`Project.instructions: BTreeMap<DeviceId, InstructionDocument>`.
Documents contain literal UTF-8 runs and only bold/italic/underline flags;
Core has no RTF, HTML, UI or I/O dependency. Limits are64KiB text and4096
canonical nonempty runs. Absent override and present empty document differ.
Set/reset and device deletion/restoration are reversible. Native13 adds strict
owner/document/run tables; empty overlays retain predecessor12 semantic hash
identity, not downgrade compatibility. Actual schema12 writer fixtures preserve
root, working state, both stacks, source context and named versions. Selected
source overlays map to remapped devices without changing destination overlays;
normalized styles/text appear in native diff, never as changed source bytes.
See [scoped evidence](evidence/instruction-native-foundation-2026-10-11.json).
The application edit API and isolated editor were published later
([combined-source evidence](evidence/instruction-editing-2026-10-11.json)) and,
on 12 October 2026, mounted as the device editor's **Installation instructions**
tab ([host](contracts/instruction-editor-host.md#workbench-host-12-october-2026)).


## Local completion vocabulary, model/native12 (2026-10-10)

[ADR-0107](adr/0107-import-source-integrity.md): CompletionStatus additionally represents FinishedCommissioning, Tested and Locked, as stated in Project Schema23 §1.1.2.6. Native/model12 is a vocabulary-only compatibility barrier; v11→v12 changes no rows or tables. Older readers must not rewrite these values to Undefined. Unknown native values are refused. Source intent is not measured device state. Local/unpublished; parallel unmerged schema work must be reconciled before integration.

## Current-source name editing (2026-10-09)

DeviceInstance.name and GroupAddressEntry.name remain plain exact strings.
RenameDevice/RenameGroupAddress change only those fields and keep stable IDs,
source refs and associations. New-input admission is separate from imported
source/native history restoration; imported exceptions are never normalized.
ProjectTree.project_incarnation is optional transient application context, not
a domain ID, provenance layer, persisted project attribute or schema migration.
[ADR-0101](adr/0101-project-local-device-and-ga-names.md) and
[contract](contracts/project-name-editing.md).

## Native history schema v11 (2026-10-09)

Native `line.model_position` preserves the independent `Topology.lines` vector
order; the existing `line.position` still preserves siblings in `Area.lines`.
The v10 migration derives the initial model order from its preceding reader's
area/line traversal. Reparenting no longer makes exact native history admission
fail because of a serialization-only reorder.

The normalized core model version is unchanged. Native project storage advances
from v10 to v11 with working-state, undo/redo, immutable version and shared
retained-context tables ([ADR-0100](adr/0100-persistent-native-project-history.md)).
Snapshots preserve typed model/provenance, ordered rows, opaque entries and
manufacturer references; a version does not contain the global product catalogue.
Envelope v1 and exact image hashes are checked before decoding; semantic baseline
identity is independent of SQLite page layout. History tables are empty inside
embedded images, preventing recursive snapshots. Generations bind writes to the
saved baseline; ID allocator high water never rewinds. Migration starts legacy
stores with empty history; unknown/future/corrupt history is refused, not reset.


## 1. Scope

This describes the target domain model of `knx-core`. It is the reference
Session 2 implements against.

Session 1 implemented two of these types: `Layer` and `Resolved<T>`. Session 2
implemented the rest of the domain model described here, in `knx-core`, plus
the migration-chain skeleton in `knx-store`. Session 3 added one more type,
`Override<T>` — see the amendment in section 3 and
[ADR-0010](adr/0010-per-attribute-override-representation.md) — and built
the importer (`knx-etsproj`) that actually constructs this model from a
real project; it added no other new `knx-core` type. Session 3 also built a
`.knxproj` writer, which was withdrawn on 2026-09-20
([ADR-0028](adr/0028-no-knxproj-export.md)) — the model is unchanged by
that, but sentences below that explain a design choice by what "export
writes" are explaining a decision made when one existed. Every section below states whether it is **implemented**,
**planned** or **retained but uninterpreted**, so that the document can be
read as a status as well as a design.

Every count cited here was measured on the reference project in Session 0 and
is reproducible with [tools/inspect_knxproj.py](../tools/inspect_knxproj.py).
Section references point into [RESEARCH.md](RESEARCH.md).

## 2. Identity

*Implemented: the `*Id` newtypes and `SourceRef` in `knx-core/src/ids.rs`.*

Two kinds of identifier, never conflated.

**Internal IDs** — `DeviceId`, `GroupAddressId`, `ComObjectInstanceId`, and so
on — are stable, project-unique and persisted. These are the primary keys.

**`SourceRef { path, ets_id }`** carries the original ETS identifier string,
for example `M-006A_A-0001-22-26C0_O-0_R-10001`, together with the path in the
source document it came from.

ETS identifiers are never used as primary keys. They collide across projects
and they change. They are also never discarded: provenance needs them to
explain where a value came from, retained attributes are keyed by them
(`knx_etsproj::xpath`), and the project diff uses them to recognize the same
entity across two imports.

Note that ETS ids are not opaque. `ComObjectInstanceRef/@RefId` is a compound
key — application program id, `_O-<ComObject number>`, `_R-<ComObjectRef id>` —
which identifies the base object and the variant at once (RESEARCH §3.2). It is
parsed on import to reconstruct the override chain, and preserved as written.

## 3. The override chain

*Implemented: `Layer`, `Resolved<T>` (Session 1, `knx-core/src/provenance.rs`);
`Override<T>` (Session 3, `knx-core/src/provenance.rs` — see the amendment
below and [ADR-0010](adr/0010-per-attribute-override-representation.md));
the command layer that produces `UserEdit` values and undoes back to the
originating layer lives in `knx-core/src/command.rs` (Session 2); the
`Program`/`ProgramRef` layers are now populated — see the Session 4
amendment below.*

**Amendment (Session 4):** `Program` and `ProgramRef` are no longer
theoretical layers this crate merely defines and never produces.
`knx_productdb::enrich(&mut Project, &Connection)` fills them by resolving
each device's `Hardware2ProgramRefId` to an application program in the
shared product database, then each communication object's
`ComObjectInstanceRef` source id (`ComObjectInstance.source.ets_id`,
already the full `ComObjectRef` id, `map.rs:660`) to that program's
`ComObjectRef`/`ComObject` pair — no change to `knx-core` itself was
needed for the second step.

Enrichment writes **only into `Override::Absent` slots**
([ADR-0012](adr/0012-enrichment-into-absent-slots.md)): `Empty`,
`Malformed` and an instance-level `Value` are what the project file
actually said, and overwriting any of them would destroy the record of
that. A space-separated, multi-alternative `ComObjectRef/
@DatapointType` (RESEARCH §4.2) fills nothing and is reported rather than
guessed. `ComObjectInstance.size` is the one field enrichment fills
without this restriction, exactly per its own doc comment's stated
purpose.

**Amendment (Session 3):** the chain resolves **per attribute**, not per
object. `ComObjectInstanceRef` alone can leave `Text` absent while stating
`DatapointType` as an empty string and `Description` with a real value —
three different states on three different attributes of the same instance.
A single `Resolved<T>` per object cannot express that; `Override<T>` below
is what does.

This is the single most constraining finding of Session 0 (RESEARCH §3.2). A
communication object's effective properties resolve through three layers in the
source data:

```text
ApplicationProgram/.../ComObject       defaults: Name, Text, FunctionText,
                                       ObjectSize, Priority, DatapointType, flags
        ↓ overridden by
ApplicationProgram/.../ComObjectRef    per-variant override: Text, FunctionText,
                                       ObjectSize, DatapointType, flags, Tag
        ↓ overridden by
0.xml  ComObjectInstanceRef            per-device override: Text, Description,
                                       DatapointType, five of the six flags,
                                       IsActive
```

Measured override frequencies in the reference project: `DatapointType` 758×
(of which 497 are the empty string and 261 carry a value — see the amendment
above), `Description` 691×, `Text` 121×, `ReadFlag` 39×, `UpdateFlag` 30×,
`TransmitFlag` 27×, `WriteFlag` 18×, `CommunicationFlag` 8× — against 907
communication object instances in total. `ReadOnInitFlag`, the sixth flag,
occurs 0× at instance level — in this project and in both others measured
(KNOWN_LIMITATIONS §117). It is a program-layer attribute in every file
sampled here, which is why the instance row above names five and
`ResolvedFlags` still models six.

758 of 907 instances carry a `DatapointType` attribute at instance level at
all (149 do not). An importer that reads only the application program is
therefore wrong for the large majority of objects, and a model without
provenance cannot tell the user which of the three layers a value it is
showing actually came from.

No resolved scalar exists without its layer, and no overridable attribute
exists without its three-state presence:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    /// Default from the application program's `ComObject`.
    Program,
    /// Per-variant override from the application program's `ComObjectRef`.
    ProgramRef,
    /// Per-device override that was present in the imported project.
    Instance,
    /// Derived by this application, for example a datapoint type taken from
    /// linked communication objects. Never written back as if the user set it.
    Inferred,
    /// Changed in this application.
    UserEdit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Resolved<T> {
    pub value: T,
    pub layer: Layer,
}

/// A source attribute in one of its four real states — Session 3,
/// ADR-0010. `Override::Empty` and `Override::Absent` are distinct:
/// collapsing them loses exactly the 497-vs-149 distinction above.
/// `Override::Malformed` keeps the raw text of a present value that
/// could not be parsed, so the file's own text is never silently
/// replaced by a guess.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Override<T> {
    #[default]
    Absent,
    Empty,
    Value(Resolved<T>),
    Malformed(String),
}
```

Whether a value is the project's **own** follows from the layer alone,
which is what `Layer::is_exported()` returns:

| Layer | Origin | The project's own value |
| --- | --- | --- |
| `Program`, `ProgramRef` | Product database | No |
| `Instance` | Present in the source project | Yes |
| `UserEdit` | Changed in this application | Yes |
| `Inferred` | Derived by us, for example a DPT from linked objects | No — shown in the UI as inferred |

The method's name is a fossil of the `.knxproj` writer that first needed
the distinction (ADR-0028 withdrew it on 2026-09-20). The distinction
itself did not go anywhere: `knx-diff` uses it to decide what is worth
comparing, and the CSV and documentation exports use it to decide what is
worth writing. All four `Override` states keep their meanings — `Absent`
is "never stated", `Empty` is "stated as an empty string", `Malformed`
holds the unparsable raw text, and `Value` carries its layer with it —
because the point of the distinction was always to record what the source
file said, not to drive one writer. See [ADR-0004](adr/0004-provenance-model.md) for the layer model and
[ADR-0010](adr/0010-per-attribute-override-representation.md) for why it is
wrapped in `Override<T>` per attribute rather than applied once per object.

**Module-based objects (schema ≥21):** a module-based device resolves its
`ComObjectInstance` defaults through one extra hop before reaching the
product database — `ModuleInstance` → `ModuleDef` → `ComObjectRef` →
`ComObject`, rather than the direct `ApplicationProgram` chain above, which
schema 11 (and any non-module device) still uses unchanged. This section
states only the chain's *shape*; see [ADR-0013](adr/0013-module-instance-representation.md)
for why `ModuleInstance` is a first-class entity and
[ADR-0014](adr/0014-group-object-tree-authoritative-source.md) for why
`GroupObjectTree`, not `ComObjectInstanceRef`, is the authoritative source
for which module instance a given object belongs to. The `ModuleDef` side
of the chain — its own `Arguments`/`Static`/`Dynamic`, argument binding,
and the id-mangling rule connecting its internal ids to a project's
instance-level ones — is now researched at the application-program level;
see [RESEARCH.md](RESEARCH.md) §4.4 (R4 spike, 2026-09-11).
`knx-productdb`'s `Dynamic` evaluator now expands a `Module` node into its
`ModuleDef`'s own stored tree at the application-program level (T18 slice
2, 2026-09-11), but this domain model and the import path are untouched
by that — per-instantiation `ModuleInstance` resolution stays a
project-side concern this model still does not evaluate
([KNOWN_LIMITATIONS.md §3](KNOWN_LIMITATIONS.md#3-device-parameters-are-preserved-but-not-interpreted)).

## 4. Entities

*Implemented: `knx-core/src/{device,parameter,devices,group,building,topology,
installation,project}.rs`.*

The attribute sets below are those actually observed in the reference project
(RESEARCH §3), not the full schema — no authoritative XSD is available, so the
model is built from evidence and extended when an import reports something
unknown.

| Entity | n | Observed attributes | Treatment |
| --- | --- | --- | --- |
| `Project` | 1 | `Id` | Modelled; `schema_version` added by us |
| `Installation` | 1 | `InstallationId`, `Name`, `BCUKey`, `DefaultLine`, `IPRoutingMulticastAddress`, `SplitType`, `CompletionStatus` | Modelled; `BCUKey` and `SplitType` retained opaque |
| `Area` | 1 | `Id`, `Name`, `Address`, `CompletionStatus` | Modelled |
| `Line` | 1 | `Id`, `Name`, `Address`, `MediumTypeRefId`, `DomainAddress`, `DomainAddressIsChecked`, `IPRoutingMulticastAddress`, `MulticastTTL`, `CompletionStatus` | Modelled |
| `BusAccess` | 1 | `Name`, `Edi`, `Parameter` | Opaque — ETS tool configuration, see section 10 |
| `DeviceInstance` | 36 | `Id`, `Name`, `Description`, `Address`, `ProductRefId`, `Hardware2ProgramRefId`, `LastModified`, `LastDownload`, `CompletionStatus`, the five `*Loaded` flags, `IsCommunicationObjectVisibilityCalculated`, `Broken` | Modelled; commissioning attributes in section 7 |
| `ComObjectInstanceRef` | 907 | `RefId`, `IsActive`, `DatapointType`, `Description`, `Text`, `ReadFlag`, `WriteFlag`, `TransmitFlag`, `UpdateFlag`, `CommunicationFlag` | Modelled with provenance, section 3 |
| `ParameterInstanceRef` | 1390 | `RefId`, `Value` | Retained uninterpreted, section 10 |
| `Send` / `Receive` | 569 / 27 | `GroupAddressRefId` | Modelled as directional links, section 6 |
| `GroupRange` | 35 | `Id`, `Name`, `RangeStart`, `RangeEnd` | Modelled |
| `GroupAddress` | 514 | `Id`, `Name`, `Address`, `Central`, `Unfiltered` | Modelled |
| `BuildingPart` | 22 | `Id`, `Name`, `Number`, `Type`, `DefaultLine`, `CompletionStatus` | Modelled, section 5 |
| `DeviceInstanceRef` | 29 | `RefId` | Modelled as a building-to-device reference |
| `BinaryData` | 6 | `Id`, `Name` | Opaque, section 10 |
| `ModuleInstance` | 4 devices' worth in the KV sample (schema 21; not present in the schema-11 reference project) | `RefId`, `RepeatIndex`, `Arguments`/`Argument` | Modelled as a first-class entity, retained-but-uninterpreted arguments/repeat_index, ADR-0013 |

`ComObjectInstance` is the entity the override chain hangs off. Every
overridable attribute is `Override<T>`, per the amendment above — not the
`Resolved<T>` / `Option<Resolved<T>>` mix this section originally sketched
before Session 3 measured what "resolved" actually needs to represent:

```rust
pub struct ComObjectInstance {
    pub id: ComObjectInstanceId,
    pub source: SourceRef,
    pub device: DeviceId,
    pub number: u16,                       // from _O-<n>
    pub text: Override<Text>,
    pub description: Override<Text>,
    pub dpt: Override<DptRef>,
    pub flags: ResolvedFlags,              // six independent Override<bool>
    pub size: Option<Resolved<ObjectSize>>,
    pub is_active: bool,
    pub links: Vec<GroupLink>,
    pub module_instance: Option<ModuleInstanceId>,
}
```

`module_instance` is `Some` only for objects belonging to a module-based
device (schema ≥21, [ADR-0013](adr/0013-module-instance-representation.md)):
such an object resolves its DPT/Text defaults through
`ModuleInstance` → `ModuleDef` → `ComObjectRef` → `ComObject` instead of the
direct `ApplicationProgram` chain schema 11 uses. It is `None` for every
schema-11 device.

`size` stays a plain `Option<Resolved<ObjectSize>>`, not `Override<T>`:
schema 11 never states an object size at instance level at all (Session 3
measurement), so there is no empty-vs-absent distinction to preserve for
this one field yet — only "known, from the product database" versus
"unknown". `text`/`description` hold `Text`, not `LocalizedString`, per
[ADR-0010](adr/0010-per-attribute-override-representation.md) and section
8's `Text::Literal`/`Text::Localized` split: schema 11's instance-level
overrides are literal strings ETS wrote directly into the project, never a
handle into the string table.

`Functions` are defined in the schema but absent from the reference project —
`xknxproject` reports an empty functions map. ETS5 and later projects do use
them, so the model must not be shaped in a way that assumes their absence. This
is an assumption, not a verified fact (RESEARCH §3.1).

**Decided, not implemented — project notes:**
[ADR-0031](adr/0031-project-notes-are-a-project-owned-collection.md) reserves a
future ordered `ProjectNote` collection on the `Project` aggregate. A note has
a stable ID and a typed target for either the project or a supported
user-facing entity; it is not a text field copied onto every entity. The
current `Project` in `knx-core/src/project.rs` has no such collection,
and schema version 9 (still true at version 10, checked 2026-10-06) has no note table. Implementation therefore requires a
future schema bump, ordered migration, and frozen predecessor fixture. Existing
projects will migrate to an empty collection; this paragraph does not claim
that notes can currently be created, stored, projected, or reported.

## 5. Two orthogonal hierarchies

*Implemented: `knx-core/src/{topology,building,devices}.rs`.*

`Devices` is the sole owner of devices. `Topology` (Area → Line → devices) and
`Buildings` (recursive typed `BuildingPart` → devices) hold references only
(RESEARCH §3.1). A device is placed in a building and in a line independently;
neither placement owns it.

Observed `BuildingPart/@Type` values: `Building` (1), `Floor` (3), `Room` (14),
`Corridor` (2), `DistributionBoard` (1), `BuildingPart` (1). `BuildingPart`
nests recursively and carries `DefaultLine`. Beyond those six observed values,
`BuildingPartType` supports the complete documented Space vocabulary.
*Project Schema23 v01.00.00* §1.1.2.3 enumerates ten and §1.2.6.4
names eleven, including both `RoomPart` and `Segment`: only `RoomPart` is
absent from the enumeration. `Stairway`, `RoomPart`, `Area`, `Ground` and
`Segment` retain exact types through import, native save/load/re-save,
projection, API creation and localized UI. Synthetic tests verify these five;
the local reference projects do not contain them. Unknown ETS types still
produce a `MapProblem`; unknown native types cause a typed load error.
The unconstrained `kind TEXT NOT NULL` column needs no migration: schema v9
is unchanged. ETS project export remains absent (ADR-0028).

**A site/property is a `Ground` root, not a new kind**
([ADR-0038](adr/0038-site-is-a-ground-root-space.md), 2026-09-26). Several
buildings sharing one KNX infrastructure are `Building` children of one
parentless `Ground` part in one `Installation`. The installation owns the
shared topology and group addresses, so the site owns no device and
duplicates none. Schema23 §1.2.6.3 names `Ground` among the normal root
types. No `Site` kind exists, and an undocumented `Site` token on import
stays a reported `UnknownEnumValue` rather than becoming `Ground`. A level
above `Installation` (grouping *separate* infrastructures) is explicitly not
modelled and would need its own ADR.

**A device without a line is valid** and lives in `Topology::unassigned`. The
reference project contains exactly one, and it is precisely the device
`xknxproject` loses (RESEARCH §7.1). Any model that makes line membership
mandatory reproduces that bug.

**Both hierarchies are topological, and neither carries coordinates**
([ADR-0019](adr/0019-building-model-stays-topological.md), 2026-09-13). No
entity in this model has a position, an extent, a rotation or a floor-plan
reference, and none is planned for v1.0.0. The decision rests on evidence
rather than on omission: `Space_t` (schema 23 §1.2.6.4) and
`DeviceInstance_t` (§1.2.5.1) have no spatial attribute, an attribute
inventory of all three reference projects — schema 11's
`<Buildings><BuildingPart>` and schema 21/23's `<Locations><Space>` — finds
none either, and the KNX Standard's own spatial model (3/10/3 *KNX IoT
Information Model*) keeps geometry out of its location classes on purpose,
referencing IFC instead. Graphical topology and building views therefore
compute their layout at render time and persist nothing, consistent with
[ADR-0009](adr/0009-ui-boundary.md). ADR-0019 also
pre-commits the shape of a later spatial layer — separate `FloorPlan` and
`Placement` entities in their own tables, integer millimetres, origin at the
plan's own top-left, no `z` — so that it cannot be bolted onto these
entities as fields; building it needs its own ADR and its own store schema
version, and neither exists.

## 6. Directional links

*Implemented: `knx-core/src/flags.rs` (`Direction`, `GroupLink`).*

```rust
pub struct GroupLink {
    pub ga: GroupAddressId,
    pub direction: Direction,   // Send | Receive
}
```

Direction is semantically meaningful — which object writes the group address
versus which listens — and is never flattened into an undirected association.
The reference project has 569 send links against 27 receive links (RESEARCH
§3.1); collapsing them would discard that distinction for 596 links at once.

## 7. Commissioning state

*Implemented: `knx-core/src/commissioning.rs`.*

Commissioning state is domain data, not import metadata. It describes the delta
between the planned project and the physical installation, which is
engineering-critical (RESEARCH §3.1). `CompletionStatus` in the reference
project: 25× `FinishedDesign`, 11× `Editing`.

```rust
pub struct CommissioningState {
    pub completion: CompletionStatus,   // Undefined | Editing | FinishedDesign | Accepted
    pub individual_address_loaded: bool,
    pub application_program_loaded: bool,
    pub parameters_loaded: bool,
    pub communication_part_loaded: bool,
    pub medium_config_loaded: bool,
    pub last_modified: Option<DateTime<Utc>>,
    pub last_download: Option<DateTime<Utc>>,
    pub broken: bool,
}
```

Modelling these as data, rather than dropping them as ETS bookkeeping, is what
keeps a future commissioning path open — and, in v1, what lets the application
tell the user which devices are not in the state the project says they are.

## 8. Localized strings

*Implemented: `knx-core/src/string_table.rs`.*

`LocalizedString` is a handle into a `StringTable` keyed by `(key, language)`,
not a `String`. Import populates the table from the `TranslationUnit` trees:
one application program alone carries 5919 translation elements (RESEARCH
§4.1). Display resolves against the active language and falls back to
`DefaultLanguage`.

A field that can hold either form — `ComObjectInstance::text`/`description`,
for instance — is typed `Text`, not `LocalizedString` directly:

```rust
pub enum Text {
    Literal(String),
    Localized(LocalizedString),
}
```

**Amendment (Session 3):** schema 11's instance-level `ComObjectInstanceRef/
@Text`/`@Description` are always `Text::Literal` — ETS writes the string
directly into the project and keeps no translation for it (measured: this
session's importer never calls `StringTable::insert`, since it ingests no
application program yet). `Text::Localized` is reachable only once an
application program is ingested (Session 4) and resolves a `Program`/
`ProgramRef`-layer value — which `Layer::is_exported()` rejects as not the
project's own regardless, so the distinction matters for display, not for
what any writer emits.

This is retrofit-hostile — replacing `String` with a handle after the fact
touches every entity, every projection and every test — which is why it is in
the model from day one.

**Amendment (T32, 2026-09-12).** Product-data translations live in
`knx-productdb` — a separate crate and a separate schema from this model —
and that table changed shape. `translation` was keyed by `(program_id,
language, ref_id, attribute_name)`, which only a translation belonging to
an `ApplicationProgram` could satisfy; schema v4 replaces `program_id`
with `(scope, scope_id)`, where `scope` is `Program`, `Catalog`,
`Hardware` or `Master`. `Catalog`/`Hardware` rows key off the owning
`Manufacturer/@RefId`, `Program` rows off the application program's `@Id`
exactly as before, and `Master` rows — `knx_master.xml` has no owning
element at all — use `''` as their `scope_id`. The empty string is a
deliberate sentinel, not laziness: SQLite treats NULLs in a
non-`INTEGER` primary key as pairwise distinct, so a NULL `scope_id`
would silently permit duplicate master rows, the one thing the key
exists to prevent (`dynamic_node.module_def_id` carries the identical
sentinel for the identical reason). A v3→v4 backfill replays already
stored blobs so existing databases gain the rows without a reinstall.
The core model's own `StringTable` is untouched by this and still has no
resolver ([KNOWN_LIMITATIONS.md §37](KNOWN_LIMITATIONS.md#37-imported-translations-are-stored-but-never-read-and-the-ui-is-english-only--partially-resolved-2026-09-12)).

## 9. Addresses and datapoint types

*Implemented: `knx-core/src/address.rs`, `knx-core/src/dpt/` (a module
directory since T29, 2026-09-11: `mod.rs` for `DptRef` itself, `codec.rs`
for decoding/encoding a value against one, `resolve.rs` for inferring a
group address's DPT from its linked communication objects — see
[KNOWN_LIMITATIONS.md §61](KNOWN_LIMITATIONS.md#61-the-dpt-codec-covers-thirty-main-types-infers-rather-than-reads-its-input-and-leaves-several-encoding-questions-to-a-stated-ruling-rather-than-the-standard) for exactly what the
codec covers).*

Addresses are dedicated types, not integers. `IndividualAddress(u16)` exposes
area, line and device; `GroupAddress(u16)` is rendered according to the
project-wide `GroupAddressStyle` (Free, TwoLevel, ThreeLevel). Parsing and
formatting are pure functions with typed errors, which makes them exhaustively
unit-testable and keeps formatting decisions out of the UI. The raw `u16`
never changes when the style does — restyling
(`knx_core::Command::SetGroupAddressStyle`, undoable, `knx-server`'s
`POST /api/project/group-address-style`) only changes how every address is
subsequently rendered, and refuses to touch anything if even one existing
address would not survive the new style, though since TwoLevel's 5+11 bits
and ThreeLevel's 5+3+8 bits both exhaust the full 16, that refusal currently
has no way to trigger (`knx_projection::ProjectTree.group_address_style`
carries the current choice out to the UI's Inspector, read-only —
[KNOWN_LIMITATIONS.md §84](KNOWN_LIMITATIONS.md#84-a-projects-group-address-style-can-be-chosen-and-afterwards-never-seen--resolved-2026-09-14-t4)).

Two rules that an over-strict model would get wrong:

- **A group address without a datapoint type is normal, not an error** — 194 of
  514 in the reference project (RESEARCH §6.1).
- **A group address may state its own type** (schema ≥21
  `GroupAddress/@DatapointType`, `GroupAddressEntry::declared_dpt`, an
  `Override<DptRef>`). It is weighed against the linked objects by
  `resolve_group_address_type` and never filled by inference
  ([ADR 0078](adr/0078-group-address-declared-dpt.md)). Store schema v10.
- **A group address with no linked communication object at all is normal** —
  110 of 514.

Both must survive import unchanged and stay that way in `.knxdb`. Neither is
a validation failure; at most, both are findings in a report.

Datapoint types are referenced, not inlined: `knx_master.xml` defines 289 DPT
subtypes, which belong to the product database rather than to each project.

`DptRef` parses a single `DPST-<main>-<sub>` / `DPT-<main>` string. It does
not yet handle `ComObjectRef/@DatapointType` being a space-separated list of
alternatives, which the reference project's raw XML contains (RESEARCH
§4.2 — `M-0083/M-0083_A-0019-13-A892.xml`, e.g. `"DPST-9-21 DPST-9-21"`).
Deferred to `knx-productdb` (Session 4), which owns DPT compatibility
resolution.

## 10. Retained but uninterpreted

*Retained but uninterpreted.*

Kept in the model so that the commissioning path stays open (RESEARCH §8.3),
but not interpreted in v1:

- `ParameterInstance { ref: SourceRef, raw: String }` — 1390 values in the
  reference project, dropped entirely by `xknxproject`. Held as raw strings
  because interpreting them requires evaluating the `Dynamic` tree; its
  `@test` value grammar is now documented and its structural grammar is
  corpus-observed (RESEARCH §4.3, RESEARCH R3). `knx-productdb` — a
  separate crate and a separate schema from this one — now stores that tree
  losslessly in a `dynamic_node` table (schema v3, backfilled into
  existing databases from their stored blobs) and evaluates it headlessly
  into active `ParameterRef`/`ComObjectRef` sets (T18 slice 1, 2026-09-11).
  A `ModuleDef`'s own tree is stored under the same table as its own scope
  (`module_def_id` set to the `ModuleDef`'s own `@Id`, rather than the
  empty string the owning application program's own tree uses), and is
  now *evaluated* too: the evaluator follows a `Module` node in the
  program's tree into the referenced `ModuleDef`'s stored tree (T18 slice
  2, 2026-09-11) — no schema change and no v4, `dynamic_node` already
  stored everything this needed. This domain model was untouched by
  either slice; **T18 slice 3 (2026-09-11) gives `ParameterInstance` a
  reader and a writer** — `apps/knx-server`'s parameter routes
  (`GET`/`POST /api/device/{id}/parameters`) — without any schema change
  here either: `ParameterInstance` is still keyed by `(device, ets_id)`
  only and still holds a plain `raw: String`. That single-key shape is
  exactly why module-scoped (per-channel) editing is out of scope for this
  slice (design D25). **T18 task 12 (2026-09-14)** gives the product
  database its first structure for module *arguments*: `products.sqlite`
  schema **v11** adds a `module_def_argument` table (one row per
  `ModuleDef/Arguments/Argument`, keyed `(program_id, module_def_id, id)`,
  carrying `name`/`arg_type`/`allocates`/`position`) and a
  `dynamic_node.value` column holding a `NumericArg`/`TextArg`'s `@Value`
  in a column of its own rather than only inside the deliberately
  not-re-parseable `extra` audit string. `migrate_v10_to_v11` backfills both
  by replaying stored `ApplicationProgram` blobs ([ADR-0020](adr/0020-migrations-may-rederive-from-stored-bytes.md)
  rule E1). The evaluator uses them to substitute `{{ArgumentName}}` into
  `Channel`/`ParameterBlock`/`ParameterSeparator` text, so two
  instantiations of one `ModuleDef` no longer read identically. This
  domain model is again untouched: the project side still stores a
  `ParameterInstance` keyed by `(device, ets_id)`, and argument
  interpretation happens entirely on the product-database side of the
  fence ([KNOWN_LIMITATIONS.md §§68-71](KNOWN_LIMITATIONS.md) name what
  that leaves open). **Schema v18 (2026-09-30, [ADR-0052](adr/0052-channel-name-and-number-are-stored-verbatim.md))**
  adds `dynamic_node.name` and `dynamic_node.number`: a `Channel`'s `@Name`
  and `@Number`, verbatim (`number` is text; not every corpus value is a
  number). `migrate_v17_to_v18` backfills them from the stored blobs as v11
  did, but keeps every recorded unknown row except the retired
  `Channel/@Number` ones. Again product-database side only.
  **Schema v20 (2026-10-05, [ADR-0080](adr/0080-parameter-write-authority.md))**
  adds `parameter_ref.access` (`ParameterRef/@Access`, verbatim), the
  `parameter_calculation_ref` index (which `ParameterRef`s a
  `ParameterCalculation` names, per side) and
  `application_program.write_authority_recorded`. `migrate_v19_to_v20`
  backfills all three from the stored blobs; a blob that cannot be re-read
  leaves its programs unrecorded, which the parameter editor treats as
  read-only. The project model is unchanged.
  **Schema v21 (2026-10-05, [ADR-0081](adr/0081-parameter-attributes-are-reported.md))**
  has no DDL: `Parameter`/`ParameterRef` now report every attribute outside
  their stored columns (`SuffixText`, `InitialValue`, a union member's
  `Offset`/`BitOffset`, `ParameterRef/@Name`, …) in `ingest_unknown`, and
  `migrate_v20_to_v21` adds those rows from the stored blobs and re-derives
  measured install reports and `package.unknown_count`; a blob that cannot
  be re-read is named and downgrades its reports to `unavailable`.
  **Schema v22 (2026-10-08, [ADR-0094](adr/0094-legacy-exim-product-files.md))**
  is additive: `legacy_source`, `legacy_source_file`, `legacy_program` and
  `legacy_diagnostic` record where a legacy EX-IM program came from. Its
  rows live in the existing product tables under an `LX<sha8>` id
  namespace, and its `source_sha256` names an EX-IM payload, not XML.
- `Memory`, `AbsoluteSegment`, `LoadProcedures`, mask and resource data — held
  in the product database, not in the project.
- `BusAccess`, `BCUKey`, `SplitType`, `BinaryData` and vendor baggage — held in
  the opaque store keyed by source path, written back byte-identical, never
  executed and never interpreted ([ADR-0006](adr/0006-opaque-passthrough-store.md)).

"Uninterpreted" is not the same as "discarded". Everything listed here
round-trips.

### 10.x Project Functions (schema 15, 2026-10-13)

`Project.functions` holds ETS Functions: each is placed in one building part
and lists, in order, group addresses of that part's installation with an
optional role ([ADR-0124](adr/0124-project-functions.md),
[contract](contracts/project-functions.md)). A Function owns only its
members. `Type` is kept as text; `Implements`, `DefaulGroupRange` and `Puid`
stay in the retained raw element, not in the model. Deleting a referenced
group address or building part is refused.

## 11. Versioning and migration

*Implemented: `Project::schema_version` and `CURRENT_SCHEMA_VERSION` (now
`6`, module-scoped parameter editing's id retention — see amendments below)
in `knx-core/src/project.rs`; the migration chain (`open_and_migrate`,
`migrate_v0_to_v1` through `migrate_v5_to_v6`, the frozen `v1-empty.sqlite`
through `v5-empty.sqlite` fixtures) in `knx-store/src/migration.rs`.*

**Amendment (Session 3):** `migrate_v1_to_v2` adds the opaque-passthrough
table (`opaque_entry`, section 10 / [ADR-0006](adr/0006-opaque-passthrough-store.md)).
`knx-store`'s own `CURRENT_SCHEMA_VERSION` and `knx-core`'s track each
other in lockstep by design (the migration.rs doc comment states this
directly) — bumping to 2 here does not mean the *Rust shape* of `Project`
changed in Session 3 (it did not: no new field, no new entity type), only
that a new table now exists for a version this schema number to describe.

**Amendment (Session 4):** `migrate_v2_to_v3` adds the manufacturer
manifest table (`manufacturer_ref`, [IMPORT_EXPORT.md §10](IMPORT_EXPORT.md)
/ [ADR-0011](adr/0011-product-database-storage.md)). Same lockstep
relationship as Session 3: bumping to 3 does not mean the Rust shape of
`Project` changed (it did not).

**Amendment (Session 5, cycle 2):** `migrate_v3_to_v4` adds one table (or
more) per `knx_core::Project` entity — installation/area/line, building
parts, devices and communication objects (including a normalized
`com_object_override` table for the `Override<T>` chain), group
ranges/addresses, parameter instances — plus `project_info` and
`id_allocators` for the project's own scalar/counter state. Full detail,
including the owned-list-vs-flat-list `position`-column reasoning, is in
[the design spec](https://github.com/KNXBench-Labs/KNXBench/blob/6222e17754f3/docs/superpowers/specs/2026-09-03-knx-entity-persistence-design.md),
not repeated here. Unlike Sessions 3 and 4, this one *does* change
`knx-core`'s Rust shape, though only by derive: `Project`, `Devices`,
`StringTable` and `IdAllocators` all gain `#[derive(PartialEq)]`, and
`StringTable` gains a public `iter()` — both additive, no behavior change,
needed so `knx-store`'s round-trip test can assert `Project == Project`
and so it can enumerate string-table entries to persist them.

**Amendment (schema 21/23 import support):** `migrate_v4_to_v5` bumps
`CURRENT_SCHEMA_VERSION` 4 → 5, adding new `module_instance`/
`module_instance_argument` tables plus a nullable
`com_object_instance.module_instance_id` column and a
`project_info.ets_schema_version` column. Unlike the table-only Session 3/4
amendments above, this one *does* change `knx-core`'s Rust shape: a new
`ModuleInstance` entity (`knx-core/src/module.rs`), one new field on
`ComObjectInstance` (`module_instance: Option<ModuleInstanceId>`, section 4),
and one new field on `ProjectInfo` (`ets_schema_version: u32`, defaulting to
11). See [ADR-0013](adr/0013-module-instance-representation.md).

**Amendment (module-scoped parameter editing, D38):** `migrate_v5_to_v6`
bumps `CURRENT_SCHEMA_VERSION` 5 → 6, adding `module_instance.
instance_ets_id TEXT NOT NULL DEFAULT ''` — the verbatim project-side
`ModuleInstance/@Id` (e.g. `"MD-2_M-4_MI-1"`), which schema-≥21 import
already parses but previously discarded after using it only as a local
wiring key. `knx_core::ModuleInstance` gains the matching
`instance_ets_id: String` field, retained uninterpreted next to
`repeat_index`; existing rows migrate to `''`, treated identically to a
missing instance by the read/write path (design D39): every module-scoped
section for such a `ModuleInstance` stays read-only until the project is
re-imported, since the migration cannot invent the id
([KNOWN_LIMITATIONS.md §71](KNOWN_LIMITATIONS.md#71-a-project-imported-before-store-schema-6-has-no-module-instance-ids-to-write-with)).
`source.ets_id` keeps holding the `@RefId` unchanged — the two differ by
exactly the `_MI-<k>` suffix, which is the entire point of keeping both.
The server reads `instance_ets_id` to reconstruct the exact id a write
must target, never a guessed `MI-1` (design D38/D39). See the design doc
at `docs/superpowers/specs/2026-09-12-module-scoped-editing-design.md`
(Evidence E1/E5, Decisions D35-D43).

**Note (spatial coordinates, 2026-09-13):**
[ADR-0019](adr/0019-building-model-stays-topological.md) adds **no**
migration and no version — `CURRENT_SCHEMA_VERSION` stays 6 — because it
decides *not* to model coordinates in v1.0.0 (section 5). It does constrain
the migration a later spatial layer would need: two new tables (`floor_plan`,
`placement`) and no altered column, so every existing project migrates with
zero rows. Zero rows is a complete project rather than a project missing
something, which is what makes that migration safe in a way §71's invented
module ids were not.

```rust
pub struct Project {
    pub schema_version: u32,
    // ...
}
```

The schema version is stored in SQLite's `user_version` pragma and mirrored in
the model. Migration is an ordered chain `v_n → v_n+1` implemented in
`knx-store`; there is no version-skipping path and no downgrade. All pending
steps and the version bump run in one transaction, so a failed upgrade leaves
the file unchanged (since 2026-10-05; before that each step committed on its
own). Readers never upgrade the file: they open it read-only and migrate an
in-memory copy (`open_existing_read_only`, ADR-0090; every CLI reader and
`knx diff` since 2026-10-13). The first write rewrites the file in place, with
no copy ([KNOWN_LIMITATIONS §157](KNOWN_LIMITATIONS.md#157-opening-an-older-project-upgrades-it-in-place)).

Every schema version gets a frozen fixture file, committed once and never
regenerated, which must keep loading. A migration that cannot open its
predecessor's fixture is a failing test, not a release note.

See [ADR-0003](adr/0003-sqlite-project-format.md).

**Amendment (AR02, 2026-10-01): checked project-local ID allocation.** All
nine `IdAllocators::next_*_id` methods return `Result<Id, IdAllocationError>`.
Counters store the last issued ID: zero is never allocated, `u32::MAX` is a
valid final ID, and subsequent allocation refuses without changing counters.
This changes the internal Rust API, not the native schema (currently v9),
HTTP DTOs or project format. `map::map` also becomes fallible; project import
propagates `ImportFailure::Allocation` and never returns its detached partial
project. Source bytes are not rewritten.

An exhausted counter is valid persisted state, not a malformed counter.
Existing load-time repair of a counter below an in-use ID remains separate.
CSV/reconciliation plan against cloned allocators and refuse an entire plan
on exhaustion; failed command batches restore reservations. Undo/redo keeps
the monotonic high-water mark, including the maximum. All nine final entities
and counters have a synthetic save/reopen equality regression; editing an
existing entity does not require a new ID. This is not activation or sealing
of the parked ADR-0039 phases 3–5.

**Amendment (Goal A4, 2026-10-13): schema 15, project Functions.**
`migrate_v14_to_v15` adds `project_function_state` (both allocator
high-water marks), `project_function` (ordered, placed in a `building_part`)
and `project_function_member` (ordered, referring to a `group_address`).
Additive: an older file gains empty tables. A history image of schema 12–14
still decodes and migrates in memory, and an image without Functions keeps
its semantic identity because empty Function tables are left out of it
([ADR-0124](adr/0124-project-functions.md)).

**Amendment (GitHub #21, 2026-10-14): schema 16, carried manufacturer files.**
`migrate_v15_to_v16` adds `manufacturer_file` (`sha256` primary key, checked as
64 lower-case hex digits; `source_path`; `len` up to 64 MiB, since ADR-0142
up to the storage ceiling of 1,000,000,000 bytes; `codec = 'zlib'`;
`bytes`). It holds the bytes of the files the `manufacturer_ref` manifest names,
so a `.knxdb` reopens with its application programs next to an empty product
database. The rows belong to the file, not to `Project` (no Rust field changed)
and not to the editor history. A snapshot image with rows is refused, the
semantic snapshot hash skips the table, and a schema-15 image still decodes and
migrates. Additive: an older file gains an empty table and fills it on its next
save ([ADR-0128](adr/0128-native-project-files-carry-their-manufacturer-files.md)).

**Amendment (WP-37 step 2, 2026-11-11): schema 20, parameter baselines.**
`migrate_v19_to_v20` adds `device_parameter_baseline` (`device_id` primary key,
`program_id`, `at` as RFC 3339 UTC with every fractional digit) and
`device_parameter_baseline_value` (`device_id` referring to the header,
`ref_id`, `raw`; primary key `(device_id, ref_id)`, `WITHOUT ROWID`). Both
`STRICT`. A row holds the effective value (chosen, else product default) of an
unscoped `ParameterRef` as a completed download built its image from. The rows
belong to the file, not to `Project` (no Rust field changed): no undo, redo,
snapshot recovery or version restore brings one back, a history image carrying
rows is refused, the semantic snapshot hash skips both tables and a schema-19
image still decodes. No foreign key binds them to `device`: a device created and
downloaded after the last save has a baseline before the saved root holds it.
Only settlement writes them, in the same transaction as the working-journal
write that persists the settled flags; a manual programming mark removes one
in its own journal write. A native save prunes the rows of devices the saved
project lacks, and a plain save of another project (other `project_id`) drops
all of them. A save not admitted at the journal's generation (a plain store
save such as `knx import --replace`) also drops every row whose device differs
in `source`, `program_ref` or `product_ref` from the device under that id in the
project the rows were written for. A version restore keeps a row only where the
restored device under that id has the live device's identity and the version
belongs to the same `project_id`; the server takes exactly the set the file
kept. A plain server save writes no row. Additive: every baseline of an older
file is unknown ([ADR-0173](adr/0173-last-downloaded-parameter-values.md)).
