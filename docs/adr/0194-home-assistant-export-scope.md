# ADR 0194: WP-56 Home Assistant export scope — staged: YAML entity snippets first, allowlisted DPT mapping, never a `.knxproj`

Date: 2026-12-18
Status: Proposed
Session: WP-56 (subagent scope decision)

## Context

WP-56 (issue #156) asks KNXBench to hand group addresses, names and DPTs to
Home Assistant. The published research note
[`docs/research/2026-12-14-home-assistant-knx-export.md`](../research/2026-12-14-home-assistant-knx-export.md)
(verified against Home Assistant Core 2026.12.2, which pins xknx 4.1.1 and
xknxproject 3.12.0, all source-level — no running Home Assistant was used)
lists two independent exporter-scope options and explicitly selects neither:

1. **YAML entity snippets** for explicitly selected roles — a GA name as the
   initial entity name, an explicitly chosen HA platform and address role, and
   exact DPTs mapped against a pinned HA schema.
2. **Project metadata** — an xknxproject-shaped parsed-data payload for the
   KNX panel's picker/monitor/decoder, via `knx/set_knx_project` or the file
   picker (the latter accepts `.knxproj`, which ADR-0028 forbids us to write).

Facts from the note that force the shape of any exporter:

- A command address and a feedback address must not be paired by DPT alone: a
  one-bit GA can be a switch command or a binary status, and a dimming light
  has distinct switching and brightness fields. Role selection is therefore a
  human decision, not derivable from the DPT.
- HA's YAML DPT validators accept strings or integers, restrict the transcoder
  class per platform, and do **not** fall back from an exact subtype to the
  main type. KNXBench's codec coverage (KL-61: thirty main types, main 31+
  and the 200-series refused as `UnsupportedDpt`) and xknx's registry are not
  interchangeable, and an xknx decoder does not establish a YAML entity
  mapping. `28.001` has a KNXBench codec but no registered xknx 4.1.1
  transcoder — no clean automatic mapping exists there.
- The parsed-data route replaces the **whole** project and its payload must
  satisfy the installed xknxproject typed model (4 MiB WebSocket cap); a bare
  GA list is not the documented payload, and sending one would overwrite an
  operator's existing project unintentionally.
- Neither option needs credentials: `.knxkeys`/keyring material is a separate
  HA input, never something an exporter produces.

[ADR-0028](0028-no-knxproj-export.md) already forbids any `.knxproj` write;
[KL-22](../limitations/KL-022-server-authentication-and-exposure.md) caps any
add-on at one shared password on a trusted LAN/VPN.

## Decision

1. **Staged scope: YAML entity snippets first.** The first exporter emits
   Home Assistant YAML entity snippets (`knx:` platform lists) for group
   addresses whose role the user explicitly selected. The xknxproject-shaped
   project-metadata payload is **deferred, not rejected** — it stays a separate
   later decision because its open questions (smallest useful valid payload,
   overwrite protection, supported HA versions) are unresolved in the note.
2. **Explicit allowlist for DPT → platform/type.** The exporter maps only DPTs
   on a pinned, reviewed allowlist (DPT → HA platform + `type`/address-role
   contract) checked against the pinned HA schema baseline (Core 2026.12.2 /
   xknx 4.1.1). Anything not on the allowlist — missing DPT, conflicting or
   unresolved DPT (KL-61's inference can leave 38% of GAs unresolved or
   `Conflict`), unsupported main type, or a subtype xknx does not register — is
   **reported as omitted with its reason** in the export report. It is never
   guessed: no main-type fallback, no subtype invention, no silent role choice,
   no silently dropped auxiliary addresses.
3. **No `.knxproj`, ever, from this work.** ADR-0028 is unaffected and applies
   verbatim: no library function, CLI subcommand, HTTP route or UI control may
   produce a `.knxproj` or a `.knxprojarchive`. **Credentials are never
   exported**: no `.knxkeys`, keyring material, passwords or tokens appear in any
   export; HA's keyring input stays the operator's own. Any Home Assistant
   add-on around the `knxbench/knxbench-server` image is a separate
   repository and remains subject to KL-22 (one shared password, no per-user
   rights, trusted LAN/VPN only, self-signed TLS caveat).
4. **Layering.** The exporter sits in the exporter role of the documented
   data pipeline (Parser → Validation → Normalized KNX Model → Application →
   Exporter), as a pure crate in the `knx-csv` pattern (like `crates/knx-csv`:
   project data in, text out; no filesystem, SQLite, HTTP or `AppState` inside;
   orchestration in `apps/knx-server` / `apps/knx-cli`). There is no `Exporter`
   trait today ([PLUGIN_FEASIBILITY](../PLUGIN_FEASIBILITY.md)); this decision
   introduces none. The KNX domain core (`knx-core`) is untouched; the exporter
   reads the normalized model and the effective (declared-vs-linked) DPT
   resolution, it does not change them.
5. **Done when.** No compatibility claim before a real Home Assistant
   configuration test: the exported YAML is loaded into a running HA (pinned
   baseline or newer) and the entities, address roles and DPT decoding behave
   as exported. "HA-compatible" may only ever describe what that test
   demonstrated; the export report and docs must state the tested scope. The
   xknxproject-shaped payload, when and if it is decided, gets its own ADR and
   its own real-HA test.

## Alternatives considered

- **Project-metadata payload first (or both at once).** Rejected for now: the
  note lists unresolved questions (smallest useful valid payload, avoiding
  unintentional overwrite of an operator's project, HA version support), and
  the WebSocket route replaces the whole project. YAML snippets are the option
  whose contract is fully specified at the pinned baseline and which delivers
  working entities without touching HA's stored project.
- **Automatic DPT crosswalk instead of an allowlist.** Rejected: the note
  verifies that KNXBench codec coverage and xknx's registry are not
  interchangeable, that HA does no main-type fallback, and that roles cannot
  be derived from a DPT. A guessed mapping would be a compatibility claim
  without a test.
- **Both options shipped together.** Rejected as premature; staging keeps the
  first exporter small and testable and leaves the payload decision to its own
  evidence.

## Consequences

- The first WP-56 deliverable is a pure exporter crate plus server/CLI wiring,
  with an export report that lists every omitted GA and why (no DPT, conflict,
  unsupported main type, DPT not on the allowlist, role not selected).
- UI work is limited to explicit role selection per GA; nothing is inferred.
- Docs and UI copy must avoid "HA-compatible" beyond the tested scope; the
  compatibility statement names the HA/xknx versions actually tested.
- Enforcement: the ADR-0028 guard (no `.knxproj` in any write path) covers
  this exporter automatically; a grep for credential-shaped fields in export
  output belongs in the exporter's tests. LEDGER and KL entries need no change
  — KL-22 and KL-61 are cited, not lifted.
