# Independent docs-only review — WP-53/WP-54 findings notes and ADR-0194 (2026-12-18)

Date: 2026-12-18
Reviewer: independent subagent review (docs-only; no experiments, no VM, no bus/hardware access, no implementation authority)
Subject: `docs/research/2026-12-18-knx-usb-hid-findings.md`, `docs/research/2026-12-18-ft12-findings.md`, `docs/adr/0194-home-assistant-export-scope.md` and `docs/open-work/WP-56-home-assistant-export.md`; baseline `origin/main` `441fa9c3e`.

## What the package is

The three documents merged on 18 December that feed owner decisions — the WP-53 KNX USB HID findings note, the WP-54 FT1.2 findings note and the proposed WP-56 scope ADR — had not been independently reviewed. This package is that docs-only reviews: a claim and citation check of the notes' "Verified" bullets against the cited public sources, and a consistency check of ADR-0194 against the 14 December research note and the repository facts it cites. No code, hardware, bus, VM or experiment; no owner Go is implied.

## Verification

- The reviewer fetched the cited public sources for the two findings notes (via browser page text and web search snippets; the configured URL-extract backend was unavailable) and re-checked the load-bearing claims: HID 1.11 report/transfer rules, the 64-byte KNX HID report and PacketInfo layout, 52/61 payload maxima and the 5-report 296-byte span, the 8-byte transfer protocol header constants, hidraw read/write and udev rules, cEMI message codes, the FT1.2 frame shapes and control field, 8E1/19200 termios mapping, KNX PEI control bytes `0x73`/`0x53`/`0xF3`/`0xD3`, the worked hex examples (checksums and L recomputed), and the timeout defaults.
- The reviewer checked ADR-0194's quoted facts against `docs/research/2026-12-14-home-assistant-knx-export.md` and against `docs/limitations/KL-061-dpt-codec-coverage.md` (thirty main types, main 31+ and the 200-series refused as `UnsupportedDpt`, the 38% unresolved / 21% `Conflict` figures), `docs/limitations/KL-022-server-authentication-and-exposure.md`, `docs/adr/0028-no-knxproj-export.md` and `crates/knx-csv` (dependency list, no filesystem/SQLite/HTTP/`AppState`). All quoted figures match.
- Honesty boundaries hold: the notes label paywalled IEC and licence-gated KNX Standard text, hardware-dependent behaviour and the unconfirmed "~3 s" figure as `Unverified`/`Assumption`; no support claim is made; the UI/status cells say USB HID and FT1.2 stay unsupported. No private data, path or credential appears.
- Some sources did not render in the reviewer's browser (usb.org HID 1.11 PDF, the Weinzierl BAOS PDFs, the KSC 2005 paper, the iTeh preview, and the Beckhoff page, which returned a CDN 403). The coordinator re-read three of them directly: the Weinzierl BAOS V2 PDF (`pdftotext`: "in-line with the USB specification of KNX", 64-byte reports starting with report ID 1, the `0x73`/`0x53`/`0xF3`/`0xD3` control bytes and both worked hex frames), `thelsing/knx` `usb_tunnel_interface.cpp` (transport header field order: version `0x00`, header length `0x08`, body length 2 B, protocol ID, EMI/service ID, manufacturer code 2 B) and the Beckhoff page over `curl` (HTTP 200, the quoted control-field table with `0xE5` positive and `0xA2` negative acknowledge).

## Findings and disposition

