/** Explicit-TCP download lane in a browser: start, refusals, connection facts. */
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { messages as en } from "../src/messages/en";
import { messages as de } from "../src/messages/de";

const GATEWAY = "192.0.2.10:3671";
const device = (id: number, address: string, name: string) => ({ id, name, address, description: null, com_object_count: 0 });
const tree = {
  schema_version: 11, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
  group_address_style: "ThreeLevel", server_incarnation: "download-tcp", project_incarnation: 3, snapshot_revision: 1,
  installations: [{
    id: 1, name: "Installation 1", buildings: [], unassigned: [], group_addresses: [], group_ranges: [],
    topology: [{ id: 2, name: "Area", address: 1, lines: [{ id: 3, name: "Line", address: 1,
      devices: [device(10, "1.1.67", "Fictional actuator")] }] }],
  }],
};
const plan = {
  planId: 7, address: "1.1.67", deviceId: 10, deviceName: "Fictional actuator",
  programId: "M-0002_A-A060-14-0000", maskVersion: 0x0701, manufacturer: 0x0002,
  parameterValues: 3, groupLinks: 1,
  segments: [{ id: "M-0002_A-A060-14-0000_AS-4400", address: 0x4400, size: 32, written: 32 }],
  dataOctets: 32, steps: ["connect", "check the mask", "write 4400h"],
  confirmationPhrase: "I confirm download to 1.1.67", accessKey: "none",
  support: { level: "untested", evidence: null, inferences: [] },
  untestedAcknowledgement: "I accept an untested download to 1.1.67",
  partial: false, notWritten: [], warnings: [],
};
const finished = {
  downloadId: 7, address: "1.1.67", deviceName: "Fictional actuator", steps: 3, dataOctets: 32,
  status: { state: "finished", written: "yes", restart: "acknowledged", restartNote: null },
  nextSince: 32, events: Array.from({ length: 32 }, (_, index) => ({ kind: "dataWritten", number: 3,
    address: 0x4400 + index, octets: [index], written: index + 1, of: 32 })), backupFile: "device-backups/1.1.67_fixture.json",
};
const CONNECTION_OK = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.67", skippedFramesBeforeDisconnect: 0 };
const CONNECTION_DISCONNECT = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.67", skippedFramesBeforeDisconnect: 2 };
const CONNECTION_NULL = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null };
const REFUSAL = "the project changed since the plan was prepared";

type Mode = "tcp-ok" | "refused" | "connect-failure" | "notfound" | "malformed-start" | "udp" | "malformed-status";
interface Answer { status: number; body: unknown }
interface Call { method: string; path: string; body: unknown }
type Messages = Readonly<Record<keyof typeof en, string>>;

/** Hand-written stand-ins; `KNX_DEVICE_DOWNLOAD_HTTP_CAPTURE_DIR` swaps in the Rust test's own bodies. */
function answer(name: "start-ok" | "start-refused-preconnect" | "start-connect-failure" | "status-disconnect" | "status-udp", fallback: Answer): Answer {
  const dir = process.env.KNX_DEVICE_DOWNLOAD_HTTP_CAPTURE_DIR;
  if (dir) return JSON.parse(readFileSync(join(dir, `${name}.json`), "utf8")) as Answer;
  return fallback;
}
const startTcpAnswer = (mode: Mode): Answer => {
  switch (mode) {
    case "tcp-ok": case "malformed-status":
      return answer("start-ok", { status: 200, body: { downloadId: plan.planId, connection: CONNECTION_OK } });
    case "refused":
      return answer("start-refused-preconnect", { status: 409, body: { kind: "staleBinding", error: REFUSAL } });
    case "connect-failure":
      return answer("start-connect-failure", { status: 502, body: { kind: "tcpConnectFailed", error: "connect to 192.0.2.10:3671 timed out", connection: CONNECTION_NULL } });
    case "notfound":
      return { status: 404, body: { error: "no explicit TCP download route on this server" } };
    default: // malformed-start: 200 but the connection facts contradict a success
      return { status: 200, body: { downloadId: plan.planId, connection: { ...CONNECTION_NULL, requestedTransport: "tcp" } } };
  }
};
const statusAnswer = (mode: Mode): Answer => {
  switch (mode) {
    case "tcp-ok":
      return answer("status-disconnect", { status: 200, body: { ...finished, connection: CONNECTION_DISCONNECT } });
    case "malformed-status": {
      // The status must carry the downloadId this run's start actually returned (captured starts use the server's own id).
      const started = (startTcpAnswer("malformed-status").body as { downloadId: number }).downloadId;
      return { status: 200, body: { ...finished, downloadId: started, connection: { requestedTransport: "tcp", actualTransport: null, assignedAddress: "1.1.67", skippedFramesBeforeDisconnect: -1 } } };
    }
    case "udp":
      return answer("status-udp", { status: 200, body: finished });
    default:
      return { status: 404, body: { error: "no download to a device yet" } };
  }
};

