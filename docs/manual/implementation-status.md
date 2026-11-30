← Previous: [Known issues](known-issues.md) · [Manual index](README.md)

# Implementation status

## Catalogue keyboard selection (main since PR #154, 26 November 2026)

When Product is hidden, Tab reaches one selection button in each row's first
visible metadata cell; Enter or Space selects that product. The accessible name
includes the product identity, and valid column preferences survive reload.
The unresolved batch-outcome selection lock remains. Delivered on `main` via
PR #154 (merge `ca93fa4d5`) after a passing 11-stage change-scoped package gate
(1,553 browser tests). This is not part of the released Alpha 23 baseline or a
full accessibility compliance claim.

## Alpha 23 baseline

[Alpha 23](../releases/alpha23.md) ships, at the bounded scope its notes list: parameter
values and last-download marks kept per module instance; a **Configuration** tab for
devices with an installed module package (editing and exporting only, nothing is sent to a
device) and the `knx devconf` command including read-only `export-stored`; an optional,
manual Reko catalogue source beside local files; a searchable send destination and a send
action from the group-address workspace; bus-monitor sticky details, sortable columns and
session counters; more parameter-layout fidelity; compact dropdowns and configurable
table columns; and further programming safeguards that were tested against simulators
only. Project schema moves **21 → 22** and the product database **33 → 34**; **Alpha 22
and older refuse the upgraded files.** The Reko catalogue was tested with local fixtures,
not the live provider. #50, #51 and #53 are closed; #49 and #52 remain open; #22 remains
open. Native evidence below retains its measured builds, not blanket acceptance of the
Alpha 23 desktop.

## Alpha 22 baseline

[Alpha 22](../releases/alpha22.md) ships the bounded workspace, parameter,
caption, focus and module-owner changes below. It also moves more server waits
off the asynchronous runtime and extends **experimental**, explicitly selected
TCP to CLI diagnostics, comparison, service control, ordinary download/restore
and System-2 observation/execution/recovery, plus server/Web device comparison,
diagnostics and service control. UDP stays the default, with no fallback;
software/loopback evidence is not real-interface interoperability.
Project schema 21 and product database 33 are unchanged from Alpha 21.
The #36/#48 reporter confirmations concern fixes shipped in Alpha 21, not new
Alpha 22 fixes. #30 is closed; #22 remains open. Native evidence below retains
its measured builds, not blanket acceptance of the Alpha 22 desktop.

<a id="folder-caption-language-14-november-2026-wp06-s1-published-on-main"></a>

## Folder-caption language (since Alpha 22)

A bounded runtime successor reads literal installed-product folder captions
from uniform project/20 or a schema-23 owner's exact namespace and selects a
translation for an explicitly requested product language using the existing rule.
Saved text, including blank fields, still wins; grouping, placement and history
stay unchanged. Optional provenance names the selected language or why the
literal default was kept; without a language request the field is absent.
A translation-pass resource refusal withholds the whole optional caption overlay,
not a default-caption fallback. Runtime `8de9487de` is independently reviewed,
software-accepted through the complete selected 17-stage gate and published on
main with parent-verified exact readback, frozen inputs and checked user data
untouched. The selected namespace corpus regression passed 97/97; this is not
full manufacturer/reference compatibility. **Ships in Alpha 22, not whole-WP-06
acceptance.** Templates,
empty/nested/module folders, recomputed placement and new writes remain outside
this slice; no ETS compatibility, native UI or hardware claim.
[Exact epochs, amendments and coverage limits](../status/2026-11-14-wp06-folder-caption-language.md).

<a id="unresolved-module-owner-activation-14-november-2026-integration-candidate"></a>

## Unresolved module-owner activation (since Alpha 22)

The bounded read-only server overlay reports an imported module object's
activation as `Undetermined` with no channel when its own instance cannot be
resolved and evaluation ran. Genuine unscoped/resolved controls are unchanged;
without an evaluable program the state remains `NotEvaluated`. Corrected source
has retained focused 17 unit + 9 HTTP passes and independent approval. The
main-first slice is software-accepted and published as `e31f0e062` (selected
gate14/14, Rust2090passed/73ignored, separate corpus51/51). Ships in Alpha 22;
this is not native UI acceptance, a new module mapping or
permission to create/write module objects. Whole WP-07/KL-068 remains open.
[Source epochs, fictional controls and limitations](../status/2026-11-14-wp07-unresolved-module-owner.md).

<a id="notes-and-instructions-keyboard-focus-14-november-2026-integration-candidate"></a>

## Notes and instructions keyboard focus (since Alpha 22)

Preview settlement and explicit Cancel restore focus to the exact initiating
button while that action still owns focus; moving elsewhere withdraws automatic
restoration. Buttons retain real disabled semantics, and Confirm/Apply is never
automatically activated. Focused component and production-browser checks passed.
The [bounded native record](../status/2026-11-14-wp11-editor-focus-candidate.md)
combines five valid carried cells with Native05's new Notes 100% cell: six whole
cells / twelve focus predicates across two epochs, not a fresh six-cell run.
The measured build is frozen `9ea3c5a9c-DIRTY`, not the main-first integration
candidate `994d9bd5d`. The record retains failed attempts, shared-service/software
rendering exclusions and separate native/runtime source epochs. The bounded
focus slice is independently reviewed, software-accepted and published on main
as `ea7ac7ae1` (selected package gate 11/11, nested web 43/43). It ships in
Alpha 22, does not rebind the native evidence to main and does not close broader
WP-11.

<a id="parameter-navigation-hierarchy-14-november-2026-source-candidate"></a>

<a id="parameter-navigation-hierarchy-14-november-2026-main-only"></a>

## Parameter navigation hierarchy (since Alpha 22)

