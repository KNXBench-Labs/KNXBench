# Explicit-TCP batch download (server + web), 18 December 2026 — source candidate

Status: source candidate on `work/wp29-batch-tcp-download-20261218`. Server half
committed as `643354d0c` ("Add strict explicit-TCP batch download start
endpoint"); web + e2e + docs are the uncommitted slice finished here. Evidence
is loopback/simulator only; no real gateway was contacted.

## Server (`643354d0c`, `apps/knx-server` — untouched by this slice)

- Strict route `POST /api/device-download/batch/start/tcp`: legacy start body plus
  a required `binding` (`{ serverIncarnation, projectIncarnation, revision }`),
  `deny_unknown_fields` (unknown fields answer 422 via axum). Validation order:
  stop-admission → binding (409 on mismatch) → gateway → shown-batch match →
  device check → reservation. Pre-connect refusals carry no `connection` key and
  never open a tunnel; reservation/stop/holder rules (ADR-0172) unchanged.
- Start answer: `200 { batchId, transport: "tcp" }`. The legacy
  `POST /api/device-download/batch/start` route, body and answer are
  byte-identical — no `transport`/`connection` added to legacy responses.
- Batch run threads the transport per device: TCP rows open exactly one TCP
  tunnel per device, no UDP fallback, reconnect or replay; a connect failure is
  an ordinary device failure under the existing doubt policy.
- Status view: always-present top-level `transport: "udp" | "tcp"`, plus a
  per-device `connection` (shared `ComparisonConnection` shape) for launched TCP
  devices — present with all-null values when the connect failed, omitted for
  never-started rows and for all UDP rows.

## Web (`apps/knx-web`, uncommitted)

- `DeviceDownloadPanel` passes the project `binding` into `DeviceDownloadBatch`.
- Batch review gains a transport select: UDP default, frozen before the
  asynchronous per-device consents, reset to UDP after every outcome. Choosing
  TCP without an open project binding is refused locally
  (`deviceDownload.batch.blocked.tcpNeedsProject`, en+de) with zero requests.
- Strict client `startDeviceDownloadBatchTcp` posts only to
  `/api/device-download/batch/start/tcp` with
  `{ batchId, gateway, binding, devices: [{ address, confirmation, acceptUntested? }] }`;
  it accepts only a 2xx with numeric non-negative `batchId` and
  `transport === "tcp"` — any other 2xx is a status-0 refusal with
  `detail: null, connection: null` (no UDP fallback); 404/405 map to
  `tcpUnsupported`; failure bodies keep valid `connection` facts.
- Status DOM gains `data-batch-transport` on the status container and a per-row
  `data-batch-connection` line (`actualConnection` / `connectionUnavailable` /
  `connectionInvalid`, en+de), hidden when a row carries no `connection` key.
- `api.ts` types: `DeviceDownloadBatchConnection`, optional `connection?` on the
  run-state variants, required `transport` on `DeviceDownloadBatchStatus`.

## Verification (this slice)

- Focused Vitest: `DeviceDownloadBatch.test.tsx` + `deviceDownloadTcpApi.test.ts`
  — 45 passed, 0 failed (includes positive control, refusal and malformed-2xx
  no-fallback tests for the strict client; no skipped/pending).
- Production-lane Playwright `e2e/batch-download-tcp.e2e.ts` (added to
  `playwright.device-download-support.config.ts`, lane inventory test updated in
  `tools/tests/test_production_lanes.py`, 17 tests OK): en+de at 1440 px and
  400 px — 20/20 pass. Covers: TCP start body contains the binding and posts
  only to `/batch/start/tcp` (legacy start asserted empty), per-device connection
  facts vs all-null vs omitted, pre-connect 409 shows the server detail and never
  falls back to UDP, 404 maps to `tcpUnsupported`, UDP default path unchanged
  with no binding and no connection facts.

## Limits

Loopback evidence only — no real-gateway interoperability claim. System-2 and
address programming are still not TCP; no KNX IP Secure; no restore. UDP stays
the default everywhere and TCP never falls back to UDP.
