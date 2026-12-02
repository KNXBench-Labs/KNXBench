# Repeated-module activation

[Current summary and ledger status](../KNOWN_LIMITATIONS.md#catalogue-kl-068)

This dossier preserves the technical detail and dated history. Earlier
headings, failures and lifting conditions are historical where later
updates supersede them; they are not new work assignments.

<!-- BEGIN retained catalogue record -->

<a id="68-repeated-module-instantiation-is-refused-not-supported"></a>

## 68. Repeat activation stays unsupported; own instance values are readable

**Update 2026-11-17 — accepted mapping resolves repeated instances by their
MI- counter (WP-07, ADR-0177).** With the owner-accepted witness
([2026-11-17 witness](../research/2026-11-17-wp07-module-mapping-witness.md),
149/149 `RepeatIndex` positions, 292/292 argument strides), the program-side
`Module/@Id` carries the instance counter itself (`…_<RefId>_M-<m>_MI-<k>`).
`resolve_mi_authority`, the parameter-write scoped-owner check and
com-object activation now read that counter through
`knx_core::ModuleInstance::instance_counter()`: a well-formed `MI-<k>`
picks exactly the imported instance with counter k, so evaluation,
parameter writes and object reconciliation attribute each expansion to its
own instance instead of refusing the whole group. A missing, malformed or
unmatched counter keeps the previous refuse/undetermined semantics —
nothing is guessed. Identity-keyed module comparison keys on
`<ets_id>#k=<n>`, so two instances of one `Module` never merge into one
compared row.


**Update 2026-10-10 — read-only instance dimension delivered in code.**
[ADR-0108](../adr/0108-read-only-module-instance-values.md) separates stored
instance evidence from Dynamic evaluation. `ValueMap` now has a separate
`(module_id, instance_id, ref_id)` map. The device evaluator validates the
imported owner and a unique declaration, then records each recognized instance's
own raw value. Missing values never fall back to a sibling or a program default.
The new map is not seeded from defaults and is not consumed by Dynamic.

HTTP `instanceValues`, the Inspector's explicitly read-only/not-evaluated
section, and both MCP parameter readers expose this evidence separately.
MCP uses `notEvaluated` / `moduleInstanceNotEvaluated`. Unknown, missing or
ambiguous identities remain raw/stale evidence; duplicate stored rows preserve
the first own row and report the later raw row instead of overwriting it.
Namespace association is an additional guard for this new map, not a new
restriction on the existing alias-tolerant single-instance evaluator.

**Still unsupported:** expansion/activation of a `Module` beneath `Repeat`,
iteration-to-MI mapping, writable repeated instances and inferred resolution
of omitted counters. Project Schema23 describes the list-valued `RepeatIndex`
shape and nominal identity reference; that is not a complete mapping algorithm
for nested pairs, subsets or missing controlling values. Private correlation
is not normative evidence. RepeatIndex stays uninterpreted.

**Unchanged single-instance contract:** a lone imported instance may have an
MI suffix above one and remain writable under the existing authority rules.
The legacy definition-alias path is likewise unchanged. Neither fact grants
write authority to the new read-only evidence.

**Verification:** `repeated_instance_values` (including sibling isolation,
missing values, identity/declaration ambiguity, duplicates, controller/default
independence and legacy aliases); `http_repeated_instance_values`; unchanged
`http_parameter_panel` write tests; MCP `instance_tests`; Inspector en/de unit
and browser witnesses. Code `d050c7e78b02`.
[Receipt](../evidence/kl68-instance-values-2026-10-10.json).

**Private verification passed after import integration (2026-10-10).** The
ignored opt-in `private_instances_read_their_own_stored_values` ran explicitly
on `734064823e19` and passed with boolean assertions; the independent private
RefId gate passed too. Missing input still refuses, never passes. The earlier
parser refusal on `8901affa` is historical, not the current result.
Whole-project reconciliation remains a separate KL-1 gate.
Full Repeat support remains an accepted boundary (PDB-01).

**Final integrated admission 2026-10-10 (`f4af614eac30`).** The explicit
`private_instances_read_their_own_stored_values` and independent RefId gates
pass again after import-integrity and public-research integration. The full
corrected corpus also passes; its four inherited test contracts were updated
only with owner authorization after exact fresh-main failures (`e74be53a`),
without runtime changes or private expected values. This closes the old parser
and corpus delivery blockers, not the Repeat/activation/write boundary.
<!-- END retained catalogue record -->

**Software-scope acceptance (2 December 2026), WP-48 F14:** image values
are integrated within the bounded offline scope (ADR-0189 still
Proposed). The image seam now carries the device's
imported `ModuleInstance`s as explicit authority (`ImageRequest.module_instances`,
filled by `image_request_from_project`, passed by the `object_last_download`
consumer to `resolve_effective_object_flags_with_refs`). Module-qualified stored
values (`…_M-<m>_MI-<k>_<RefId>`) are decomposed, validated against the
canonical `knx_core::resolve_module_owner` resolver and written scoped at each
instance's own bound base; missing/malformed/ambiguous owners refuse by name.
This acceptance covers bounded offline per-instance image bytes only; no
released-product, hardware, bus or download behaviour is verified. The 22
November fail-closed paragraph below is superseded within this software scope.
Evidence: `crates/knx-productdb/tests/it/module_scoped_image.rs` (incl.
per-instance octet vectors and named refusals) and producer tests in
`crates/knx-productdb/src/image_request.rs`. Repeat-driven (Repeat) activation
remains unsupported; a module `ComObjectRef` still refuses.

**Image-building gap (WP-48 F14, 22 November 2026).** Devices whose module
instances carry stored, module-qualified parameter values are refused at image
building (`no such ParameterRef`, download refusal category `ParameterValue`).
This is fail-closed: no wrong octets are written, but such devices cannot be
downloaded. Per-instance image values are not implemented; the lift condition
is in [WP-07](../open-work/WP-07-module-instance-authority.md). Current policy
is pinned by the `current_policy_*` tests in
`crates/knx-productdb/tests/it/module_scoped_image.rs`.
