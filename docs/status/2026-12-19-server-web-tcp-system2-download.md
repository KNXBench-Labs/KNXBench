# Explicit-TCP System-2 download (server + web), 19 December 2026 — source candidate

Status: source candidate on `work/wp29-system2-tcp-20261219`. Server half
committed as `ac979730e` ("Add strict explicit-TCP System-2 start and recover
routes"), web + e2e as `f5501b651`, docs as the follow-up commit. Evidence is
loopback/simulator and intercepted-browser only; no real gateway was contacted.

## Server (`ac979730e`, `apps/knx-server` — untouched by the web slice)

- Strict routes `POST /api/device-system2/start/tcp` and
  `POST /api/device-system2/recover/tcp`: the exact legacy start/recover bodies
  plus a required `binding` (`{ serverIncarnation, projectIncarnation, revision }`,
  `deny_unknown_fields`). A stale or mismatched binding is refused before any
  I/O with `409 { kind: "system2ContextChanged" }`; pre-connect refusals carry
  no `connection` key.
- Both routes answer with the status view, now `STATUS_SCHEMA_VERSION = 6`: the
  v5 keyset plus a required `connection` key — `null` for UDP and for
  historical/reloaded records, the shared `ComparisonConnection` shape for a
  TCP operation (all-null at start, sampled facts after connect/disconnect).
  Legacy `/start`, `/recover`, `/status` answers are v6 with `connection: null`
  and are otherwise unchanged.
- A TCP start/recover opens exactly one TCP tunnel per operation; no UDP
  fallback, reconnect or replay. Server tests
  (`device_system2/tests/caption_mounted/tcp.rs`) pin the strict bodies, the
  binding refusal, the v6 null connection on UDP, and the sampled facts on TCP.

## Web (`f5501b651`, `apps/knx-web`)

- `system2DownloadApi.ts`: `System2Status` gains `connection: TcpConnectionFacts |
  null` and `schemaVersion` 6; `statusV6` = v5 keyset + a required `connection`
  validated by `validTcpConnection(v, false)` as an exact four-key object; v1-v5
  may not carry the key and normalize to `connection: null` (older wire carries
  none, never inferred). `startSystem2Tcp` / `recoverSystem2Tcp` post only to
  the `/tcp` siblings with `{ ...legacyBody, binding }`, accept only a strict
  **v6** status 2xx on the TCP routes (`checkedStatusV6`; an older schema version
  is a status-0 refusal, never normalized), while the legacy UDP routes keep
  accepting v1-v6, and throw `System2TcpRefusal(status, detail, connection)` on
  4xx/5xx (404/405 keep their status; 409 `system2ContextChanged` keeps its
  detail; well-formed failure `connection` facts are kept, malformed dropped) and
  on a malformed 2xx (status 0). Never resent, never a UDP fallback. UDP and TCP
  2xx both go through the same `checkedStatus`.
- `System2DownloadPanel` gains `binding?: DeviceDownloadBinding` (passed through
  from `DeviceDownloadPanel`, computed in `BusDiagnosticsPanel`), a transport
  select in the consent fieldset (UDP default, TCP option disabled without a
  binding) and a separate, visible recovery transport select
  (`data-system2-recovery-transport`, inside the recovery section, UDP default,
  independent of the start select; reset to UDP on a context change, a new
  operation or a refusal), and a `data-system2-connection` line showing
  `system2.actualConnection` / `system2.connectionUnavailable` for
  `status.connection` and for a refusal's connection facts. TCP without a
  binding is refused locally (`system2.tcpNeedsProject`, en+de) with zero
  requests; 404/405 map to `system2.tcpUnsupported`, status 0 to
  `system2.tcpMetadata`, other refusals show the server detail
  (`system2.tcpFailed` fallback). New `system2.*` keys in `messages/en.ts` and
  `messages/de.ts`.

## Verification (this slice)

- Focused Vitest: `system2DownloadApi.test.ts` + `System2DownloadPanel.test.tsx`
  — 123 passed, 0 failed (v6 accepted with valid/null connection; v6 refused on
  missing/malformed/extra-keyed connection; v1-v5 normalize to null; TCP
  start/recover post only the strict routes with the binding; 404/405/409 with
  and without connection facts; malformed 2xx → status-0 refusal; panel transport
  select, refusal mapping, connection line en+de, UDP default unchanged).
  Neighbouring suites re-run green: `deviceDownloadTcpApi.test.ts` +
  `DeviceDownloadBatch.test.tsx` (164 total across the four files) and
  `system2Result`/`system2Status`/`DeviceDownloadMode`/`DevicesWorkspace`/
  `System2Lifecycle` (74 passed).
- `tsc` (main) and `tsc -p tsconfig.system2-fixtures.json` clean; oxlint clean on
  the touched files.
- Production-lane Playwright `e2e/system2-download-tcp.e2e.ts` (added to
  `playwright.device-download-support.config.ts`, lane inventory updated in
  `tools/tests/test_production_lanes.py`): 6 scenarios x en/de x 1440/400 px =
  24 cases, 24/24 pass via
  `node_modules/.bin/playwright test --config playwright.device-download-support.config.ts e2e/system2-download-tcp.e2e.ts`
  against the built web bundle (`vite build` + config `webServer` preview on
  127.0.0.1:4833). The viewport width and the UI language of each case are
  honoured (an earlier revision silently reset every case to 1440 px / en).
  Covers: TCP start body carries the binding and posts only to `/start/tcp`
  (legacy start asserted empty); connection facts vs all-null vs absent (a later
  UDP-run status removes the line); pre-connect 409 shows the server detail and
  never falls back to UDP; 404 maps to `tcpUnsupported`; UDP default path sends
  no binding and shows no connection line; TCP recovery posts only to
  `/recover/tcp` with the binding after choosing TCP in the recovery select
  (legacy `/recover` asserted empty).

## Limits

Loopback/intercepted evidence only — no real-gateway interoperability claim, no
hardware. Address programming is still not TCP; no KNX IP Secure; no restore over
TCP beyond the System-2 recover route. UDP stays the default everywhere and TCP
never falls back to UDP.
