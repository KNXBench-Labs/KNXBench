# WP-11 — Native Linux acceptance

**Status:** In progress: bounded native editor, capture and real-pointer cells recorded; Properties has historical and pinned current-source six-cell pointer counterparts; separate current Navigation height and width counterparts are recorded at 80/100/150% (3 November), with an explicit software-render profile; four File-submenu viewport cells on that old source were observed on 7 November. Broader current-source parity and the wider matrix remain open; twelve native Save As cells and restart/Open on fresh admission source `38d7ad5f5` were recorded on 13 November (not rebound to later runtime changes). Listed in [OPEN_WORK](../OPEN_WORK.md); per-ID status of record is the [ledger](../status/LEDGER.md).

## Task

Record actual native behaviour for named workflows with fictional or
simulator data (no bus contact needed):

- WebKitGTK keyboard, focus, draft and dialog behaviour, including the
  notes, instruction and checked-parameter editors.
- Orca / screen-reader behaviour.
- Wayland save/cancel/overwrite paths and the bus-monitor capture export.
- Application zoom cases on WebKitGTK (KL-130; bounded native controls now
  recorded, remaining pointer/layout/hover matrix open).
- AppImage startup smoke on a newer-Mesa host (issue #6).
- Firefox for the app.

## Consent and scope — 27 October 2026

The owner explicitly authorises desktop control for these bounded native tests
with isolated fictional/simulator data, including keyboard/focus, dialogs, zoom,
save paths and screen-reader checks where available. No bus access or changes
to real projects are authorised. Consent is granted; the first bounded native Alpha 17 slice below is
separate executed evidence, not consent alone. Missing environments remain
explicitly untested.

## First bounded slice recorded — 27 October 2026

The published Alpha 17 AppImage was exercised in an actual isolated native
Wayland/WebKitGTK window. Save/Cancel/Replace, exact note save/reopen before and
after process restart, settings focus wrap/return, 80/150% shortcuts, bounded
keyboard table/pane controls and File submenus have resulting state/file
evidence. See [acceptance and exclusions](../status/2026-10-27-wp11-native-acceptance.md).

At that first cutoff the fictional demo only established checked-editor
`unsupportedXml` refusal and instruction `MissingSource` feedback, not positive
editing. Those historical outcomes remain refusal evidence.

## Positive native editor cells — 27 October 2026

A separate [positive continuation](../status/2026-10-27-wp11-positive-native-editors.md)
uses independently reviewed original fictional source-20 data. It verifies one
declared integer slider's Cancel/Apply/Save/Undo/Redo and native-created-device
plain instruction preview/cancel/confirm/save. Read-only saved-result oracles
and a real native process restart verify slider `7` and exact instruction text.
This is not all checked controls or imported-original instruction editing.
Virtual-key replacement remains unestablished; physical-keyboard comparison
and product-cause attribution are missing.

## Bounded native capture export — 27 October 2026

The [capture continuation](../status/2026-10-27-wp11-native-capture-export.md)
uses one source-bound fictional UDP peer and the actual Alpha 17 backend,
not mocked Tauri/HTTP. Native Export Cancel creates no capture; Save writes
one real received row with JSON-v1 session/loss provenance; overwrite Cancel
preserves exact bytes/mtime and Replace changes only the export timestamp.
Actual heartbeat/disconnect and ordinary native/peer closure are recorded.
The original/replaced JSON and original-source fixture discrimination remain
separate retained evidence. This is one bounded capture cell, not protocol,
hardware, complete bus-history or whole-WP-11 acceptance.

Remaining work includes other controls, imported-original instructions,
virtual-key replacement attribution, keyboard/pointer/layout cells and
vendor-specific EGL/GPU evidence. Orca and Firefox remain untested; their
previously missing environments were not installed by this continuation.
No ledger row is closed.

## Real-pointer drag and hover cells — 28 October 2026

The [pointer continuation](../status/2026-10-28-wp11-native-pointer-cells.md)
drove the real compositor cursor at 80/100/150% with fictional data. Completed
navigation-pane drags follow the pointer and scale correctly. Table column drags
are stable and reversible: exact at 100/150%, fit-stretched at 80%. Topology
device hover keeps its geometry and shows the highlight at all three scales.

**Defect, fixed in source 28 October 2026:** the pane separators and height
splitters did not cancel the `pointerdown` default. In WebKitGTK a drag could
select document text, and later drags then stopped after their first motion
without committing. Both now apply the table column handle's guards: they
cancel the primary `pointerdown` default, block `dragstart`, set
`user-select: none` and take focus; a primary press also clears an existing
selection, as the native press did. Unit tests pin these guards. A Chromium
test checks repeated drags still commit without a selection, but Chromium never
showed the loss, so it also passes without the fix. The
[source-bound native re-check](../status/2026-10-28-wp11-native-separator-recheck.md)
now records 12 cells / 42 real-pointer drags on a fresh build containing the fix,
at 80/100/150%. Repeated ±100 drags and the height splitter complete, including
immediately after selecting text elsewhere; all post-drag selections are empty.
Width settings match each announced value. Pointer-away focus crops show the
accent outline, byte-identical to native keyboard-refocus controls; this is an
observed appearance, not a keyboard-only ring policy assertion. The historical
pre-fix defect remains recorded; the bounded drag-after-selection trigger check
passes. This sequence is not a replay of the exact original +100 then −5
sequence with a live selection before the small return drag.
At that 28 October cutoff, Properties-pane drags, other sizes/themes and the
wider native matrix were still untested; no ledger row was newly closed.

## Properties pointer continuation — 3 November 2026

The [bounded Properties record](../status/2026-11-03-wp11-native-properties.md)
adds six actual Wayland/WebKitGTK cells and 18 separator drags on retained source
`1a4f5a970`, with unchanged executable/frontend/fictional input bytes. At each
80/100/150% scale, repeated drags and a real preselected-text case commit exact
widths to `inspectorPaneWidth`; inverse legs restore 360 and post-drag selections
are empty. All 14 final-run seat receipts and ordinary teardown are verified.
The explicit software-render profile, historical artifact, no Properties restart
test and missing per-zoom image-control matrix remain disclosed. This is not
current-source, AppImage/GPU, Orca/Firefox or whole-WP-11 acceptance; ledger status
is unchanged.

## Current-source navigation-height counterpart — 3 November 2026

The separate [height record](../status/2026-11-03-wp11-current-native-height.md)
and [measurement](../evidence/wp11-current-height-native-2026-11-03.json) record
six cells/18 real vertical legs at 80/100/150%, three real text preselections,
36 before/after native trees and 17 verified seat restores. All recorded height
step observables match the historical receipt. The authenticated retained
Properties-run binary/frontend are reused: actual build source `6ecb69427`,
admission `a5e42a8f0`, complete delta only docs/restart metadata, tracked runtime
code/build/locks/assets equal. No new build or future docs-HEAD runtime claim.

The first zoom setup refused a collapsed target announced 72 before separator
input and remains failed/not accepted. Source/native observation explains the
fresh-profile collapsed default, not a product regression. Only the observed
Workspaces disclosure was expanded; actual 252 was then observed without seeds,
settings changes or oracle reduction. The first selected 100% inverse pair passed
252 → 312 → 252 before the other five cells. Ordinary close and owned teardown
are verified. Height is component-only, with no preference/restart/save claim.
Software-render/session-bus exceptions remain. No full-tree/pixel/focus-policy,
AppImage/GPU/X11/XWayland/Orca/Firefox, other sizes/themes/clamping, or wider
WP-11/KL-130 acceptance follows. Properties/navigation-width/diagnostics/menu and
earlier native records are not upgraded. No production code or ledger status
changed; historical and current Properties records remain distinct.

## Current-source Properties counterpart — 3 November 2026

The separate [current-source record](../status/2026-11-03-wp11-current-native-properties.md)
and [measurement](../evidence/wp11-current-properties-native-2026-11-03.json) bind
the same six-cell/18-leg Properties subset to freshly built source `6ecb69427`,
not a later documentation HEAD. Current executable/147-file frontend hashes and
the unchanged fictional fixture are recorded. The first 100% preselected-text
pair passed 360 → 408 → 360 before the other five cells. The parent audit of 36
full before/after native trees and 18 actual settings byte captures matches all
historical step observables; it does not assert full-tree or pixel parity.
All 14 seat restores, ordinary exit and owned process/window/rule/private-runtime
retirement are verified. No production code changed.

The historical-source Properties record above remains intact. Software-render
flags and the host session-D-Bus/AT-SPI exception remain explicit; this is not
AppImage/GPU, X11/XWayland, internal WebKit sandbox/full host-service attestation,
Orca/Firefox, other sizes/themes, boundary clamping, Properties restart or
save-roundtrip acceptance. Earlier non-Properties cells are not promoted to this
source; broader current-source/native coverage and WP-11/KL-130 remain open.
Ledger status is unchanged.

## Current-source Navigation-width counterpart — 3 November 2026

The separate [width record](../status/2026-11-03-wp11-current-native-navigation.md)
and [measurement](../evidence/wp11-current-navigation-native-2026-11-03.json) add
six cells/24 real pointer legs, three real text preselections, 48 before/after
native trees, 24 actual persisted-width captures and 16 verified seat restores.
All recorded historical width-step observables match. One named 150% clean
short-leg cursor quantization exception remains explicit, not a widened tolerance.
The first selected 100% pair passed 320 → 420 → 320 before the other five cells.

Authenticated source `6ecb69427` artifacts were reused, not rebuilt at admission
`90b85c2fd` or a future docs HEAD. Default 250 and native End/ten-Left preparation
to 320 are separate from this pointer matrix; historical preparation is unknown.
An initially collapsed Project explorer hid the guarded fictional identity and
caused refusal before setup keys. Only that observed native disclosure was then
expanded; no identity guard, settings seed or oracle changed. The refusal remains
failed/unaccepted, not a product bug. A private logging/release fault was blocked
before live input, corrected and independently approved; product code did not
change. Ordinary close/owned teardown are verified. Software-render/session-bus,
no restart/save-roundtrip, no full-tree/pixel/focus-policy and wider native
exclusions remain. Earlier Properties/height/historical evidence is not upgraded;
WP-11/KL-130 and ledger status remain unchanged.

## Native File submenu viewport cells — 7 November 2026

The [viewport record](../status/2026-11-07-wp11-file-submenu-viewport.md) adds
four cells (80%/150% by actual root client 900x800 and 900x560) on pinned source
`6ecb69427`, executed binary `563b9b03`, 147 frontend files. This is the old
source epoch, not current main or Alpha 19 acceptance. The original fourth cell
(150% short) failed on an over-strict harness precondition, not a product defect,
and is retained; only that cell was rerun in a fresh isolated profile after an
independently reviewed harness correction (128 offline tests). Each submenu
returned Escape focus correctly, and 16 post-scroll crops are accepted across
the four cells. Ordinary close, launcher and cleanup exited 0. No product change,
no new zoom/click/scroll policy, no Close pointer-reachability claim. Existing
bounded Properties/navigation records are unchanged. Orca, Firefox,
GPU/AppImage, other sizes/themes and the wider matrix remain outside this
slice; ledger status is unchanged.

## Current-source notes cells — 9 November 2026

The [record](../status/2026-11-09-wp11-current-native-notes.md) and
[measurement](../evidence/wp11-current-native-notes-2026-11-09.json) cover the
notes editor on freshly built source `0b182054a` in an isolated actual
Wayland/WebKitGTK window at 80/100/150% (observed by persisted scale and control
geometry): create, exact save, draft Cancel/Discard with unchanged file hash and
mtime, edit + Save with read-only oracle, reopen, and one real process restart.
Confirm change does not write the note row; the toolbar Save does. Offscreen
controls at 80/150% needed AT-SPI scroll-to; failed and contaminated attempts
are retained. Software-render and shared session-bus exceptions remain. Only the
Project target; not instructions, checked parameters, capture export or whole
WP-11. Ledger status is unchanged.

## Current-source positive editor cells — 9 November 2026

The [record](../status/2026-11-09-wp11-current-positive-editors.md) and
[measurement](../evidence/wp11-current-positive-editors-2026-11-09.json) cover the
native instruction editor and one declared checked integer Slider (original
fictional `M-7FF2`, bounds 0…240) at 80/100/150% on the retained source
`0b182054a` build, reused for admission `bf6065f0f` because the complete
tracked diff is documentation only (no new build). Per zoom: slider draft Cancel
leaves the file unchanged; Apply+Save, Undo+Save and Redo+Save change exactly the
selected raw value; instruction preview/Cancel/discard leaves the saved text and
file unchanged; exact two-line plain text is confirmed, saved and reopened. One
ordinary close and process restart read back the exact final instruction, slider 21
and zoom 150%. Failed and refused attempts (caret, offscreen controls) are retained.
Software-render and shared session-bus exceptions remain. Not other controls,
imported-original instructions, Orca/Firefox/AppImage or whole WP-11; ledger status
is unchanged.

## Current-source capture export cells — 9 November 2026

The [record](../status/2026-11-09-wp11-current-native-capture.md) and
[measurement](../evidence/wp11-current-native-capture-2026-11-09.json) cover the
bus-monitor capture export on the retained `0b182054a` build (reused for
admission `4c427fc0d`: documentation-only tracked diff, no new build) at
80/100/150% in an isolated actual window. A source-bound fictional frame from a
disposable loopback KNXnet/IP peer reaches the real backend after a proven
connected, empty session. Per zoom: chooser Cancel leaves no file; Save writes a
parseable v1 capture with the one row; overwrite Cancel preserves bytes and
mtime; Replace changes only `exportedAt`. Direct-chooser, software-render and
shared session-bus exceptions remain. Not hardware or protocol completeness,
other cells or whole WP-11; ledger status is unchanged.

## Native Save As cells — 13 November 2026

The [source-bound record](../status/2026-11-13-wp11-native-save-as.md) and
[measurement](../evidence/wp11-native-save-as-2026-11-13.json) add twelve actual
native chooser cells on freshly built `38d7ad5f5`: Cancel, Save, overwrite Cancel
and Replace at 80/100/150%. Separate frozen overwrite targets make Cancel checks
valid despite background journal writes. SQLite schema 21, project identity,
exact fictional edits, ordinary restart/native Open and scale 150% persistence
are verified. Source was current at original admission, not rebound to later
CLI-runtime changes. Software-render/shared-service and incomplete screensaver
restoration boundaries remain explicit. Other native cells and whole WP-11 stay
open; no product change or ledger closure follows.

## Acceptance target — owner decision 8 November 2026

The owner chose the simplest complete target. Required are the cells that run
on the development machine under the 27 October consent, with fictional or
simulator data on current source:

- WebKitGTK keyboard, focus, draft and dialog behaviour of the named editors
  (notes, instructions, checked parameters);
- Wayland save, cancel and overwrite paths, including the bus-monitor capture
  export;
- the zoom cells at 80, 100 and 150 %.

Orca and other screen readers, Firefox as the app host, the AppImage on a
newer-Mesa host (issue #6) and other desktops or compositors stay explicitly
untested boundaries. They are documented, not claimed, and need no further
work for WP-11.

## Preview/Cancel focus implementation and observations — 14 November 2026

After focus loss reproduced on `38d7ad5f5`, the
[source-bound result](../status/2026-11-14-wp11-editor-focus-candidate.md) records
request-local exact-initiator restoration, real disabled semantics and no
completion-driven focus stealing or automatic Apply. Independent production
and test-delta reviews approve; focused components 88/88 and browsers 44/44
passed. These are not the final package gate.

Five complete Native01 cells (Notes 80/150%, Instructions 80/100/150%) plus the
newly completed Native05 Notes 100% cell provide six whole cells / twelve focus
predicates across two epochs, not a fresh six-cell run. Native05 passes both
original exact AT-SPI proxy predicates; first Tab leaves the initiating Preview
for Confirm without activating it, and after Cancel for the Properties
separator. Draft text stays exact; full backend, all 43 typed SQLite tables /
84 rows including history and whole file hash/size/mtime remain equal. Apply
was not performed; there is no mutating-HTTP trace proving zero requests.

The actual retained ELF is bound to frozen `9ea3c5a9c-DIRTY` and its 147-file
frontend, not integration base `52559229b` or main-first candidate `994d9bd5d`.
Independent native aggregate review approves that bounded six-cell composition.
The main-first runtime delivery is software-accepted and published as `ea7ac7ae1` (hash mapping 2026-11-22: alpha-22 history; current-main counterpart `6cc02a44c`)
after the complete selected 11-stage package gate (43 nested web stages), with
frozen inputs and checked user data untouched. The focus slice ships in Alpha 22;
no deployment or native source rebinding is inferred.
Native01 remains failed/incomplete as an original attempt; its Notes 100%
partial is discarded, and Native02/03/04 add no valid measured predicates.
Native05's seat restoration and owned teardown are verified without upgrading
earlier partial restoration receipts. Software-render/shared-service exceptions,
other E4 items, earlier persistence/source epochs and whole WP-11/KL-130 remain
open or unchanged; no bus/device/VM or broad environment acceptance follows.

## Slice 1 (binding, 1 December 2026): authenticated release-build run — 2 December 2026

Per the binding owner decisions Q1–Q15 of 1 December 2026 (grill rounds 1–3,
`wp11-slice-plan-2026-12-01.md`), Slice 1 required an authenticated
`knx-desktop` Release build from `origin/main` `acd0d2929` running natively
on Linux with Virtual-Key-Replacement-Attribution evidence.

**Build:** `cargo build --release -p knx-desktop` on `acd0d2929119cbf8a53c93bb4c29f87b49b3a92e`.
Binary SHA256 `a6d48830b020e30cc339fcbf6d402420e71c2dac46d3671f82afe787ec0cb8c6`
(ELF 64-bit LSB pie, x86-64, not stripped).

**Native run (launch v115, 2026-12-02 03:17:33):** Release binary launched
in a user+mount namespace with `/usr/lib` bind-mounted from a staged copy
containing `KNXBench/frontend` (the hardcoded `resource_dir` from
`tauri.conf.json` productName). Process PID 2192309, native Wayland window
(class `knx-desktop`, title `KNXBench`, 2536×1386, `xwayland: 0`).

**HTTP evidence (port 46317):** `GET /` → 200 (4767 b, `<title>KNXBench</title>`),
`GET /index.html` → 200 (4767 b), `GET /healthz` → `ok`,
`GET /assets/index-DFMPLKME.js` → 200 (2428783 b),
`GET /assets/index-3CUBiiNk.css` → 200 (388253 b).

**Rendered UI (grim screenshots, vision-analyzed):** Toolbar with File menu,
Search (Ctrl+K), Commands (Ctrl+Shift+P), Share; sidebar with Navigation >
Workspaces/Diagrams/Settings; main area "Your KNX workspace" with three
cards (New project, Open KNXBench project, Import ETS project); right
Properties panel; status bar (KNXBench, Ready, No connection). The earlier
blank-window root cause was identified as running a Debug build (which loads
`http://localhost:1420`) instead of the Release build.

**Virtual-Key-Replacement-Attribution (launch `v117_atspi`, 2026-12-02):**
Re-launched the same authenticated Release binary (`a6d48830…`) with AT-SPI
enabled (`NO_AT_BRIDGE=0`, `ACCESSIBILITY_ENABLED=1`) on `HEADLESS-1`
(workspace `11`, `xwayland: false`; `DP-2` untouched), created a fictional
project and installed `native-slider.knxprod` (`M-7FF2`) via the native UI,
and measured all **9 cells** (`{100%, 80%, 150%} × {Notes, Instructions,
Checked Parameter}`):
- Wayland virtual-key replacement (`wtype` `Ctrl+A` → `BackSpace` → typing):
  **9/9 `clean_replacement`** with **9/9 Q12 focus preserved** (`focused` true
  across every step).
- Pure-`wtype` end-to-end save (no `EditableText` after typing): Notes
  (`PURE_WTYPE_NOTE_100`), Instructions (`PURE_WTYPE_INSTR_100`, incl.
  `Preview` → `Edit` roundtrip preserving text and focus), and Checked Parameter
  (`77`) all committed via `Apply change` and persisted to SQLite `.knxdb`
  (SHA-256 `7dc668c2…`).
- AT-SPI `generate_keyboard_event` (Q14): returned `True` over D-Bus but
  delivered **zero keystrokes** to WebKitGTK on Wayland (`delivered: false` in
  all 3 editors); recorded as a documented environment boundary.
- Teardown verified: zero leftover `knx-desktop`, `WebKitWebProcess`, or
  `WebKitNetworkProcess` processes.

**Retained failures (Q14):** `launch2.log` through `launch_s1_v114.log` (and
`v115`/`v116` `NO_AT_BRIDGE=1` runs) remain preserved unchanged in the evidence
directory documenting the iterative diagnosis.

Status & structured evidence: `docs/status/2026-12-02-wp11-virtual-key-attribution.md`,
`docs/evidence/wp11-virtual-key-attribution-2026-12-02.json`, and
`<profile-scratch>/2026-12-01-wp11-s1-virtual-key-attribution/`.

## Slice 2 (binding, 1 December 2026): imported/fictional original instructions — 2 December 2026

Using the same authenticated `knx-desktop` Release build (`a6d48830…`,
`acd0d2929` tracked-input equivalent to `origin/main` `9d6e9d595` per Q11 —
zero non-docs diff), imported a 100% fictional `.knxproj` fixture
(`fictional-imported-instructions.knxproj`, SHA-256 `abcd9837…`, schema `20`,
multiline UTF-8 `<InstallationHints>`) strictly through the native UI
(`Import ETS project` → `Save As`) and exercised **100%**, **80%**, and
**150%** zoom plus a clean restart (`s2_launch1`, `s2_launch2` on `HEADLESS-1`
workspace `11`; `DP-2` untouched; zero leftover processes):
- Overlay hint (`Editing creates an overlay over the imported original instructions.`)
  verified; `Cancel` left `.knxdb` SHA-256/mtime unchanged at all 3 zoom levels.
- Multiline UTF-8 `wtype` overlay edit → `Preview` → `Edit` → `Apply change` →
  `Save`, `Undo` + `Save` (`0` override rows), `Redo` + `Save`, and
  `Restore original` + `Apply change` + `Save` (`0` override rows) verified at
  80/100/150% while `devices.device_instructions` preserved the imported original.
- Clean restart reopened `.knxdb` with identical SHA-256 (`1780d980…`), intact
  150% overlay, and working post-restart `Restore original`.

Status & structured evidence: `docs/status/2026-12-02-wp11-imported-original-instructions.md`,
`docs/evidence/wp11-imported-original-instructions-2026-12-02.json`, and
`<profile-scratch>/2026-12-02-wp11-s2-imported-instructions/`.

## Done when

Native actions and resulting files/states are recorded for each tested cell;
unsupported environments stay explicit. Chromium, Broadway startup and a mock
Tauri runtime are not substitutes. Not a GTK4 port or new window policy.

## References

[KL-020](../limitations/KL-020-overlay-accessibility-evidence.md) ·
[KL-130](../limitations/KL-130-ZOOM-application-zoom.md) ·
[AppImage launcher](../APPIMAGE_LAUNCHER.md) ·
[history](../history/OPEN_WORK_2026-10-25.md#wp-11--native-linux-acceptance)