| ID | Severity | Document | Finding | Disposition |
| --- | --- | --- | --- | --- |
| F1 | IMPORTANT | WP-53 note §4 (line 31) | Control Field 2 bits were misstated ("low nibble = hop count, low bits of address type in bit 6"); the cited implementations define bit 7 = destination address type (0 = individual, 1 = group), bits 6–4 = hop count, bits 3–0 = extended frame format (0 = standard). | **Applied.** Line 31 now states the bit layout correctly (corroborated by three independent sources, including KNXBench's own `knx-core` `CemiFrame` constants). |
| F2 | MINOR | WP-53 note (8-byte header order) | Reviewer could not see the byte order verbatim in a readable source. | **Not reproduced.** Read verbatim in `thelsing/knx` `usb_tunnel_interface.cpp`; the note's order is correct. No change. |
| F3 | MINOR | WP-53 note (Bus Access Server feature IDs 1..5) | Numeric IDs not confirmed in this review; feature names are confirmed. | No change; the bullet cites KNXer.net and KSC 2005 and the numeric list was not independently re-read here. |
| F4 | MINOR | WP-53 note (Weinzierl BAOS V2 §2/§5 quote) | PDF unreadable in the reviewer's browser. | **Not reproduced.** PDF quotes confirmed via `pdftotext` by the coordinator. No change. |
| F5 | IMPORTANT | WP-54 note §1 (line 9) | Cited Beckhoff URL returned a CDN 403 in the reviewer's browser. | **Not reproduced.** URL answers HTTP 200 and contains the exact quoted table and `0xE5`/`0xA2` single characters. No change. |
| F6 | MINOR | WP-54 note §1 (line 8 vs line 23) | Generic checksum rule omits the KNX PEI no-link-address variant. | No change: the next bullet states the PEI exception explicitly; both worked examples and their checksums recompute correctly. |
| F7 | MINOR | WP-54 note §4 (line 35) | `ack_timeout` default 1000 ms applies to the serial `ft12.fpid`; USB/IP fpids default 2000 ms. | No change: the sentence is scoped to an FT1.2 driver and is accurate as written. |
| F8 | IMPORTANT | WP-56 detail (line 7) and OPEN_WORK row | "Research note recorded; exporter scope undecided." contradicted the document's own Status line and the OPEN_WORK row (scope in ADR-0194). | **Applied.** Detail and row now say the scope is proposed in ADR-0194 and awaited owner acceptance; the row no longer says "decided". |
| F9 | IMPORTANT | ADR-0194, decision 4 | Claimed "the existing Exporter adapter boundary"; `docs/PLUGIN_FEASIBILITY.md` states there is no `Exporter` trait and no exporter registry today. | **Applied.** Decision 4 now places the exporter in the exporter role of the documented pipeline, cites `PLUGIN_FEASIBILITY.md` and says the decision introduces no trait. The `knx-csv` purity part was confirmed. |
| F10 | MINOR | ADR-0194 (KL-61 vs KL-061) | Short form vs file name. | No change: both forms are used in the tree (e.g. ADR-0078 uses "KL-61"), and the ADR cites KL-22 the same way. |

## Verdict

- **WP-53 findings note — CHANGES REQUESTED (one factual bullet), corrected in place; no open finding.** Every other concrete claim that could be checked is supported; the hardware-dependent and licence-gated points stay honestly labelled.
- **WP-54 findings note — APPROVE WITH COMMENTS (no document edit required).** No factual error was found; the reviewer comments were source-access limitations that the coordinator resolved.
- **ADR-0194 — APPROVE WITH COMMENTS, applied.** Its quoted facts match the research note and the repo; wording corrected; status remains **Proposed** pending owner acceptance.
- **WP-56 detail and OPEN_WORK row — APPROVE WITH COMMENTS, applied** (stale "undecided" wording removed; status says proposed/awaits owner acceptance).

## Recommended next doc steps

- No further docs-only work is blocked here. WP-53 and WP-54 wait for an owner Go naming a simulator-first implementation WP; ADR-0194 waits for the owner's acceptance or rejection.
- Any later WP-56 implementation must restate these pins (Core 2026.12.2 / xknx 4.1.1, allowlist, omit-with-reason) and only claim "HA-compatible" after the real Home Assistant configuration test named in ADR-0194.
- Keep the "no hardware, no runtime test, no vendor contact, clean-room facts only" boundary sentences in any future edit of the two findings notes.
