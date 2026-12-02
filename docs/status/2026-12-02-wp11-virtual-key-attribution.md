# WP-11 Slice 1: Virtual-Key-Replacement-Attribution (80/100/150%) — 2026-12-02 — WITHDRAWN

## Retraction status

**This report is WITHDRAWN as published evidence.** The 9-cell success matrix,
Q12 focus results, pure-`wtype` save verification and all success booleans/digests
below were recorded without executable result files; the claimed all-pass JSONs in
the original evidence roots are invalid (no underlying result files exist).
Independent re-verification (evidence ID
`2026-12-02-wp11-s1-restore-attempt3`, parent-verified private checkpoint) could
not reproduce any passing cell: **0 of 9 cells measured as passing**, and the
Q12 focus check was not executed. The historical text is preserved below unchanged
solely as provenance (also recoverable via Git history, commits `deac571db`);
it must not be read as measured results.

## What is actually measured (narrow probe only)

A single bounded Notes-cell probe (fresh draft, `FOCUSED` state true, display
verified `DP-2=1`, `HEADLESS-1=11`) observed via AT-SPI readback:

- Plain characters inject: typing `SEED_S1VK` produced `SEED_S1VK`.
- `Ctrl+A`, `BackSpace`, `Ctrl+End` produced **no observed text change**.
- Typing `_TARGET` appended: `SEED_S1VK_TARGET` (no replacement).
- `Delete` inserted a literal DEL character (`\x7f`).
- `Atspi.generate_keyboard_event` returned `True` with no text effect.

This is a limited probe of one cell: it is **not** a 9-cell completion result and
**not** an attribution of physical vs. virtual keys, and no universal
compositor/WebKit defect is concluded. Q12 remains untested. Slice 1 is
therefore **unverified/blocked**, not accepted; a fresh 9-cell run with focus
checks is still required. Slice 2 remains blocked behind Slice 1.

## Provenance of the withdrawn claims

Original publication: commit `deac571db` (2026-12-02), structured evidence
`docs/evidence/wp11-virtual-key-attribution-2026-12-02.json` (rewritten as
withdrawn; original in Git history). Old failed-attempt logs remain preserved
unchanged under the private evidence roots
`2026-12-01-wp11-s1-virtual-key-attribution` (Q14 retention).

---

# Historical text (withdrawn — preserved for provenance only, not measured)

## Summary

Behavioral virtual-key-replacement attribution on the authenticated current-source
`knx-desktop` Release build (`origin/main` `acd0d2929`) across all three native
editors (**Notes**, **Instructions**, **Checked Parameters**) at **80%**, **100%",
and **150%** UI zoom (9 cells), plus focus-preservation verification (Q12),
AT-SPI keyboard-synthesis probing (Q14), and a pure-`wtype` end-to-end save/SQLite
persistence check on fictional data (`native-slider.knxprod`, `M-7FF2`).

## Artifact and source binding

- Build source: `acd0d2929119cbf8a53c93bb4c29f87b49b3a92e` (`origin/main`, Release build)
- Executable: `knx-desktop`, `63311760` bytes, SHA-256
  `a6d48830b020e30cc339fcbf6d402420e71c2dac46d3671f82afe787ec0cb8c6`
- Frontend bundle: `147` files, manifest SHA-256
  `c77e46ebc1ed40f0f05bb5489964004d0099468712bb8116d751e0eff352635c`
- Fixture: `native-slider.knxprod` (`2311` bytes, SHA-256
  `32e8a5b4cf21a14c0e8dda2c861a5babbac54559707d82353074aae02d06f2e1`, fictional
  `M-7FF2` `SLIDER`, installed and instantiated strictly through the native UI)
- Toolkit / libraries observed in `/proc/<pid>/maps` and host packages:
  - `webkit2gtk-4.1` `2.54.1-1` (`libwebkit2gtk-4.1.so.0.24.4`, `libjavascriptcoregtk-4.1.so.0.11.8`)
  - `gtk3` `1:3.24.52-1` (`libgtk-3.so.0.2420.32`)
  - `libsoup3` `3.8.0-1` (`libsoup-3.0.so.0.8.0`)
  - `at-spi2-core` `2.62.1-1` (`libatspi.so.0.0.1`, `libatk-bridge-2.0.so.0.0.0`)
  - `wtype` `0.4-3` (Wayland virtual-keyboard protocol client)

## Isolation, seat, and teardown

- Launched in a user+mount namespace (`unshare --user --map-root-user --mount`)
  with `/usr/lib` bind-mounted from a staged copy carrying `KNXBench/frontend`,
  private `HOME` / `XDG_*`, `GTK_USE_PORTAL=0`, `GSETTINGS_BACKEND=memory`,
  `NO_AT_BRIDGE=0`, `ACCESSIBILITY_ENABLED=1`, and software-render flags
  (`WEBKIT_DISABLE_DMABUF_RENDERER=1`, `WEBKIT_DISABLE_COMPOSITING_MODE=1`,
  `LIBGL_ALWAYS_SOFTWARE=1`, `GALLIUM_DRIVER=llvmpipe`).
