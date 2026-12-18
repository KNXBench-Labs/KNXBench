# PRG-01: invisible-parameter investigation matrix and experiment runbook

Date: 4 December 2026. Source baseline: `c9c2f0cc620d189ddeb3de9cf9864c26a7e5b02d`.
Status: documentation package for independent review and coordinator gate; no
experiment executed, implementation authorised or new software/hardware acceptance.
Successor to the [21 November N5 inventory](2026-11-21-prg01-n5-remaining-parameter-policy-evidence.md).
Binding [scope contract](../contracts/prg01-remaining-parameter-policy-scope.md).

Dated successor — 17 December 2026: cells I-N and I-B were observed against
the simulator; see the
[observation record](2026-12-17-prg01-invisible-parameter-differential-observations.md).
The matrix and runbook here remain the protocol; `DefaultValue`, absent and
the physical axis are not covered by that record.

## Confirmed owner decisions and delivery boundary

The owner confirmed Q1–Q12 on 4 December, including the corrected Q4. These are
scope and method decisions, not technical evidence. This record transfers their
operative meaning into the repository; the private decision note is not a public
source dependency.

| Decision | Consequence for PRG-01 |
| --- | --- |
| Q1 | Keep delivered software explicitly accepted within its recorded bounds; PRG-01 remains open on N4/N5/N6/N14. |
| Q2 | N5 parameter policies are the next investigation; this package delivers planning only. |
| Q3 | Reuse existing evidence. Reopen only an exactly named rule/source with a new source or previously unexamined access; no repeated general search. |
| Q4, corrected | Reconstruct functional ETS programming/download behaviour so the long-term scope can be programmed, including currently refused cases. Merely adding markers/refusals is not the goal. The rejected narrower recommendation is not a decision. |
| Q5 | Catalogue occurrence, schema legality and demonstrated download effect are separate evidence levels. |
| Q6 | Accept a supported software selection rule separately from physical retention through unload/allocation/restart. Omitted transfer bytes prove no physical retention. |
| Q7 | Reconstruct domain rules and technically necessary bytes/order, with independent KNXBench architecture. Internal ETS structures or identical incidental telegram scheduling are not targets. |
| Q8 | Long-term scope is PRG-01's non-Secure scope, including current refusals, delivered incrementally against a checked coverage matrix. Secure stays separate; completeness needs a defined and proved scope. |
| Q9 | Use public primary sources and controlled ETS differential observations. Each experiment needs a bounded plan and appropriate approval; one observation does not establish a universal rule. |
| Q10 | First slice: `DownloadInvisibleParameters` = `None`, `DefaultValue`, absent; `Background` comparator. Customer-adjustable and editable Union rules follow separately. |
| Q11 | Distinguish current value C, product default D and prior physical bytes P; include visible and deliberately hidden controls. Unknown memory permits conclusions about observed writes only. |
| Q12 | Deliver a source/current-code-checked matrix and runnable manual procedure with candidates, eligibility, discriminators, gates, artifacts and abort criteria. Simulation alone supplies no independent semantics. |

No new VM, hardware, bus, download, reset, seeding or implementation operation is
approved here. Execution, later implementation, and hardware acceptance are
separate packages. Existing family, plug-in, identity, authorisation and recovery
gates remain in force. No full ETS compatibility or PRG-01 completion is claimed.

## Evidence pins and what they establish

These are retained evidence references, checked against the current branch; no
new web search, source-PDF retrieval or private payload disclosure was performed.
A retained source citation is not a fresh verification of that source's bytes.

