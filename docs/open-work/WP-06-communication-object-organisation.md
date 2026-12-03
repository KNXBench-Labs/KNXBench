# WP-06 — Communication-object organisation: remaining slices

**Status:** Saved schema-20 text display delivered; bounded literal installed-product declaration fallback and captured saved-instance priority foundation software-accepted on main. WP06-S1 same-schema namespace/explicit-language caption runtime is independently reviewed, software-accepted and published on main `8de9487de` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `02cb3beca`); its result-only documentation successor is published on main (`1dab91cfa`) and was reviewed retrospectively against source on 22 November 2026 ([note](../status/2026-11-14-wp06-folder-caption-language.md#retrospective-source-review--22-november-2026); not a new gate). Broader slices remain evidence-gated. Listed in [OPEN_WORK](../OPEN_WORK.md); per-ID status of record is the [ledger](../status/LEDGER.md).

**Evidence route (8 November 2026):** clean-room observation is admitted by the owner ([OWN-01](OWN-01-owner-decisions.md#decisions-recorded--8-november-2026), [rules](../RESEARCH.md#evidence-routes)); no observation has been made for this package yet.

## Admitted increment — saved schema-20 node text

The [source observation and bounded contract](../research/2026-11-05-saved-schema20-node-text.md)
admit literal saved `Node/@Text` as additional read-only display, without changing
folder identity or resolving manufacturer text/templates. Source `e4aa31945`
was independently reviewed and software-accepted through the complete selected
branch and main-first gates; runtime `61e28d225` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `00d871e96`) is published and its original
live/tracking readback is retained. The [acceptance record](../status/2026-11-05-saved-schema20-node-text.md)
keeps original failures and narrow-viewport limits separate. No new compatibility
or hardware claim follows. The remaining requirements below stay independent.

## Additional bounded increment — installed-product literal declarations

The [literal declaration contract](../contracts/declared-product-folder-captions.md)
adds separate current installed-product provenance to an already assigned saved
Folder. Existing admitted saved text, including blank fields, keeps precedence;
IDs/keys/placement/history never derive from labels. Measured source identity,
exact full ancestry, bounded admission and normalized corroboration are required.
The [implementation/verification boundary](../status/2026-11-06-declared-product-folder-captions.md)
distinguishes the four real-source reader calibrations from synthetic fallback,
HTTP lifecycle and production-client evidence. It does not establish original
package import, original-tool rendering, current placement or whole-WP acceptance.
Source `1e3b441d3` and main-first `252b11c3c` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `55ce05d4b`) passed both complete selected
17-stage gates; the integrated server build/version and exact publication
readback passed. This closes this literal-only software slice, not the broader
requirements below or any hardware/native/release/deployment acceptance.

## Additional bounded increment — same-schema and explicit-language captions

The [WP06-S1 result](../status/2026-11-14-wp06-folder-caption-language.md)
records corrected source `9b0d937dc`, main-first integration `789ab6143` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `a6b7fda7e`) and
published runtime `8de9487de` on `041df68a0` (the Alpha 22 history identity; the
tree-identical runtime merge on main is `a6b7fda7e`, see the
[22 November source review](../status/2026-11-14-wp06-folder-caption-language.md#retrospective-source-review--22-november-2026)). Independent correction review APPROVE
closes F1/F2/F3/F5; retained focused GREEN is captions 29, shared language rule 7,
HTTP 12 and server unit 5 (filtered/overlapping, not additive). The parent verified
Standards/Spec APPROVE, complete selected gate 17/17, nested web 34/34 and exact
local/tracking/live readback. Fresh Rust is 6,187 passed / 181 ignored (binding 100
overlaps), separate namespace corpus regression 97/97 and tool tests 547 passed /
16 skipped. Inputs/fingerprint were frozen and user data checked untouched. The
bounded runtime ships in Alpha 22; the historical documentation review and
publication epochs remain separate.

Uniform project/20 or the schema-23 owner's exact project/23 namespace is
admitted; mixed/foreign namespaces and schema 21 remain refused. Explicit
product-language requests use the existing language selector with optional
translated/untranslated provenance. No language request means the provenance
field is absent, preserving old responses. Translation-pass resource refusal
withholds the whole optional caption overlay, **not** a default-caption fallback.
Saved text precedence, placement, keys, grouping, currency, priority, history
and stored bytes remain unchanged; no new schema, mapping or writes.

The record separates unit-only A7 disagreement from HTTP coverage and the
mixed-namespace fixture's installer bypass from actual uniform project/23
installation. Templates, empty/nested/module-folder semantics and recomputed
placement remain open. This bounded slice supplies no new ETS observation,
full manufacturer/reference compatibility or multi-program importer repair.

## Task

**Delivered foundation, software-accepted on main `ed0cf7737` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `a6f240a34`):**
[captured saved-instance priority](../contracts/saved-instance-priority.md)
adds a schema-23 source observation through native model/history and read-only
projection. The additive 16→17 migration does not infer old declarations or
absence: old files/history remain NotCaptured and retain their opaque facts.
This is a captured saved-source fact, not effective, product or wire priority.
A read-only object-editor row now shows that captured fact or its unavailable
reason ([UI consumer](../contracts/saved-instance-priority.md#read-only-ui-consumer-7-november-2026)),
project comparison reports its changes ([comparison consumer](../contracts/saved-instance-priority.md#comparison-consumer-7-november-2026))
and the documentation report shows it as a column ([report consumer](../contracts/saved-instance-priority.md#documentation-report-consumer-7-november-2026)).
A read-only effective priority now names the winning source (saved instance or
product layer) and stays unresolved for empty/unknown declarations or missing
product data ([effective contract](../contracts/effective-object-priority.md)).
Still open: editing, a web object-table column, wire encoding, product-version
staleness and whole-WP acceptance.
[Execution and evidence](../status/2026-11-06-saved-instance-priority.md).

Organise communication objects by source-backed folders and represent object
priority losslessly.

## Added bounded witness — synthetic schema-23 folder-import regression

An additive end-to-end witness (`crates/knx-app/tests/it/schema23_folder_import_regression.rs`)
covers a synthetic schema-23 `.knxproj` whose `GroupObjectTree` declares a root
`Folder` (`PB-1`) before a `Channel` (`CH-1`), with no root `@GroupObjectInstances`
and no `Node/@Text`. Two independent static fixtures with disjoint ID sets are
exercised (not transitions): State A lists one object in the Folder and the Channel
and carries an override-only reference absent from the authoritative tree only through
a bare `ComObjectInstanceRef`; State B lists two objects in the Folder. The witness
checks the explicit active-id set (schema >=21 tree
membership, ADR-0014; an override-only id stays a warning, not a domain object),
absence of tree unknown-diagnostics and import errors, verbatim retained bytes
(exact source member plus `GroupObjectTree` element), then a real import into a
temporary store with save/reopen, folder resolution by source identity
(Folder objects `Folder(PB-1, text=None)`, channel object `NoFolder`) and
`SavedTreeCurrency::Unchanged` after reload. It is test-only coverage of an already
supported import shape (nested nodes are covered by `import_integrity.rs`, a real
synthetic schema-23 archive by the server folder tests); it makes no general parser,
compatibility or whole-WP claim.

## Open

1. Broader product-folder captions: the bounded literal installed-product subset
   is software-accepted on main; WP06-S1 same-schema/explicit-language runtime is
   also software-accepted and published as `8de9487de` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `02cb3beca`) (above), not whole-WP
   acceptance. Templates, rename and broader
   source-schema mapping still need evidence, not guessed manufacturer behavior.
2. Folders for module objects (depends on
   [WP-07](WP-07-module-instance-authority.md)).
3. Staleness of the saved tree after edits: a conservative read-only
   "changed since import" marker compares parameter values and the object set
   with the retained original ([contract](../contracts/saved-folder-currency.md)).
   WP06-S3 test-only witness: a real `AddComObjects` command flips the marker to
   `changedSinceImport` against the retained original, undo/redo flip it back,
   and native save plus open in a completely fresh default state keeps it changed
   while the added object gains no invented folder and the original placements
   and the retained original source member (identity, stored digest, exact
   bytes) stay intact
   (`http_com_object_folders.rs::folder_currency_follows_a_real_object_addition_undo_redo_and_survives_reopen`).
   WP06-S4 test-only witness: a real `RemoveAddedComObjects` command removing
   one original imported object flips the marker to `changedSinceImport`,
   undo/redo flip it back and restore the exact original placements, and
   native save plus open in a completely fresh default state keeps it
   changed while the removed object gains no invented folder, all remaining
   original placements stay intact, and the retained original source member
   (identity, stored digest, exact bytes) stays unchanged
   (`http_com_object_folders.rs::folder_currency_follows_a_real_imported_object_removal_undo_redo_and_survives_reopen`).
   Recomputing folder membership after edits stays open (needs manufacturer
   `ShowInComObjectTree` mapping and evidence of the original tool's rebuild).
4. A broader real-export membership/import witness (the public schema-20 source
   observation does not establish end-to-end vendor-export equivalence).
5. Object priority across core, persistence, import, projection and
   comparison. [ADR-0158](../adr/0158-object-priority-provenance.md) defines
   raw/effective provenance and the bounded product-query origin increment;
   the captured instance/native-history/read-only GET slice is software-accepted
   on main (`ed0cf7737` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `a6f240a34`), see above); a read-only object-editor row displays it.
   Project comparison compares it and the documentation report shows it.
   Read-only effective resolution is delivered
   ([contract](../contracts/effective-object-priority.md)); editing as a
   separate user layer with a programming guard follows
   ([contract](../contracts/object-priority-edit.md), KL-188). An optional
   read-only object-table column (off by default) shows the effective value
   ([table contract](../COMMUNICATION_OBJECT_TABLE.md#presentation-and-derived-data)).
   [Source admission](../research/2026-11-06-object-priority-provenance.md)
   does not establish new wire priority or whole-WP acceptance.
   The bounded product-query origin is software-accepted and published as
   `edd41cd25` ([result](../status/2026-11-06-product-priority-provenance.md));
   that foundation does not close the remaining project-priority requirement.

## Already delivered (do not redo)

The source/identity contract (`9145b03f`), the saved-folder display by
declared `RefId` and the *By saved project folder* grouping view
(`e6f227c4`). Object size and effective flag columns exist.

## Done when

Folder membership is deterministic and source-backed; ambiguous, inactive and
module objects do not acquire invented folders; priority survives
migration/save/reopen/undo where editable. No slice changes bus priority or
manufacturer activation rules.

## References

[Folder contract](../contracts/communication-object-folders.md) ·
[object table](../COMMUNICATION_OBJECT_TABLE.md) ·
[KL-003](../limitations/KL-003-parameter-evaluation-and-editing-boundaries.md) ·
[history](../history/OPEN_WORK_2026-10-25.md#wp-06--communication-object-organisation)
