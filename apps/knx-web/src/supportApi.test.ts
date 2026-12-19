/** Tests the strict explicit-TCP support diagnose client and its connection-fact checks. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { diagnoseSupportTcp, SupportTcpRefusal } from "./supportApi";

vi.mock("./api", () => ({ noteRefusal: vi.fn() }));
const binding = { serverIncarnation: "fixture", projectIncarnation: 3, revision: 1 };
const preview = { token: "a".repeat(64), digest: "b".repeat(64), report: {}, summary: "s", localAddress: "1.1.67", mask: null, profile: "p", reads: ["r"], deadlineSeconds: 30 };
const opened = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.250", skippedFramesBeforeDisconnect: 2 };
const unopened = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null };
const reply = (body: unknown, status = 200) => vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } }));
async function refused(promise: Promise<unknown>): Promise<SupportTcpRefusal> {
  try { await promise; } catch (e) { expect(e).toBeInstanceOf(SupportTcpRefusal); return e as SupportTcpRefusal; }
  throw new Error("expected a refusal");
}
afterEach(() => vi.unstubAllGlobals());

describe("explicit TCP support diagnose client", () => {
  it("posts only the strict route with consent and binding, and returns the opened facts", async () => {
    const fetch = reply({ ...preview, connection: opened }); vi.stubGlobal("fetch", fetch);
    const result = await diagnoseSupportTcp(preview.token, "192.0.2.10:3671", binding);
    expect(fetch.mock.calls[0][0]).toBe("/api/support/diagnose/tcp");
    expect(JSON.parse(fetch.mock.calls[0][1].body)).toEqual({ token: preview.token, gateway: "192.0.2.10:3671", consent: true, binding });
    expect(result.connection).toEqual(opened); expect(result.token).toBe(preview.token);
  });
  it("keeps valid failure facts, drops malformed ones, keeps 404/405 status", async () => {
    vi.stubGlobal("fetch", reply({ error: "x", connection: unopened }, 502));
    const failure = await refused(diagnoseSupportTcp(preview.token, "g", binding));
    expect([failure.status, failure.connection]).toEqual([502, unopened]);
    vi.stubGlobal("fetch", reply({ error: "x", connection: { ...opened, actualTransport: "udp" } }, 502));
    expect((await refused(diagnoseSupportTcp(preview.token, "g", binding))).connection).toBeNull();
    vi.stubGlobal("fetch", reply({ error: "x" }, 404));
    expect((await refused(diagnoseSupportTcp(preview.token, "g", binding))).status).toBe(404);
    vi.stubGlobal("fetch", reply({ error: "x" }, 405));
    expect((await refused(diagnoseSupportTcp(preview.token, "g", binding))).status).toBe(405);
  });
  it.each([
    ["no connection", preview],
    ["unopened connection", { ...preview, connection: unopened }],
    ["udp connection", { ...preview, connection: { ...opened, actualTransport: "udp" } }],
    ["negative skipped", { ...preview, connection: { ...opened, skippedFramesBeforeDisconnect: -1 } }],
    ["bad token", { ...preview, token: "x", connection: opened }],
    ["array body", []],
  ])("refuses a 2xx with %s as a status-0 refusal", async (_name, body) => {
    vi.stubGlobal("fetch", reply(body));
    const failure = await refused(diagnoseSupportTcp(preview.token, "g", binding));
    expect([failure.status, failure.connection]).toEqual([0, null]);
  });
});