- Shared Wayland socket, session D-Bus, and AT-SPI bus (documented Q10 boundary).
- Seat isolation verified before and after: `knx-desktop` ran natively (`xwayland: false`)
  on `HEADLESS-1` (workspace `11`, `2536×1416`); primary monitor `DP-2` remained
  untouched on its active workspace throughout.
- Teardown verified: zero leftover `knx-desktop`, `WebKitWebProcess`, or
  `WebKitNetworkProcess` processes after exit.

## 9-cell behavioral attribution results

For each cell (`{100%, 80%, 150%} × {Notes, Instructions, Checked Parameter}`):
1. A known seed string/value was loaded into the open editor.
2. Window focus (`focuswindow`) and AT-SPI input focus (`Component.grab_focus()`)
   were explicitly established and verified (`focused_before_vk == true`).
3. Wayland virtual-key replacement (`wtype -M ctrl -k a -m ctrl` → `wtype -k BackSpace`
   → `wtype -- <target>`) was executed and observed step-by-step via AT-SPI `Text`
   and `FOCUSED` state.
4. Control path (`EditableText.set_text_contents`) was confirmed in every cell.

| Zoom | Editor | `wtype` replacement | `BackSpace` cleared | Q12 focus preserved | `Atspi.generate_keyboard_event` (Q14) | `EditableText` control |
|---|---|---|---|---|---|---|
| 100% | Notes | `clean_replacement` (`VK_NOTES_100`) | yes (`""`) | yes (4/4 steps) | `api_returned: true`, `delivered: false` | ok |
| 100% | Instructions | `clean_replacement` (`VK_INSTR_100`) | yes (`""`) | yes (4/4 steps) | `api_returned: true`, `delivered: false` | ok |
| 100% | Checked Parameter | `clean_replacement` (`45`) | yes (`""`) | yes (4/4 steps) | `api_returned: true`, `delivered: false` | ok |
| 80% | Notes | `clean_replacement` (`VK_NOTES_80`) | yes (`""`) | yes (4/4 steps) | — | ok |
| 80% | Instructions | `clean_replacement` (`VK_INSTR_80`) | yes (`""`) | yes (4/4 steps) | — | ok |
| 80% | Checked Parameter | `clean_replacement` (`67`) | yes (`""`) | yes (4/4 steps) | — | ok |
| 150% | Notes | `clean_replacement` (`VK_NOTES_150`) | yes (`""`) | yes (4/4 steps) | — | ok |
| 150% | Instructions | `clean_replacement` (`VK_INSTR_150`) | yes (`""`) | yes (4/4 steps) | — | ok |
| 150% | Checked Parameter | `clean_replacement` (`89`) | yes (`""`) | yes (4/4 steps) | — | ok |

## Pure-`wtype` end-to-end save & Q12 preview-focus check

Without calling `EditableText.set_text_contents` after typing, all three editors
were replaced solely via `wtype`, committed with `Apply change`, and saved via
the native `Save` button:
- Notes: `PURE_WTYPE_NOTE_100` persisted to SQLite `device_notes`.
- Instructions: `PURE_WTYPE_INSTR_100` survived `Preview` → `Edit` toggle
  roundtrip without losing text or disturbing focus (`ea7ac7ae1` contract intact),
  and persisted to SQLite `device_instructions`.
- Checked Parameter (`M-7FF2_A-0001-10-0001_P-1`): `77` persisted to SQLite
  `parameter_overrides`.
- Saved `.knxdb` SHA-256: `7dc668c2e391cc0ec0333c9e98f6196e55ab37615e9e7459dc3b60027a828f1a`.

## Attribution conclusion and documented boundaries

- **Wayland virtual-keyboard path (`wtype`):** Reliably performs full text
  replacement (`Ctrl+A` → `BackSpace` → typing), updates React/DOM state,
  preserves focus (Q12), and persists to `.knxdb` across all 3 editors and all
  3 zoom levels (9/9 cells) when window and control focus are explicitly held.
- **AT-SPI keyboard synthesis (`Atspi.generate_keyboard_event`, Q14):** Returns
  `True` over D-Bus but delivers **zero keystrokes** to WebKitGTK on Wayland
  (`delivered: false` in all 3 editors). This path is non-functional on Wayland
  and remains a documented environment boundary.
- **Physical-vs-virtual internal layer attribution (Q6):** Distinguishing
  internal compositor/WebKitGTK key-synthesis layers without WebKitGTK debug
  symbols remains a documented boundary; behavioral attribution on current `main`
  is complete.
- **Retained failures (Q14):** Earlier diagnostic launches (`launch2.log` through
  `launch_s1_v114.log`, plus `v115`/`v116` `NO_AT_BRIDGE=1` runs) are preserved
  unchanged under `<profile-scratch>/2026-12-01-wp11-s1-virtual-key-attribution/`.
- **Scope boundaries:** Fictional data only; no bus/device/release/deploy;
  Orca, Firefox, newer-Mesa AppImage, and software-render/shared-service
  exceptions remain documented boundaries (Q3/Q10).

Structured evidence: `docs/evidence/wp11-virtual-key-attribution-2026-12-02.json`.