Supported evaluated display containers organize their existing child parameter
areas. Disclosure state is presentation-only; search and contextual paths name
the container, and existing downloaded-value marks aggregate from its children.
No new write authority or arbitrary nested hierarchy is inferred. This bounded
slice is independently reviewed, software-accepted and published on main as
`2867ee1b5`; ships in Alpha 22, without a hardware-interoperability claim.
[Actual checks and boundaries](../status/2026-11-14-parameter-navigation.md) ·
[Bounded contract](../contracts/parameter-workspace.md#evaluated-display-containers-source-candidate-after-alpha-21).

<a id="literal-rowcolumn-translations-14-november-2026-sourcefocused-verification"></a>

## Literal row/column translations (since Alpha 22)

The bounded WP-05 implementation projects literal program-owned axis captions in
the requested product language through the existing grid text fields. Own-source
fallback, explicit empty and conservative template/scope exclusions are retained.
Fictional ProductDB/actual HTTP and both matrix browser configurations have passed
focused regressions; independent Standards and Spec source reviews approve with
no findings. [Contract and evidence limits](../contracts/alpha16-parameter-layout.md#literal-program-owned-axis-translations).
Afterwards the selected 15-stage package gate (Rust 6001 passed/181 ignored, corpus 97/97, 37 web stages) accepted it and it was published on main 14 November; ships in Alpha 22 without a new native-app claim. Parameter-driven axis captions, modules/Repeat and the broader layout
backlog stay open.

<a id="experimental-transport-labels-main-only-after-alpha-20"></a>

## Experimental transport labels (since Alpha 21)

TCP tunnelling and USB/serial TP-UART are labelled **experimental** wherever
transport is selected or observed in the status bar, Bus Monitor and TCP line
scan. A translated note makes UDP tunnelling the supported path and discloses
that TCP/serial tests use simulated and loopback peers, not a real interface.
This changes presentation only, not connection behaviour. The
[Alpha 21 notes](../releases/alpha21.md) retain the same boundary.
[Transport scope](user-guide/07-bus-and-interfaces.md#optional-tcp-source-candidate-8-november-2026).

<a id="manufacturer-names-and-complete-product-metadata-source-candidate-after-alpha-20"></a>

## Manufacturer names and complete product metadata (since Alpha 21)

Devices and Product data share a read-only name resolver for installed names and
unambiguous retained masters, with exact-ID fallback. Expand Database records for
all normalized scalar product/hardware/program data, every matching catalogue
placement/section, sanitized source provenance and file-scoped additional
attributes. Original XML, binary payloads and verified hardware capabilities are
not implied. [Coverage, regression seam and limits](../contracts/device-product-metadata.md).
Available in Alpha 21; existing Alpha 20 installations need an upgrade.

<a id="background-activities-source-only-after-alpha-20"></a>

## Background activities (since Alpha 21)

An expandable footer observes actual App-owned project loading/saving, device
editor reads, read-only comparison and retained catalogue jobs. Its summary
waits two seconds; visible success clears after three seconds, errors require
acknowledgement. Existing bus status and result panels remain. Ordinary device
downloads and other panel-owned jobs are not migrated. Focused regression and
real-App browser verification cover both languages and narrow/wide layouts.
[Scope and remaining work](../status/2026-11-10-background-activity-footer.md).

<a id="serverweb-tcp-scan-candidate-after-alpha-20"></a>

<a id="serverweb-tcp-scans-main-only-after-alpha-20"></a>

## Server/Web TCP scans (since Alpha 21)

The bounded source successor adds a scan-local UDP/TCP selector, actual
transport/skip/cleanup provenance and strict session/incarnation cancellation,
comparison and deliberate reconciliation. UDP remains the default independently
of the monitor preference. Independent source closure passed; the complete selected acceptance plan
is closed by source-bound composition; included in Alpha 21, no real-gateway claim.
[Acceptance and verification boundary](../status/2026-11-10-server-web-tcp-scans.md).

<a id="german-parameter-metadata-main-only-after-alpha-20"></a>

## German parameter metadata (since Alpha 21)

The parameter editor translates known type, value-source and manufacturer-access
labels with the UI language. German shows **Auswahl**, **Im Projekt gespeichert**,
**Programmstandard**, **Nur lesen** and **Lesen und Schreiben** instead of raw
English metadata. Original tokens remain in tooltips. Manufacturer parameter
names, choices and values still use the separate product-data language and its
existing fallback; changing UI language never rewrites them.
[Scope and regression coverage](../status/2026-11-09-german-ui-copy.md).

## Alpha 21 — current pre-release

Alpha 21 adds pending-device navigation, batch programming with explicit review,
last-download comparisons for parameter values, links and flags, improved
save/editor concurrency, background journal writes, description editing and
richer product metadata. TCP scans and read-only CLI lookups are explicit and
experimental; UDP remains supported. No new physical-hardware evidence.
[Release scope, upgrade notes and boundaries](../releases/alpha21.md).

Project schema **19 → 21**, product database **32 → 33**. Alpha 20 refuses both
after writable conversion. Close KNXBench and back up the complete data directory,
projects, product database and original inputs before upgrading. Return only by
restoring pre-upgrade copies. History not yet flushed can be lost on a crash;
ordinary editor requests skipping a save queue is not a blanket nonblocking claim.

## Alpha 20 — previous pre-release

The [Alpha 20 notes](../releases/alpha20.md) retain that release's historical
scope and upgrade boundary; the newer capabilities above ship with Alpha 21.

<a id="optional-tcp-monitorgroup-traffic-candidate-8-november-2026"></a>

## Optional TCP monitor and group traffic (since Alpha 20)

Alpha 20 adds explicit TCP to CLI bus monitor/write and the shared
server/Web bus-monitor session. UDP remains the default; device programming,
scans and discovery/routing do not follow the TCP preference. The source-backed
[contract](../contracts/tcp-tunnelling.md) requires truthful observed transport,
bound group actions, skip/loss accounting and cancellation cleanup. Independent
review and all 15 selected package stages passed ([software acceptance](../status/2026-11-08-optional-tcp-tunnelling.md)).
This is not real-gateway interoperability evidence.

**10 November source successor:** CLI `bus scan --device` and `--line`/`--range`
now accept explicit UDP/TCP. UDP remains the default; invalid transport options
refuse before I/O, dry runs open nothing and device replies still determine
occupancy. Independent review and integrated acceptance passed on `ac9b23814`
([results and limits](../status/2026-11-10-cli-tcp-scans.md)); this does not change
server/Web scans or claim release/hardware interoperability.

<a id="current-source-implementation-captured-saved-instance-priority"></a>

## Captured saved-instance priority (since Alpha 20)

Alpha 20 implements a separate read-only captured saved-instance
priority observation in the model and device-detail API. Native schema17 retains
old files/history as NotCaptured; original source facts are not inferred or
resolved against products ([acceptance and limits](../status/2026-11-06-saved-instance-priority.md)).
It is shown as a read-only **Saved project priority** row in the
communication-object editor, with no table column and no editing control
([UI consumer](../contracts/saved-instance-priority.md#read-only-ui-consumer-7-november-2026)).
Project comparison compares it, and the documentation report lists it in a final
column ([report consumer](../contracts/saved-instance-priority.md#documentation-report-consumer-7-november-2026)).
A second read-only **Effective project priority** row shows the resulting value
and whether it comes from the saved object or the product
([effective contract](../contracts/effective-object-priority.md)). Alpha 19 and earlier have none of these rows.

<a id="main-only-implementation-literal-product-folder-declarations"></a>

## Literal product-folder declarations (since Alpha 20)

In **By saved project folder**, an already assigned Folder can show a bounded
literal declaration from its authenticated current installed product. A separate
source badge distinguishes it from saved text; IDs and full saved paths stay
visible. Existing admitted saved text keeps precedence, including blank/space
fields. Labels never change grouping, activation, placement, edits or history.
Templates, translations, module placement, staleness and priority remain outside
this slice. The real-source probe calibrates four literal declarations, not a
complete original-package import or a real missing-saved-text fallback.
The bounded software slice passed independent review, both complete selected
package gates and the source-bound server build/version; this is not hardware or
native-shell acceptance.
[Scope and verification](../status/2026-11-06-declared-product-folder-captions.md).

<a id="main-only-after-alpha-19-passive-usb-serial-listing"></a>

## Passive USB-serial listing (since Alpha 20)

Settings, status-bar configuration and Bus Monitor share **List USB-serial
candidates** beside the manual path. It inspects only bounded Linux server-local
by-id aliases and metadata; candidates are not KNX compatibility, availability or
permission evidence. Selection sets only the path, never Connect or source/mode.
Missing/unreadable aliases, unsupported platforms, older servers and truncated
lists are disclosed separately. Manual paths remain available. There is no new
physical witness.
[Acceptance](../status/2026-11-05-wp26-passive-serial-candidates.md) · [Usage and limits](user-guide/07-bus-and-interfaces.md#passive-usb-serial-candidates-since-alpha-20).

<a id="main-only-after-alpha-19-linux-usbserial-tp-uart"></a>

## Linux USB/serial TP-UART (since Alpha 20)

`knx bus monitor` and `knx bus write` accept an explicit `--serial` device plus
`--source` for a Busware TUL running transparent firmware. Monitoring is passive;
active sending waits for link confirmation and supports standard TP1 frames only.
This is software-tested transport support, not physical compatibility or USB/HID
support. The Linux server, Settings, browser monitor and status-bar selector also
offer explicit serial passive/active selection with session-bound sends and
reserved cleanup. They require a server-local path and unique source address;
selection never connects. The software package is not physically verified.
Device management, downloads and scans remain IP-only.
[Server/UI usage](user-guide/07-bus-and-interfaces.md#usbserial-tp-uart-linux-server-since-alpha-20) ·
[Server/UI acceptance](../status/2026-11-04-usb-serial-ui.md).
[CLI usage](user-guide/10-command-line.md#usbserial-tp-uart-linux) ·
[Evidence and limits](../status/2026-11-04-usb-tpuart.md).

<a id="main-only-after-alpha-19-compare-from-the-device-editor"></a>

## Compare from the device editor (since Alpha 20)

**Compare** beside **Download to device…** opens the existing gateway-confirmed
read-only review for the exact edited device. It shares progress, cancellation
and session results with the Devices table; changing views does not create a
second comparison queue. Opening the review alone contacts no device. Existing
family/read/adoption limits remain unchanged.
[Acceptance and boundaries](../status/2026-11-03-wp27-device-editor-compare.md).

<a id="main-only-after-alpha-19-group-address-sub-range-navigation"></a>

## Group-address sub-range navigation (since Alpha 20)

Columns and Atlas no longer lose a populated sub-range when local navigation
leaves an Explorer-selected range. Explicit local navigation takes over; a later
Explorer activation takes it back, even when selecting the same range again.
Search, selection and stored membership remain unchanged. Atlas still shows direct
members only after local range selection. [Acceptance and boundaries](../status/2026-11-03-wp28-group-address-subranges.md).

<a id="main-only-after-alpha-19-import-findings-after-reopening"></a>

## Import findings after reopening (since Alpha 20)

Opening a native project reprojects the stored primary report's counted errors
and warnings into the session log. The log explains historical/opening-time
provenance and provides the full original report on explicit request, including
when its 16,000-entry cap leaves fewer findings than the counters. No reimport,
new compatibility assessment or recovery of missing legacy evidence is implied.
[Scope and verification](../open-work/WP-25-import-findings-after-reopen.md).

<a id="alpha-19--current-pre-release"></a>

## Alpha 19 — previous pre-release (history)

Alpha 19 (`v0.1.0-alpha.19`, source cutoff `858b0a24d`) adds read-only
manufacturer-distribution inspection, the consented diagnostic bundle and narrower
regular-programming and restore rules. None of it is new hardware support;
programming, restore and diagnostic behaviour is tested with simulated or loopback
transports only, and the allocation mismatch of issues #30/#22 is unresolved.
[Release scope, upgrade notes and boundaries](../releases/alpha19.md).

| Capability | Boundary |
| --- | --- |
| Distribution inspection | `knx products inspect-distribution <source.xml\|source.zip>` prints JSON (or opt-in `--output-format html`) about catalogue, hardware, application, dependency, source-candidate and baggage facts. It installs nothing, runs no scripts, uses no network and always reports `complete: false`. [Contract](../contracts/distribution-inspection.md). |
| Diagnostic bundle | **Report problem…** builds one reviewed, consented local ZIP; on device/bus CLI commands `--diagnostic-bundle <new.zip>` is consent for that invocation. See the sections below. System-2 leaves only as its closed projection and short report. |
| Post-download run state | The read-only check after a regular download can report PID 6 of the application program object on exact masks `0701h`/`0705h`, and on `0700h` only after a qualified property description. It is the property's state, not device health. [Contract](../contracts/post-download-run-state.md). |
| Write and restore rules | `CustomerAdjustable` declarations refuse regular preparation and restore; the Easy3/070n route omits only whole bytes proved inactive; restore needs captured serial evidence that matches the live answer, so format-1/2 backups no longer restore. New backups use format 4. [Inactive bytes](../contracts/inactive-byte-write-selection.md) · [restore binding](../contracts/regular-restore-exemplar-binding.md). |
| Workbench | Settings as a center page, passive source Button labels, a checked IP-address literal editor and the support-read activity-history fix. |

Native/store and model **16** are unchanged; the product database moves **30 → 31**
through one data-only migration on a writable open. Alpha 18 refuses product31,
format-3/4 device backups, activity-history pages with the `supportDiagnostics`
kind and System-2 journals with an allocation-comparison record. Opening Alpha 19
files in Alpha 18 is not tested. Keep independent backups before upgrading.

<a id="main-only-after-alpha-18-settings-workspace"></a>

## Settings workspace (since Alpha 19)

App settings use one continuous center-workspace page, with top section jumps,
normal navigation and no modal Escape behavior. Settings remains available
without a project. Properties is temporarily hidden without changing its prior
visibility preference; project selection and real notes/instructions editor
drafts remain intact. Existing immediate-apply, acknowledged-save and failure
feedback paths are unchanged. Alpha 18 and earlier have the older modal.
[Settings contract](../contracts/settings-workspace.md) ·
[Opening Settings](user-guide/09-settings-and-appearance.md#opening-settings).
Since Alpha 22: Settings has its own direct sidebar entry alongside
Diagnostics, reachable without opening a category; the toolbar gear and palette
still open the same workspace. Released Alpha 19–21 keeps the sidebar entry
inside Diagnostics. Browser verification is not native WebKitGTK/Tauri or hardware acceptance.

<a id="diag-03-local-candidate--not-released-29-october-2026"></a>

<a id="diag-03-main-only--not-in-alpha-18-31-october-2026"></a>

## DIAG-03 diagnostic bundle (since Alpha 19)

The recorder/bundle foundation reached main through `bc77abdb2`; the supplementary-section, quit-layering and no-source review closeout is delivered through `7443e2ea6`. The latest [source acceptance](../status/2026-11-01-diag03-closeout.md) includes actual EN/DE production-Web downloads, not only API fixtures. The
server records tunnel-opening device operations; the Web wizard and CLI share
previewed, explicitly consented local ZIP export. A real simulator → server →
production-Web → ZIP run checked byte-identical recordings, EN/DE layouts and
installed-CLI flag boundaries. All fourteen original System-2 boundary cases ran
on synthetic data with real producers and writers. These are source-bound
software checks, not physical-hardware acceptance.

The optional whole-project section copies the **saved** native project, not
unsaved edits; it stays off by default and is not comprehensive anonymization.
System-2 exports only an admitted closed projection and report, never raw
expected/readback bytes or recordings. Declared memory and raw non-System-2
recordings require consent and carry a "possibly passwords; keep private" note;
recognized keys stay redacted at capture, but arbitrary memory is not classified
as credential-free. Session log and browser state now carry reduced typed facts
with explicit omitted-field counts, not arbitrary free error text. The optional
monitor section pins the existing session's reviewed ten-minute window so new
traffic does not change what was reviewed; access/text and unclassified payloads
are withheld. P1/P2 would apply only to a separately authorized future raw
System-2 export.
[Work/status](../open-work/DIAG-03-unified-diagnostic-bundle.md) ·
[Privacy boundary](../research/2026-10-29-system2-bundle-credential-boundary.md).

<a id="source-implementation-after-alpha-17-system-2-results-and-reports"></a>

<a id="alpha-18--current-pre-release"></a>

## Alpha 18 — previous pre-release (history)

Alpha 18 (`v0.1.0-alpha.18`, source cutoff `bb2d8e51e`) answers issue #31 and
follows up on issue #30. None of it is new hardware support; System-2, tunnel and
report behaviour is tested with simulated or loopback transports only, and the
allocation mismatch of issues #30/#22 is unresolved.
[Release scope, upgrade notes and boundaries](../releases/alpha18.md).

| Capability | Boundary |
| --- | --- |
| System-2 result and report | The experimental path distinguishes completed transfer steps from an unfinished final check, keeps download and recovery results separate and saves a privacy-safe report of an ended retained operation without a new bus read (status schema 4, report format 3). Workflow: [devices](user-guide/05-devices-and-products.md). |
| Final-step failure category | When the last step fails in its own verification or Verify Mode restore, the panel and report say whether a comparison disagreed, a read gave no usable answer or the final write did not complete, with the stage. This names the operation, not its cause. Older operations and uncertain stops show "unavailable"; nothing is backfilled. [Contract](../contracts/system2-download-result.md#final-step-failure). |
| Project settlement | Uncertain writes make memory parts pending; only verified results whose exact preparation/source is still current clear programming marks. A central notice and explicit **Reload marks** retry identify stale displayed marks outside the Download tab or Devices table. [Evidence](../status/2026-10-28-system2-result-integration.md). |
| Tunnel and waits | A closed tunnel ends a send with a typed cause; System-2 and ordinary download persistence no longer run on the tunnel's runtime workers; experimental waits are 10 s / 15 s / 120 s. Field verification (S2-04) was open at this release; later (15 November 2026): two reporter runs (28 October, 8 November 2026) held the tunnel to the end, the original loss cause is unproven. [S2-04](../open-work/S2-04-tunnel-loss-after-checkpoint.md#closure-15-november-2026). |
| UP258 defaults profile v3 | Invisible parameters keep their source data (observation-supported hypothesis). New physical execution of v1/v2 bundles refuses. |
| Workbench and CLI | Group-address CSV column profiles (address-only), `knx doc-export --language de`, explicit installation for line-less catalogue devices, `TypeDate` and legacy long-enum binary retention, desktop separator text-selection fix. |

Native/store and model **16** are unchanged; the product database moves **28 → 30**
through data-only migrations on a writable open. Alpha 17 refuses product30,
defaults-profile-v3 bundles and System-2 journals with a final-step record. Opening
Alpha 18 files in Alpha 17 is not tested. Keep independent backups before upgrading.

<a id="alpha-17--current-published-pre-release"></a>

## Alpha 17 — previous published pre-release (history)

Alpha 17 (`v0.1.0-alpha.17`, source cutoff `20ab2f7ea`) is published as a
pre-release on 26 October 2026. It answers issue #30 for the experimental UP 258D12
System-2 download, makes the regular memory download stricter about what it writes
and claims, keeps the cause of failed downloads and adds association links to
comparison adoption. None of this is new hardware support; new download, System-2
and diagnostic behaviour is tested with simulated or loopback transports only.
[Release scope, upgrade notes and boundaries](../releases/alpha17.md).
Publication is verified at immutable `a9ea32d72364478b25e158d0b95465af7a4702df`:
both release workflows succeeded, public asset checksums/digests and the Docker
amd64/arm64 index and revision match the tag, and isolated smokes on the public
artifacts passed. No FUSE launch, interactive GUI, hardware or local ARM64 run.
[Public verification record](../evidence/release-alpha17-2026-10-26.json) ·
[acceptance](../releases/alpha17.md#acceptance-and-verification).

| Capability | Boundary |
| --- | --- |
| System-2 prestate observations and safe recovery offer | Exact UP 258D12 application `M-0001_A-9205-04-9270` only. Hardware type, mask version and manufacturer stay hard; other prestate differences are recorded, not refused. No placeholder backup; recovery unavailable when the prestate does not describe the device. Hardware outcome unverified; issue #30 stays open. |
| System-2 refusal diagnostics | Own locks are no longer shown as a foreign holder; an early refusal shows the server's reason code for the current server run only. `gatewayBusy` still does not identify its mechanism. [Workflow](user-guide/05-devices-and-products.md#a-busy-hint-is-not-the-system-2-failure-reason-since-alpha-17) · [S2-02](../open-work/S2-02-gateway-busy-after-failed-runs.md). |
| PID 7 width and typed refusal | Two- or four-octet pointer element kept raw; a refused PID 7 answer shows a closed typed reason with counts, raw bytes stay private. [Contract](../contracts/system2-safe-failure-diagnostic.md). |
| Regular download checks | Identity widths, scope advice, read-only check after download, backup format 2 with the prior application, source-checked settlement, stop only before the first change, vendor-plug-in programs refused. No device family or hardware claim added. |
| Download failure cause | One payload-free cause in status, log, history, report and CLI; System-2 runs outside this contract. [Contract](../contracts/download-failure-diagnostic.md). |
| Workbench | Association link adoption, saved object folders, Flow group names, version timeline, sortable catalogue table, shared matrix object width. |

Native/store and model **16** and product database **28** are unchanged from
Alpha 16; no migration. Device backups (format 2), new activity-history rows and
new System-2 operation records are refused by Alpha 16 rather than dropped.
Opening Alpha 17 saves in Alpha 16 is not tested. Keep independent backups before
upgrading.

<a id="alpha-16--published-pre-release-public-artifacts-verified"></a>

## Alpha 16 — published pre-release, public artifacts verified (history)

**Snapshot: 24 October 2026**, frozen runtime/test source
`86b4a7fc68b3d3206c00511b14f41e025e33de4d`. Bounded software outcomes and all four
final local amd64 artifacts have parent acceptance; **local amd64 software/package
acceptance is complete**. Alpha 16 is published at immutable
`f2e3ec6e4b227b49dc74fdba4cdadc3ab91e7c3d`; CI-built public assets retain that
separate identity. Both formerly blocked
pinned-input criteria passed at documentation HEAD `a9295a52` with the owning
release-mode integration build after owner-authorized exact historical restoration
of 111 files (one non-package), 115 instances / 113 unique payloads. Parent verified
the results and preserved mapping/original/input/archive/source/user/history guards.
No further materialization or repinning is authorized. The owner explicitly limits
local preacceptance to amd64; extra local ARM64 preacceptance is deferred and
unverified, not a blocker. Normal release channels and the standard amd64+arm64
container workflow remain unchanged; both remote workflows and public asset/OCI
identities are now separately verified.
The named final standalone artifact smoke now passes public synthetic ETS
import/save/switch/reopen and authentic committed native13 upgrade to native16,
save, switch and reopen: 23 checks in one attempt, preserved topology/retained XML, matching
common-column rows across 14 predecessor tables and SQLite integrity OK in both
stores. Originals/protected data remain unchanged; processes end and leases
release. This is not undo/redo operation proof, per-package replay, browser,
hardware or ARM64 acceptance.
Parent documentation review is complete and the parent exercised conditional
publication Go after readiness/preflight confirmation. The explicit 24 October
bundled amendment accepts historical Gate9
plus reviewed affected-successor checks/owning builds and final artifact smokes,
not one full gate at this SHA or summed coverage. The remote dry-run criterion is
superseded by required actual normal final-tag publication and public verification;
no remote dry run is claimed. Both normal publication workflows and public
artifact/checksum/digest/revision readback are complete, including exact native
amd64/arm64 OCI revisions and version/`latest` index equality at readback.
[Public verification record](../evidence/release-alpha16-2026-10-24.json). Final
Pages run `40086558178` deployed docs/site revision `83376509`; 40/40 files and
4/4 aliases matched live HTTP bytes, with no exclusions. This is deployment and
HTTP byte verification, not independent browser-rendering acceptance.
[Current evidence matrix](../goals/alpha16-release-plan-2026-10-23.md#current-acceptance-disposition--24-october-2026)
and [published release scope](../releases/alpha16.md).

| Source capability | Current boundary |
| --- | --- |
| Configured experimental System-2 download in the existing device UI, HTTP and shared App/CLI | Exact UP 258D12 application `M-0001_A-9205-04-9270` only; actual project parameters/links/flags, retained-source refusal rather than defaults. Ordinary programming consent plus four exact typed phrases. Fresh actual affected prestate must be persisted/read back before setup or data writes. Bounded software acceptance recorded; hardware outcome unverified. |
| Original-operation status and explicit System-2 recovery | Durable selected-original reattachment; historical inventory/selection over authenticated HTTP, no historical dropdown. Original backup/target and separate acknowledgements, never current defaults; no automatic retry/resume/restore. Affected-region backup and source-shape replay are best-effort, not a whole-device/allocator image or proven physical recovery. |
| Process-owned catalogue update jobs and App-root UI | Mounted managed installer, bounded upload/preview/apply and complete paged reports, cooperative cancellation and close/drain ownership. Blocking corrections and one actual mounted Large-profile outcome have source-bound acceptance. COMMIT evidence, uncertainty, cleanup and backup retention remain independent facts. Named bounds are not aggregate RSS/disk quotas, hard latency or power-loss guarantees; the measured input did not exceed Standard's 4 GiB decoded ceiling. |
| Device → project comparison adoption | Separately previewed/confirmed named parameters with exact typed source attribution only; one atomic undoable edit. Stale/ambiguous or unsupported mixed selections refuse. Raw/unknown/masked rows, tables, individual addresses, GA and associations cannot be adopted. Project → device uses the existing validated download review, not a second write path. |
| Catalogue-authored Save/Save As source acquisition | Unique measured winning sources and recorded package ownership acquire the complete exact original `CataloguePackage` plus required members. Server/desktop reopen uses the normal installer, including with an empty catalogue. Missing/corrupt/ambiguous new dependencies refuse; old missing sources are not invented. Older-reader compatibility is untested despite no schema bump. |
| Parameter block/separator caption language | Selected product-language `Text` overlays precede existing placeholder resolution. Explicit empty translations remain empty; row/column text-parameter references and broader layout semantics are not newly admitted. |

Source constants remain **native/store 16 and model 16**, with the separate
**product database at 28**. Writable catalogue open migrates product26 → 27 → 28,
including master provenance and promotion repair; Alpha 15 refuses product28.
Historical provenance that was never measured stays unavailable. Keep independent
closed-catalogue and project backups before upgrading; no older-reader promise
follows from unchanged native/model numbers.

[System-2 mount](../contracts/alpha16-system2-http-mount.md) ·
[Catalogue runtime](../contracts/catalogue-jobs/alpha16-runtime.md) ·
[Comparison adoption](../contracts/alpha16-comparison-adoption.md) ·
[Source portability](../contracts/alpha16-catalogue-portability.md) ·
[Caption-language scope](../contracts/alpha16-parameter-layout.md).

The final mounted HTTP/worker/store recovery scenario reaches all 105 assertions:
exact original TestHardware state, reopened `Restored` journal, immediate once-only
refusal and second-restart refusal without further connection/mutation. This is
not a physical-device result, ETS parity or whole-device recovery certification.
Operation-local fresh/recovery plan reuse retains independent integrity barriers;
no universal performance or >4 GiB Large-boundary result is claimed. Local amd64
artifact identities and minimal-smoke exclusions are in the release note, not
evidence of ARM64 runtime acceptance or CI-built public download identity. The
separate public record does not add public-container runtime or AppImage GUI
acceptance. No ledger/limitation closure follows.

The dated Alpha-15 and older sections below retain their historical evidence;
the Alpha 16 and Alpha 17 sections above supersede their old System-2, migration and
catalogue-authored portability boundaries, not their release availability.

## Alpha 15 workbench and data boundary

Since Alpha 15, the File menu has keyboard/focus-aware submenus and viewport/zoom
placement; shared controls distinguish primary and destructive actions; topology
counts name communication objects. Measured/resizable table columns and pane
drags account for zoom, Overview separates current file size from unsaved state
and counts canonical catalogue entities, and the monitor explains missing DPTs
without guessing one. These features are delivered at the cutoff, not local-only.
[Table contract](../contracts/table-column-widths.md),
[status metrics](../contracts/project-status-metrics.md).

Product data migrates 24 → 26 on writable open: typed placements/enumerations,
idempotent unknown-row identity/repair, and translated `SuffixText` beside values
(including the checked editor). Complete response-local module paths keep nested
nameless areas, diagnostics and drafts apart; they grant no durable instance mapping
or new writes. Unavailable catalogue errors are retained and read-only CLI
catalogue/documentation readers no longer create or migrate the on-disk database.

Native/model16 stays with no new persisted project kind. Larger measured bounds
and uppercase legacy-table import are included. Older builds refuse product26;
opening Alpha 15 project saves in Alpha 14 is unverified. V23–v25 promotion
residues remain open. Independently back up closed project/catalogue files and
all Docker data before upgrade.

The System-2 source preview is offline; the separate declared-memory diagnostic
profile is CLI-only, ProductDB-derived and identity-gated, with offline/simulator
evidence but no hardware run. Web diagnostics remain generic identity-only in
this release; since Alpha 17 the web dialog also offers the memory profile
(simulator-verified only).
Neither enables System-2 programming, new write admission or complete recovery.
[Release scope and explicit boundaries](../releases/alpha15.md).

<a id="system-column-in-devices-source-builds-after-alpha-14"></a>

## System column in Devices (since Alpha 15)

The Devices list shows each device's KNX system family (System 1, 2, 7 or B;
other profiles by name) from the mask version its application program declares
in the product database, through one cited table. Unknown masks and missing
product, program or mask are shown as such, never guessed; a mask read from a
device is not used. Sortable and filterable by label or mask.
[Operating instructions](user-guide/05-devices-and-products.md#system-column-source-builds-after-alpha-14),
[sources](../research/2026-10-19-mask-version-system-family.md).

<a id="catalogue-entries-explained-and-cleanup-source-builds-after-alpha-14"></a>

## Catalogue entries explained, and cleanup (since Alpha 15)

Device catalog rows show the application, its version, the catalogue section and
the source file, so entries with equal names can be told apart. **Clean up
catalogue** removes only entries you select, after a preview that names entries
that are the last one for their product and application, and after a full
catalogue backup. Products, applications and package files stay; no disk space is
freed. [ADR-0145](../adr/0145-catalogue-cleanup-removes-placements-only.md),
[operating instructions](user-guide/05-devices-and-products.md#cleaning-up-the-catalogue-source-builds-after-alpha-14).

<a id="device-empty-topology-ranges-source-builds-after-alpha-14"></a>

## Device-empty topology ranges (since Alpha 15)

The Topology diagram hides lines without devices and areas without a populated
line. All ranges remain in the project tree, with the same editing and device
creation actions. Devices with zero communication objects and unassigned devices
remain visible. [Operating instructions](user-guide/03-buildings-and-topology.md#the-two-views).

## Product data and parameter presentation (Alpha 14)

Manufacturer ZIPs that hold `.knxprod` packages install as a whole from the
catalogue picker and `knx products ingest` (every inner package or none; other
files listed, not stored; complete databases need `--allow-large-package` on the
command line). Rows declared as indented are indented, the object table names an
object's size, and packed time units show the original value instead of a count.
[ADR-0140](../adr/0140-vendor-zips-of-product-packages-install-as-a-whole.md),
[operating instructions](user-guide/05-devices-and-products.md#parameters).

## Object-local function dropdowns (Alpha 14)

The separate Device functions disclosure is removed. Expand an object to find
its supported manufacturer enum controls below DPT. Exact structural references
map to configured object IDs; ambiguous and module-local mappings are not guessed.
Use Parameters to enable a device with no objects. Existing revision-bound
writes, inline errors, Undo and native persistence remain in force.
[Operating instructions](user-guide/05-devices-and-products.md#device-functions-since-alpha-13).

## Notes when deleting (Alpha 14)

Deleting a device, group address, area, line, building part or group range that a
project note belongs to now lists those notes first. For each one you choose:
keep it on the project, move it to another element, or delete it; confirming
applies your choices and the delete as one step that Undo reverses. The command
line, a group address CSV import with delete rows and removing missing devices
after a bus scan still refuse, but now name the affected notes instead of a
generic error.
[Operating instructions](user-guide/01-user-interface.md#notes-when-deleting),
[ADR-0138](../adr/0138-notes-get-an-explicit-decision-before-a-delete.md).

## Declared parameter grids (Alpha 14)

Parameter areas whose product data declares a `Table`/`Grid` layout render as a
matrix of the existing editable rows at their declared cells, with declared
captions. Other areas keep rows and say why (no grid, unknown variant, invalid or
unreadable declaration). Drafts, write checks and closed areas are unchanged.
[Operating instructions](user-guide/05-devices-and-products.md#parameters),
[ADR-0137](../adr/0137-declared-parameter-grids-reach-the-workspace.md).

<a id="source-button-labels-in-parameter-grids-main-only"></a>

## Source Button labels in parameter grids (since Alpha 19)

A declared grid shows the literal text of an activated program-owned `Button`
at its declared cell as plain text with the cue "Source button label – action
unsupported". It never runs, writes or requests anything; restricted blocks,
search results and module-scoped Buttons show none. A block holding only such
a Button is now an area of its own. Not an ETS Button implementation.
[Contract](../contracts/alpha16-parameter-layout.md#passive-source-button-labels-button-literal-passive-v1).

## KNX Functions in comparisons, the desktop and MCP (Alpha 14)

A project comparison lists KNX Functions one by one (added, removed, changed,
ambiguous), in the application, `knx diff` and MCP `diff_projects`. The
read-only AI-agent server has a ninth tool, `list_functions`. The desktop app
reaches Functions through the same embedded server as its other views; this is
now covered by a test of the shell itself. No Function can be edited through
MCP or the CLI. [Comparison](user-guide/08-reports-and-diff.md#what-it-compares),
[AI agents](user-guide/12-ai-agents.md#what-it-can-and-cannot-do) and
[contract](../contracts/project-functions.md#comparison-desktop-and-mcp-17-october-2026).

<a id="parameter-captions-source-only-after-alpha-14-integration-pending"></a>

## Parameter captions (since Alpha 15)

Issue #26 extends the existing text-parameter resolver to area captions and
separator text. Readable fallbacks replace empty, marker-only or unresolved
section names; tooltips preserve the source and reason. Device values and source
metadata do not change. [Caption contract](../contracts/positional-text-templates.md#parameter-workspace-captions-issue-26).

## Parameter workspace (Alpha 14)

The ordinary Parameters tab uses source-group navigation, compact label/value
rows, cross-area search and contextual source metadata. Areas follow the
closed-by-default rule below: none opens until chosen. Device/module identities,
read-only reasons, checked editors and revision-bound writes are reused; drafts
stay mounted across navigation and search. This is not a manufacturer-specific
faceplate or exact source-grid reproduction. [Operating instructions](user-guide/05-devices-and-products.md#parameters)
and [contract](../contracts/parameter-workspace.md).

## Closed disclosure defaults (Alpha 14)

Navigation content blocks, explorer branches, parameter sections/source groups,
Function entries, matrix column selection and report/evidence disclosures start
closed. Manual opening, drafts, explicit search/selection reveal and remembered
per-project group-address view choices remain supported. No domain, persistence,
protocol or compatibility change. [Behaviour](user-guide/01-user-interface.md#closed-by-default-since-alpha-14).

## Workbench configuration (Alpha 13)

Navigation blocks fold independently; File actions have four labelled groups.
Device functions exposes supported manufacturer mode enums beside communication
objects; Parameters uses declared blocks and retains folded drafts. Supported
parameter edits create missing positively active unscoped objects in one durable,
undoable batch without replacing existing links/overrides. Missing module mappings
refuse, and ambiguous DPTs are not selected automatically. No new hardware or ETS
compatibility is implied. These changes are in Alpha 13, not a
retroactive update to an Alpha 12 AppImage. [Operating instructions](user-guide/05-devices-and-products.md#device-functions-since-alpha-13)
and [contract](../contracts/parameter-object-refresh.md).

This chapter is the honest inventory: what exists, what half exists, and what
does not exist at all, area by area across the whole application.

The detailed inventory retains its **8 October 2026** source audit and dated
follow-ups. [Alpha 15](../releases/alpha15.md) covers source through cutoff
`21b9d46f`. Source acceptance and artifact verification are separate; neither
expands device admission.
The version number is where the project starts counting, not a claim that
anything has reached a finish line.

The [ideas/roadmap audit](../status/2026-10-08-ideas-roadmap-audit.md) checked
source `608a204b`, actual UI callers and recorded boundaries. An accepted
alpha boundary is not implemented functionality or an active work package.

<a id="project-versus-devices-p4-main-only-source"></a>

## Project versus devices (P4, Alpha 12)

Devices has explicitly confirmed single/filtered-batch read-only comparison,
progress/cancel, per-device failures and volatile tags. P3 content revisions
invalidate old readings; identity is checked before memory. The 0701 address
and association tables are decoded; all raw read ranges remain reachable.
Since Alpha 15, WP-18 opens the result with differences only,
mark differing and unread raw bytes without relying on colour, and reveal every
row, including every raw read range, with **Show equal rows**
([what differs](user-guide/05-devices-and-products.md#what-differs-wp-18-source-builds-after-alpha-14)).
Named parameter rows show name/reference/bit metadata and separate project/device
values for supported numeric and text fields. Unknown, incomplete or overwritten
fields keep an explicit reason and all raw bytes. Negative signed project values
and new image types are not admitted. Both P4 packages are published in source on main (`17cfd5b7`);
combined full51/51 and corpus152/152+16/16 pass after the separate inherited
corpus-prerequisite correction. This is not an Alpha11 artifact update.
[Publication record](../evidence/p4-device-comparison-parameters-2026-10-15.json).
[Use and limits](user-guide/05-devices-and-products.md#comparing-the-project-with-devices-p4-since-alpha-12),
[contract](../contracts/device-comparison.md).

## Universal device-support evidence (15 October 2026 source)

The File menu's universal support workflow accepts wholly unknown devices,
selected project devices or a manually supplied local individual address.
Offline preview needs no project/catalogue/plan/gateway. Optional fixed read-only
recipes require separate target-specific consent; output is reviewed before a
separate local ZIP save and manual issue/mail handoff. The report distinguishes
unknown, established refusal/support, prior run scope and a user's functional
answer. Installation identifiers, configuration values and raw/vendor assets are
excluded; an optional bounded numeric source projection needs rights confirmation.
This does not enable System-2 programming or promote a device to Verified.
Implementation acceptance/publication is tracked in the delivery index; included in Alpha 12, not retroactively in an Alpha 11 binary.
[Contract](../contracts/universal-device-support.md).

## Diagnostic navigation selection (Alpha 12)

Selecting the active Bus monitor or Log sidebar entry keeps the same workspace,
including its tab/input or filter, rather than returning to the previous project
view. Select another view explicitly to leave. Settings and Diagnostics window
retain their separate overlay/window actions. No protocol or storage change.
[User guide](user-guide/01-user-interface.md#the-navigation-pane),
[contract](../contracts/diagnostic-sidebar-selection.md).

<a id="per-part-programming-marks-15-october-2026-source-main-only"></a>

## Per-part programming marks (Alpha 12)

Devices shows pending-only Adr/App/Par/GA chips, a Pending only filter and an
explorer dot. Properties lists each part and offers undoable, logged manual
marks. The existing loaded flags now follow edits in their same undo step;
server full/partial/address programming settles only the applicable parts,
without adding an undoable hardware operation. Interrupted writes mark attempted
parts pending; edits during a run do not gain false clean claims. Native flags
and recovered undo need no migration. After a later device write, recovered
snapshot undo conservatively invalidates older clean claims and can show extra
pending parts without proving a device difference. This is project belief, not
P4 live-device comparison; CLI/external work needs manual reconciliation.
[Use and limits](user-guide/05-devices-and-products.md#programming-marks-p3-since-alpha-12),
[ADR-0129](../adr/0129-per-part-pending-programming.md).

In a Alpha 21 the opened device editor also names its
pending parts under the heading and marks the Parameters and Communication
objects tabs (issue #40). Its parameter editor marks each value that differs
from the value the last completed KNXBench download used and counts them above
the fields ([ADR-0173](../adr/0173-last-downloaded-parameter-values.md)); that is
the value the download used, not a device read, and devices without such a
download show only the pending marks. Areas holding such values and their scope headings carry
the dot too, before an area is opened (#48); Manufacturer-field sections and
groups do the same. Its communication-object table marks
objects whose links or flags differ from that download and lists the
differences in the object's editor row
([ADR-0174](../adr/0174-last-downloaded-links-and-flags.md)).
[Use](user-guide/05-devices-and-products.md#programming-marks-p3-since-alpha-12).

A download can use these marks to choose its scope (since Alpha 17):
*Only what the project marks pending* in the Download to device tab and
`knx device download --changes` plan the complete, partial or no download the
marks advise, show the resolved scope, and list a pending address or medium
configuration separately. The marks stay hints; the partial download still
checks the device before it writes. Synthetic offline tests only.

Since Alpha 21 (issue #42, WP-38 step 1): a read-only **Pending
programming** block in the navigation lists every device with a pending part
(count in its heading, chips, address order, unreported states counted, not
listed), opens a device on click and hands it to the Download to device tab
with **Download…**. The block itself never plans, starts or connects. Step 2
(same day, [ADR-0172](../adr/0172-batch-programming-stops-at-the-first-doubt.md)):
**Download all…** reviews every pending device, asks one confirmation and
programs them one after another, stopping at the first doubt; tested against
simulated devices only.
[Use and limits](user-guide/05-devices-and-products.md#pending-programming-panel-main-only-after-alpha-20),
[Download all](user-guide/05-devices-and-products.md#download-all-pending).
[Download tab](user-guide/07-bus-and-interfaces.md#downloading-to-a-device),
[CLI](user-guide/10-command-line.md#knx-device-download--download-a-project-devices-configuration-to-the-device).

<a id="community-hall-of-fame-link-14-october-2026-source-main-only"></a>

## Community Hall of Fame link (Alpha 12)

About links the public GitHub document instead of bundling its JSON snapshot.
The Docker frontend no longer needs `docs/community` in its app-only build
stage. No board request is made until the user activates the link; there is no
local/offline participant list. Repository scoring and award automation are
unchanged. [User guide](user-guide/01-user-interface.md),
[contract](../contracts/community-recognition.md#about-dialog-issue-19-owner-amendment-14-october-2026).

<a id="active-task-status-shimmer-14-october-2026-source-main-only"></a>

## Active task status shimmer (Alpha 12)

Existing active-work text gains a slow monochrome sweep followed by a quiet
pause; real text, counters and progress bars remain. It stops for results,
errors or decisions and respects Motion Off, OS reduced motion, forced colours
and printing. Ordinary connection labels and busy action-button captions are
unchanged. Chromium is the acceptance target; native WebKitGTK/Orca and arbitrary
imported-theme contrast are not certified by this cosmetic change.
[Use and controls](user-guide/01-user-interface.md#active-task-status-text-14-october-2026-source-main-only),
[contract and boundaries](../contracts/task-status-shimmer.md).

<a id="pre-plan-programming-support-help-14-october-2026-source-main-only"></a>

## Pre-plan programming support help (Alpha 12)

The download tab shows a reason and next action before any plan or report exists,
with EN/DE instructions, the support-gap issue form and an unsent email draft.
Technical details remain local and copyable; links contain no project-derived
metadata. B15's pending context and readiness/status retry remain. This is not a
new encoder, device approval or release. [How to report](../contribution-intake/README.md#device-programming-refused-before-a-plan-exists).

## Help verify a device (13 October 2026 source)

The download tab now shows what a plan warns about in plain words, the assumptions it
rests on, and a hint on untested programs. After every download it offers **Help verify
this device**: steps, a checklist, a report file without names or addresses, and the
GitHub issue form or a mail to issue@knxbench.com to send it. Nothing is sent
automatically; a maintainer reviews each report before a program counts as verified.
Included in Alpha.11.

## Steadier notifications, Flow images and motion per category (13 October 2026 source)

Error cards stay until you have seen them, hold still under the pointer and no longer
replace each other; the Explorer's import counts open the matching Log entries. The
Flow view saves a PNG or a GIF clip of up to 30 seconds after asking; toasts,
achievements and the Flow each get their own motion setting that can only reduce
motion; four more achievements. Included in Alpha.11
([notifications](user-guide/09-settings-and-appearance.md#toast-notifications),
[Flow images](user-guide/07-bus-and-interfaces.md#saving-the-flow-as-an-image-since-alpha-11),
[limits](../KNOWN_LIMITATIONS.md#ported-ux-feedback-2026-10-13)).

## Original import reports, retained payloads and read-only project facts (12 October 2026 source)

Native files keep the complete original import report, so a reopened project shows
**Historical import findings** with the original counts instead of "unavailable".
The Overview also lists retained attachments and extension files (inert downloads)
and the modeled project information; **Export project…** asks before a native
download; the Properties Inspector shows a device's recorded load state. All of it is
read-only and contacts no device
([how to use it](user-guide/02-projects.md#review-the-complete-original-import-report),
[limits](../KNOWN_LIMITATIONS.md#ported-native-import-evidence-2026-10-12)). Included
in Alpha.10. Stored bus access and IP settings are shown read-only since Goal B3
(after Alpha 11), endpoints hidden until revealed
([contract](../contracts/stored-bus-access.md)).

## Group-address members and download preparation (12 October 2026 source)

A group address's members — communication-object links, not devices — can now be
added from the address: **Add member…** in all four presentations and in Properties,
choosing device, object and direction, with the existing link rule, duplicate check,
server refusals and one undo step per add. The **Download to device** tab chooses its
gateway from the start-up interface search (one answer filled in, several offered by
name and endpoint, typed addresses kept), the device editor opens it with that device
preselected, and a five-step list names what is still missing. No new protocol,
download capability or compatibility claim
([limits](../KNOWN_LIMITATIONS.md#group-address-members-and-download-preparation-2026-10-12)).
Included in Alpha.10.

## Catalogue updates with a preview (12 October 2026 source)

The catalogue's **Update with preview…** shows what a newer `.knxprod` would add or
change before anything is installed, backs up the product catalogue before
installing, and lists backups you can restore after confirming
([how to use it](user-guide/05-devices-and-products.md#updating-with-a-preview-since-alpha-10),
[limits](../KNOWN_LIMITATIONS.md#catalogue-updates-come-only-from-files-you-supply-2026-10-12)).
That supplied-file workflow is included in Alpha.10 and stays the default. Since Alpha 23, an
optional, manual [Reko catalogue workflow](user-guide/05-devices-and-products.md#reko-online-catalogue)
can fetch size- and hash-verified product files into the same importer; nothing contacts the
service until you ask, and it was tested with local fixtures, not the live provider.

## Checked parameter editors (12 October 2026 source)

Time, number, colour and picture parameters have an opt-in **Checked editor** that
reads the type from the imported product data: time values as an exact decimal
count with their declared unit, sliders where the manufacturer declared one, and
colour/picture values unchanged with a note
([how to use it](user-guide/05-devices-and-products.md#checked-editor-since-alpha-10),
[limits](../KNOWN_LIMITATIONS.md#checked-parameter-editors-in-the-device-editor-2026-10-12)).
Included in Alpha.10. Since Alpha 19 it additionally offers a checked
IPAddress literal editor for an exact `HostAddress` source declaration. It keeps
IPv4/eight-group IPv6 spelling through explicit Apply, without address lookup,
automatic repair or a memory codec. Other source forms retain the existing plain
field. Alpha 18 and earlier do not have this addition; broader specialised
codecs and module mapping remain open.

Since Alpha 20 it also offers a source-bound checked Date **text** editor
with Gregorian-day preflight and explicit Apply. This is not a native date picker
or parameter memory codec; unknown Date declarations and module mapping keep the
fallback. The [bounded contract](../contracts/checked-date-text-editor.md) leaves
the existing server validation and date-image refusal unchanged.

## Notes follow-ups (12 October 2026 source)

Notes can now be attached to communication objects; the target list comes from the
server and offers only targets a note can really use. In a browser, reloading or
closing the tab with an unapplied note or instruction draft asks first, and the
note review names its action in your language
([how to use it](user-guide/01-user-interface.md#project-notes-since-alpha-10),
[limits](../KNOWN_LIMITATIONS.md#project-notes-workbench-host-2026-10-12)).
Included in Alpha.11.

## Installation instructions in the device editor (12 October 2026 source)

The device editor's **Installation instructions** tab shows the hints a device
brought from an imported ETS project and lets you replace them with formatted text
through a preview and an explicit Apply; the imported original is kept. Drafts of
notes and instructions now survive saving the project
([how to use it](user-guide/05-devices-and-products.md#installation-instructions-since-alpha-10),
[limits](../KNOWN_LIMITATIONS.md#installation-instructions-tab-and-save-proof-drafts-2026-10-12)).
Included in Alpha.10. Since Goal B4 (after Alpha 11) devices added in KNXBench get
instructions too, without an invented original.

## Project notes in the workbench (12 October 2026 source)

The **Notes** view opens the project's engineering notebook: literal plain-text
notes on the project or one of its parts, changed only through a reviewed preview
and an explicit confirmation, with Undo/Redo and the usual Save. Drafts survive
view switches; leaving the project with a draft asks first
([how to use it](user-guide/01-user-interface.md#project-notes-since-alpha-10),
[limits](../KNOWN_LIMITATIONS.md#project-notes-workbench-host-2026-10-12)).
Included in Alpha.10.

## Clearer dialogs and an actionable project status (12 October 2026 source)

The unsaved-changes dialogs (Quit, Open/Import, New project) label all three
answers by what they do — **Keep editing**, **Discard …**, **Save and …** — with
explicit colours in every palette and a content-sized panel. A save-first that you
withdraw while it runs no longer opens the other project afterwards. About is a
compact, centred card that keeps version, licence, update notice and legal text.
The Overview's project status uses three labelled cards; non-zero import counts open
the matching session-log entries ([limits](../KNOWN_LIMITATIONS.md#project-status-import-links-and-unsaved-changes-dialogs-2026-10-12)).
Included in Alpha.10.

## Name-first DPTs and monitor selection (12 October 2026 source)

Current source reuses the 454-ID EN/DE display vocabulary for **Name (main.sub)**
in object and group-address views and monitor decoded values. The monitor send
form now offers named DPT choices, with exact current aliases/unknowns retained
and no send on selection. Raw object references are disclosed on demand; domain,
API, project files and codec support are unchanged. Included in Alpha.10.
[Preservation and verification](../contracts/dpt-selection.md).

## Release notifications (11 October 2026 source)

The workbench can announce newer GitHub releases at startup and hourly while
visible, with release details and manual checking in File → About KNXBench.
Settings → Updates disables automatic checks; no project data is transmitted.
Stable builds exclude prereleases; alpha/beta builds include newer prereleases.
No automatic installation or upgrade-compatibility approval is implied. Offline
and rate-limited checks leave editing usable. Included in Alpha.10; Alpha.9 does not have it. [Contract and privacy](../contracts/RELEASE_NOTIFICATIONS.md),
[verified source scope](../evidence/release-notifications-2026-10-11.json).

## Read-only diagnostic export (Alpha 14)

One-device identity export in the web UI and CLI, simulator-verified only; no
memory reads and no hardware compatibility claim yet
([contract](../contracts/device-diagnostic-export.md)). Since 24 October 2026
(since Alpha 17) a device's Diagnostics tab opens this dialog and
the support report with that device preselected; the dialogs are unchanged.
The 25 October 2026 lifecycle correction owns a running Start response before its
progress view commits, so project close or entry removal cannot strand that job.
Since Alpha 17 the dialog also offers the System-2
declared-memory profile (needs the product database; same consents; simulator
only, no hardware run).
Revision-only refreshes still retain analysis and separately consented partial
export; stale replies and cleanup failures cannot affect a replacement job.

<a id="alpha-12-release-candidate-boundary-15-october-2026"></a>

## Alpha 12 release boundary (15 October 2026)

[Alpha 12](../releases/alpha12.md) includes the delivered post-Alpha 11 work:
portable native product sources, per-part programming marks, read-only comparison,
universal support reports, Functions, revision-bound workbench writes and the
reported UI repairs. Native/model schema **16** and product schema **23** require
independent pre-upgrade project/catalogue backups. Alpha 11 and earlier refuse
upgraded native files. Public AppImage/MCP downloads match their checksums;
Docker version/latest identify the same amd64/arm64 image set and the frozen
source. An isolated HTTPS/auth/save/reopen and authentic predecessor-file
migration probe passes; the user's running container was not replaced. The
live website matches the accepted build, including the new stills and unchanged
Story. AppImage Broadway/embedded-server startup is verified, not FUSE/native
visual/EGL/Orca feature acceptance. No new hardware compatibility is implied.
[Publication verification](../evidence/release-alpha12-2026-10-15.json).

## Alpha.11 release boundary (13 October 2026)

[`v0.1.0-alpha.11`](https://github.com/KNXBench-Labs/KNXBench/releases/tag/v0.1.0-alpha.11)
packages frozen source `758a112b` (main cutoff `2a43ad5c`): everything above marked
"Included in Alpha.11", the group-address picker (#8), tree indentation (#9), named
gateway busy/refused states and offline readiness marks in the download tab (#10),
and the read-only byte-order probe with its named download warning (KL-170 stays
LATER: little-endian downloads are still refused). Schema stays **14**; no migration
from Alpha.10. Not exercised in the native WebKitGTK window; #10 was not tried
against a real gateway.
[Release notes](../releases/alpha11.md) · [artifact verification](../evidence/release-alpha11-2026-10-13.json).

## Alpha.10 release boundary (12 October 2026)

[`v0.1.0-alpha.10`](https://github.com/KNXBench-Labs/KNXBench/releases/tag/v0.1.0-alpha.10)
packages frozen source `73420e13` (main cutoff `4a0294b8`): everything above marked
"Included in Alpha.10", plus the Mesa AppImage fix (#6) and ETS 5.7 import (#7).
Native/model **schema 14** requires independent native/Docker backups; Alpha.9 and
earlier refuse upgraded files. Functions/Sites, the remaining UX-feedback package
and colour/picture parameter editors are not included.
[Release notes](../releases/alpha10.md) · [artifact verification](../evidence/release-alpha10-2026-10-12.json).

## Alpha.9 release boundary (11 October 2026)

[`v0.1.0-alpha.9`](https://github.com/KNXBench-Labs/KNXBench/releases/tag/v0.1.0-alpha.9)
packages frozen source `5b21323e`, including published import/native-history,
DPT, installation navigation, login/message and download-layout repairs.
Native/model **schema13** requires independent native/Docker backups; Alpha.8
and earlier refuse upgraded files. Instruction/parameter components remain
unmounted production-workbench foundations, not advertised usable editors
(the instruction editor was mounted in later source, see above).
[Release notes](../releases/alpha9.md) and [artifact verification](../evidence/release-alpha9-2026-10-11.json)
separate the tag from later `main`, browser fixtures from native UI evidence,
and preservation from ETS/hardware certification. Later parallel/local packages
are not included, and existing containers are not automatically replaced.

## Device-download layout (2026-10-11 local source)

The local layout correction keeps the four download-scope radios compact,
places their labels beside them and separates the scope from the device and
gateway fields. EN/DE production-browser checks cover 400/1440 px in Graphite,
Porcelain and CRT, including keyboard selection. The change is presentation
only; download planning and safety confirmations are unchanged. The source
repair is now published on `main` as merge `0dae7c93`, but is not included
in the existing Alpha.8 release or running containers.
[Source publication](../history/implementation/JOURNAL_2026-10_to_2026-11.md#2026-10-11--device-download-layout-published-on-main);
[initial local acceptance](../history/implementation/JOURNAL_2026-10_to_2026-11.md#2026-10-11--local-device-download-configuration-layout-repair).

## Installation-node navigation (11 October 2026, local source)

Unnamed imported installations now have translated display-only labels with
stable IDs. Their Explorer labels select Properties with a name editor and an
explanation; arrows still toggle the subtree. This reuses the existing installation
rename command and native history/storage, with no new model, schema or bus behavior.
Local acceptance is recorded in [the focused contract](../contracts/installation-node.md);
[verified main source publication](../evidence/installation-node-publication-2026-10-11.json)
supersedes the local-only source boundary, not its historical measurements.
This is not an Alpha.8 release or live deployment claim.

## Alpha.8 release boundary

Alpha.8 packages selected-line/device import, schema-23 source/ZIP integrity
repairs, bounded payload content/unverified-role evidence, own stored module-instance
values in read-only views and the **1024 MiB**
expanded project budget with localized refusals. It requires native/model
**schema12**; back up before upgrading, because Alpha.7 and earlier refuse the
new files. [Release notes](../releases/alpha8.md) and the source-bound publication
[receipt](../evidence/release-alpha8-2026-10-10.json) separate downloaded artifacts from later `main`, synthetic/private
evidence from full ETS semantics, and packaging from hardware certification.
Unmerged Functions/Sites and remaining research work are not included.

## Alpha.7 release boundary

`v0.1.0-alpha.7` bundles the verified changes since Alpha.6: persistent native
history/schema11, object-table UX, rename support, offline AP1 diagnostics,
legacy improvements, the header badge and browser upload/return fixes.
The detailed entries below retain their original source acceptance boundaries;
Alpha.6 still does not contain those later additions. Back up native projects
before upgrading: old builds refuse schema11. No new whole-ETS/hardware claim.

<a id="project-archive-budget-2026-10-10-local-source"></a>

## Project archive budget (2026-10-10 source integration)

The owner-requested source change raises the expanded `.knxproj` archive budget
from 512 MiB to **1024 MiB**. The 64 MiB limit per expanded member and all
archive identity, layout and bounded-read checks remain in place. This does not
raise HTTP upload limits or guarantee peak memory usage. The size refusal is
shown plainly in both the popup and persistent load-failure banner, for example:
“Die Datei ist entpackt mit 1280 MiB zu groß. Das Limit liegt bei 1024 MiB.”
The displayed limit comes from the server, including an older server's 512 MiB
limit. MiB accurately names the binary unit used by the importer, rather than
compressed file size. Unknown technical messages still pass through unchanged.
The verified source change is published on `main`, separately from any new
release/deployment; Alpha.7 artifacts retain their existing limits. Alpha.8
packages the new budget.
[Verification](../history/implementation/JOURNAL_2026-10_to_2026-11.md#2026-10-10--archive-budgetreadable-refusals-main-integration-accepted)
· [Import limits](../IMPORT_EXPORT.md).

## Local login, notification details and larger inputs (2026-10-11)

The isolated login/feedback package reuses the KNXBench logo and shows the built
frontend version before authentication. Toast message actions navigate by exact
local ID into the separately disclosed browser notification history; server/UI
messages have raw details, exact clipboard copying and a selected-text fallback.
Backend JSON export remains v1/server-only. Raw analysis/evidence sources and
streamed file uploads admit 1024 MiB; contribution expanded inventory also
admits 1024 MiB. XML/member/manufacturer/selective-source/public-output safety
budgets are not blanket-raised. This is **local source**, not a released or
deployed image. [Contract](../contracts/LOGIN_FEEDBACK_AND_FILE_LIMITS.md).

## Docker upload and browser return fixes (2026-10-09 source)

The source fixes for GitHub #1/#2 raise the streamed upload file ceiling to
**256 MiB**, with a separate 16 KiB multipart-envelope allowance, without
changing ZIP expansion/import limits. Diagnostics and Flow's explicit browser
return navigate this tab to the editor and resume the current server project
with a read-only request; native return still focuses the existing main window.
A separate browser editor is not closed and transient selection is not copied.
These fixes are **not in the published alpha.6 artifacts**. See the
[behavioral contract](../contracts/DOCKER_UPLOAD_AND_RETURN.md).

## Source integration: selected lines/devices

The 10 October 2026 source package adds a File-menu selector and the matching
CLI for a previewed merge into the open project. Shared application logic maps
required dependencies, refuses conflicts/stale confirmations and creates one
native undo step. Target settings/identity remain owned by the open project.
Retained complete source evidence can include unselected private data and
survives Undo; explicit consent is required. [Source integration acceptance](../status/2026-10-10-import-expansion-integration.md)
records the source separately; Alpha.8 packages the feature without changing the
existing Alpha.7 artifacts. [Workflow](../SELECTIVE_IMPORT.md) ·
[local verification](../status/2026-10-10-import-expansion-verification.md).
The authorized historical-export harness lacks its real export set; cvexc
analysis does not activate device comparison/download rules. Native/Orca and
real ETS/hardware evidence remain unverified.

## Published main source: localized DPT dropdown and field provenance

The 2026-10-11 [display/selection extension](../contracts/dpt-selection.md)
replaces the CO DPT free-text field with a native dropdown containing 454
versioned EN/DE names, resolves primary table/filter/search labels by UI language
and explains provenance directly at the DPT/description heading. Unknown/raw
aliases and main-only values stay exact options; program defaults stay display-only.
Ordinary Web2625/0 in166 files, production build/types, complete intercepted
Chromium252/0 and built Chromium23/0 are verified; native ArrowDown/Enter1/0
also commits exactly the selected canonical DPT. All browser cases are offline.
Owner-authorized no-ff main integration is accepted on actual `e57e3a09ff34`:
Web2648/0, Rust3946/0,
full Chromium274/0 and built23/0.
[Source/remote-boundary receipt](../evidence/dpt-selection-publication-2026-10-11.json).
**Not in Alpha.8 or the live container**; no core/database/API/protocol or
device/codec compatibility extension. Earlier local counts above are historical.

## Communication-object table: accepted main-delivery source

The 2026-10-09 owner-approved local UI package adds explicit column headings,
channel/flat views, search, status/link/effective-DPT filters and stable numeric/
text sorting in a single-device editor. Draft/refusal/pending state survives view
changes; counts exclude open editing exceptions. Core/storage/API/protocol are
unchanged. The owner authorized main publication after fresh combined-source
acceptance; the [delivery receipt](../evidence/communication-objects-publication-2026-10-09.json)
records the publication boundary. This is **not in alpha.6**; it is bundled in Alpha.7. The
[contract and acceptance receipt](../COMMUNICATION_OBJECT_TABLE.md) distinguish
synthetic/built-browser checks from native/Orca, real-bus and ETS compatibility.

## New on main: native project history

The user-authorized 2026-10-09 package implements restart-safe native undo/redo,
named and automatic saved-state versions, and confirmed restore with a safety
version. Unsaved native work remains marked unsaved while its recovery journal
is durable. Before first Save As history is session-only. Versions are inside
the same file, not independent disaster backups. Native schema v11 needs a new
build; this source feature is **not** in the published alpha.6 snapshot.
[Contract](../PROJECT_HISTORY.md) · [verification](../status/2026-10-09-project-history-verification.md).
Native/Orca, physical power-loss and hardware/ETS evidence remain separate;
Alpha.7 is the first release containing this history feature.

## New on main: Devices navigation

The owner-approved Devices list/editor package was implemented in the isolated
`devices-navigation-20261008` package and is on `main` since 2026-10-09; it is
part of the `v0.1.0-alpha.6` release and its Docker Hub image. It adds
the navigation/palette entry, a filterable/sortable canonical device table,
central editor with app-local Back, preserved list state and scoped device links.
Product-only metadata uses a read-only snapshot-bound batch; unavailable data
is named, not inferred. [Contract and verification](../DEVICE_NAVIGATION.md).
The older alpha.5 AppImage does not contain it. Native/Orca/hardware acceptance,
URL/browser history, persistent state, grouping and project-diff/log-prose links
are not part of this package.

## How to read the tables

| Marker | Meaning |
| --- | --- |
| ✅ Implemented | Reachable and backed by named tests or a documented run at the stated scope; the evidence may be synthetic/offline |
| 🟡 Partial or experimental | Works for part of its scope, or works but has never been verified against a real-world sample |
| 🚧 In progress | Started, not usable end to end |
| ❌ Not implemented | Does not exist, or exists only somewhere a user cannot reach |

Two rules were applied while filling these tables in. A ✅ needs evidence
that can be pointed at — no marker was awarded for code that looks finished.
**Evidence is a separate axis:** synthetic tests, real-file/corpus runs,
real-gateway/device runs and native/assistive-technology checks prove different
things. A ✅ never upgrades one into another. Real-data counts below remain
scoped measurements, not universal compatibility or a newly repeated corpus run.
And where the choice was close, the row got 🟡, because "partial" is a
smaller lie than "done" when it turns out to be wrong.

[Supported and unsupported KNX/ETS functionality](reference/02-supported-and-unsupported.md)
carries the same markers at a finer grain for file formats, datapoint types,
the bus and KNX Secure; where this chapter gives one row, that chapter often
gives five, with the measured counts behind them.

---

## Project storage

| Capability | Status | Notes |
| --- | --- | --- |
| Native `.knxdb` project file (SQLite, store schema12 in Alpha.8; Alpha.7 uses v11 and Alpha.6 uses v10) | ✅ Implemented | Open, save, save as — [Projects](user-guide/02-projects.md) |
| Schema migration of an older project file, with a refusal rather than a guess when the file is newer than the build | ✅ Implemented | Migration tests per version step — [`docs/DATA_MODEL.md`](../DATA_MODEL.md) |
| Undo and redo across project edits | ✅ Implemented | Native-backed reversible edits survive restart with undo/redo; before first Save As it is session-local. Cannot undo bus writes — [history contract](../PROJECT_HISTORY.md) (local package, not alpha.6) |
| New-project wizard with an optional starting structure (areas/lines, building tree, main/middle group ranges, two presets) | ✅ Implemented | Applied with the new project in one step or refused without replacing anything — [Projects](user-guide/02-projects.md), [ADR-0093](../adr/0093-wizards-are-views-over-existing-commands.md) |
| Add-device wizard: product, placement (installation, line, building part), server preview of names and addresses, confirmed create | ✅ Implemented | Creation/placement are one undo step. Changed computed names/addresses cause stale-preview refusal; this is not a whole-project revision lock — [Devices and products](user-guide/05-devices-and-products.md#the-add-device-wizard), [ADR-0093](../adr/0093-wizards-are-views-over-existing-commands.md) |
| Provenance for modelled layered values | ✅ Implemented | `Override` distinguishes absent/empty/malformed/value, and `Resolved` carries the source layer. Not every ordinary project attribute is layered — [Data model](../DATA_MODEL.md), [ADR-0010](../adr/0010-per-attribute-override-representation.md) |
| Exporting the open project through the browser | ✅ Implemented | File → Export project… streams a newly serialized `.knxdb`; Save As still writes to the server's directory — [Projects](user-guide/02-projects.md) |
| Autosave for a project that already has a file | ✅ Implemented | Configurable interval, cancellation notice and reported failures — [Projects](user-guide/02-projects.md#saving) |
| Native project versions and persistent undo history | ✅ Included since Alpha 7 | Named/save/pre-restore versions, revision-bound confirmed restore, bounded atomic journal — [Projects](user-guide/02-projects.md#project-history-restart-safe-undo-and-versions). Not in alpha.6; keep independent copies against file/disk loss |

## ETS project import

| Capability | Status | Notes |
| --- | --- | --- |
| `.knxproj` at schema 11 (ETS4) and schema 21 | ✅ Implemented | Measured counts on real files — [Supported and unsupported](reference/02-supported-and-unsupported.md) |
| `.knxproj` at schema 23 | 🟡 Bounded evidence | Reference/private-original import and native `.knxdb` roundtrip/source reconciliation are evidenced; retained-uninterpreted information is not full module semantics. No ETS export roundtrip — [Supported and unsupported](reference/02-supported-and-unsupported.md) |
| `.knxproj` at schemas 12–14, 20, 22 | 🟡 Unverified sample coverage | Parser-family admission is not verification against real project files at those schemas — [Supported and unsupported](reference/02-supported-and-unsupported.md) |
| Import report with errors, warnings, unsupported constructs and conflicts | ✅ Implemented | Also available as JSON from the command line; since the 12 October source the complete original report is kept in native files |
| Preserving opaque source data and reporting unsupported constructs | ✅ Implemented | See the import report and [data-integrity contract](../IMPORT_EXPORT.md); retained bytes do not imply editable semantics |
| ZipCrypto-protected projects (ETS4/ETS5) | 🟡 Partial or experimental | Implemented and tested against synthetic fixtures only |
| AES-protected projects (ETS6) | ❌ Not implemented | Refused by name — [§13](../KNOWN_LIMITATIONS.md#13-password-protected-projects-zipcrypto-ets4ets5-is-decrypted-aes-ets6-is-still-refused) |
| Importing part of a project into an existing one | ❌ Not implemented | Import is whole-file — [`docs/GAP_ANALYSIS_ETS.md`](https://github.com/KNXBench-Labs/KNXBench/blob/994ac08c0328/docs/GAP_ANALYSIS_ETS.md), row C3 |

## ETS project export

| Capability | Status | Notes |
| --- | --- | --- |
| Writing a `.knxproj` at any schema version | ❌ Not implemented, deliberately | Withdrawn on 2026-09-20 with the writer, the `knx export` subcommand, the HTTP route and the button — [ADR-0028](../adr/0028-no-knxproj-export.md) |

Import is one-way. This table used to have five rows describing a writer that shipped
between 2026-09-10 and 2026-09-20; none of it exists now, and neither do the warnings it
raised. A project that has been imported stays in `.knxdb`.

## Product databases

**Support-gap reporting:** source builds include **File → Analyze support gaps…**
for own-instance, read-only analysis and an explicitly previewed evidence ZIP.
It does not change the active project or install into your product database.
See the [contribution guide](../contribution-intake/README.md) and
[evidence contract](../COMMUNITY_EVIDENCE.md). Analysis completion is not
verified ETS/device support, and submission remains manual.

**Local source extension (2026-10-09):** the same analysis displays ordered
`MV-07B0` `Load/ap1` procedure declarations with local provenance and unresolved
steps. It is not a materialized download plan and enables no additional bus
execution. The reduced evidence ZIP retains value-free findings/counts, not the
local source details. [Scope and evidence](../OFFLINE_PROCEDURE_RESOLUTION.md).
Main source delivery is [verified](../status/2026-10-09-offline-ap1-verification.md); this is not a packaged release.

| Capability | Status | Notes |
| --- | --- | --- |
| Product data ingested from inside a `.knxproj` | ✅ Implemented | The reference project's 4 manufacturers and 12 application programs ingest completely |
| A `.knxdb` carries available manifest manufacturer files (store schema 16) | ✅ Included in Alpha 12; bounded extension since Alpha 16 | Existing manifest-backed files remain carried. Since Alpha 16, Save/Save As also acquires complete exact `CataloguePackage` originals for uniquely measured catalogue dependencies; absent/corrupt/ambiguous new ownership refuses. Missing historical sources remain explicit, and older-reader compatibility is untested despite schema16 — [current contract](../contracts/alpha16-catalogue-portability.md), [ADR-0128](../adr/0128-native-project-files-carry-their-manufacturer-files.md) |
| Standalone `.knxprod` at master data scheme 11 or 20 | ✅ Implemented | Four real files, content-addressed, idempotent re-install — [Devices and products](user-guide/05-devices-and-products.md) |
| Legacy ETS3 `.vd3`/`.vd4`/`.vd5` product databases, offline use (web, CLI) | 🟡 Partial or experimental | The real `.vd3` and `.vd4` import completely; the real Siemens `.vd5` (88 programs) imports, including mapped `string`/`long enum` parameters; post-Alpha-17 source retains validated long-enum binary values with authenticated v30 backfill; ordinary-enum binary fields remain diagnosed/uninterpreted; password dialog and one remembered password; download plans from the file's own load procedure (untested: never run on a device); no DPTs yet — [Devices and products](user-guide/05-devices-and-products.md#old-ets3-product-databases-vd3-vd4-vd5), [ADR-0094](../adr/0094-legacy-exim-product-files.md) |
| Standalone `.knxprod` at schemes 12, 13, 14 and exact-namespace 21 | 🟡 Partial or experimental | Synthetic tests and the passing read-only corpus matrix verify parser/persistence behavior, not full manufacturer semantics |
| Standalone `.knxprod` at exact namespaces 10 and 23 | 🟡 Scope-limited | Strict parser/persistence admission is delivered, not full manufacturer or project-module semantics — [ADR-0083](../adr/0083-admit-exact-product-scheme-10.md), [product namespace admission](../../crates/knx-productdb/src/package.rs) |
| Standalone `.knxprod` at schemes 15–19 and 22 | ❌ Not implemented | No observed standalone sample or verified namespace support |
| Encrypted `.knxprod` packages, and legacy `.vd2` files | ❌ Not implemented, deliberately | A permanent scope exclusion, refused as a typed error |
| Online catalog update from a manufacturer | ❌ Not implemented | Files are installed by hand — [`docs/GAP_ANALYSIS_ETS.md`](https://github.com/KNXBench-Labs/KNXBench/blob/994ac08c0328/docs/GAP_ANALYSIS_ETS.md), row C6 |
| Devices configured by a manufacturer plug-in | ❌ Not implemented | No plug-in host exists and none is planned; a program declaring an ETS download plug-in is refused for every download scope (`vendor-download-plugin`), read-only compare stays — [§6](../KNOWN_LIMITATIONS.md#6-devices-behind-vendor-plug-in-dlls) |
| Adopting one device's stored plug-in data from a newer export (web, CLI; Alpha 14) | 🟡 Partial or experimental | Bytes copied verbatim after a preview by digest; same-lineage only; not in Undo, the way back is a project version; never verified that a plug-in or ETS accepts the result — [Devices and products](user-guide/05-devices-and-products.md#adopting-plug-in-data-since-alpha-14), [§186](../KNOWN_LIMITATIONS.md#catalogue-kl-186) |
| Package/version identity inspection | 🟡 Bounded implementation | Source/candidate identity is recorded; a version pin/selector is not implemented. First-installed normalized rows remain the winner — [§135](../KNOWN_LIMITATIONS.md) |
| Manufacturer signature verification | ❌ Not implemented | Signature members are retained and labelled, not cryptographically verified — [§85](../KNOWN_LIMITATIONS.md) |

## Topology and buildings

| Capability | Status | Notes |
| --- | --- | --- |
| Areas, lines and individual addresses: read and edit | ✅ Implemented | [Buildings and topology](user-guide/03-buildings-and-topology.md) |
| Buildings, floors, rooms and building parts: read and edit | ✅ Implemented | 22 building parts in the reference project |
| Creating a project from scratch in the interface | ✅ Implemented | Browser-verified — [§83](../KNOWN_LIMITATIONS.md#83-the-from-scratch-launcher-is-browser-verified--resolved-2026-09-16-goal-task-17) |
| Five additional documented space types kept distinct on import | ✅ Implemented | `Stairway`, `RoomPart`, `Area`, `Ground` and `Segment` survive import and native save/load; synthetic coverage, with the Schema23 vocabulary inconsistency documented in [§89](../KNOWN_LIMITATIONS.md#89-five-documented-spacetype-values-are-coarsened-to-buildingpart-on-import) |
| Device-instance name editing in editor/Properties and F2/context menu | ✅ Current source, newer than alpha.6 | Names only; no product/address/program change — [naming contract](../contracts/project-name-editing.md) |
| Moving a device by drag and drop | 🟡 Partial or experimental | Single device → line/building part within its own installation; a group address dropped on a link row links it; other structural gestures remain unavailable — [Buildings and topology](user-guide/03-buildings-and-topology.md) |

## Group addresses

| Capability | Status | Notes |
| --- | --- | --- |
| Create/delete and address/reference validation | ✅ Implemented | Numeric duplicate/still-linked rules; display names may repeat; a range heading's **+** creates in that range with the next free address suggested (issue #20, Alpha 12) — [Working with group addresses](user-guide/04-group-addresses.md#creating-an-address-right-in-its-range) |
| Individual group-address name editing through Properties, F2/context menu | ✅ Current source, newer than alpha.6 | Name-only, all installations, guarded revision and exact undo/native history; [naming contract](../contracts/project-name-editing.md) |
| Choosing free, two-level or three-level style when the project is created | ✅ Implemented | Initial display/address structure; the next row describes changing it later |
| Changing the style afterwards | ✅ Implemented | On the Project node in the properties pane, undoable |
| CSV export and re-import in KNXBench's own format | ✅ Implemented | Every address in the reference project round-trips unchanged |
| CSV column-profile import | ✅ Bounded adapter | Four fixed name/address layouts; range rows explicitly omitted, unsupported metadata atomically refused. Since Alpha 20 a CSV datapoint type applies to addresses the import creates; existing addresses keep theirs. [Contract](../contracts/group-address-csv-profiles.md). No external export or general ETS/ESF interoperability claim. |
| ETS6 CSV exports and explicit encoding | ✅ Since Alpha 20, bounded | ETS6 exports with a header line, including "CSV (ETS3 Format)" and tab-separated files; UTF-8 (default) or Windows-1252 chosen by you, never guessed; a byte invalid for that encoding stops the import with its offset; headerless files refused — [ADR-0164](../adr/0164-group-address-description-and-csv-encoding.md), [KL-038](../KNOWN_LIMITATIONS.md#catalogue-kl-038) |
| Group-address description | ✅ Since Alpha 20; editor since Alpha 21 | Stored from `.knxproj` imports and CSV description columns (native schema 19); edited in the inspector; an empty CSV cell removes one only with the explicit, confirmed *clear blank descriptions* option; shown by the MCP `get_group_address` tool |
| Explicit, preview-confirmed re-addressing and unreferenced deletion through CSV | ✅ Implemented | Stable ids, directional-link preview, state-bound confirmation |
| Creating or restructuring ranges through CSV | ❌ Not implemented | [§39](../KNOWN_LIMITATIONS.md#39-csv-import-never-re-addresses-deletes-or-manages-group-ranges) |

## Communication objects and links

| Capability | Status | Notes |
| --- | --- | --- |
| Viewing every communication object of a device, with its resolved values and their provenance | ✅ Implemented | [Devices and products](user-guide/05-devices-and-products.md) |
| Editing the datapoint type and the description | ✅ Implemented | Both are undoable commands |
| Filling a product name's or channel heading's `{{0}}` from its text parameter | ✅ Implemented (2026-10-14) | Device detail and documentation report; index `0` only, project-owned names untouched — [contract](../contracts/positional-text-templates.md) |
| All six communication flags, including Read on init (`I`) | ✅ Implemented | Stored, resolved through the product-data layers, undoable |
| Exporting Read on init into a `.knxproj` | ❌ Not applicable since 2026-09-20 | There is no `.knxproj` export at all — [ADR-0028](../adr/0028-no-knxproj-export.md). The flag is stored and undoable in `.knxdb`; the warning that used to announce its loss is gone with the exporter — [§117](../KNOWN_LIMITATIONS.md#117-read_on_init_flag-is-parsed-and-stored-then-discarded-before-it-reaches-knx-core) |
| Linking and unlinking a communication object to a group address, with a send/receive direction | ✅ Implemented | [Working with group addresses](user-guide/04-group-addresses.md) |

## Parameters

**2026-10-08 presentation:** the editor is separated from **Diagnostics** and
inspection-only **Manufacturer fields** (evaluated Access Read/None). Repeated
causes are grouped while every detail and unmatched stored value is retained.
See [Device parameter workspace](../PARAMETER_WORKSPACE.md) for contract and
source-bound browser/unit/build evidence; this does not expand KNX compatibility.

| Capability | Status | Notes |
| --- | --- | --- |
| Reading, storing and displaying parameters from the application program | ✅ Implemented | 1,390 parameter values from the reference project |
| Editing a value, with validation and re-evaluation of the program's dynamic tree | ✅ Implemented | Stored as an undo step |
| Writing a declared but currently hidden parameter | ❌ Not implemented, deliberately | Refused rather than written blind — [§70](../KNOWN_LIMITATIONS.md#70-writing-a-declared-but-not-currently-shown-parameter-is-now-refused) |
| Module arguments and module-scoped parameters | 🟡 Partial or experimental | Repeated instantiation is refused; a module without an `Id` cannot be matched — [§68](../KNOWN_LIMITATIONS.md#68-repeated-module-instantiation-is-refused-not-supported), [§69](../KNOWN_LIMITATIONS.md#69-a-module-with-no-id-cannot-be-matched-to-a-project-instance) |
| Writing a parameter value to a real device | 🟡 Partial or experimental | As part of a device download; verified on one device — see *Commissioning and device download*, below |

## Datapoint types

| Capability | Status | Notes |
| --- | --- | --- |
| Encoding and decoding across DPT main families 1–30 | 🟡 Scope-limited | Main-family coverage is not complete subtype/application semantics — [DPT audit](../spec-audits/2026-10-07-dpt-document-audit.md), [Datapoint types](knx-basics/04-datapoint-types.md) |
| Types outside implemented main families 1–30 | ❌ Not implemented | Includes structured/system types; not every higher-numbered type is LTE. No blanket subtype conformance — [DPT audit](../spec-audits/2026-10-07-dpt-document-audit.md) |
| Resolving a group address's type from its linked objects, reporting conflicts instead of guessing | ✅ Implemented | — |
| Declared versus linked group-address DPT | ✅ Implemented at stated scope | Typed declaration, linked alternatives and conflict/outcome are kept distinct and shown in the Inspector — [ADR-0078](../adr/0078-group-address-declared-dpt.md) |
| Explicitly declaring a typed value's input grammar | ✅ Implemented | CLI, HTTP, and web callers can pass the format explicitly; omitted legacy CLI/HTTP fields retain their prior inferred grammar, while new web writes are explicit. Project-judgment encodings are queryable metadata — [§61](../KNOWN_LIMITATIONS.md#61-the-dpt-codec-covers-thirty-main-types-infers-rather-than-reads-its-input-and-leaves-several-encoding-questions-to-a-stated-ruling-rather-than-the-standard) |

## Documentation export

| Capability | Status | Notes |
| --- | --- | --- |
| HTML project documentation | ✅ Implemented | [Reports and comparison](user-guide/08-reports-and-diff.md) |
| Preview, print and section selection | ✅ Implemented | Sandboxed in-app preview with warnings, print through the browser, section checkboxes shared by preview and export; desktop-webview printing unchecked — [§49](../KNOWN_LIMITATIONS.md#49-project-documentation-export-has-no-in-application-print-preview), [§50](../KNOWN_LIMITATIONS.md#50-project-documentation-export-has-no-section-selection) |
| Native PDF | ❌ Not implemented | Print the preview to PDF instead — [§45](../KNOWN_LIMITATIONS.md#45-project-documentation-export-has-no-native-pdf-output) |
| Manufacturer, product and program names in the report | 🟡 Partial or experimental | Resolved only from a matching installed product/program pair; raw identifiers and warnings remain the fallback — [§46](../KNOWN_LIMITATIONS.md#46-project-documentation-export-does-not-resolve-manufacturer-product-or-program-names) |
| Parameter values and module arguments in the report | 🟡 Partial or experimental | Raw values are listed; enum labels and names resolve when supported, while unformatted kinds and unsupported module semantics warn — [§47](../KNOWN_LIMITATIONS.md#47-project-documentation-export-does-not-list-parameter-values-or-module-instance-arguments) |
| Parity with an ETS report | ❌ Not implemented | And not measurable here, with no ETS to compare against — [§44](../KNOWN_LIMITATIONS.md#44-project-documentation-export-t13-has-no-ets-report-parity-and-none-can-currently-be-measured) |

## Project comparison

| Capability | Status | Notes |
| --- | --- | --- |
| Comparing two `.knxdb` projects, in the interface and on the command line | ✅ Implemented | [Reports and comparison](user-guide/08-reports-and-diff.md) |
| Showing before and after values for every entity type | ✅ Implemented | Field names are shown untranslated — [§59](../KNOWN_LIMITATIONS.md#59-project-diffs-text-and-web-renderers-show-which-fields-changed-not-their-beforeafter-values-for-most-entity-types) |
| The web panel's detail level | ✅ Implemented | Expandable per-entity list; long tables scroll (virtualised) with text and status filter; no search across tables — [§60](../KNOWN_LIMITATIONS.md#60-project-diffs-web-panel-shows-grouped-counts-only) |
| Comparing against a raw `.knxproj`, in the interface and on the command line | ✅ Implemented | Import diagnostics shown; an import with errors is refused — [§57](../KNOWN_LIMITATIONS.md#57-project-diff-cannot-compare-against-a-raw-knxproj) |
| Merging or applying a difference | ❌ Not implemented | [§55](../KNOWN_LIMITATIONS.md#55-project-diff-cannot-merge-or-apply-a-diff-back-onto-a-project) |
| A non-zero exit code for pipelines | ✅ Implemented | `knx diff --exit-code`: 0 equal, 1 different, 2 failure — [Command line](user-guide/10-command-line.md) |
| Three-way comparison | ❌ Not implemented | [§56](../KNOWN_LIMITATIONS.md#56-project-diff-does-not-do-a-three-way-comparison) |

## Command line

| Capability | Status | Notes |
| --- | --- | --- |
| `knx import` | ✅ Implemented | With `--report-json` for the full import report — [Command line](user-guide/10-command-line.md). `knx export` was removed on 2026-09-20 — [ADR-0028](../adr/0028-no-knxproj-export.md) |
| `knx ga-export`, `knx ga-import` (with `--dry-run`) | ✅ Implemented | — |
| `knx doc-export`, `knx diff` | ✅ Implemented | — |
| `knx products list / ingest / show / verify` | ✅ Implemented | `ingest` accepts a `.knxproj` or a `.knxprod`; a `.vd2` argument is listed but always refused |
| `knx products inspect-distribution` | 🟡 Partial or experimental | Read-only JSON report of a manufacturer XML or distribution ZIP (e.g. OpenKNX releases); installs nothing — [contract](../contracts/distribution-inspection.md), [KL-187](../KNOWN_LIMITATIONS.md#catalogue-kl-187) |
| `knx bus discover / monitor / write / route-monitor / route-send / scan` | ✅ Implemented | Some with the limitations under *KNXnet/IP and the bus* |
| Command-specific exit codes | ✅ Implemented | Import/GA-import use `2` for report errors; `diff --exit-code` uses 0 equal / 1 different / 2 failure. Read the command's contract, not one global meaning for `2` |
| Creating a project from the command line | ❌ Not implemented | No command exists; create one in the application |
| Writing to a device from the command line | 🟡 Partial or experimental | `knx device download` (five programs verified for a complete download, each on one device, the fourth and fifth from tester reports); address programming is refused for now — see *Commissioning and device download*, below |
| `knx-mcp`: read-only questions from an AI agent over MCP | 🟡 Partial or experimental | Eight read tools over saved files; never writes, no bus; parameter visibility from the `Dynamic` tree, access not applied — [AI agents over MCP](user-guide/12-ai-agents.md), [§165](../KNOWN_LIMITATIONS.md#165-the-mcp-adapter-reads-saved-files-only-and-its-visibility-ignores-access) |

## KNXnet/IP and the bus

| Capability | Status | Notes |
| --- | --- | --- |
| Gateway discovery | ✅ Implemented | CLI and graphical bus monitor — [Bus monitor and KNXnet/IP](user-guide/07-bus-and-interfaces.md) |
| Tunnelling: connect, monitor, decode | ✅ Implemented | Verified live against one gateway; a 34-minute session read 1,299 telegrams with no drops |
| Flow view: who talks to whom in the running session | ✅ Implemented | Read-only, session-local; checked in Chromium with synthetic traffic, not on a real bus; Motion Off advised for large installations — [§154](../KNOWN_LIMITATIONS.md#154-the-telegram-flow-view-is-checked-and-measured-in-chromium-only) |
| Routing (multicast) | 🟡 Partial or experimental, command line only | The graphical monitor has no multicast routing; the serial transport is separate — [§62](../KNOWN_LIMITATIONS.md#62-the-group-monitor-gui-t15-is-tunnelling-only-single-session-client-filtered-and-only-its-passive-receive-path-has-real-gateway-evidence) |
| Sending a group value write | 🟡 Implemented, live evidence limited | Tested write paths are reachable; passive receive evidence does not prove every live send/UI/gateway combination. Undo does not reverse a bus write |
| Line scan | 🟡 Partial or experimental | CLI and graphical diagnostics; live bus load, cannot identify products or cross couplers — [§72](../KNOWN_LIMITATIONS.md#72-line-scan-t17-an-unthrottled-scan-is-a-live-bus-cost-not-a-theoretical-one--shipped-2026-09-13-still-true) |
| Verification against more than one gateway model | 🟡 Partial or experimental | Exactly one model so far |
| Optional TCP tunnelling | 🟡 Since Alpha 20, software-tested | Bus monitor and its bound group read/write (web, desktop, `knx bus monitor`/`knx bus write --tunnel-transport tcp`); UDP default, no fallback, no tunnelling ACK so acceptance is not device delivery; not KNX IP Secure; no real-gateway interoperability verified — [contract](../contracts/tcp-tunnelling.md) |
| USB/serial transparent TP-UART | 🟡 Since Alpha 20, software-tested | Linux server, explicit passive/active settings/footer/monitor; bound sends and cleanup reservation; correction review and package gates passed, physical compatibility unverified; [scope](../status/2026-11-04-usb-serial-ui.md) |
| Other USB/non-IP interfaces | ❌ Not implemented | KNX USB HID, FT1.2 and arbitrary serial adapters unsupported |

## Commissioning and device download

The historical hardware results below do not verify the configured System-2 path
(since Alpha 16, revised in Alpha 17). That separate UI/HTTP/App/CLI implementation
is restricted to UP 258D12 `M-0001_A-9205-04-9270`, with actual-project preparation,
normal consent plus four phrases and backup-before-setup. It is software-tested
only; hardware outcome and physical best-effort recovery remain unverified.
[Current scope](../contracts/alpha16-system2-http-mount.md).

| Capability | Status | Notes |
| --- | --- | --- |
| Downloading a project device's configuration to the device | 🟡 Partial or experimental | `knx device download` and the **Download to device** tab: plan first, confirmation, live progress. Verified in the simulator; real devices: `1.1.67` (MDT, mask `0701h`) via both the command and the tab, and an Eibmarkt presence detector plus the MDT fourfold bathroom button (both mask `0701h`, complete download only, 2026-10-09) via the command, every octet read back. Tester reports add a Hager push button (mask `0701h`; parameters only 2026-11-10, complete and parameters plus group addresses 2026-11-12) — [Bus](user-guide/07-bus-and-interfaces.md#downloading-to-a-device). Four additional reports add a Hager STCC510S presence detector (mask `0701h`, application version 16) in all four download scopes; restart unconfirmed — [evidence](../evidence/tester-report-hager-stcc510s-2026-11-16.json) |
| Programming an individual address | 🟡 Refused safety boundary | The command/tab exist, but confirmed writes fail before connection until device-specific durable recovery exists. Not a working write or an active task; historical live evidence does not grant permission — [web](user-guide/07-bus-and-interfaces.md#programming-an-individual-address), [ADR-0058](../adr/0058-individual-address-reset-requires-durable-recovery.md) |
| The load/unload/reset/memory-write procedures inside the core library | 🟡 Bounded implementation | Five real memory-download devices, all mask `0701h`, two of them from tester reports; property procedures have simulator-only evidence. No generic real-device coverage or new hardware authorization — [§7](../KNOWN_LIMITATIONS.md#7-commissioning-and-device-download-are-required-but-blocked), [§92](../KNOWN_LIMITATIONS.md#92-commissioning-phase-2-is-verified-against-a-simulator-this-project-wrote-and-has-never-addressed-a-device) |
| Read-only verification against a real installation | 🟡 Partial or experimental | Reading device state has been exercised against real hardware — [§7](../KNOWN_LIMITATIONS.md#7-commissioning-and-device-download-are-required-but-blocked) |
| Live activity and persisted commissioning metadata | ✅ Implemented at bounded scope | Bus → Live/History shows supported activity, partial coverage and untracked categories. Not project undo, a complete traffic journal or a recovery image — [Bus](user-guide/07-bus-and-interfaces.md), [history UI](../../apps/knx-web/src/BusActivityHistory.tsx) |

## KNX Secure

| Capability | Status | Notes |
| --- | --- | --- |
| Data Secure, IP Secure, keyring handling | ❌ Not implemented | No sample key material has been available to verify against; IP Secure was scoped and then shelved indefinitely — [§8](../KNOWN_LIMITATIONS.md#8-knx-secure-is-not-implemented), [§26](../KNOWN_LIMITATIONS.md#26-busconnection-does-not-yet-support-knx-ip-secure) |

## Web interface and Docker

| Capability | Status | Notes |
| --- | --- | --- |
| The full workbench in a browser, served by `knx-server` | ✅ Implemented | [Web and Docker](user-guide/11-web-and-docker.md) |
| Docker image, running from the host network | ✅ Implemented | Measured against the built image |
| Docker image, reached through a published port | ✅ Implemented | Needs a credential, which is also what makes it safe to publish — measured against the built image |
| Password authentication, server side | ✅ Implemented | PBKDF2-HMAC-SHA256, session cookie, loopback-only binding when unset — [ADR-0026](../adr/0026-server-authentication-or-loopback.md) |
| Logging in from the browser | ✅ Implemented | A login card in front of the workbench, driven by `GET /api/auth/status`; verified end to end — [Web and Docker](user-guide/11-web-and-docker.md) |
| HTTPS with self-signed or supplied certificates | ✅ Implemented | Enabled by default with authentication — [Web and Docker](user-guide/11-web-and-docker.md#https), [ADR-0088](../adr/0088-server-terminates-tls-itself.md) |
| User accounts, roles and per-user audit trail | ❌ Not implemented | One password, no identities — [§22](../KNOWN_LIMITATIONS.md#22-knx-server-authenticates-with-one-password-or-refuses-to-leave-loopback) |
| Two people editing the same project | ❌ Not implemented | One project, one undo stack, no conflict detection — [§63](../KNOWN_LIMITATIONS.md#63-knx-server-has-no-multi-userconcurrent-edit-support--one-shared-project-one-shared-undo-stack-no-conflict-detection-at-all) |

## Desktop application

| Capability | Status | Notes |
| --- | --- | --- |
| Tauri desktop shell and native file-dialog path | 🟡 Implemented, platform evidence bounded | Shell/dialog code is present and scoped native runs exist, but there is no complete native-dialog/Orca/host-matrix acceptance — [Installation](getting-started/04-installation.md) |
| Linux AppImage | 🟡 Partial or experimental | Built and launched on one host, x86-64 only |
| Owned Wayland/X11 AppImage launcher | 🟡 Source-integrated, one-host evidence | Current/tagged alpha.5 source includes the packaging hook; historical direct-image tests are not a new native run of every released asset/GPU — [Launcher contract](../APPIMAGE_LAUNCHER.md) |
| Code signing, auto-update, distribution packages, other architectures | ❌ Not implemented | Build from source, or use the server |
| Windows and macOS builds | ❌ Not implemented | Linux-first, by design |

## Additional workbench features

| Capability | Status | Notes |
| --- | --- | --- |
| Themes, System selection and managed declarative packs | ✅ Implemented | Porcelain/Graphite/Cupertino/LCARS/Rail/Rail Dark plus bundled/importable packs; Technical Light/Dark ship in Alpha 22; no arbitrary CSS or code — [Settings](user-guide/09-settings-and-appearance.md) |
| Shared engineering density | ✅ Since Alpha 22 | Both densities, common 10 rem scalar and bounded 24 rem text classes in Devices/parameters/Inspector; browser-verified, not new native acceptance — [WP-41](../status/2026-11-14-wp41-workspace-density.md) |
| Achievements | ✅ Implemented at stated scope | Shipped catalogue and server record; does not authorize device operations — [ADR-0089](../adr/0089-achievements.md) |
| Toast notifications | ✅ Implemented | Status, error and achievement cards share their frame, nine-second duration and motion-aware exit; errors retain alert semantics and server-text disclosure — [Settings](user-guide/09-settings-and-appearance.md#toast-notifications) |
| Humour templates | ✅ Implemented | Thirty error wrappers and thirty late-night entries plus holiday pairs; extra copy is optional |
| Dashboard | 🟡 Partial | Counts/diagnostics work; clickable count-to-detail drill-down does not |
| Project notes | ❌ Not implemented | ADR-0031 defines the shape only; not F1 help or HTML report export |
| Generic repetitive-task automation | ❌ Not implemented | Atomic command batches exist, but no macro recorder, template UI or scheduler |

## Language and accessibility

| Capability | Status | Notes |
| --- | --- | --- |
| English and German interface | ✅ Implemented | [Settings and appearance](user-guide/09-settings-and-appearance.md) |
| Playful Bavarian and Klingon language packs | ✅ Implemented | Shipped packs (`bar`, `tlh`) supplement the English/German catalogues; playful translations, not a technical-language certification — [Settings and appearance](user-guide/09-settings-and-appearance.md#language-packs) |
| Other interface languages | 🟡 Partial or experimental | Importable JSON language packs; completeness depends on the supplied pack — [Settings and appearance](user-guide/09-settings-and-appearance.md#language-packs) |
| Using the translations that come with product data | 🟡 Partial or experimental | **Product data language** in Settings picks the language for parameters, catalogue, product data and DPT texts; a missing translation falls back to the program's own text and is marked — [§37](../KNOWN_LIMITATIONS.md#37-translations-reach-selected-surfaces-not-every-imported-text-or-ui-output) |
| Keyboard operation with documented shortcuts | ✅ Implemented | [Keyboard shortcuts](reference/01-keyboard-shortcuts.md) |
| Respecting the system's reduced-motion preference | ✅ Implemented | Settings also offers motion style and level; the OS reduced-motion preference takes precedence — [Settings and appearance](user-guide/09-settings-and-appearance.md) |
| Screen-reader support | 🟡 Partial or experimental | Successful project loads now announce a localized status; end-to-end assistive-technology validation is still missing — [Known issues](known-issues.md) |

---

## What this adds up to

KNXBench reads, understands, edits and writes back KNX project data, and it
can watch a non-secure bus. “Writes back” means native `.knxdb`, not an ETS
archive; supported editable semantics are narrower than retained source bytes.
It can download a device's configuration only within a very
narrow verified scope (five device programs so far), cannot handle KNX Secure, and
cannot be shared between two people. The last two are absences, the first is
a beginning, and the next chapter is careful about what it does and does not
promise regarding them.

The engineering record behind every row is the archived
[delivery log](../history/implementation/JOURNAL_2026-10_to_2026-11.md), which is a
running log rather than a summary — long, chronological, and written for
maintainers. What is still open is listed in
[`docs/IMPLEMENTATION_STATUS.md`](../IMPLEMENTATION_STATUS.md).

The [known-issues/status audit](../status/2026-10-08-known-issues-status-audit.md)
maps these areas to source consumers and evidence. It does not rewrite dated
historical test results or close another owner's ledger rows.



## Browser-local data-table column widths (18 October 2026 source, local-only)

All 18 native data-table surfaces use the pointer/keyboard width adapter and
column/table reset, with validated width preferences retained in this browser.
Columns can shrink below their defaults. Automatic fitting measures header/cell
word floors for every adjustable column, capped at 320 px; narrower panes scroll
within the table. Explicit shrinking can go below those floors. Narrow browser
proof covers grouped/flat object words and status, a long German address DPT and
monitor decoded text; wide fitting proof covers demo/fixture content. Resize handles announce the rendered
width in layout pixels, and header sort indicators stay visible beside clamped labels.
Application scaling keeps saved widths and keyboard steps in those same units;
pointer drags follow visual movement at 80–150%. The matrix's
select/address/name columns resize; since 25 October 2026 its per-object columns share one
resizable width (no per-object widths); lists, trees and manufacturer parameter
grids are outside scope. See the [coverage checklist](../contracts/table-column-widths.md).

[Manual index](README.md) · Next: [Ideas and roadmap](ideas-and-roadmap.md) →