| Pin | Existing evidence and exact coordinate | Established / unresolved |
| --- | --- | --- |
| E1 | [28 October source search](2026-10-28-background-precedence-source-search.md), Sources inspected: KNX Project Scheme20 v01.00.00 and Schema23 v01.00.00, printed p.22, §1.1.2.32; retained full SHA-256 values there | `DownloadBehavior_t` enumerates the three spellings. No token algorithm or manufacturer-format binding follows. |
| E2 | Same note: third-party namespace-20 schema mirror line 2049, retained digest `7147f18b…b2c3`, provenance in [validation-rule sources](2026-10-20-system2-validation-rules.md) | Optional attribute with schema default `DefaultValue` in that mirror. This is not proof of absent-option runtime equivalence across manufacturer formats/versions. Test absence separately. |
| E3 | [8 November property observation](2026-11-08-property-placed-parameters.md), Method and provenance, findings 5–9; [ADR-0161](../adr/0161-property-placed-parameters-and-master-resets.md) | ETS 6.4 against a simulator, M-0009 0701h actuator: hidden drive time stored as 200, default 120, wrote 120; visible wrote 200. Two prior property fills EE/11 distinguish read/merge data. Only `Background`, property placement, this observation. |
| E4 | [9 November observation](2026-11-09-overlapping-when-tests.md), observation 4; [ADR-0171](../adr/0171-assigned-invisible-parameters.md) | ETS 6.4.1, 0705h glass push-button program 018Bh: active Assign made hidden bytes at 4E29h–4E2Bh FF instead of template 06/08/0A. Assignment is a separate cause, not a general hidden-current rule. |
| E5 | [26 October UP258 differential](2026-10-26-up258-image-differential.md), Class 2; E1, Observation used for decision | Exact M-0001_A-9205-04-9270, 0025h, `Background`: reference image agrees with source Data for 94 inactive parameter octets. Observation-supported scoped hypothesis; not a universal token definition. |
| E6 | [Inactive-byte contract](../contracts/inactive-byte-write-selection.md#specification-and-storage-limits): Manufacturer Tool v01.00.01 §§2.2.1–2.2.2 p.5; Load Controls v01.00.02 Fig.4 p.7 | Parameters, references, presentation, shared Union storage; template plus modifications. No universal skip rule; template literals matter. |
| E7 | Same contract: Management Procedures v02.01.02 §3.31.2 pp.134–137; Resources v01.10.01 §4.23.3 p.297 | No physical retention guarantee across 070nh memory control. Relative 0Bh keep/fill (§3.31.3 pp.141–142) is not interchangeable with absolute controls. |

E3–E5 are independent ETS observations using a simulator as the instrument. A
KNXBench-only simulation repeating a chosen rule is not such evidence. Their
private raw captures must be available to an authorised reviewer before reuse
as an implementation oracle; otherwise mark provenance unavailable and stop that
admission. No claim is made that this package inspected those private captures.

## Current-code matrix

Source links: [image builder](../../crates/knx-productdb/src/image.rs),
[property images](../../crates/knx-productdb/src/image/property.rs),
[experimental policy](../../crates/knx-productdb/src/image/experimental.rs),
[option capture](../../crates/knx-productdb/src/code.rs),
[inactive selection](../../crates/knx-productdb/src/image/inactive_selection.rs),
[generic System2 tests](../../crates/knx-productdb/tests/it/system2_image.rs),
[experimental fixtures](../../crates/knx-productdb/tests/it/experimental_system2_image.rs),
[revision controls](../../crates/knx-productdb/tests/it/experimental_system2_image/background_admission.rs).

Coordinates below refer to the baseline above and name stable symbols/tests so
later revisions can re-resolve them. Image construction, write selection and
actual transport are three different layers.

| Route / placement | None / DefaultValue / absent | Background comparator | Current source pin |
| --- | --- | --- | --- |
| Regular Easy3/070n, memory | No general hidden-current/default overlay from these policies. Source Data can still be transferred. Absent option may separately qualify for bounded inactive whole-byte omission. | Active Assign may supply an invisible target's value within ADR-0171; otherwise no universal hidden-default overlay. | `image.rs` active-parameter loop and `assigned_invisible_values` at 1260; test `an_invisible_parameter_an_active_assign_sets_is_written` at 4215. |
| Regular Easy3/070n, property | Visible property placement refuses without Background; invisible property parameters do not create an image. This says nothing about other procedure writes. | Visible value, invisible product default with agreeing refs, ownership mask and device-bit merge (ADR-0161). | `image.rs:790`; `image/property.rs:75`, `property_images` / `default_of`, default-consensus logic; property test at `image.rs:4159`. |
| Generic strict System2 image | Every present token refuses; absent is not refused by this particular option check, but has no proved token algorithm. | Present option also refuses in this entry point. | `image.rs:644`; `tests/it/system2_image.rs:256`, `explicit_invisible_parameter_policies_never_return_an_uninterpreted_image`. |
| Explicit experimental System2 | Revision 2 refuses None, DefaultValue and absence. Historical revision 1 reproduces old defaults images for DefaultValue/absence; that is reproducibility, not evidence. | Revision 2 admits source-template retention under its separate bounded policy/binding. | `image/experimental.rs:541–561`; `tests/it/experimental_system2_image/background_admission.rs:34–99`. |
| Regular inactive-byte selector | Any present unqualified own-root option blocks this proof, regardless of token; failed proof keeps regular writes. Absent alone is insufficient to qualify. | Same presence fallback. | `code.rs:650` accumulates presence before repeated Options collapse; `image/inactive_selection.rs:185`; [contract](../contracts/inactive-byte-write-selection.md). |

The generic System2 test enumerates `Default`, not `DefaultValue`; the generic
present-token guard covers the latter in code, not an exact-token test assertion.

The phrase “writes no invisible parameter” in historical N5 means no parameter
value overlay, not necessarily address omission. Preserve source Data/Mask and
report actual write ranges. Likewise, an image default is not evidence that a
physical device retained or adopted that value.

## Investigation matrix and competing hypotheses

For each candidate, record exact manufacturer/app/version, namespace, mask,
placement and procedure scope. First experiment scope is Complete download with
no unrelated group-link changes; Partials/Changes, other masks, module instances,
Union, Assign and customer-adjustable interactions require separate rows later.
A refused KNXBench route stays in the coverage matrix: ETS evidence can inform a
future positive implementation, without bypassing today's guard.

Use a byte-aligned exclusive unsigned 8-bit hidden target H and a distinct visible
control V. Choose legal values C=`35h` (53), D=`6Ah` (106), physical P1=`C7h`
(199), P2=`D8h` (216); source template T=`92h` (146) must also differ. V has
current `24h` (36), default `59h` (89), prior `B6h` (182). These are proposed
sentinels, not claims about existing product ranges. Reject or document an
injective replacement set if the chosen product cannot represent them. Record
the effective default per ParameterRef, not just Parameter/@Value. Assign targets
are excluded from the core; a later assignment control uses A=`E1h` (225).

| Cell | Known evidence | Competing hypotheses to discriminate | Required observation |
| --- | --- | --- | --- |
| I-N: explicit None, H hidden | E1 occurrence only; no download algorithm | omit H addresses; write C; write D; retain/write T; read and rewrite P; route/context-specific behaviour | Full ordered memory/property reads and writes, decoded address/bit ownership and payload; compare P1/P2 runs. |
| I-D: explicit DefaultValue, H hidden | E1 spelling, E2 schema default only | Same alternatives; name alone does not establish D | Same; discriminate D from C, P and T. |
| I-A: absent option, H hidden | E2 suggests schema default but binding unproved | equal I-D; equal I-N; equal Background; distinct format/version default | Separate untouched absent source; distinguish no Options from Options without attribute where both are valid. |
| I-B: Background, H hidden | E3 property D; E4 assigned memory A; E5 scoped template T | Placement-dependent selection versus universal rule; template transfer versus actual omission | Reproduce eligible comparator in its original placement; do not impose one Background oracle on all routes. |
| V-N/V-D/V-A/V-B | Visible control for each token, H toggled visible | Hidden policy effect versus failed mapping/download, C normalisation or unchanged-value optimisation | H and V should show independently verified visible-current behaviour. A contrary result invalidates the assumed setup, not the token. |
| P axis, every cell | No physical retention proof (E7) | P survives; allocation fills; restart/application rewrites; explicit writes dominate | Independent prestate and staged physical poststate, only in separately approved hardware phase. |

If a write returns P, correlate prior reads and vary P; a single matching byte
does not show read/merge causation. If T equals D in an unchanged candidate, that
candidate cannot discriminate template from default; report those hypotheses as
unseparated. Never relabel an ambiguous observation as D by token spelling.

## Existing candidate inventory and exact eligibility checks

These are candidates, not a claim that four ETS-importable token variants already
exist. No new corpus census or product acquisition was run.

| Candidate / existing asset | Suitable role | Eligibility before execution |
| --- | --- | --- |
| `crates/knx-productdb/src/image.rs` test `PROGRAM`, property test at 4159, Assign test at 4215 | Existing in-source synthetic fixtures exercise placement, refs, current/default distinction; adapt only in a later authorised implementation/test package | Test-only XML is not an ETS-loadable signed product or independent semantic proof. Map every replacement and ensure distinct sentinels, ownership and Dynamic branch. |
| `crates/knx-productdb/tests/it/experimental_system2_image.rs`, `inactive_xml`; `background_admission.rs` | Namespace20/0025h hidden Q at PAR+2, Parameter default 258 (01 02), QR override 772 (03 04); namespace20/23 refusal/reproducibility controls | Remains synthetic; revision1/2 outputs cannot establish None/DefaultValue semantics. |
| M-0009 10-channel switch/blind actuator, 0701h, E3 | Strongest property Background comparator: drive-time visible/hidden toggle, known C=200/D=120 observation | Resolve exact app ID/version and package/XML hashes from retained private receipt; verify licensed use, own-root Background, agreeing refs, relevant property object/PID/offset/Count and channel mode. Existing 200/120 are not 8-bit sentinels: keep separate property-width case with distinct legal P and recorded byte order. No None/DefaultValue variant is demonstrated. |
| 0705h glass push-button program 018Bh, E4 | Background Assign positive comparator, later interaction control | Resolve full app/package identity and active Assign path. Exclude from clean core unless a target with no Assign/Union/module coupling is independently found; recorded FF is A, not proof of hidden C. |
| M-0001_A-9205-04-9270, 0025h UP258, E5; [existing binding fixture](../../data/system2-validation/up258d12-920504-v2.json) | Existing System2 Background/template comparator; deliberately retain this currently restricted family row | Match original package digest `520d3fcee5b63d079ac7d0bd5e7ce9467ff84cb5cde06ac341b77aba47e3ee0f` and retained application digest in E5/linked evidence. Exact experimental binding/revision, source template, aliases/Union/LegacyPatchAlways must be accounted for. It does not qualify as a clean 070n core or prove other tokens. |

For **each token cell**, eligibility requires all of the following recorded:

1. Lawfully usable original product, project and ETS version/build; signed/importable
   source and exact app identity, hashes and namespace. Verify actual token in
   own `Static/Options`; missing, empty, foreign-qualified and duplicate options
   are different cases. Record raw XML and imported effective option separately.
2. A valid way to obtain that cell: an existing genuine product variant or an
   authorised manufacturer-tool test application legitimately importable by ETS.
   Do not assume changing signed manufacturer XML yields an importable product.
   No suitable None/DefaultValue/absent product is yet established by this package;
   leave those cells BLOCKED_CANDIDATE until this condition is met.
3. Resolve H/V Parameter and ParameterRef IDs, defaults, legal range, width,
   byte order, segment/absolute address or property tuple. Prove H's visibility
   from the effective Dynamic branch and ETS UI/export; keep its stored C after
   hiding, or record ETS's actual normalisation and reject the C/D discriminator.
4. Exclusive whole-byte placement, writable source Mask, no shared ownership,
   Union, module/Repeat offsets, Assign, plug-in, customer-adjustable marker,
   LegacyPatchAlways or opaque transformation affecting H/V. Save mapping evidence.
   A failure moves the candidate to a separately bounded interaction study.
5. Same configuration, procedure scope and state for comparisons. Different
   genuine products are matched observations, not a causal token-only differential.
   Demonstrate valid variants differing only in option for that stronger claim.
6. Sufficient capture coverage for every route that could write H: memory,
   property/function calls, reset/allocation effects, not just image bytes.
   All eligibility fields must be complete or the cell remains blocked.

## Manual RUNBOOK — future execution only after its gates

### Gates and controls

G0: Reviewer accepts this plan's scope; coordinator records the documentation
gate. This does not authorise execution. G1: Owner separately approves named ETS
version, VM/session, lawful inputs, cells, simulator connection and capture scope
for tool observation. A simulator-only session must be isolated from real bus
routing. G2: For physical P/retention, owner explicitly names dedicated test
hardware, target identity, operations (read, seed, Complete download, unload,
allocation, restart as applicable), recovery limits and stop owner under
[WP-12](../open-work/WP-12-field-evidence-and-owner-acceptance.md).
Unlisted operations require another approval. G3: Evidence review and a bounded
implementation contract plus semantic regression oracle are required before any
later code change. Neither G1 nor G2 implies G3.

Use an untouched source/project copy and a visible V in every run. Capture a
known visible-current case before hidden cases. Keep an unmodified Background
comparator and an unchanged-project repeat to expose optimisation/state effects.
Control source-protected/unowned bytes separately from H; they must not be used
as positive parameter-selection evidence. Use no KNXBench execution to “confirm”
ETS semantics in this package.

### Procedure and completion criteria

1. **Freeze the cell manifest.** Complete all candidate checks above; bind hashes,
   app, ETS build, selected mode/scope, H/V mapping and expected hypothesis set.
   Record approvals and capture destination. Completion: no unresolved identity,
   lawful-input or mapping field. Block ineligible cells without running them.
2. **Prepare the isolated observation environment after G1.** Confirm transport
   targets the approved simulator only; record its executable/config hash, memory
   model and property element counts. Initialise P1 for observable read/merge
   effects; simulator P is model state, never a physical-retention measurement.
   Hardware proceeds only after G2, with approved seed/read method and recovery
   readiness. Completion: captured prestate independently confirms P at H/V.
3. **Construct and verify the project state.** With H visible, set C distinct from
   D, save/export and verify the effective values. Toggle only the agreed selector
   to hide H; verify hidden UI state and re-export still retaining C. Keep V
   visible/current throughout. Completion: source default, stored C, visibility
   and physical/model P have independent records. If ETS changes C on hiding,
   report that effect and stop this discriminator rather than assuming old C.
4. **Observe one Complete download.** Start capture before any pre-download
   action; retain all reads, writes, function commands, unload/allocation, task
   controls, LoadCompleted and Restart with responses and chronology. Record ETS
   success/failure and export after the operation. Completion: contiguous raw
   capture and correlation to H/V through all writes, including bulk template
   writes. A successful UI message alone is insufficient.
5. **Decode transfer evidence.** Produce ordered write intervals and owned-bit
   payloads for H/V; separately list overlapping template/property writes, reads
   used in merges and indirect controls. Classify C/D/T/P/other or no addressed
   write. Completion: every event that could affect H is accounted for. A missing
   transfer capture is inconclusive, never “omitted”.
6. **Run matched controls after restoring the approved preconditions.** For each
   eligible token use H visible and hidden, P1 and P2, and two independent repeats
   from the same declared baseline: 4 × 2 × 2 × 2 = 32 runs if all four tokens
   qualify (otherwise mark unrun cells). V remains visible. Repeat absent with
   `<Options />` separately when valid; add a C-only change, e.g. `46h` (70),
   to distinguish stale/cached/current selection where necessary. Re-seed/reload
   only by the approved method; log optimisation/checksum skips as inconclusive
   unless a fresh download can be legitimately forced within approval.
   Completion: matched pairs have no unexplained source/project/prestate drift.
7. **Physical phase, only G2.** Independently read P immediately before mutation.
   At approved observable boundaries record H/V after unload, allocation,
   LoadCompleted and restart, with application/task state and elapsed time. If
   intervening reads alter the procedure, use separately reset matched runs and
   disclose that limitation. If boundaries are inaccessible, report only the
   measured endpoints; do not attribute retention/loss to an unseen stage.
   Completion: distinguish explicit transfer from observed physical change.
   Unknown/uncontrolled P closes only the transfer axis, never retention.
8. **Conclude and archive.** Preserve originals with hashes; produce a public
   redacted matrix and private receipt mapping. Compare independent repeats,
   enumerate surviving hypotheses and unsupported cells, and request a separate
   evidence admission/review. Completion: each conclusion has its cell IDs, raw
   events, scope and non-claims; no new rule is implemented by this procedure.

### Artifact schema

One manifest plus raw captures, project exports, source mapping and derived event
rows per run; use content hashes and relative artifact IDs, not public local paths
or real installation addresses. Keep proprietary payloads and physical identities
private. The reviewer must be able to follow public IDs to authorised originals.

| Record | Required fields |
| --- | --- |
| Manifest | package/source/project hashes; exact app/version/namespace/mask; ETS build; route/placement; token raw/effective/absence form; scope; candidate eligibility; approval reference; environment/config hash; run ID and matched-control IDs |
| Target mapping | H/V Parameter/Ref IDs; source and ref default D; current C before/after hiding; visibility evidence; T; P expected/observed and read method; legal encoding/width/order; address/property/bit ownership; source Mask; excluded interactions |
| Events | monotonically ordered index/time; request/response artifact offset; operation; object/PID/element or address/length; raw bytes; decoded payload; H/V overlap and owned bits; lifecycle stage; capture gaps/errors |
| Physical observations | device evidence ID; stage; independent read artifact; observed bytes; load/task/application state; timing; read invasiveness; unobserved stages explicitly unknown |
| Result | hypothesis C/D/T/P/omit/other; transfer axis supported/inconclusive; physical axis supported/inconclusive/not-run; repeat/visible-control verdict; deviations; permitted scope; remaining hypotheses; reviewer disposition |

### Abort criteria and permitted conclusions

Stop on missing approval, wrong target, real-bus routing during simulator work,
identity/source/hash mismatch, invalid ETS import/signature, unresolved ownership,
C=D/P/T collision, loss of hidden C, unsupported encoding, capture gaps, failed
visible control, unexplained checksum optimisation, timeout/error, unexpected
reset/write scope or inability to restore the approved initial state. Preserve
partial artifacts and record the reason. No blind retry, recovery escalation,
new operation or workaround of KNXBench admission is authorised.

A successful transfer cell permits only: “this ETS build, application/configuration,
placement and scope selected these bits or omitted these writes”. Complete capture
of no addressed write supports transfer omission, not physical preservation.
A separate physical result may state measured P survived the observed procedure
and endpoints on the named hardware; universal retention across unobserved stages,
versions or devices does not follow. Simulator retention earns no physical claim.

Agreement with E3/E4/E5 strengthens only their bounded comparator. Reproducible
None/DefaultValue/absent results can support a later bounded positive selection
contract, including a currently refused route, after independent review and a
semantic regression test. Conflicting results split the coverage matrix by
placement/family/version rather than inventing a universal token rule. Customer-
adjustable, editable Union, broader mutation effects/recovery and N4 remain open.

## Maintained-document audit and remaining gaps

OPEN_WORK, PRG-01 detail, IMPLEMENTATION_STATUS and ROADMAP now point to this
planning continuation rather than treating the historical pause as an indefinite
owner-decision wait. ADR-0183 and the N5 contract retain evidence-before-semantics
and distinguish that safeguard from the positive long-term reconstruction goal.
The historical N5 inventory has a dated successor link; its queued-0702 context
is not reused as current status. The delivered N1–N14 acceptance records stand.

LEDGER has no PRG-01 source-ID row; relevant KL-7 and KL-136 acceptance/hardware
boundaries do not change. KNOWN_LIMITATIONS is generated from the catalogue;
this package changes no runtime limitation or catalogue status, so neither it nor
its retained dossier/hash blocks is edited. Coordinator owns the restart snapshot;
this package deliberately neither reads nor updates it.

Remaining factual gaps: eligible ETS-importable None/DefaultValue/absent variants;
exact private comparator identities/receipts where not public; lawful access to
raw ETS evidence; hidden-C persistence and discriminating byte mappings on each
candidate; token-specific algorithms and format binding; physical P and staged
retention; coverage beyond these finite cells. These are prerequisites or future
observations, not invented product behaviour. No new N4 result is inferred from
this baseline or from another worktree's private recheck.
