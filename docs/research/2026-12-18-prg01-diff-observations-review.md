# PRG-01 differential record — independent review

- **Date:** 2026-12-18
- **Reviewer:** independent docs-only review (subagent), read-only on the worktree
- **Subject:** commit `180394010` on branch `docs/prg01-diff-sim-observations-20261218` (base `origin/main` `4306fe1a0`), adding `docs/research/2026-12-17-prg01-invisible-parameter-differential-observations.md` and updating the investigation plan, PRG-01 detail, `OPEN_WORK.md`, `IMPLEMENTATION_STATUS.md`, `.ai/CURRENT_STATE.md` (PRG-01 block only)

## Verification of claims

Worktree and commit shape (verified with git in the review worktree):

- `git status` clean; diff vs base touches exactly 6 files, all under `docs/` and `.ai/`; +175/−6; no source or test code changed (review question 4: PASS).
- Commit author `KNXBench <github@knxbench.com>`, no co-author trailers.

Numbers and hashes (recomputed independently from the private evidence bundle, read-only):

- All 14 artifact sha256 values quoted in the record's evidence manifest (4 `.knxproj` exports, 6 `run.capture` files, 4 distinct `written-bytes.json` values covering 6 runs) match recomputed `sha256sum` values exactly. One quoted hash, labeled `simulator_gateway` (campaign build, scratch flag), has no counterpart file in the bundle; it is a build hash, not an artifact hash, and the record labels it as such — acceptable, noted as unverifiable-from-bundle.
- Capture byte counts match `wc -c` exactly: cheops R0 251 112, R1/R2 243 692 each; gateway R0 2 234 280, R1 2 233 906, R2 2 232 422. Export sizes match: 407 807 / 407 813 / 408 443 / 413 292 bytes.
- A_Memory_Write_Ext (APCI `fb32`) frame counts: 39 frames in each cheops run (summed count-bytes 1 629, recomputed by parsing the TOOL-> datagrams), and 1 146 frames / 19 212 bytes in each gateway run per the per-run `analysis.json`; the written-byte totals 1 629 (cheops) and 19 212 (gateway) match the record and the per-run byte maps.
- R0→R1 differing bytes recomputed from the six `written-bytes.json` maps: cheops exactly `0x7055` 00→07, `0x8067` 01→00, `0x806b` 00→40, `0x806c` 11→00; gateway exactly `0x701c` 1b→00, `0x880a` 01→00, `0x880b` 35→14. R1→R2 byte-identical in both cells, as claimed.
- Application XML in the exports matches the record's parameter table: Cheops `M-0048_A-7315-11-6882` P-313 `Value="5"`, `Memory Offset="108"` (→ 0x806c at base 0x8000), template byte at offset 108 = `0x00`; selector 0x8067, V 0x80ac (offset 172, template `0x00`, written `14` in all runs). Gateway `M-0007_A-A0C1-11-8DB7-O0002` P-13 `Value="10"` offset 2059 (→ 0x880b), P-12 (selector) offset 2058 (→ 0x880a) `Value="0"`, P-3 offset 2048 (→ 0x8800); template bytes 0x02 / 0x00 / 0x14 respectively (offsets 2048 / 2058 / 2059 in the single `RS-04-00000` segment Data). Record's H/C/D/T columns (17/5/0x00/0x00 and 53/10/0x14/0x14) all reproduce from the XML and the byte maps.
- `DownloadInvisibleParameters` tokens: `None` on the Cheops application program, `Background` on the gateway application program, as claimed.
- Export diffs: r0→r1 and gwbg-r0→gwbg-r1 project XML differ only in the `ParameterInstanceRef`/instance values for the affected parameters; the hidden parameter C's instance ref and value are retained in the post-download export, as claimed.

Claim scope (review question 2):

- The record has an explicit "Scope of these claims" section: transfer axis only for the named ETS build (6.4.1 build 8718), the two product programs, placements and segment base; explicitly "Not established: `DefaultValue` and absent tokens, any ETS read-back, physical retention (no hardware used), token-level rule"; explicit "Simulator only — no bus, no hardware"; explicit "still writes H's address … not as 'omits the address'"; explicit "No KNXBench behaviour change follows". The result table carries a "Physical axis: not run" column. No overclaim found; every limiting sentence checked against the evidence is supported.

Conventions (review question 3):

- No absolute local paths, host names, user names or private evidence paths in any added line of the tracked diff (grep over `git diff origin/main...HEAD` plus `tools/check_local_info.py` run: clean). The record refers to private originals by artifact ID + content hash only.
- Relative links in the touched files resolve to existing files (checked mechanically); two links in `docs/OPEN_WORK.md` that resolve to absent targets are pre-existing at base `4306fe1a0`, not introduced by this commit.
- Status surfaces are consistent with each other and with the record: PRG-01 detail N5 section, `OPEN_WORK.md` row, `IMPLEMENTATION_STATUS.md` row and the `.ai/CURRENT_STATE.md` PRG-01 block all state the same outcome (I-N/I-B observed, hidden slot written with template T, export keeps C, repeat identical; `DefaultValue`/absent/physical axis open; no behaviour change). Other snapshot tracks (stored device-profile consumer, WP-56) are untouched in the diff.
- Package gate receipt `target/package-gates/1797575047306813931/receipt.json` present and green (coordinator-run; not re-run per limits).

## Open questions

1. The `simulator_gateway` campaign-build hash in the manifest cannot be re-verified from the evidence bundle (no binary retained there); acceptable since it is labeled a build hash, but a future record could note where the binary hash is anchored.
2. Carried from the N5 review, still open: raw ETS captures behind the claims remain with the campaign owner; `DefaultValue`/absent cells and the physical axis remain unobserved.

## Verdict

**APPROVE WITH COMMENTS**

1. `docs/research/2026-12-17-prg01-invisible-parameter-differential-observations.md` (manifest table): the `simulator_gateway` build hash is not independently re-verifiable from the evidence bundle; keep the "campaign build, scratch flag" label so readers do not treat it as an artifact hash. Not blocking.
2. All artifact hashes, byte counts, frame counts, written-byte counts, differing bytes/addresses, parameter offsets/defaults/template bytes, tokens and export-diff claims verified against the private evidence; no corrections needed.
3. Scope wording is exemplary — keep the "Scope of these claims" section verbatim in any follow-up record for other cells.

## Recommended next doc steps

- Record this review outcome in the PRG-01 detail N5 section (one-line pointer), mirroring how the N5 review pointer was added.
- Leave runtime/limitation surfaces (`KNOWN_LIMITATIONS.md`, `IMPLEMENTATION_STATUS.md` beyond the PRG-01 row) untouched; the record grants no implementation authority.
- Post-execution records for further approved cells should reuse this record's manifest + scope structure, including a Physical-axis column kept at "not run" until hardware-authorised evidence exists.
