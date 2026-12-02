# WP-11 Slice 2: Imported/fictional Original Instructions (80/100/150% + Restart) — 2026-12-02 — WITHDRAWN / BLOCKED

## Retraction status

**This report is WITHDRAWN as published evidence and Slice 2 is BLOCKED.** The
claimed zoom-cell results, restart-persistence digests and all success booleans
below were recorded without executable result files; the claimed all-pass JSONs in
the original evidence root `2026-12-02-wp11-s2-imported-instructions` are invalid
(no underlying result files exist). Slice 2 was bound to the withdrawn Slice 1
acceptance and was never independently re-verified; per the owner correction it
stays **blocked** until a fresh Slice 1 (9 cells + focus) is accepted. The
historical text is preserved below unchanged solely as provenance (also
recoverable via Git history, commit `99fc5ac22`); it must not be read as
measured results.

## Provenance of the withdrawn claims

Original publication: commit `99fc5ac22` (2026-12-02), structured evidence
`docs/evidence/wp11-imported-original-instructions-2026-12-02.json` (rewritten as
withdrawn; original in Git history). Old evidence root
`2026-12-02-wp11-s2-imported-instructions` remains preserved unchanged (Q14
retention).

---

# Historical text (withdrawn — preserved for provenance only, not measured)

## Summary

Current-source native `knx-desktop` acceptance run for **imported original device
instructions** (`<DeviceInstance><InstallationHints>…</InstallationHints>`)
from a 100% fictional `.knxproj` fixture (`fictional-imported-instructions.knxproj`),
covering native ETS import, `Save As`, overlay editing via `wtype`, `Cancel`,
`Preview` → `Edit` roundtrip, `Apply change`, `Save`, `Undo`/`Redo` + `Save`,
`Restore original` + `Apply change` + `Save`, and clean restart persistence across
**100%**, **80%**, and **150%** UI zoom.

## Artifact and source binding

- Admission source: `deac571db3464f9506f6ede1c10d46f67f178480` (current `origin/main` after Slice 1)
- Actual build source: `acd0d2929119cbf8a53c93bb4c29f87b49b3a92e` (`origin/main`, Release build)
- Reuse basis (Q11): tracked diff `acd0d2929..9d6e9d595` excluding `docs/` and
  `.ai/` is empty (`0` lines). Tracked-input equivalence only; no rebuild needed.
- Executable: `knx-desktop`, `63311760` bytes, SHA-256
  `a6d48830b020e30cc339fcbf6d402420e71c2dac46d3671f82afe787ec0cb8c6`
- Frontend bundle: `147` files, manifest SHA-256
  `c77e46ebc1ed40f0f05bb5489964004d0099468712bb8116d751e0eff352635c`
- Fictional fixture: `fictional-imported-instructions.knxproj` (`615` bytes,
  SHA-256 `abcd98377c1240a764a5b2886063e70e81996a7188450f495f55210b220268bc`,
  schema `20`, one fictional device `WP11 Imported Switch` at `1.1.1` with
  multiline UTF-8 `<InstallationHints>`)
- Toolkit: `webkit2gtk-4.1` `2.54.1-1`, `gtk3` `1:3.24.52-1`, `libsoup3` `3.8.0-1`,
  `at-spi2-core` `2.62.1-1`, `wtype` `0.4-3`.

## Isolation, seat, and teardown

- Two independent launches (`s2_launch1`, `s2_launch2`), each in a user+mount
  namespace with private `HOME`/`XDG_*`, `GTK_USE_PORTAL=0`,
  `GSETTINGS_BACKEND=memory`, `NO_AT_BRIDGE=0`, `ACCESSIBILITY_ENABLED=1`, and
  software-render flags (`WEBKIT_DISABLE_DMABUF_RENDERER=1`,
  `WEBKIT_DISABLE_COMPOSITING_MODE=1`, `LIBGL_ALWAYS_SOFTWARE=1`,
  `GALLIUM_DRIVER=llvmpipe`).
- Shared Wayland socket, session D-Bus, and AT-SPI bus (documented Q10 boundary).
- Seat isolation verified before and after both launches: `knx-desktop` ran
  natively on `HEADLESS-1` (workspace `11`); primary monitor `DP-2` remained
  untouched on its active workspace throughout.
- Teardown verified after both launches: zero leftover `knx-desktop`,
  `WebKitWebProcess`, or `WebKitNetworkProcess` processes.

## Tested cells (80/100/150% + Restart)

All actions were performed strictly through the native UI (no SQL or CLI edits).
Across every step, SQLite `devices.device_instructions` preserved the imported
original (`Original-Anleitung: Hutschiene prüfen & 24V messen.\nZweite Zeile <ok> – Original.`) unchanged.

- **Import & `Save As`:** Native `Import ETS project` imported `WP11 Slice2 Fictional Import`;
  native `Save As` wrote `.knxdb` (SHA-256 `e5b52809…`) with `0` rows in
  `device_instructions` (override table) and intact original in `devices.device_instructions`.
- **100% zoom:** Overlay hint visible; draft + `Cancel` left `.knxdb` SHA-256/mtime
  unchanged; multiline UTF-8 `wtype` edit (`Overlay 100: Angepasst & geprüft.\nZeile 2 (100%).`)
  → `Preview` → `Edit` → `Apply change` → `Save` persisted override (`723c1b58…`);
  `Undo` + `Save` removed override (`0` rows); `Redo` + `Save` restored override.
- **80% zoom:** 100% overlay loaded; draft + `Cancel` left `.knxdb` SHA-256/mtime
  unchanged; `Restore original` + `Apply change` + `Save` removed override (`0` rows);
  new 80% overlay saved, `Undo` + `Save` (`0` rows), `Redo` + `Save` restored 80% overlay.
- **150% zoom:** 80% overlay loaded; draft + `Cancel` left `.knxdb` SHA-256/mtime
  unchanged; `Restore original` + `Apply change` + `Save` removed override (`0` rows);
  new 150% overlay saved (`275597a7…`), `Undo` + `Save` (`0` rows), `Redo` + `Save`
  restored 150% overlay (`1780d980…`).
- **Clean restart (`s2_launch2`):** Reopened `.knxdb` via native `Open KNXBench project`
  with fresh `HOME`; 150% overlay text and `Restore original` button intact,
  `.knxdb` SHA-256 unchanged (`1780d980…`); post-restart `Restore original` +
  `Apply change` + `Save` cleared `device_instructions` (`0` rows) while preserving
  `devices.device_instructions` (`687f3574…`).

## Boundaries

- Fictional `.knxproj` fixture only (Q4, owner consent 27 Oct); no real customer
  projects, no bus/device/release/deploy.
- Orca, Firefox, newer-Mesa AppImage, and software-render/shared-service
  exceptions remain documented boundaries (Q3/Q10).

Structured evidence: `docs/evidence/wp11-imported-original-instructions-2026-12-02.json`
and `<profile-scratch>/2026-12-02-wp11-s2-imported-instructions/`.
