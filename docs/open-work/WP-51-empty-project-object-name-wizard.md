# WP-51 — Wizard for empty project-object names

Owner request: 24 November 2026, approved naming-wizard interview decisions
Q1, Q2 and Q4–Q17; Q18 requests this independent work package.
Status: DONE with documented boundaries (owner decision 30 November 2026). All slices 51.1a–51.6 are on `main`, all 13 acceptance-matrix rows are ticked and the user guide is published. Boundaries that stay: a real desktop file chooser and the Tauri webview are unverified (headless Chromium only); project and installation names stay manual (no verifiable source, see below); web lint is Oxlint correctness rules, not ESLint. Earlier slice history follows. Original status line: Partial in progress — slices 51.1a–51.1c and 51.2a–51.2c published (`c6c6cfbcf` after independent re-review APPROVE and a green change-scoped package gate); 51.3a (web wizard dialog and manual entry) is published (`a3af339e1`); 51.3b (automatic opening and Later) is published on `main` (`13e5cb946`..`688eb5aeb`); 51.3c (Q17 read-only rule) is published on `main` (`1510e8883`, `e210ed533`); 51.3d (Q2 device-name display in the web consumers) is published on `main` (`8be1e12f8`..`5c89c93fc`; the filter follow-up is a work-branch candidate, pending review); the rest of 51.3, 51.4 and the Wizard as a whole are not complete.
Slice 51.1a covers validated, reversible name-only domain commands for Project (`RenameProject` / `RestoreProjectName`) and Project Function (`RenameFunction` / `RestoreFunctionName`), unambiguous Function ID resolution, native working-history snapshot replay/roundtrip coverage, and diagnostic allowlist wiring. Slice 51.1b adds validated structural renames and exact Restore*Name inverses for Installation, all 11 supported BuildingPart kinds, Area, Line and GroupRange. Slice 51.1c records the verified Q9 source/model/name constraints audit and adds the structured provenance data model and deterministic, strictly read-only missing-name detection across all Q9 entity types in `knx-edit::missing_names` (backed by shared `knx_core::names::is_blank_name`). Slice 51.1c did not include recipes or wizard/Apply paths; the bounded 51.2a successor below adds recipes only.
Blocked by: None (WP-51 and WP-52 are independent).

## Source report and evidence limits

The owner requested a wizard that proposes and, after explicit confirmation,
really renames unnamed project objects. This record translates the finished
Q1–Q18 interview into public requirements; private interview material and project
data are not reproduced. The reporter's ETS project and screenshots have not
been reproduced or validated here. This is not a proven fix for that project.
Source observations were read-only and bounded; the anchors below were checked
against current source at `8ab381831afffc42c25326747bb6775c5ba9e90f`, 24 November
2026. No build, test, import or runtime experiment was performed for this intake.

## Requested outcome

An end-to-end, context-aware wizard for genuinely missing project-object names:
detect, explain, preview, select/edit, explicitly apply validated real names,
undo, save and reopen. It covers every Q9 entity below, not just devices or GAs.
Device names must appear uniformly in topology, device list/editor and GA
assignment/selection, with physical addresses still identifiable (Q2). IDs and
addresses remain stable. An address or display fallback alone is not a rename.

## Existing verified base

All links are repository-relative source anchors at the recorded base, not
claims that the requested feature exists:

