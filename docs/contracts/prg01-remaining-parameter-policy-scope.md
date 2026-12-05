# PRG-01 remaining parameter policies: scope and refusal rule

Status: **scoping contract, no code change**, 21 November 2026; planning
continuation and confirmed owner decisions recorded 4 December 2026 in the
[investigation plan](../research/2026-12-04-prg01-download-invisible-investigation-plan.md). Evidence:
[research](../research/2026-11-21-prg01-n5-remaining-parameter-policy-evidence.md);
decision: [ADR-0183](../adr/0183-prg01-remaining-parameter-policies-need-evidence.md).
Related: [customer-adjustable](customer-adjustable-write-admission.md),
[inactive bytes](inactive-byte-write-selection.md).

## Goal and first investigation (4 December 2026)

Q1–Q12, including corrected Q4, are recorded in the investigation plan. The
long-term goal is functional reconstruction of ETS programming/download behaviour
for PRG-01's non-Secure scope, including currently refused cases, through an
independent KNXBench architecture. Refusal expansion alone does not meet it.
Delivered software keeps its bounded acceptance; N4/N5/N6/N14 remain open.
First investigate `None`, `DefaultValue` and absence with `Background` as a
placement-specific comparator. Customer-adjustable and editable Union rules
follow separately. This package authorises documentation only; individual ETS
observations, VM/hardware operations and implementation need separate scope and
approval as applicable. New research needs a concrete new source/access, not a
repeat of the general search.

## Rules

1. **Refuse rather than guess.** Until the evidence named in the research record
   exists, KNXBench adds no behaviour for: further `DownloadInvisibleParameters`
   tokens, customer-adjustable markers outside the contract's contexts, editable
   Union cases or storage-survival claims.
2. **Unchanged baselines stay authoritative.** `Background` is the only
   invisible-parameter policy that acts (ADR-0161, ADR-0171); other present
   values add no general invisible-parameter overlay on regular Easy3/070n;
   source-template bytes can still be transferred. Generic strict System2
   refuses every present token. Its explicit experimental revision-2 route
   separately requires Background; DefaultValue/absence refuse and revision-1
   defaults remain historical reproduction only. Absence does not imply a
   proved default algorithm. Present options also block the separate regular
   inactive-byte omission proof, leaving regular writes unchanged.
   Customer-adjustable presence in admitted contexts refuses regular writes.
   Inactive whole-byte omission keeps its byte-precise fallback.
3. **Admission needs a named artifact.** A later increment may widen a policy
   only when it cites (a) a scope-matched ETS observation or primary-source statement and (b)
   a simulator test whose RED fails on the old behaviour. A simulator test alone
   never justifies new write semantics. Catalogue occurrence, schema legality
   and demonstrated download effect are separate evidence levels. A bounded
   software selection rule may be accepted while physical storage retention
   remains open; physical retention through unload/allocation/restart needs its
   own evidence. Unknown prior physical bytes permit transfer conclusions only.
4. **Wording.** "KNX-compatible, hardware-untested". Never "certified" or "full
   ETS compatibility". `regular-070n-exclusive-inactive-storage-survival` stays
   OPEN and is not claimed by any simulator result.

## Verification of this scope

Document-only. The existing pins that make rule 2 testable are the unit tests
in `knx-productdb` `image.rs` (no general hidden overlay; Background Assign and
property defaults), `tests/it/system2_image.rs` (generic refusal) and
`tests/it/experimental_system2_image/background_admission.rs` (revision-specific
admission) and the
customer-adjustable suite; they are unchanged and were not rerun for this
document.
