# Server/Web TCP support diagnose — source candidate

Date: 19 December 2026. Source candidate only; not released or deployed. Loopback
evidence only: no real-gateway interoperability.

## Contract

- New strict `POST /api/support/diagnose/tcp` (`{ token, gateway, consent, binding }`,
  `deny_unknown_fields`; `binding` is the project snapshot `serverIncarnation`,
  `projectIncarnation`, `revision`). The 200 answer is the legacy preview fields plus
  `connection` (`requestedTransport` and `actualTransport` `"tcp"`, assigned address,
  skipped frames before disconnect). Errors carry `connection`, all null when no tunnel
  was opened. The legacy `/api/support/diagnose` is unchanged (UDP, no `connection`), so
  an old server answers the sibling with 404/405 instead of silently using UDP.
- Web: `diagnoseSupportTcp` in `supportApi.ts` calls only the sibling route and rejects
  a 2xx without valid opened facts (`SupportTcpRefusal`, status 0). The identity-read
  dialog has a transport select (UDP default, TCP only with an open project snapshot);
  changing it withdraws the live-read consent; a failed TCP read never falls back to
  UDP. The result shows the actual transport and assigned address; all-null facts read
  "unavailable".

## Evidence

Server: `apps/knx-server/tests/it/http_support_diagnostics/tcp.rs` (loopback). Web:
Vitest `supportApi.test.ts` and `IdentityReadButton.test.tsx`; the browser case in
`apps/knx-web/e2e/report-problem.e2e.ts` runs against a mocked API with hand-written
bodies, so it does not prove producer/client wire agreement by itself.

## Limits

Experimental. The skipped-frame count is a pre-disconnect sample, not telegram loss.
No KNX IP Secure. No real gateway was contacted.