- [Literal GA recipe intent and limits](../../crates/knx-edit/src/name_recipe.rs#L16)
  and [prefix/suffix construction](../../crates/knx-edit/src/name_recipe.rs#L152):
  the existing engine concatenates literals around GA names. It is **not** the
  context-aware suggestion engine requested here.
- [Candidate stack, stale snapshot and write-before-publish](../../crates/knx-edit/src/name_recipe.rs#L195):
  rejects snapshot/revision conflicts, applies to clones, persists native working
  history before publishing. [Batch construction](../../crates/knx-edit/src/name_recipe.rs#L176)
  and [core batch rollback](../../crates/knx-core/src/command.rs#L3914) are reuse
  foundations, not a second undo implementation to replace.
- [Server preview](../../apps/knx-server/src/name_recipe_routes.rs#L159),
  [confirmation and apply](../../apps/knx-server/src/name_recipe_routes.rs#L220)
  and [native/session-only result](../../apps/knx-server/src/name_recipe_routes.rs#L273)
  provide preview identity, expiry, revision and persistence patterns.
  [GA toolbar entry](../../apps/knx-web/src/BulkActionToolbar.tsx#L84) is currently
  GA-only, not the requested project-wide entry.
- [Device/GA validated rename and old-name restore](../../crates/knx-core/src/command.rs)
  distinguish edited names from undo of imported text. Published slice 51.1a
  adds Project and Function name-only commands. Slice 51.1b extends this pattern
  to installations, all supported building kinds, areas, lines and group ranges:
  edited names pass `validate_edited_name`; dedicated restore commands retain
  exact imported names, including invalid historical text. Missing or duplicate
  target identities refuse mutation and name lookup. Labels may repeat. These
  are backend foundations; discovery, preview and Apply wiring remain open.
- Entity bases: [project name](../../crates/knx-core/src/project.rs#L231),
  [installation](../../crates/knx-core/src/installation.rs#L15),
  [device name/description](../../crates/knx-core/src/device.rs#L20),
  [building type/number/parent](../../crates/knx-core/src/building.rs#L13),
  [topology names/addresses](../../crates/knx-core/src/topology.rs#L12),
  [group ranges and GA descriptions](../../crates/knx-core/src/group.rs#L12),
  [function details versus member labels](../../crates/knx-core/src/function.rs#L30).
  Empty function-member labels can be normal; they are not wizard targets.
- Reuse [WP-49](WP-49-ui-sdk-behavior-pilot.md) and the existing
  [Overlay shell](../../apps/knx-web/src/Overlay.tsx#L18) for dialog focus,
  background isolation and dismissal; [focus restoration](../../apps/knx-web/src/Overlay.tsx#L107)
  needs an explicit surviving return target when the opener disappears. Recheck
  WP-49's pending policy decisions at implementation time; this package does not
  decide them or claim its review/acceptance.

## Authoritative owner decisions

These Q numbers belong to the 24 November naming interview, not WP-49's questions.

| Decision | Binding requirement |
| --- | --- |
| Q1 | Wizard for empty names across devices, rooms, GAs and all Q9 objects; proposals become real project names only after an explicit preview confirmation, not display-only fallbacks. |
| Q2 | Use the confirmed device name consistently in topology, list/editor and GA assignment/selection; retain the recognizable physical address. |
| Q4 | Check after import and on project open. If eligible candidates exist, automatically open the wizard at most once per project session; provide Later and a manual “Fill missing names” entry. Q17's read-only exception suppresses automatic opening. |
| Q5 | Only missing, empty or whitespace-only names qualify. Preserve every nonempty name, including defaults, placeholders and address-based names; no unsolicited cleanup. |
| Q6 | Suggest only from existing project/product evidence, with visible provenance. Never invent a location or function; require manual input without a basis. |
| Q7 | Editable preview grouped by object type with context and stable identifier, individual/group selection; only explicit Apply changes the project. |
| Q8 | Selected names apply atomically as one undoable batch. Never overwrite changes since preview; addresses, assignments and parameters are unchanged. |
| Q9 | Include project/installations, building parts, devices, topology areas/lines, group ranges/GAs and project functions. Exclude product/manufacturer data, communication-object text and labels of individual function memberships. |
| Q10 | Device recipe: location path – product designation; product alone if location is absent; existing device description if product is absent. Show missing evidence; without a usable basis require manual input. |
| Q11 | GA recipe: unambiguous function/role/location context, alternatively an existing GA description. Conflicting context requires manual input. DPT alone is insufficient. |
| Q12 | Building-part recipe: actual number plus type. Without a basis require manual input; never invent room purpose. |
| Q13 | Duplicate names are allowed and visibly warned, not blocked or silently numbered. Distinguish by stable IDs/context; no automatic suffixes. |
| Q14 | Use existing native durable editing history for a `.knxdb` target; an import without a native target remains session-only with a clear save notice. Never overwrite `.knxproj`; read-only has no Apply. |
| Q15 | Topology names derive from addresses; group ranges from the actual span in the project's address format. Project, installation and function names use only clearly associated existing descriptive text, otherwise manual input; never infer semantics from IDs/numbers. |
| Q16 | Resolve parents before children. Use existing parent names or parents selected in the same batch only. Parent edit/deselection invalidates dependents; preserve manual child edits, recheck and then apply atomically. |
| Q17 | Count and paginate; at most 256 selected changes per explicit Apply. Reject 257 or more without partial application. Further batches require manual confirmation and have separate Undo entries. Label limited detection incomplete; full totals only after a full scan. Read-only gets no automatic change prompt; manual inspection is available without Apply. |
| Q18 | Record the complete wizard independently from WP-52 and only link WP-50. A backend layer alone is not a finished wizard. |

### Per-type suggestion and ambiguity contract

| Type | Evidence-based recipe | Manual / ambiguity handling |
| --- | --- | --- |
| Project | Clearly associated existing descriptive text only | No such text or unclear association: manual; IDs/project numbers do not imply a purpose. |
| Installation | Clearly associated existing descriptive text only | No such text or ambiguous association: manual; no inferred semantics. |
| Building part, including room and every supported building-space kind | Actual number + actual type | Missing basis: manual; no fabricated room function. |
| Device | Location path – product designation; product alone without location; existing device description without product | Show missing location/product; no usable basis or conflicting evidence: manual. Do not manufacture product data. |
| Topology area / line | Existing topology address in its correct context | Missing/ambiguous address ownership or context: manual; never alter the address. |
| Group range | Actual start–end span in the project's group-address format | Missing/ambiguous span: manual; no inferred function from address numbers. |
| GA | Unambiguous function/role/location context; alternatively existing GA description | Conflicting context: manual, not silent fallback. No usable context/description: manual; DPT alone never suffices. |
| Project function | Clearly associated existing descriptive text only | Absent/ambiguous text: manual; member labels are evidence only where unambiguous, never rename targets. |

Every automatic suggestion shows its contributing source and missing/ambiguous
inputs. Manual edits remain identifiable as manual. Source descriptions,
communication-object text, member labels and product data are read-only inputs,
not fields to “repair”. Parent names from outside the selection may be used only
if already nonempty; a proposed but unselected parent is not an accepted name.

## Bounded internal stages and actual status

WP-51 is explicitly partial. The stages below are internal steps of one feature;
none is an individually complete product slice, and the Wizard is not complete.

| Stage | Planned work | Actual status |
| --- | --- | --- |
| 51.1a | Validated, reversible name-only domain commands for Project (`RenameProject`/`RestoreProjectName`) and Project Function (`RenameFunction`/`RestoreFunctionName`), unambiguous Function identity checks, native working-history replay and focused regression tests | Published before 51.1b (publication record at `746778942`; backend foundation only) |
| 51.1b | Validated structural name-only commands and exact restore inverses; unique installation name resolution; core identity/admission/no-op/batch regressions and native history replay across every supported building kind | Published (`3d335ab7e` / `b57106993`; backend foundation only) |
| 51.1c (remaining 51.1) | Audit Q9 source/model/name constraints beyond the implemented command paths; define provenance and deterministic missing-name detection without mutating import data | Published as `9c8c4e039`; independent review and 16/16 scoped gate accepted; publication recorded in snapshot archive |
| 51.2 | Implement all recipes, ambiguity/manual cases, parent dependency invalidation, bounded scan/count/page semantics and preview binding; reuse candidate stack, `Command::Batch`, stale-snapshot guards and durable native write-before-publish | Partial: 51.2a read-only recipes (`2867d28da`) and 51.2b offline preview, parent dependency invalidation, confirmation token and atomic `Command::Batch` apply (`0aa842ee1`, independent APPROVE, 14/14 scoped gate) published in `knx-edit`; server/API plumbing and durable native persistence wiring remain open |
| 51.3 | Implement entry timing, Later/manual reopen, grouped editable selection, source/context/errors, duplicate warnings, 256 cap and explicit confirmation; reuse Overlay; keyboard/focus, narrow displays and all supported translations; update all Q2 device consumers | Partial: 51.3a (published `a3af339e1`) adds the web wizard dialog (scan, editable selection, preview, explicit Apply, 256 cap, en/de) and a manual “Fill missing names” entry in the File menu and command palette. 51.3b (published on `main`, `13e5cb946`..`688eb5aeb`) adds Q4 automatic opening after import/open and a Later button, vitest only. 51.3c (published on `main`, `1510e8883`, `e210ed533`) adds the Q17 read-only rule (scan/preview `readOnly`, 409 `missingNameReadOnly` before any state change, no auto-open, review without Apply). 51.3d (published on `main`, `8be1e12f8`..`5c89c93fc`, vitest only) shows a blank device name as “Unnamed device (ID n)”, display-only (nonblank names unchanged), in these web consumers: device links, Project Explorer, Inspector, Devices and Structure workspaces, bulk toolbar, group-address links/matrix/member add/object inventory, global search, bus-monitor flow view, Device Download panel and batch, device checks (readiness table and compare target), pending-programming list, address-programming suggestions and identity-read device choice. Added in round 3: `useDeviceComparisons`, `App.tsx` activity entity, `System2DownloadPanel`, `PluginDataDialog`, diagnostic export, report-problem and selective-import device pickers, and the `DeviceDownloadPanel` consent/plan names. Server-provided names without an ID (download progress title, compare result) are labelled only when exactly one project device has the reported address (51.3e); otherwise a blank name stays raw. Search/filter sites (global search, group-address matrix column filter, `deviceList.ts` device search, `GroupAddressObjectInventoryList` and `SelectiveImportButton` search) also match the fallback label next to the raw name (merged as `1212e38ae`; vitest only; physical-address matching unchanged). 51.3f (work branch) adds a real-browser e2e that verifies the Q2 display (explorer, search, group-address links), the wizard at a 390px viewport, focus entering and returning to File, and the read-only wizard without Apply; it also fixes focus dropping to the page when a busy scan disables the focused button. Keyboard-only, 390px and en/de real-browser checks followed in 51.4l (matrix row ticked); 51.4o localizes the gap reasons (en/de). Still open: no ESLint is set up in `apps/knx-web` (not a dependency, no config; nothing to migrate), so the web files are only typechecked with `tsc` (plus vitest/Playwright); user docs |
| 51.4 | Integrate native/session-only persistence, save/reopen and Undo, failure/conflict paths and end-to-end acceptance across every supported entity; update affected user/status/limitations docs only with verified results | Partial: first server integration tests (`knx-server --test it http_missing_names_persist`) cover native `.knxdb` reopen before Undo, Undo/Redo after reopen and session-only Save As across all nine Q9 target categories (building kinds Room and Floor only). 51.4b adds mocked-API browser acceptance (see below). 51.4c adds a real-server browser spec, 51.4d extends it to the device list/editor and GA add-member picker, 51.4f adds the Topology node and ticks the Q2 consumer row (see below). 51.4e–51.4n tick all 13 acceptance-matrix rows with recorded evidence; 51.4n extends native persistence to all 11 building kinds. Still open: preview editing is proven per target class (9 classes) only against a mocked server in the browser, not per building kind and not on a real server; ESLint cannot run (web files only typechecked with `tsc`); user docs. The Wizard as a whole is not declared complete |

### 51.1b focused implementation diagnostics (26 November 2026)

Two offline, locked Cargo selections passed with dedicated scratch data/config
homes: `knx-core --test it structural_names::` (7 passed) and
`knx-store --test it project_history::structural_names_replay_inverses_save_open_undo_reopen_and_redo_exact_snapshots`
(1 passed, four historical-name fixtures). The [core matrix](../../crates/knx-core/tests/it/structural_names.rs)
checks all 11 building kinds, both group-range levels and the other structural
types for Unicode admission/limits, exact invalid-name restoration, complete
state equality, identity refusals, duplicate labels, no-ops and failed mixed-batch
history preservation. The [native history regression](../../crates/knx-store/tests/it/project_history.rs)
compares full snapshots including opaque data and manufacturer references through
inverse replay, save/open, undo, reopen and redo. No bus or hardware operations.
These are focused implementation diagnostics, not package acceptance: independent
review, the scoped package gate and delivery remain the coordinator's next steps.

### 51.1c Q9 audit conclusions and focused diagnostics (26 November 2026)

Verified source/model/name constraints across all 9 Q9 categories without mutating import data:

- **Command and admission coverage**: All 9 Q9 entity categories have validated `Rename*` and exact `Restore*Name` inverses in `crates/knx-core/src/command.rs`. Eight categories (`Project`, `Installation`, all 11 `BuildingPartType` kinds, `Device`, `Area`, `Line`, `GroupRange` at all nesting levels, `GroupAddress`) enforce `names::validate_edited_name` (non-blank via `is_blank_name`, <= 1024 Unicode scalars, no control chars or U+2028/U+2029). `Function` additionally enforces `FunctionDetails::validate_name` (<= 255 code points, `knx:String255_t`).
- **Import lowering and Q5 blank rule**: `crates/knx-etsproj/src/map.rs` and `map/functions.rs` lower absent XML `@Name` attributes to `""` via `.unwrap_or_default()` and keep present empty/whitespace strings verbatim. Shared `knx_core::names::is_blank_name` (`trim().is_empty()`) matches `validate_edited_name` exactly and preserves defaults, placeholders, address-based names and `\u{feff}`.
- **Identity and parent-child constraints (Q13, Q16)**: `InstallationId(0)` is valid, while `FunctionId(0)` is reserved (`FunctionInvariantError::ZeroId`). Vector-backed collections (`installations`, `buildings`, `areas`, `lines`, `group_ranges`, `group_addresses`, `functions`) can represent duplicate IDs, dangling or cyclic parent links, and multi-parent placements (line in multiple areas; device in multiple lines or building parts). `knx_edit::missing_names::detect_missing_names` surfaces every occurrence and parent state explicitly in deterministic parent-before-child order.
- **Explicit Q9 exclusions**: Product/manufacturer references (`product_ref`, `program_ref`, `medium_ref`, `ProgramDefaults`), `ComObjectInstance.{text,description}`, `FunctionMember.name`, `BinaryDataRef.name`, `DeviceInstance.description`, `GroupAddressEntry.description` and `FunctionDetails.{comment,description,function_type,number}` are read-only evidence only and never rename targets.
- **Focused diagnostics**: Offline locked Cargo checks with scratch XDG dirs passed: `knx-core --lib names::` (5 passed), `knx-edit --test missing_names --test offline_boundary` (7 passed: all 9 Q9 types + 11 building kinds, Q5 preservation + Q9 exclusions, duplicate/zero identities + cyclic/missing/ambiguous parents, Q17 incomplete-scan total suppression + pagination, determinism + immutability, Q6 provenance JSON roundtrip), `xtask check-layering`, `xtask check-headers`, and `tools/check_local_info.py`. Two mutant proofs (Q5 `\u{feff}` blank filter and Q17 incomplete-scan total leakage) failed the focused tests and were restored byte-identical. These are focused candidate diagnostics, not full package acceptance.

## Acceptance matrix (planned, unchecked)

Slice 51.2a implements the read-only recipe foundation in
`knx-edit::missing_name_recipes`: immutable proposal pages for all nine Q9 target
categories, including all 11 building kinds, with explicit contributing-source
provenance and manual gaps/refusals. Existing named ancestors may contribute;
proposed or edited parent names are not consumed. Dangling/cyclic ancestry,
ambiguous identity/installation/line ownership, contradictory evidence and DPT-only
GA semantics fail closed instead of producing invented names. Description fallbacks
must retain only sources that actually supplied the returned name.
The focused candidate suite and independent review cover exact recipes, all address
formats, structural refusal causes, fallback provenance and unchanged inputs.
Independent final review APPROVE; published as `2867d28da` after 14/14 scoped
package-gate stages passed (4,203 Rust passes, 146 ignored; corpus 92/92),
frozen inputs and no touched/unchecked user data. Live remote readback matched.
No UI, selection/draft
lifecycle, cross-page collision validation, revision-bound preview, confirmation,
Apply, save/reopen or native undo workflow is claimed for 51.2a. An Automatic
proposal is not a write authorization or a revision-bound apply plan.

Slice 51.2b implements the offline preview, parent-dependency invalidation,
confirmation-token and atomic `Command::Batch` apply layer in
`knx-edit::missing_name_apply` (`crates/knx-edit/src/missing_name_apply.rs`) with
17 focused integration tests (`crates/knx-edit/tests/it/missing_name_apply.rs`):
parent-before-child evaluation via the shared dependency graph (preventing
unselected proposed parents from leaking into child recipes while preserving
manual child edits), non-blocking duplicate-name warnings without automatic
suffixing, bounded preview payload accounting (`PreviewBudget` including full
warning payloads and JSON escaping), revision-bound confirmation tokens, the
256-item batch cap (rejecting 257+ with zero writes), stale-snapshot conflict
rejection (`HistoryError::Stale`), and single-entry atomic undoable apply on
`CommandStack`. Independent cross-vendor final review returned APPROVE (zero
findings); two targeted runtime mutants (warning payload budget charging and
`BuildingPart.children` dependency-graph edge) were killed (exit 101) and
restored in an isolated archive. Published as `0aa842ee1` after 14/14 scoped
package-gate stages passed (4,220 Rust passes, 146 ignored; corpus 92/92),
frozen inputs and no touched/unchecked user data; live remote readback matched.
No server/API routes, durable native write-before-publish wiring, wizard UI or
end-to-end save/reopen workflow is claimed for 51.2b.

Slice 51.2c adds the `knx-app` facades (`missing_names`, `missing_name_recipes`,
`missing_name_apply`), the server routes in
`apps/knx-server/src/missing_name_routes.rs` and the HTTP integration tests
(`apps/knx-server/tests/it/http_missing_names.rs`). Product-hardware conflicts
stay manual in scan and child re-evaluation (re-review finding F1), and the
cancel lock, token check and drop run inside `off_runtime` (F2). Independent
re-review: Spec and Standards APPROVE. Change-scoped package gate green
(4,234 Rust passes, 146 ignored; corpus 92/92), frozen inputs. Published as
`c6c6cfbcf`. Non-blocking follow-ups: resolve product evidence only for blank
candidates (S1) and strengthen history/reopen assertions (S2). No wizard UI
(51.3), acceptance matrix (51.4) or WP-52 work is claimed.

**51.3a status: PARTIAL (28 November 2026, published as `a3af339e1`).** The web UI
has the wizard dialog (`apps/knx-web/src/features/missingNames/`: typed client,
pure draft logic, Overlay dialog with scan pages, editable selection, preview
and explicit Apply) and a manual “Fill missing names” entry in the File menu
(History submenu) and the command palette, both enabled only with an open
project. English and German texts are added. Verification is vitest and
TypeScript only; no real-browser or end-to-end check has run. Not implemented in 51.3a:
automatic opening and Later (see 51.3b), the Q2 device-name consumers, and 51.4
persistence acceptance. **Open gap:** the web UI has no
read-only signal and the server has no read-only flag, so the Q17 read-only rule
(no automatic prompt, inspection without Apply) is not implemented in the UI.
The 51.3 row stays partial and no acceptance-matrix row is checked.

**51.3b status: PARTIAL (28 November 2026, published on `main` as
`13e5cb946`..`688eb5aeb`).** After a project open or import completes, the web UI opens the
wizard automatically at most once per project session (key
`server_incarnation|project_incarnation`). The check uses a cheap scan
(limit 1) and opens only when a candidate exists. It is silent on failure, and a
failed scan does not consume the once. It is suppressed while any overlay is
open or a save/load is running. The Later button appears only for the automatic
opening; manual reopen from the File menu or command palette is unchanged
(`features/missingNames/autoOpen.ts`, `useMissingNamesAutoOpen`, wired in
`finishLoadedProject`). Verification is vitest only (hook and App tests); no
real-browser run. Gap for native file dialogs of other components: closed by 51.3g.
The Q17 read-only rule followed in 51.3c.

**51.3g status: PARTIAL (28 November 2026, work branch, vitest only).** `filePicker.ts`
counts every dialog opened through `pickOpenPath`/`pickSavePath` (native and server-mount) and
exposes `openFileDialogCount()` and `subscribeFileDialogs()`; all callers (group-address CSV,
project diff, unresolved-program notice, plugin data, selective import, documentation, App) go
through it. `shouldAutoOpen` refuses while the count is above zero, and the auto-open hook
keeps the scan answer and re-checks once the last dialog closes (same project, no other blocker,
still once per project session). Tests: `filePicker.test.ts` (counter, subscribers, rejection),
`autoOpen.test.ts` and `useMissingNamesAutoOpen.test.tsx` (wait-and-open, project changed). Checked
as already present: duplicate-name warnings and the 256 cap in the wizard; en/de wizard strings are
complete, while the `bar`/`tlh` fun packs are partial overlays of English by design (no translation
added). Native browser `<input type="file">` choosers (settings, theme pack, product
install, contribution) emit no open event; 51.5b counts them; no real-browser run.

**51.3c status: PARTIAL (28 November 2026, published on `main` as `1510e8883` and `e210ed533`).**
Owner decision for Q17: a project is read-only when its native `.knxdb` file (or
the directory holding it) is not writable for the server process; a session-only
project is never read-only. The server checks this with `access(2)` on every
request (`missing_name_routes.rs::native_read_only`), so a file made read-only
after a scan or preview is still caught. Scan and preview responses carry
`readOnly`. Preview and Apply refuse a read-only project up front with HTTP 409
`missingNameReadOnly`, before a plan, token, command-stack entry, working-history
write or publication exists; the earlier late 422 `missingNamePersistenceFailed`
path no longer applies to this case. The web client admits the flag (absent means
writable, a non-boolean is a contract error); the auto-open hook feeds the
one-item scan's `readOnly` into `shouldAutoOpen`, so a read-only project never
opens the wizard by itself; the manual wizard still scans and lets the user
review and edit the selection, shows an English/German read-only note and keeps
Preview and Apply disabled. Verification: HTTP integration tests (scan reports
`readOnly`, preview and a forged apply return 409, project, `history_lengths()`
`(0, 0)`, file bytes and on-disk history generation unchanged; a file made
read-only after the preview refuses the apply the same way; session-only stays
writable) and vitest (client, hook, wizard EN/DE). No real-browser run. Not
covered: write permission granted or revoked through ACLs or a read-only mount is
detected by `access(2)` but untested; the desktop app's native picker gap from
51.3b is unchanged. Open: Q2 device consumers (now 51.3d), narrow-display browser
check and 51.4. The 51.3 row stays partial and no acceptance-matrix row is
checked: the read-only row also needs the real-browser and import-timing evidence.

**51.3d status: PARTIAL (28 November 2026; display published on `main`, `8be1e12f8`..`5c89c93fc`; filter follow-up `1212e38ae` merged on `main`).**
Q2 in the web UI: `devicePresentation.ts::deviceLabel` returns a nonblank device
name unchanged and shows a blank one (same rule as the wizard, now shared from
`blankName.ts`) as “Unnamed device (ID n)” / “Unbenanntes Gerät (ID n)”. It is
display-only: no stored name, ID, address, assignment, parameter or programming
state changes, and the server DTOs are unchanged. Wired consumers: explorer
topology rows and drag-and-drop summaries, device list (name cell and selection
label), topology and building views, Inspector device heading and tab-list label,
GA links, GA matrix columns (the `addressTable.unknownDevice` fallback still
covers a missing device), GA member add, object inventory and `DeviceLink` (text
and accessible name). The physical address stays next to the label wherever it
was shown. The rename fields keep the raw stored name. Round 3 adds the device pickers and download/programming panels named in the 51.3 table row; the flow model stays plain data (the snapshot arrives pre-labeled from the feed). The remaining server-provided names are covered by 51.3e below. The matrix column filter, device-list search, object-inventory filter and selective-import search match the fallback label as well as the raw name (`deviceFallbackSearch.test.tsx`, `SelectiveImportButton.test.tsx`). After the wizard Apply
(`onTreeUpdate`) and after Undo/Redo (`App.tsx` passes `api.undo()`/`api.redo()`
to `handleTreeUpdate`), the consumers re-render from the republished tree; the
Undo path is confirmed by source reading, not by a test through `App`.
Verification: vitest `devicePresentation.test.ts` (blank variants incl. NBSP and
EM SPACE, exact nonblank names, German, English fallback, shared blank rule),
`DeviceLink.test.tsx` (blank label and accessible name), `StructureWorkspace.test.tsx`
(topology and building views: blank → named → blank re-render keeps ID and
address) and the `DiagnosticsCompanion` import-graph guard extended for the two
pure modules; full `vitest run` and `tsc` for every web tsconfig pass. No
real-browser run. The Q2 acceptance row stays unchecked: it also needs an
end-to-end Apply/Undo run against a native project.

Each row requires recorded evidence at implementation time, using fictional
fixtures and simulated/offline workflows. No row has been executed for intake.

| Accepted | Case | Observable result |
| --- | --- | --- |
| [x] | All Q9 types, including project, installation, every building kind, topology, range, GA and function | Every supported object is discoverable, editable in preview, applied, undoable and persistent where a native target exists; excluded fields are byte-for-byte unchanged. Evidence (51.4n): `http_missing_names_persist::native_knxdb_every_building_kind_survives_reopen_undo_redo_and_exclusions_stay_exact` applies all 11 `BuildingPartType` kinds plus the other Q9 types natively, compares the whole project after reopen, Undo+save+reopen and Redo+reopen, and pins the scan targets (no ComObject text, product data or FunctionMember name); ComObject text, product/program references and member names are byte-for-byte unchanged (negative evidence: Q9 excludes them). Preview editing: `apps/knx-web/e2e/missing-names-preview-edit.e2e.ts` (9 Playwright cases, one per target class, mocked server) checks the typed proposal is what preview and Apply submit; not per building kind and not against a real server. Earlier partial: `native_knxdb_all_q9_names_survive_reopen_before_undo_then_undo_redo_reopen_exactly`. |
| [x] | Missing/empty/whitespace versus nonempty default, placeholder and address-based names | Only the former are candidates; preview/scan/Later/cancel never rename anything. Evidence: `missing_names::detects_all_q9_types_including_all_11_building_kinds_in_parent_before_child_order` (empty/whitespace candidates), `missing_names::preserves_nonempty_defaults_placeholders_addresses_feff_and_excludes_non_q9_fields` and `missing_names::mixed_project_lists_only_blank_names_and_scan_never_renames_defaults_or_addresses` (edit crate; scan leaves the project equal); `http_missing_names::nonempty_default_placeholder_and_address_names_are_never_candidates_or_renamed` (scan, refused preview of nonempty targets, preview and cancel: project unchanged, no Undo); `MissingNamesWizard.test.tsx` Later/Escape cases (no Apply, shown preview cancelled). |
| [x] | Each recipe, absent inputs, contradictory evidence and DPT-only GA | Exact Q10–Q12/Q15 behavior above; visible provenance/gaps, manual input where required; no invented semantics. Evidence (51.4m): edit crate `missing_name_recipes::q10_device_without_any_basis_is_manual_and_names_each_missing_input`, `q10_location_alone_never_names_a_device_and_leaves_no_location_source`, `q10_exact_sources_for_full_recipe_and_product_alone`, `q10_unclear_or_mismatched_product_evidence_blocks_the_description_fallback`, `q11_dpt_alone_is_manual_and_never_appears_as_a_source`, `q11_conflicting_location_context_is_manual_even_with_a_description`, `q11_identical_contexts_from_two_memberships_are_unambiguous`, `q11_refused_membership_blocks_the_description_fallback_without_sources`, `q12_building_part_uses_actual_number_and_type_only`, `q15_topology_and_range_names_cite_only_the_actual_address`, `q15_project_and_installation_need_clearly_associated_text_never_ids` and `q15_function_uses_only_its_own_descriptive_text` (exact names, exact source lists and gap kinds per recipe); `MissingNamesWizard.test.tsx` "names every missing or ambiguous input and every contributing source in English", "names the inputs in German as well" and "keeps an evidence kind this client does not know visible as sent". Scope: the web cases use a mocked scan. Since 51.4o each reason gap carries a stable `detail_code` that the wizard localizes (en/de); the English `detail` stays the fallback for an unknown or absent code. |
| [x] | Parent selected, edited, deselected; child automatic versus manually edited | Invalidated dependencies require revalidation; no use of unselected proposed parents and no silent loss of manual child edits. Evidence: edit crate `missing_name_apply::q16_parent_selection_edit_deselection_and_validation_failures` (select, edit, partial and full deselection of parents re-propose children) and `q16_parent_invalidation_and_reevaluation_preserve_snapshot_and_provenance`; `http_missing_names::q16_reevaluate_recomputes_invalidated_children_without_mutating_project` (invalidated children recomputed, manual child edit not overwritten, project untouched, stale 409); `drafts.test.ts` "re-proposes unedited children and keeps manual edits on a parent change"; `MissingNamesWizard.test.tsx` "re-evaluates dependents after a parent name changes", "blocks the preview after a parent edit until Re-evaluate has run", and (51.4i) "deselecting a selected parent blocks the preview until Re-evaluate, which sends no unselected parent", "selecting a parent also needs Re-evaluate…", "keeps a manually edited child through a parent change and submits that edit". |
| [x] | Duplicate labels and duplicate/missing/ambiguous target identity | Labels warn and remain allowed without suffixes; invalid target identity is refused without partial mutation. Evidence: `http_missing_names::duplicate_labels_warn_without_suffix_and_bad_target_identity_is_refused` (duplicate label: one warning, preview row and applied name verbatim; duplicate selection `missingNameDuplicate`, missing target `missingNameTarget`, each mixed with a valid entry: project unchanged, no Undo); ambiguous duplicate ID `AmbiguousTarget` at the edit layer only (`missing_name_apply.rs` preview tests); wizard warning `MissingNamesWizard.test.tsx` "warns about duplicate names without blocking the preview". |
| [x] | Import/open/session timing, Later and manual reopen; read-only project | Automatically open the wizard after completed import or project opening when eligible candidates exist, at most once per project session; Later dismisses and manual reopen works. Read-only suppresses automatic opening and manual review cannot Apply, including via API. Evidence: `useMissingNamesAutoOpen.test.tsx` ("opens only once for the same project session, and again for the next one", "never opens a read-only project…", modal/dialog/saving blockers); `App.test.tsx` "App — automatic missing-name wizard" ("opens with Later after a project with candidates loads, once per project session" incl. manual reopen without Later; 51.4i: "opens automatically after a completed .knxproj import…", "never opens automatically for a read-only project…"); `MissingNamesWizard.test.tsx` "reviews a read-only project but never previews or applies it (Q17)", "explains a read-only refusal of the apply"; API: `http_missing_names::read_only_native_project_scans_but_refuses_preview_and_apply` (409 `missingNameReadOnly` for preview and apply with a pre-issued token, project, Undo stack and file bytes unchanged) and `symlinked_native_project_with_read_only_target_directory_is_read_only`; session-only never read-only. Scope: vitest with mocked scan for timing; real-browser timing is in `apps/knx-web/e2e/missing-names.native.ts` (auto-open and Later). |
| [x] | Individual/group selection, inline edits and explicit confirmation | Only selected validated names from the shown preview apply; no background auto-apply; stale or expired confirmations cannot overwrite newer project state. Evidence: `http_missing_names::only_selected_preview_rows_apply_and_a_confirmation_stale_after_a_newer_edit_is_refused` (two of nine candidates previewed; a wrong token and a confirmation stale after a newer edit are refused, 409 `missingNameStale`, newer state and Undo stack untouched), `one_selection_applies_one_name_and_later_batches_get_separate_undos` (the other eight stay blank); expiry: unit test `missing_name_routes::tests::an_expired_matching_preview_is_refused_without_mutating_project` (server TTL 300 s, no HTTP-level clock control); `MissingNamesWizard.test.tsx` "previews only the selected entries…", "retires the preview when a name is edited", Later/Escape cancel (no auto-apply). |
| [x] | 0, 1, 256 and 257 selected changes; large/paginated/limited scan | 256 succeeds atomically with one Undo; 257 explicitly rejects with zero changes, no automatic splitting. Zero/no-op adds no write or history entry. Each later manual batch has its own Undo. Incomplete scan says incomplete; no full-project total without complete detection. Evidence: `selection_cap_256_passes_257_and_empty_noop_reject_with_zero_writes` (0, 256, 257), `one_selection_applies_one_name_and_later_batches_get_separate_undos` (1 selection; two later batches give two Undo entries, each Undo reverts one batch), `q17_pagination_and_incomplete_scan_suppresses_full_totals`, vitest "caps the selection at 256 and never submits 257". |
| [x] | Invalid edited names, stale snapshot, concurrent native edit or failed history write | Entire batch refused; in-memory project, command stack and durable history remain unchanged; retry requires an appropriate fresh preview, not silent overwrite. Partial evidence: `http_missing_names::invalid_edited_names_refuse_the_whole_batch_without_change_or_undo` (blank, whitespace, control characters, 1025 code points next to a valid entry: `missingNameInvalidName`, project and Undo stack unchanged; 1024 accepted) and `MissingNamesWizard.test.tsx` "shows an invalid-name refusal of the preview and offers nothing to apply"; stale snapshots are refused by earlier HTTP/vitest cases. 51.4j: `http_missing_names_persist::native_invalid_name_and_stale_refusals_leave_durable_history_unchanged` (on a native `.knxdb`: invalid name at preview, stale revision at preview and a stale token at apply are refused, the latter two with 409 `missingNameStale`; generation, undo/redo stacks and version list read from the file stay identical, and a fresh preview and apply afterwards adds exactly one entry and survives reopen) and `native_external_write_between_preview_and_apply_refuses_and_keeps_external_edit` (a second server instance applies a name to the same file after the preview; the pre-issued apply gets 409 `missingNameStale`, durable history unchanged, reopen keeps the external edit); `http_missing_names::external_knxdb_concurrent_conflict_and_readonly_failure_publish_nothing` covers the in-memory side. 51.4k: `http_missing_names_persist::native_failed_history_write_publishes_nothing_and_a_fresh_preview_recovers` (the native file is replaced by a non-database after a confirmed preview; apply answers `missingNamePersistenceFailed`, not 409; project, command stack, history generation and revision unchanged; after restoring the file a fresh preview and apply add exactly one entry and survive reopen). The failure is induced by corrupting the file, not by an injected storage fault. |
| [x] | `.knxdb` apply, save/close/reopen, Undo/Redo and reopen after Undo | Exact names and existing native working history survive; Undo restores the exact original empty/whitespace names and no unrelated values change. Evidence: `http_missing_names_persist::native_knxdb_all_q9_names_survive_reopen_before_undo_then_undo_redo_reopen_exactly` (HTTP, Room/Floor fixture; reopen before Undo, Undo after reopen, save, reopen, Redo persisted; whole-project equality incl. excluded fields) and (51.4n) `native_knxdb_every_building_kind_survives_reopen_undo_redo_and_exclusions_stay_exact` (all 11 `BuildingPartType` kinds plus the other Q9 types; whole-project equality after reopen, Undo+save+reopen and Redo+reopen). |
| [x] | Imported session without native target, then Save As and reopen | Clear session-only/save notice; names and Undo work in-session, become native on explicit save; original `.knxproj` untouched. Evidence: `missing-names.native.ts` session-only cases (real server, en 1440px and de 400px): the `[data-session-only]` notice text, Apply, Undo (blank state, all consumers unnamed, `.knxproj` SHA unchanged), Redo, Save As, reopen as `.knxdb` with every name present; server side `http_missing_names_persist::session_only_knxproj_apply_save_as_knxdb_reopen_keeps_names_and_knxproj_bytes` and `http_missing_names::session_only_knxproj_apply_and_undo_leave_knxproj_byte_identical`. |
| [x] | Topology, device list/editor, GA assignment/selection after Apply and Undo | All Q2 consumers display the same device name and identifiable physical address; IDs, addresses, assignments, parameters and programming state unchanged. Evidence: `missing-names.native.ts` (real server, en 1440px and de 400px; native `.knxdb` cases) `expectConsumers` after Later, Apply, Undo, reopen and Undo after reopen: Topology node, device list row, device editor, GA member row and add-member picker show the label with `1.1.7`; `structure()` compares a name-free `/api/project` snapshot (IDs, addresses, GA links, parameters, programming state). Scope: the fictional single-device project only. |
| [x] | Keyboard-only and real-browser focus, narrow viewport, translations | Named dialog; usable selection/edit/confirm controls and error focus; Tab stays in dialog, Escape closes the appropriate level without applying, focus returns to a surviving trigger; content/actions remain reachable without clipped context, no untranslated new messages. |

## Exclusions and coordination

No bus operations, programming-state changes, GA assignments, parameter edits,
manufacturer/product editing, communication-object text repair, function-member
label renaming or changes to nonempty names. No second undo stack, persistence
store or speculative product-data inference. No `.knxproj` writer or promise to
fix the reporter's unreproduced import/screenshot.

Coordinate with [WP-49](WP-49-ui-sdk-behavior-pilot.md) for shared Overlay policy
and with existing domain/history owners for command compatibility. These are
reuse seams, not claims or changes to foreign plans. [WP-52](WP-52-windows-docker-storage-guidance.md)
is independently deliverable. [WP-50](WP-50-windows-desktop.md) is a separate
native Windows effort; linking it claims no Windows support and creates no
blocking dependency. Feature completion requires the wizard and **all** supported
objects to pass end-to-end acceptance; backend completion alone is insufficient.

**51.3f status: PARTIAL (28 November 2026; work branch).** Adds `apps/knx-web/e2e/missing-names-q2.e2e.ts` (Playwright, mocked API): Q2 display with physical address in explorer, search and group-address links; the wizard fits 390px, takes focus, returns it to File, and offers no Apply when read-only; a writable wizard keeps focus inside and Escape returns it. The run found a real bug: focus fell to the page while the scan disabled the focused button; `MissingNamesWizard` now moves it back into the dialog (unit test added). Only Q2 display, narrow-viewport and focus-return coverage is claimed; 51.4 and the wizard as a whole remain open.

**51.4c status: PARTIAL (29 November 2026; work branch).** Adds
`apps/knx-web/e2e/missing-names.native.ts`, run through
`tools/verify_name_editing.py --spec missing-names.native.ts` against the real
built server with an isolated profile (en 1440px and de 400px; the runner
generates a fictional `.knxproj` with only empty or blank names). The run found a
real defect: at narrow widths the wizard panel overflowed so the Later button sat
outside the viewport; `missingNames.css` now gives the overlay a uniform 16px
padding, guarded by `missingNamesLayout.test.ts`. Asserted in the browser:

- Native `.knxdb`: auto-open and Later, Save As, wizard Preview/Apply of all
  candidates, then the server scan reports zero candidates; Undo restores the
  original candidate count and Redo clears it; save, reload and reopen keep the
  names (scan zero again); Undo after reopen restores the count; no bus,
  download or address write; no page error; no horizontal overflow.
- Session-only import: notice shown, Apply, Save As `.knxdb`, reopen keeps the
  names, source `.knxproj` hash unchanged.
- Q2 consumers: the device name with `1.1.7` in the explorer/page text and the
  group-address name in the group-address workspace, after Apply and after reopen.

**51.4o status: DONE for gap-reason localization (29 November 2026; work branch).** `EvidenceGap`
`missing`/`ambiguous`/`insufficient` gain an optional `detail_code` (`GapDetailCode`, 29 snake_case
codes, one per recipe refusal reason); `detail` keeps the English text, so the API is additive and a
gap without a code still reads. No reason carries dynamic values, so no parameters. Gaps are computed
per request and never persisted, so no migration. The wizard shows the de/en text for a known code and
the English `detail` otherwise. Evidence: edit crate `missing_name_recipes` (every gap emitted by the
recipe tests carries a code whose text equals `detail`;
`gap_detail_codes_are_stable_unique_snake_case_and_additive_on_the_wire`); vitest
`missingNames.i18n.test.ts` (client code list and English texts match the Rust enum) and
`MissingNamesWizard.test.tsx` ("renders every gap detail code in German", "falls back to the English
detail for an unknown code"). No acceptance row changes; no bus or hardware.

**51.4n status: DONE for the all-Q9-types row (29 November 2026; work branch).** One new HTTP test
persists all 11 building kinds (blank/whitespace names) with the other Q9 types in a native `.knxdb`,
and survives reopen, Undo, Redo and reopen exactly; a blank-text ComObject and the product/program
references and FunctionMember name stay unchanged. A table-driven mocked-server Playwright spec covers
preview editing for the 9 target classes (not per building kind, no real server). No bus or hardware.

**51.4m status: DONE for the recipe row (29 November 2026; work branch).** Twelve new edit-crate
recipe tests pin Q10–Q12/Q15 per recipe: absent inputs (each missing input named as a `Missing` gap,
no sources), contradictory or unclear evidence (one `Ambiguous`/`Insufficient` blocker, manual input),
DPT-only GAs (manual, the DPT never appears in provenance) and the exact contributing source list of
every automatic name. The wizard now shows each source and gap with a localized evidence label
(`missingNames.source` and 14 `missingNames.evidence.*` keys, en/de; `data-missing-source` and
`data-missing-gap` hooks); an evidence kind unknown to the client stays visible as sent. The tests found
a real provenance bug: when the product evidence of a device was unclear or did not match its
product/program, the device was correctly refused but its description was still listed as a source,
although it contributed nothing. The same applied to the GA description fallback after a refused
function membership. Both fallbacks now stop once a higher-priority input blocked the recipe (regression
tests `q10_unclear_or_mismatched_product_evidence_blocks_the_description_fallback` and
`q11_refused_membership_blocks_the_description_fallback_without_sources`, both failing before the fix).
Sources of a rejected generated name (for example an invalid area address or a name that fails admission)
stay listed on purpose, because they are the evidence that was refused. Scope: web cases use a mocked
scan, and gap detail strings are English only because the server sends them as text.

**51.4l status: DONE for the keyboard/focus/narrow/translation row (29 November 2026; work branch).**
New `apps/knx-web/e2e/missing-names-keyboard.e2e.ts` (real Chromium, mocked API) runs
8 cases (en and de, 1440 and 390px) with no pointer input. Opening is by command palette, Tab,
Shift+Tab, Space, Enter and Escape only. It checks the named dialog, Space selection, the blank-name
error (`aria-invalid`, hint, Preview disabled) with focus staying on the field while typing and
clearing, Preview and Confirm by Enter (one apply call), Close by Enter, Tab/Shift+Tab wrap at both ends
plus 25 further presses each way without leaving the dialog, Escape with a shown preview (closes, cancels
the preview, zero apply calls, drafts dropped on reopen), Escape on the plain list, and no horizontal
overflow or off-screen action button at 390px. New `missingNames.i18n.test.ts` (6 vitest cases) checks
that de has exactly the en keys, none empty, none identical to en (except `stableId`), placeholders
preserved, bar/tlh only known keys, and every key used in the wizard sources exists. No product bug
found. Scope: the wizard has one dialog level, so Escape cancels the preview and closes it, and no
separate confirm level exists. The palette that opened it closes too; since 51.5a focus returns to the
Commands button and the test checks that; focus return to File is covered by `missing-names-q2.e2e.ts`
(mouse entry). Mocked API only; no screen reader, no vertical-clipping check, bar/tlh fall back to English
for the wizard texts.

**51.4j status: PARTIAL (29 November 2026; work branch).** Two HTTP tests on a
native `.knxdb` read the durable history back from the file: an invalid name, a
stale snapshot revision and a stale apply token (409 `missingNameStale`) leave generation, Undo/Redo and versions unchanged, and an
external write between preview and apply makes Apply refuse with 409
`missingNameStale` while the external edit survives a reopen. No product code
changed. Row 307 stays open: a failed history write is not yet tested.

**51.4i status: DONE for rows 302 and 304 (29 November 2026; work branch).**
Mapped the existing evidence first: edit-crate and HTTP tests already covered
parent select/edit/deselect and read-only API refusal with zero writes. Added
five vitest cases only: three wizard cases (deselecting a parent, or selecting
one, blocks Preview until Re-evaluate and sends only selected parents; a manually
edited child survives a parent change and is submitted as typed) and two App cases
(auto-open after a completed `.knxproj` import with Later; read-only project never
auto-opens). All behaviours were already present; no product code changed. Ticked:
the parent/child row and the import/open/session/Later/read-only row. Gap: the
timing cases use a mocked scan, not a real import in a browser.

**51.4h status: PARTIAL (29 November 2026; work branch).** Two HTTP tests: a
one-name selection of nine candidates writes exactly that name with one Undo,
and two later manual batches give two separate Undo entries that revert one at
a time; two of nine selected rows apply while the rest stay blank, and a wrong
token or a confirmation stale after a newer edit is refused (409
`missingNameStale`) without touching the newer state or the Undo stack. The
server has a 300 s preview TTL; expiry is covered by an existing unit test only
(no HTTP clock control, none invented). Ticked: the selection/confirmation row
and the 0/1/256/257 row. Gaps: expiry is not exercised end to end; "no
auto-apply" rests on vitest only. No product code changed.

**51.4g status: PARTIAL (29 November 2026; work branch).** Three cheap acceptance
tests: the edit crate and HTTP check that nonempty default, placeholder and
address-like names (`New device`, `1/2/3`, `1.1.7`, `?`) are never candidates,
and that scan, refused preview, preview and cancel never change the project or
the Undo stack. HTTP checks that a duplicate label only warns and applies
verbatim, that duplicate or missing targets are refused as a whole batch, and
that blank, control-character and over-long (1025 code points) names are
refused (`missingNameInvalidName`, 1024 still allowed). A vitest checks that the
wizard shows the invalid-name refusal. Ticked: the nonempty-name row and the
duplicate-label/identity row (ambiguous IDs at the edit layer only). The
invalid-name/stale/concurrent/failed-history row stays open: durable history
after a refusal, concurrent native edits and failed history writes are untested.
No product code changed.

**51.4f status: PARTIAL (29 November 2026; work branch).** `expectConsumers` in
`missing-names.native.ts` now opens the Topology view as a user would and asserts
that the single device node carrying `1.1.7` shows the label (`Fictional
actuator` or `Unnamed device (ID n)`, German equivalent) after Later, Apply,
Undo, reopen and Undo after reopen (en 1440px, de 400px, 4 cases passing). The
Topology view already rendered `deviceLabel`; no defect found, no UI change.
With this the Q2 consumer matrix row is ticked (one fictional device only; the
other 51.4 rows stay open).

**51.4e status: PARTIAL (29 November 2026; work branch).** The fictional
`.knxproj` generator now links a communication object on device 1.1.7 to the
group address, and `missing-names.native.ts` (en 1440px, de 400px, 4 cases,
passing) additionally (1) asserts the GA member row shows name (or the
unnamed fallback) plus `1.1.7` after Apply, Undo, reopen and Undo after reopen,
(2) compares a name-free snapshot of `/api/project` `installations` (IDs,
addresses, GA links, parameters, programming state) before Apply, after Apply,
after Undo and after reopen, and (3) in the session-only case presses Undo
in-session, asserts the blank state and an unchanged `.knxproj` SHA, Redoes,
Save As and reopens. The session-only matrix row is ticked. The Q2 consumer row
stays unticked: the Topology panel name text is still not asserted natively.

**51.4d status: PARTIAL (29 November 2026; work branch).** Extends
`missing-names.native.ts` (same runner, en 1440px and de 400px, 4 cases) with a
Q2 consumer check against the real server: the Devices workspace row, the device
editor (Inspector heading plus the "Device number" field `7` behind the `1.1.`
prefix) and the GA workspace add-member device picker (`1.1.7 — <label>`). It
runs with empty names after Later, with the confirmed name after Apply and after
reopen, and with the unnamed fallback (`Unnamed device (ID n)` / German
equivalent) after Undo and after Undo on a reopened `.knxdb`; the device ID
equals the API's ID and the address stays `1.1.7` each time. No Q2 defect found.
Not covered natively: the GA member list rows (the fictional project has no
linked communication object; mocked coverage in `missing-names-q2.e2e.ts`) and
unchanged assignments, parameters and programming state. The acceptance-matrix
row "Topology, device list/editor, GA assignment/selection" therefore stays
unticked.

Not asserted per kind: the kinds project, installation, the 11 building kinds,
topology area/line, device, group range, group address and function are
exercised together, but only installation, building part, device and group
address are checked by stored name in the project tree. The other kinds (and all
Undo/Redo/reopen steps) are proven only through the aggregate server scan
reaching zero or the original candidate count, not by exact name or restored
original value per kind. Not asserted: Undo inside a session-only project, the
device editor and group-address selection as Q2 consumers, topology panel name
text, failure/conflict paths, product-DB cases. No matrix row is ticked.

**51.4b status: PARTIAL (29 November 2026; work branch).** Adds
`apps/knx-web/e2e/missing-names-apply.e2e.ts` (Playwright, intercepted API with
fictional data; no server, bus or hardware): (1) native project: select, Preview,
confirm Apply, then the device shows the same name and `1.1.7` in the explorer
topology, the device list and the group-address member list; Undo restores
“Unnamed device (ID 7)” with the same address everywhere, and the Undo button
disables again; (2) session-only project: the existing `data-session-only` notice
(`missingNames.sessionOnly`) is shown with the preview and stays after Apply (no
new UI was needed); (3) stale Apply (409 `missingNameStale`): the visible alert
appears, the preview is dropped, Apply is disabled and nothing is renamed or
undoable. The server-side persistence and conflict behavior stays covered by
`http_missing_names*` and is not duplicated. No matrix row is ticked: the API is
mocked (not the real server), only device targets are exercised, the device
editor and GA selection are not asserted, “Save As and reopen” of a session-only
project is not driven in the browser, and invalid names and failed history write
are not covered in the browser.

**51.3e status: PARTIAL (28 November 2026; work-branch candidate, pending review).**
The last raw device-name displays now use the “Unnamed device (ID n)” fallback,
display-only (no stored name, DTO, API or ID change):

- Download hand-off (`downloadHandoff.ts` keeps the raw name; the `noAddress`
  outcome now also carries `deviceId`; `DeviceDownloadPanel` applies
  `deviceLabel` to the “selected” and “no address” messages).
- Download progress title (`DeviceDownloadStatusResponse` has no device ID) and
  the comparison result in `DeviceInspectionPanel` (`DeviceCompareResponse` has no
  device ID): `devicePresentation.ts::serverDeviceLabel` keeps a nonblank name
  exact and labels a blank one only when exactly one project device has the
  reported physical address (same rule as the existing readiness list). With no
  project, no match or an ambiguous match the blank name stays as the server sent
  it, because no stable ID is known; this is the one remaining limitation.

Verification: vitest `serverDeviceLabel.test.ts` (en/de, blank vs nonblank,
hand-off ids), `DeviceDownloadPreparation.test.tsx` and
`DeviceInspectionPanel.test.tsx`; `tsc`. No real-browser run; the Q2 acceptance
row stays unchecked.

## Open decisions

None at owner level: the naming interview frontier is closed. Slices 51.1a–51.1c
and 51.2a–51.2c (offline recipes, preview, invalidation, atomic batch apply,
server API and native write-before-publish apply) are published. 51.3a (web
dialog and manual entry) and 51.3b (automatic opening, Later) are published and
51.3c (Q17 read-only rule) is published; 51.3d (Q2 device-name display) is
published on `main`. Work-branch slices 51.3e–51.3g and 51.4b–51.4q tick all 13
acceptance-matrix rows with recorded evidence. Linting: `apps/knx-web` has no ESLint because `typescript-eslint` 8.74 requires TypeScript below 6.1 and the app uses TypeScript 7 (native); forcing it would be an incorrect resolution. Slice 51.5a instead adds Oxlint (`npm run lint`, `.oxlintrc.json`, gate stage `lint`; MIT, no TypeScript API needed): correctness rules, 0 findings on 1101 files. React-compiler rules (`set-state-in-effect`, `refs`, `globals`, `immutability`, `purity`, `use-memo`), `exhaustive-deps` (about 310 findings in deliberate patterns) and `no-control-regex` (intentional control-character validators) are off; nine real findings (unused variables/imports, one bare expression) were fixed without behaviour change. Type-aware lint rules stay unavailable until `typescript-eslint` supports TypeScript 7. The lint config is a global web gate input (`gate_scope.py`). Slice 51.5b counts native `<input type="file">` choosers for the auto-open gate (`nativeChooserTracker.ts`, installed in `main.tsx`): a click that is not cancelled starts the count; `change`, `cancel`, window focus or any later page input ends it. Vitest only (`nativeChooserTracker.test.ts`); no real-browser run, so the focus fallback is unverified in browsers and in the Tauri webview (a transient focus may end the count early, which fails safe). Slice 51.5a also fixes a product focus gap found by the 51.4l keyboard spec: the wizard is opened from the command palette, which closes with its command, so no trigger survived and focus fell to `body`; the wizard now returns focus to the always-present command entry button (`restoreFocusRef`). The 8 formerly red keyboard cases pass. 51.4q adds a browser test against the real isolated
server (`missing-names.native.ts`): every proposal of the fictional Q9 project
is overwritten with a typed name, applied, undone, redone, saved and reopened;
the 5 native tests pass. 51.4p added the user guide section
(`docs/manual/user-guide/02-projects.md`, "Naming unnamed objects"; docs checks
and the local-info check pass, no code change). The Wizard as a whole is not
declared complete. Audit of the former "source-derived details" (static read of
code and test names, no tests re-run): resolved from current code and tests are
validated command coverage and history serialization (`missing_name_apply.rs`;
`all_nine_q9_targets_scan_preview_apply_and_single_undo_restores_exact_blank_and_whitespace`,
`native_knxdb_all_q9_names_survive_reopen_before_undo_then_undo_redo_reopen_exactly`),
address/span formatting (`range_recipes_use_each_project_address_format_and_reject_reversed_spans`),
scan/page budgets and completeness signals (`DEFAULT_SCAN_LIMIT` 10 000, `DEFAULT_PAGE_SIZE` 100;
`q17_pagination_and_incomplete_scan_suppresses_full_totals`), preview invalidation/API plumbing
(`stale_snapshot_conflict_and_auth_guard_refuse_requests`, `client.test.ts`), manual-draft
retention within one open wizard (`drafts.test.ts`) and the surviving focus target for palette and
menu openers (`missing-names-keyboard.e2e.ts`). Decision for project and installation names:
`ProjectInfo` and `Installation` carry no description or comment field and the importer does not lift
`ProjectInformation@Comment`, so no clearly associated text exists in the model. They are always
manual input, which Q15 allows; the recipe evidence variants are exercised by synthetic tests only.
Adding a source would need a domain field, import, migration and a `docs/research` note first.
Slice 51.5c (focus after an automatic open; draft rule): an automatically opened wizard has only the
page body as opener, and `Overlay` treated that connected body as a valid return target, so Later
and Close left focus on `body` and the `restoreFocusRef` fallback never ran (a real defect, found by
the new tests). `Overlay` now treats an opener that is only the body as no opener and falls back to
`restoreFocusRef` (the command entry). Rule for drafts, now tested: typed or edited names live only
in the open wizard; closing (Later, Close) discards them, and a manual reopen starts from a
fresh scan (Escape shares the close path but has no dedicated test). Evidence:
`App.test.tsx` "returns focus to the command entry when Later / Close ends the automatic wizard",
"scans afresh on a manual reopen after Later"; `MissingNamesWizard.test.tsx` "starts every mount from the
fresh scan; typed drafts do not survive a close". Vitest only. Still open: the native-chooser
fallback in a real browser and the Tauri webview; project and installation names stay manual
until a researched source exists.
Slice 51.6 (native chooser gate in a real browser): `e2e/missing-names-chooser.e2e.ts` runs the
real app in headless Chromium (Playwright, mocked API). It opens a project through the command
palette so the real load path posts the scan, holds the scan answer behind a deferred route until a
native chooser is open (`filechooser` event), then answers it. The clicked input is a bare
`<input type="file">` appended to the body, not an app control: every app file input sits inside an
`aria-modal` dialog, which blocks the gate without the tracker. Proven in headless Chromium: while
the chooser is open the answered scan opens no wizard; the wizard opens after `setFiles([])`, after
choosing a file, and after a key press; a scan answered after the chooser closed opens it at once.
Events Chromium delivered after the chooser click: `input` and `change` for both an empty and a
one-file selection (no `cancel` event), `keydown` for the key press; no window `focus` was observed.
Negative control: with `installNativeChooserTracking` disabled the three held cases fail (the wizard
opens while the chooser is open). `Overlay.test.tsx` adds body-opener cases (focus stays on the
body without `restoreFocusRef`; with it, focus goes there). Not verified: a real desktop chooser
(window-focus fallback, a dismissed dialog that emits no event) and the Tauri webview. No defect
was found.
Report a genuine scope blocker rather than inventing source evidence or silently narrowing the entity set.

## Project/installation name source (2026-11-30)

Researched in `docs/research/2026-11-30-project-installation-name-source.md`: no verifiable source (`ProjectInformation@Comment` is empty or absent in all samples, installations have no description attribute). Both names stay manual; no domain field, migration, importer change or recipe (the optional name-source part is dropped).
