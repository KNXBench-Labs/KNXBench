# Server/Web TCP device download — source candidate

Date: 18 December 2026. Source candidate only; not released or deployed. Loopback
evidence only: no real-gateway interoperability.

## Contract

- New strict `POST /api/device-download/start/tcp` (the legacy start body plus
  `binding`, `deny_unknown_fields`). `binding` is the project snapshot
  (`serverIncarnation`, `projectIncarnation`, `revision`). Validation stays the legacy
  order: `stop_admission` (503 `serverStopping`, before any connect), binding
  (409 when stale or foreign), plan, gateway, confirmation phrase and the untested
  acknowledgement. The legacy `POST /api/device-download/start` is unchanged, stays UDP
  and carries no `connection` key, so an old server answers 404/405 for the sibling
  instead of silently using UDP.
- A TCP start opens TCP only: one tunnel, no UDP retry, reconnect or replay. The async
  `200 { downloadId, connection }` answer carries the launch sample of the session it
  just opened (`requestedTransport`/`actualTransport` `"tcp"`, assigned address,
  `skippedFramesBeforeDisconnect: 0`). A connect failure answers with `connection` facts
  all null (`gatewayConnectFailed`); a failure after the tunnel opened carries the opened
  facts; pre-connect refusals (400/403/409/503) carry no `connection` key. The type is the
  shared `ComparisonConnection`.
- Job status views gain an optional `connection` that is omitted when absent. For a TCP
  job `run()` samples it once more before `tunnel.disconnect()`, so the final view shows
  the disconnect-time skipped-frame count. UDP views stay shaped as before (no key).
  Batch download stays UDP by default; the explicit-TCP batch candidate is
  `2026-12-18-server-web-tcp-batch-download.md`.
- Web: `deviceDownloadTcpApi.ts` is the strict client (only `/start/tcp`, body
  `{ planId, gateway, confirmation, acceptUntested?, binding }`, refusal type with
  status, detail and facts, and `tcpStatusConnection` classifying a status view as
  absent, facts or invalid). `DeviceDownloadPanel.tsx` gains a transport select (UDP
  default; choosing TCP contacts nothing), frozen before the asynchronous consent. TCP
  without a project binding is refused locally with zero requests. 404/405 map to
  `tcpUnsupported`, an inadmissible 2xx metadata answer to `tcpMetadata`, other refusals
  show the server detail; the plan stays and there is never a legacy UDP fallback. After
  every outcome the select returns to UDP while the facts line
  (`.device-download-connection`) stays visible: actual transport and assigned address,
  "unavailable" for all-null facts, and `connectionInvalid` for a malformed status
  sample. `BusDiagnosticsPanel.tsx` passes the same binding to the service-control and
  download panels.

## Evidence

The Rust HTTP test (`apps/knx-server/tests/it/http_device_download/tcp.rs`) drives a
loopback TCP peer: a completed start with facts, a refused start, a connect failure, a
finished download whose status view carries the disconnect sample, and the legacy UDP
controls. With `KNX_DEVICE_DOWNLOAD_HTTP_CAPTURE_DIR` set, the same tests write the five
answer bodies as `{status, body}` files (`start-ok`, `start-refused-preconnect`,
`start-connect-failure`, `status-disconnect`, `status-udp`). The browser spec
`apps/knx-web/e2e/device-download-tcp.e2e.ts` runs in the production download-support
lane, en/de at 1440 and 400 px: explicit TCP start (exact body, only the TCP route, no
UDP start), pre-connect refusal, connect failure, missing route and malformed metadata,
unchanged UDP default, malformed status sample. It replays the captured bodies when that
variable is set and hand-written stand-ins otherwise, so routine runs alone do not prove
producer/client wire agreement; both runs passed. Vitest covers the client module (16
tests) and the panel lanes (9 tests).

## Limits

Experimental. The start answer is a launch snapshot: its skipped-frame count is always 0
and is not a final wire total. The disconnect sample is a pre-disconnect reading, not
telegram loss. No KNX IP Secure, no restore, no batch download over TCP at the time (batch
TCP is the 18 December source candidate). No real gateway was contacted.