async function open(page: Page, language: "en" | "de", mode: Mode) {
  const m = language === "en" ? en : de;
  const state = { mode, requests: [] as Call[], unexpected: [] as string[] };
  let projectOpen = false;
  // Only the served app origin may be reached; its port differs per lane config.
  const origin = new URL(test.info().project.use.baseURL ?? "http://127.0.0.1:4173").origin;
  await page.route((url) => url.origin !== origin, (route) => {
    state.unexpected.push(route.request().url());
    return route.abort();
  });
  await page.route("**/api/**", async (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    const method = request.method();
    const body = method === "POST" ? request.postDataJSON() : null;
    state.requests.push({ method, path, body });
    const json = (b: unknown, status = 200) => route.fulfill({ status, contentType: "application/json", body: JSON.stringify(b) });
    if (path === "/api/auth/status") return json({ required: false, authenticated: true });
    if (path === "/api/settings" && method === "GET") return json({ schemaVersion: 1, status: "ok", settings: { uiLanguage: language } });
    if (path === "/api/project" && method === "GET") return projectOpen ? json(tree) : json({ error: "no project open" }, 400);
    if (path === "/api/project/new" && method === "POST") { projectOpen = true; return json(tree); }
    if (path === "/api/bus/discover") return json({ interfaces: [] });
    if (path === "/api/bus/activity" && method === "GET") return json({ serverIncarnation: "fixture", coverage: "partial", historyState: "disabled", sessions: [], oneShot: [], oneShotDropped: 0, busyLocks: [], untracked: [] });
    if (path === "/api/device-readiness" && method === "GET") return json({ devices: [], counts: {} });
    if (path === "/api/device-download/plan" && method === "POST") return json(plan);
    if (path === "/api/device-download/start" && method === "POST") return json({ downloadId: plan.planId });
    if (path === "/api/device-download/start/tcp" && method === "POST") { const a = startTcpAnswer(state.mode); return json(a.body, a.status); }
    if (path === "/api/device-download/status" && method === "GET") { const a = statusAnswer(state.mode); return json(a.body, a.status); }
    if (path === "/api/device-download/batch/status" && method === "GET") return json({ error: "no batch download yet" }, 404);
    if (path === "/api/device-download/report" && method === "GET") return json({ error: "no report yet" }, 404);
    if (method === "GET") return json([]);
    return json({ error: "not in this fixture" }, 404);
  });
  await page.goto("/");
  await page.getByRole("button", { name: m["toolbar.newProject"], exact: true }).first().click();
  await page.getByRole("dialog", { name: m["newProject.title"], exact: true }).getByRole("button", { name: m["newProject.create"], exact: true }).click();
  await page.getByRole("dialog", { name: m["projectWizard.done.title"], exact: true }).getByRole("button", { name: m["projectWizard.done.close"], exact: true }).click();
  const toasts = page.locator(".toast:not(.toast--leaving)").getByRole("button", { name: m["toast.dismiss"], exact: true });
  for (let round = 0; round < 20 && await toasts.count() > 0; round++) await toasts.first().click();
  await page.keyboard.press("Control+Shift+P");
  await page.getByRole("combobox").fill(m["toolbar.busMonitor"]);
  await page.getByRole("combobox").press("Enter");
  await page.getByRole("button", { name: m["deviceDownload.title"], exact: true }).click();
  return state;
}

const fill = (m: Messages, key: keyof typeof en, values: Record<string, string | number>) =>
  Object.entries(values).reduce((text, [name, value]) => text.replace(`{${name}}`, String(value)), m[key]);

async function prepare(page: Page, m: Messages) {
  const panel = page.locator(".device-download-panel");
  await panel.locator("select[data-download-device]").selectOption({ label: "1.1.67 — Fictional actuator" });
  await panel.locator("input[data-download-gateway]").fill(GATEWAY);
  await panel.getByRole("button", { name: m["deviceDownload.preparePlan"], exact: true }).click();
  const shown = panel.getByRole("region", { name: m["deviceDownload.planTitle"] });
  await shown.locator("input[data-untested-acknowledgement]").fill(plan.untestedAcknowledgement);
  return { panel, shown };
}

async function pressStart(page: Page, m: Messages) {
  await page.getByRole("button", { name: m["deviceDownload.start"].replace("{address}", "1.1.67"), exact: true }).click();
  const dialog = page.locator(".programming-consent-dialog");
  try {
    await dialog.waitFor({ state: "attached", timeout: 5000 });
    await dialog.getByRole("button", { name: m["programmingConsent.confirm"], exact: true }).click();
  } catch { /* no consent prompt for this start */ }
}

const callsTo = (state: { requests: Call[] }, path: string) => state.requests.filter((r) => r.path === path);

