# WP-07 — Module-instance authority

**Release:** the delivered parts of this package ship in Alpha 23 ([release notes](../releases/alpha23.md)).

**Status:** Unblocked by owner decision 17 November 2026 (evidence block lifted; [OWN-01](OWN-01-owner-decisions.md#decision-recorded--17-november-2026)). Listed in [OPEN_WORK](../OPEN_WORK.md); per-ID status of record is the [ledger](../status/LEDGER.md).

**Evidence route:** clean-room observation is admitted by the owner (8 November 2026; [OWN-01](OWN-01-owner-decisions.md#decisions-recorded--8-november-2026), [rules](../RESEARCH.md#evidence-routes)).

**Update (22 November 2026, WP-48.2/48.9):** the ownership match is one structural resolver, `knx_core::resolve_module_owner` (exact `RefId` boundary, counter agreement, typed refusals; PR #129, merge `098f13de8`). The authority ADR is ADR-0189 (formerly numbered 0177) and stays Proposed: the owner accepted the witness, not the ADR text.

**Implementation status (17 November 2026, ADR-0189):** the authority is wired into all four consumers. `knx_core::ModuleInstance::instance_counter()` is the single reader of the `_MI-<k>` suffix. Evaluation, parameter writes and object reconciliation (`resolve_mi_authority`, the scoped-owner check, `owning_instance`) read the counter from the program-side `Module/@Id` itself when several instances share the `RefId`, so a well-formed `MI-<k>` picks exactly that instance; a missing, malformed or unmatched counter keeps the refuse/undetermined semantics. Identity-keyed module comparison keys module-based objects on `<ets_id>#k=<n>`. Ambiguous mappings still refuse the whole edit without spending IDs or changing native history.

**Mapping witness (17 November 2026, owner-accepted):** the admitted mapping contract is backed by a real, independently counted witness over eight ETS exports of one fictional project plus two modular corpus projects (42 + 32 + 75 module instances; 292 counted argument values, all matching `Start + Allocates·(k−1)`; RepeatIndex positions counted 149/149): [witness](../research/2026-11-17-wp07-module-mapping-witness.md). The first deliverable below is therefore met at the evidence level. The download-image arithmetic and bus behavior stay out of scope.

## Task

Establish `ModuleDef`/`ModuleInstance`, repeat and number-offset identity
(KL-068, PDB-01) for module-scoped consumers and for constructing newly
activated module objects. Caption matching is no substitute.

## Current state

Read-only own instance values and unscoped object creation are delivered. A
parameter write that activates an object of a static `Module` (no `MI-`
counter, not nested) creates that module's `_MI-1` instance from the program's
literal arguments and numbers the object `BaseNumber` + local `Number`
([ADR-0196](../adr/0196-static-module-instances-are-created-from-the-program.md),
Proposed). Any other write that would activate a module object not already
represented by an imported instance is refused as a whole; the project stays
unchanged. Download images still refuse module objects.

**WP07-S1 (14 November 2026; ships in Alpha 22):** an imported module
object with unresolved own instance authority projects `Undetermined` without
a channel after evaluation, rather than accidentally taking the genuine
unscoped `Inactive` path. `NotEvaluated` without an evaluable program and the
existing unscoped/resolved controls stay unchanged. Corrected source
`8873e0150f` has retained focused 17 unit + 9 HTTP passes and independent F1
closure. The main-first slice is software-accepted and published as `e31f0e062` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `da2b12808`)
after the complete selected gate14/14 (Rust2090passed/73ignored, separate
corpus51/51; frozen inputs and checked user data untouched). No deployment or
native UI claim.
The read-only overlay adds no persisted owner, numbering or write authority;
constructed missing/foreign-owner states are not malformed-store load/reopen
evidence. [Epochs, controls and limits](../status/2026-11-14-wp07-unresolved-module-owner.md).

**Remaining open item (WP-48 F14):** on main the image builder refuses devices whose
module instances carry stored, module-qualified parameter values
(fail-closed, `ParameterValue` download refusal; KL-068, ADR-0189 amendment). Base-offset module images are admitted (PR !60); a module `ComObjectRef` still refuses.
Lift condition: per-instance scoped values wired into `ImageRequest` via the
evaluator, with per-instance octet tests (the `current_policy_*` pins in
`module_scoped_image.rs` flip).

**Software-scope acceptance (2 December 2026), WP-48 F14:**
`ImageRequest` carries the device's imported `ModuleInstance`s as explicit
authority; module-qualified keys are validated via `knx_core::resolve_module_owner`
and written scoped at each instance's own base (two-instance octet vectors and
named refusals in `crates/knx-productdb/tests/it/module_scoped_image.rs`;
producer authority tests in `crates/knx-productdb/src/image_request.rs`;
consumer positive+refusal for
`resolve_effective_object_flags_with_refs`). Software-scope acceptance
(2 December 2026) covers bounded offline per-instance image bytes only, not
released-product, hardware or download acceptance. ADR-0189
remains Proposed; Repeat driven activation stays unsupported (KL-068).

## First deliverable

One admitted mapping contract backed by a real, independently counted
witness, with missing, duplicate, nested and repeated cases.

## Done when

Evaluation, parameter writes and object reconciliation reuse that authority;
ambiguous mappings refuse the whole edit without spending IDs or changing
native history. Identity-keyed module comparison follows the mapping.

## References

[ADR-0108](../adr/0108-read-only-module-instance-values.md) ·
[object-refresh contract](../contracts/parameter-object-refresh.md) ·
[KL-068](../limitations/KL-068-repeated-module-activation.md) ·
[source stop lines](../research/2026-10-16-offline-source-stop-lines.md) ·
[history](../history/OPEN_WORK_2026-10-25.md#wp-07--module-instance-authority)
