/** Tests the strict TCP device-download start client and its status-connection classifier. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { DeviceDownloadTcpRefusal, startDeviceDownloadBatchTcp, startDeviceDownloadTcp, tcpStatusConnection } from "./deviceDownloadTcpApi";

vi.mock("./api", () => ({ noteRefusal: vi.fn() }));
const binding = { serverIncarnation: "fixture", projectIncarnation: 3, revision: 1 };
const opened = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.250", skippedFramesBeforeDisconnect: 0 };
const unopened = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null };
const reply = (body: unknown, status = 200) => vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } }));
async function refused(promise: Promise<unknown>): Promise<DeviceDownloadTcpRefusal> {
  try { await promise; } catch (e) { expect(e).toBeInstanceOf(DeviceDownloadTcpRefusal); return e as DeviceDownloadTcpRefusal; }
  throw new Error("expected a refusal");
}
afterEach(() => vi.unstubAllGlobals());

describe("explicit TCP device-download start client", () => {
  it("posts only the strict route with the binding, and acceptUntested only when defined", async () => {
    const fetch = reply({ downloadId: 7, connection: opened }); vi.stubGlobal("fetch", fetch);
    await startDeviceDownloadTcp({ planId: 42, gateway: "192.0.2.10:3671", confirmation: "phrase", binding });
    expect(fetch.mock.calls[0][0]).toBe("/api/device-download/start/tcp");
    expect(fetch.mock.calls[0][1].method).toBe("POST");
    expect(JSON.parse(fetch.mock.calls[0][1].body)).toEqual({ planId: 42, gateway: "192.0.2.10:3671", confirmation: "phrase", binding });
    const withAccept = reply({ downloadId: 8, connection: opened }); vi.stubGlobal("fetch", withAccept);
    await startDeviceDownloadTcp({ planId: 43, gateway: "g", confirmation: "p", acceptUntested: "yes", binding });
    expect(JSON.parse(withAccept.mock.calls[0][1].body)).toEqual({ planId: 43, gateway: "g", confirmation: "p", acceptUntested: "yes", binding });
  });
  it("returns both the download id and the opened connection facts on a 2xx", async () => {
    vi.stubGlobal("fetch", reply({ downloadId: 7, connection: { ...opened, skippedFramesBeforeDisconnect: 3 } }));
    const result = await startDeviceDownloadTcp({ planId: 42, gateway: "g", confirmation: "p", binding });
    expect(result.downloadId).toBe(7);
    expect(result.connection.skippedFramesBeforeDisconnect).toBe(3);
  });
  it("keeps valid failure facts and drops malformed ones; 404/405 stay refusals with their status", async () => {
    vi.stubGlobal("fetch", reply({ error: "broken", connection: { ...opened, skippedFramesBeforeDisconnect: 4 } }, 502));
    const failure = await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }));
    expect([failure.status, failure.detail, failure.connection?.skippedFramesBeforeDisconnect]).toEqual([502, "broken", 4]);
    vi.stubGlobal("fetch", reply({ error: "broken", connection: unopened }, 500));
    expect((await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }))).connection).toEqual(unopened);
    vi.stubGlobal("fetch", reply({ error: "broken", connection: { ...opened, actualTransport: "udp" } }, 502));
    expect((await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }))).connection).toBeNull();
    vi.stubGlobal("fetch", reply({ error: "unsupported" }, 404));
    expect((await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }))).status).toBe(404);
    vi.stubGlobal("fetch", reply({ error: "unsupported" }, 405));
    expect((await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }))).status).toBe(405);
  });
  it.each([
    ["no connection key", { downloadId: 7 }],
    ["unopened connection", { downloadId: 7, connection: unopened }],
    ["non-numeric downloadId", { downloadId: "7", connection: opened }],
    ["negative downloadId", { downloadId: -1, connection: opened }],
    ["malformed connection", { downloadId: 7, connection: { ...opened, skippedFramesBeforeDisconnect: -1 } }],
    ["array body", []],
    ["null body", null],
  ])("refuses a 2xx with %s as a status-0 refusal", async (_name, body) => {
    vi.stubGlobal("fetch", reply(body));
    const failure = await refused(startDeviceDownloadTcp({ planId: 1, gateway: "g", confirmation: "p", binding }));
    expect([failure.status, failure.detail, failure.connection]).toEqual([0, null, null]);
  });
});

describe("explicit TCP batch-download start client", () => {
  const devices = [{ address: "1.1.8", confirmation: "p8" }, { address: "1.1.9", confirmation: "p9", acceptUntested: "yes" }];

  it("posts only the strict batch route with the binding and per-device acceptUntested only when defined", async () => {
    const fetch = reply({ batchId: 40, transport: "tcp" }); vi.stubGlobal("fetch", fetch);
    const result = await startDeviceDownloadBatchTcp({ batchId: 39, gateway: "192.0.2.10:3671", devices, binding });
    expect(result).toEqual({ batchId: 40 });
    expect(fetch.mock.calls[0][0]).toBe("/api/device-download/batch/start/tcp");
    expect(fetch.mock.calls[0][1].method).toBe("POST");
    expect(JSON.parse(fetch.mock.calls[0][1].body)).toEqual({
      batchId: 39, gateway: "192.0.2.10:3671", binding,
      devices: [
        { address: "1.1.8", confirmation: "p8" },
        { address: "1.1.9", confirmation: "p9", acceptUntested: "yes" },
      ],
    });
  });

  it("keeps valid failure facts and drops malformed ones; 404/405 stay refusals with their status", async () => {
    vi.stubGlobal("fetch", reply({ error: "broken", connection: { ...opened, skippedFramesBeforeDisconnect: 4 } }, 502));
    const failure = await refused(startDeviceDownloadBatchTcp({ batchId: 1, gateway: "g", devices, binding }));
    expect([failure.status, failure.detail, failure.connection?.skippedFramesBeforeDisconnect]).toEqual([502, "broken", 4]);
    vi.stubGlobal("fetch", reply({ error: "unsupported" }, 404));
    expect((await refused(startDeviceDownloadBatchTcp({ batchId: 1, gateway: "g", devices, binding }))).status).toBe(404);
    vi.stubGlobal("fetch", reply({ error: "unsupported" }, 405));
    expect((await refused(startDeviceDownloadBatchTcp({ batchId: 1, gateway: "g", devices, binding }))).status).toBe(405);
  });

  it.each([
    ["missing transport", { batchId: 40 }],
    ["udp transport claim", { batchId: 40, transport: "udp" }],
    ["non-numeric batchId", { batchId: "40", transport: "tcp" }],
    ["negative batchId", { batchId: -1, transport: "tcp" }],
    ["array body", []],
    ["null body", null],
  ])("refuses a 2xx with %s as a status-0 refusal (no UDP fallback)", async (_name, body) => {
    vi.stubGlobal("fetch", reply(body));
    const failure = await refused(startDeviceDownloadBatchTcp({ batchId: 1, gateway: "g", devices, binding }));
    expect([failure.status, failure.detail, failure.connection]).toEqual([0, null, null]);
  });
});

describe("tcpStatusConnection", () => {
  it("reports absent when the view has no own connection key", () => {
    expect(tcpStatusConnection({ downloadId: 7 })).toEqual({ kind: "absent" });
    expect(tcpStatusConnection(null)).toEqual({ kind: "absent" });
    expect(tcpStatusConnection("status")).toEqual({ kind: "absent" });
  });
  it("reports facts for a valid opened sample", () => {
    expect(tcpStatusConnection({ connection: opened })).toEqual({ kind: "facts", facts: opened });
  });
  it.each([
    ["unopened", unopened],
    ["null", null],
    ["bad skipped number", { ...opened, skippedFramesBeforeDisconnect: 1.5 }],
    ["wrong actual transport", { ...opened, actualTransport: "udp" }],
  ])("reports invalid for %s, never absent", (_name, connection) => {
    expect(tcpStatusConnection({ connection })).toEqual({ kind: "invalid" });
  });
});