for (const language of ["en", "de"] as const) {
  for (const width of [1440, 400]) {
    test(`${language} ${width}: explicit TCP start goes only to /start/tcp and the connection facts follow the status poll`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "tcp-ok");
      const { panel } = await prepare(page, m);
      const transport = panel.locator('select[name="device-download-transport"]');
      await expect(transport).toHaveValue("udp");
      // A status poll may arrive meanwhile; what must not happen is any start request.
      const starts = () => state.requests.filter((r) => r.path.startsWith("/api/device-download/start")).length;
      const before = starts();
      await transport.selectOption("tcp");
      expect(starts(), "choosing TCP contacts nothing").toBe(before);

      await pressStart(page, m);
      const tcp = callsTo(state, "/api/device-download/start/tcp");
      expect(tcp).toHaveLength(1);
      expect(tcp[0].method).toBe("POST");
      const body = tcp[0].body as Record<string, unknown>;
      expect(body).toMatchObject({ planId: plan.planId, gateway: GATEWAY, confirmation: plan.confirmationPhrase, acceptUntested: plan.untestedAcknowledgement });
      expect(Object.keys((body.binding ?? {}) as object).sort()).toEqual(["projectIncarnation", "revision", "serverIncarnation"]);
      expect(callsTo(state, "/api/device-download/start"), "no UDP start").toHaveLength(0);

      // The facts are read back from whatever this run's server actually answered (hand-written or captured).
      const served = statusAnswer("tcp-ok").body as { connection: { actualTransport: string; assignedAddress: string; skippedFramesBeforeDisconnect: number } };
      const facts = panel.locator(".device-download-connection");
      await expect(facts).toBeVisible();
      await expect(facts).toContainText(/tcp/i);
      await expect(facts).toContainText(served.connection.assignedAddress);
      await expect(facts).toContainText(fill(m, "deviceDownload.actualConnection", {
        transport: served.connection.actualTransport.toUpperCase(),
        address: served.connection.assignedAddress,
        skipped: served.connection.skippedFramesBeforeDisconnect,
      }));
      expect(state.unexpected, "no unexpected external requests").toEqual([]);
    });

    test(`${language} ${width}: a pre-connect TCP refusal keeps the plan and reverts the transport`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "refused");
      const { panel, shown } = await prepare(page, m);
      const refusalError = ((startTcpAnswer("refused").body as { error?: string }).error) ?? REFUSAL;
      const transport = panel.locator('select[name="device-download-transport"]');
      await transport.selectOption("tcp");
      await pressStart(page, m);

      const alert = panel.getByRole("alert");
      await expect(alert).toContainText(refusalError);
      await expect(shown.getByRole("button", { name: m["deviceDownload.start"].replace("{address}", "1.1.67"), exact: true })).toBeVisible();
      await expect(panel.locator(".device-download-connection")).toHaveCount(0);
      await expect(transport).toHaveValue("udp");
      expect(callsTo(state, "/api/device-download/start")).toHaveLength(0);
      expect(callsTo(state, "/api/device-download/start/tcp")).toHaveLength(1);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: a TCP connect failure reports that no connection opened`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "connect-failure");
      const { panel } = await prepare(page, m);
      await panel.locator('select[name="device-download-transport"]').selectOption("tcp");
      await pressStart(page, m);

      await expect(panel.getByRole("alert")).toBeVisible();
      await expect(panel.locator(".device-download-connection")).toContainText(m["deviceDownload.connectionUnavailable"]);
      expect(callsTo(state, "/api/device-download/start")).toHaveLength(0);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: missing route and malformed metadata each get their own alert, never a UDP start`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "notfound");
      const { panel } = await prepare(page, m);
      await panel.locator('select[name="device-download-transport"]').selectOption("tcp");
      await pressStart(page, m);
      await expect(panel.getByRole("alert")).toContainText(m["deviceDownload.tcpUnsupported"]);

      state.mode = "malformed-start";
      await panel.locator('select[name="device-download-transport"]').selectOption("tcp");
      await pressStart(page, m);
      await expect(panel.getByRole("alert")).toContainText(m["deviceDownload.tcpMetadata"]);
      expect(callsTo(state, "/api/device-download/start/tcp")).toHaveLength(2);
      expect(callsTo(state, "/api/device-download/start")).toHaveLength(0);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: UDP stays the default start without a binding, and a legacy status shows no facts`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "udp");
      const { panel } = await prepare(page, m);
      const transport = panel.locator('select[name="device-download-transport"]');
      await expect(transport).toHaveValue("udp");
      await pressStart(page, m);

      const udp = callsTo(state, "/api/device-download/start");
      expect(udp).toHaveLength(1);
      const body = udp[0].body as Record<string, unknown>;
      expect(body).toMatchObject({ planId: plan.planId, gateway: GATEWAY, confirmation: plan.confirmationPhrase });
      expect(body).not.toHaveProperty("binding");
      expect(callsTo(state, "/api/device-download/start/tcp")).toHaveLength(0);
      await expect(panel.locator(".device-download-connection")).toHaveCount(0);
      await expect(panel.getByRole("alert")).toHaveCount(0);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: a malformed connection sample in the status is called out as invalid`, async ({ page }) => {
      const m = language === "en" ? en : de;
      await page.setViewportSize({ width, height: 900 });
      const state = await open(page, language, "malformed-status");
      const { panel } = await prepare(page, m);
      await panel.locator('select[name="device-download-transport"]').selectOption("tcp");
      await pressStart(page, m);

      await expect(panel.getByRole("alert")).toContainText(m["deviceDownload.connectionInvalid"]);
      expect(callsTo(state, "/api/device-download/start")).toHaveLength(0);
      expect(state.unexpected).toEqual([]);
    });
  }
}
