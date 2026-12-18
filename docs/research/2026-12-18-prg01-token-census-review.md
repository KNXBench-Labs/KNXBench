# Independent docs-only review — PRG-01 public-source token census (2026-12-18)

Date: 2026-12-18
Reviewer: independent subagent review (docs-only; no experiments, no VM, no bus/hardware access, no implementation authority)
Subject: `docs/research/2026-12-18-prg01-invisible-parameter-token-census.md` on branch `work/prg01-token-census-20261218`, baseline `origin/main` `3585c353f`, plus its four status-cell touchpoints (`.ai/CURRENT_STATE.md`, `docs/IMPLEMENTATION_STATUS.md`, `docs/OPEN_WORK.md`, `docs/open-work/PRG-01-programming-gaps.md`).

## What the package is

A docs-only public-source census answering open question 2 of the 18 December N5 review: which `DownloadInvisibleParameters` token values occur in public KNX application-program XMLs. Claims: real public product XMLs carry explicit `Background`; four OpenKNX release XMLs omit the attribute (schema default `DefaultValue`, one omits `<Options>`); explicit `None`/`DefaultValue` occur only in synthetic fixtures; not lawful-access proof, no approval granted.

## Verification

- Network was available; every pinned source was re-fetched live and reproduces the note's byte size and SHA-256 exactly: selfbus M-013A XML (287468 B, `a71c483f…7436`, one `Background` attribute); all five remaining `Background` table rows (svshi ×3, KnxProjParser ×2, knx-rs ×2 — sizes/hashes match, all `Background`); the `isisdaude/simulator-knx` mirror is byte-identical to the svshi M-0083 file (328650 B, `40b7a6ad…`), so "counted once" is correct; Blizzard26 `knx.xsd` pin (`7147f18b…b2c3`) with line 2049 `use="optional" default="DefaultValue"` and line 1997 `<Options minOccurs="0">` confirmed verbatim; all four OpenKNX release ZIPs re-downloaded with matching ZIP SHA-256, in-archive XML sizes/SHA-256, ApplicationProgram IDs (`M-00FA_A-A030-35-0000` etc.), zero `DownloadInvisibleParameters` attributes, and `<Options>` counts (LogicModule 0, the other three 1) — exactly as tabled.
- Synthetic-fixture claims confirmed live: `tmbo/bussard` `initial_value.app.xml` carries `DownloadInvisibleParameters="None"` with the "Fabricated … no vendor data" header; the two `tests-support/synthetic-products` files carry `Background`; the `XKNX/xknx-editor` fixture carries `DefaultValue` with `CreatedBy="test"`/`ToolVersion="1"`.
- License labels check out via repo APIs: selfbus/KnxProjParser/knx-rs GPL-3.0, svshi MIT; OpenKNX repos span GPL-3.0 and AGPL-3.0, matching the note's "GPL-3.0/AGPL-3.0" phrasing. The knx.xsd pin matches evidence E2's retained digest `7147f18b…b2c3` in the N5 plan.
- Boundaries hold: header line 4 and the scope boundaries explicitly disclaim experiment/VM/bus/hardware/implementation authority, lawful access (eligibility checks 1–6 not satisfied by public copies), and any behaviour/transfer/retention claim; cells stay open pending an owner Go. The excluded M-0064 personal project export is named only as excluded — no private data or path leaks.
- Repo links resolve: all four Related links exist in `docs/research/`; the OPEN_WORK census link and the detail-page anchor resolve. `tools/check_local_info.py --root .` passes, 0 local machine details in tracked/untracked files. Status cells keep only open content plus a brief delivered pointer, consistent with the existing PRG-01 row style; dates (2026-12-18) and baseline hash `3585c353f` are accurate against `origin/main`.

## Open questions

1. The `gh search code` hit counts are not independently reproducible without authenticated GitHub code-search access; the pinned artifacts (the load-bearing evidence) all verify, but the negative claim "no public real product XML with explicit None/DefaultValue" is bounded to those searches — the note states this coverage limit honestly (code search does not index `.knxprod` binaries).
2. Method said XMLs were fetched "at default-branch HEAD", but the table and Reproduce section use commit pins, and some OpenKNX default branches are `v1`, not `main`; the pins are what was verified and they check out, so this was wording looseness rather than a factual error. Addressed by aligning the Method wording with the pins.

## Verdict

**APPROVE WITH COMMENTS** — as documentation only. Every claim that could be checked traces to a live-verified pinned source or is explicitly bounded; the note nowhere converts docs into experiment, implementation, hardware or lawful-access authority, and the status-cell edits follow repo policy.

Comments:

1. Align the Method wording with reality: say the XMLs were fetched at the default branch and pinned to the commits listed in the table/Reproduce section (applied).
2. Keep the "not lawful-access proof / no approval" sentences verbatim in any future edit; they are the load-bearing boundary.
3. The negative search result should stay phrased as "in the searches performed" — do not let it harden into "no such product exists".

## Recommended next doc steps

- Record this review as the review outcome of the census note, then merge on the branch.
- Status cells as edited are sufficient; no LEDGER/KNOWN_LIMITATIONS/runtime-surface changes are warranted.
- Next PRG-01 doc step remains an owner Go naming cell, product, ETS build and scope before any execution record; the census closes only the public-candidate existence question for the `absent` cell.
