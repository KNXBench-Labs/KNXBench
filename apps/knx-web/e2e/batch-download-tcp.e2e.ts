/** Explicit-TCP batch download lane: strict route only, binding, per-device connection facts. */
// Every `/api/**` request is answered here; anything not listed is recorded as
// unexpected and fails the case, so no bus route can reach a server. Modeled on
// `batch-download.e2e.ts` (review flow) and `device-download-tcp.e2e.ts` (strict TCP).
import { openExplorerBranches, openNavigationSections } from "./disclosure-fixture";
import { expect, test, type Page } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import type { DeviceNode } from "../src/bindings/DeviceNode";
import type { PendingProgramming } from "../src/bindings/PendingProgramming";
import { messages as en } from "../src/messages/en";
import { messages as de } from "../src/messages/de";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { fulfillNoProjectOpen } from "./server-project-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";

const VERSION = "0.1.0-alpha.20";
const GATEWAY = "192.0.2.10:3671";
const pending = (address: boolean, application: boolean, parameters: boolean, groupAddresses: boolean): PendingProgramming =>
  ({ address, application, parameters, group_addresses: groupAddresses });

function nodes(): DeviceNode[] {
  return [
    { id: 1, name: "Dimmer kitchen", address: "1.1.2", description: null, com_object_count: 0, pending_programming: pending(false, true, false, false) },
    { id: 2, name: "Blind living room", address: "1.1.3", description: null, com_object_count: 0, pending_programming: pending(false, false, true, false) },
    { id: 3, name: "Sensor hall", address: "1.1.4", description: null, com_object_count: 0, pending_programming: pending(true, true, true, true) },
  ];
}
function fixtureTree(): ProjectTree {
  return { schema_version: 11, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
    group_address_style: "ThreeLevel", server_incarnation: "batch-tcp-browser", project_incarnation: 3, snapshot_revision: 1,
    installations: [{ id: 1, name: "House", topology: [{ id: 1, name: "Area", address: 1,
      lines: [{ id: 2, name: "Ground floor", address: 1, devices: nodes() }] }], unassigned: [],
      buildings: [], group_ranges: [], group_addresses: [] }] };
}

const REVIEW = { batchId: 40, devices: [
  { deviceId: 1, address: "1.1.2", name: "Dimmer kitchen", status: "inBatch", planId: 41, programId: "M-00FA_A-1", scope: "complete",
    steps: 12, dataOctets: 40, support: "verified", inferences: [], warnings: [],
    confirmationPhrase: "I confirm download to 1.1.2", untestedAcknowledgement: null },
  { deviceId: 2, address: "1.1.3", name: "Blind living room", status: "inBatch", planId: 42, programId: "M-00FA_A-2", scope: "parameters",
    steps: 8, dataOctets: 4, support: "untested", inferences: [], warnings: [],
    confirmationPhrase: "I confirm download to 1.1.3", untestedAcknowledgement: "I accept an untested download to 1.1.3" },
  { deviceId: 3, address: "1.1.4", name: "Sensor hall", status: "notInBatch", reason: { code: "addressPending" } },
] };
const ROWS = REVIEW.devices.map(({ deviceId, address, name }) => ({ deviceId, address, name }));
const CONNECTION = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.2", skippedFramesBeforeDisconnect: 2 };
const CONNECTION_NULL = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null };
const REFUSAL = "the project changed since the batch plan was prepared";

type Mode = "tcp-ok" | "null-facts" | "refused" | "notfound" | "udp";

async function intercept(page: Page, language: "en" | "de", mode: Mode) {
  const state = { mode, unexpected: [] as string[], plans: 0, starts: [] as unknown[], tcpStarts: [] as unknown[], started: false };
  let projectOpen = false;
  await page.route("**/api/**", (route) => {
    const url = new URL(route.request().url()); const path = url.pathname; const method = route.request().method();
    let body: unknown; let status = 200;
    if (path === "/api/auth/status" && method === "GET") body = { required: false, authenticated: true };
    else if (path === "/api/settings" && method === "GET") body = { schemaVersion: 1, status: "ok",
      settings: { uiLanguage: language, theme: "porcelain", programmingConsent: { stage: "alpha", version: VERSION } } };
    else if (path === "/api/version" && method === "GET") body = { version: VERSION };
    else if (path === "/api/project" && method === "GET") { if (!projectOpen) return fulfillNoProjectOpen(route); body = fixtureTree(); }
    else if (path === "/api/project/new" && method === "POST") { projectOpen = true; body = fixtureTree(); }
    else if (path === "/api/project/load-progress" && method === "GET") body = null;
    else if (path === "/api/project/status-metrics" && method === "GET") body = statusMetricsFixtureBody(fixtureTree());
    else if (path === "/api/bus/discover" && method === "POST") body = { interfaces: [] };
    else if (path === "/api/product-languages" && method === "GET") body = [];
    else if (path === "/api/legacy-password" && method === "GET") body = { available: true, remembered: false, problem: null };
    else if (["/api/device-download/status", "/api/device-address/status"].includes(path) && method === "GET") { status = 404; body = { error: "no operation in this fixture" }; }
    else if (path === "/api/device-system2/status" && method === "GET") body = null;
    else if (path === "/api/bus/monitor/telegrams" && method === "GET") { status = 404; body = { error: "no monitor session is active" }; }
    else if (path === "/api/bus/activity" && method === "GET") body = { serverIncarnation: "batch-tcp-browser", coverage: "partial", historyState: "disabled", sessions: [], oneShot: [], oneShotDropped: 0, busyLocks: [], untracked: [] };
    else if (path === "/api/device-readiness" && method === "GET") body = { devices: [], counts: {} };
    else if (path === "/api/device-download/batch/plan" && method === "POST") { state.plans += 1; body = REVIEW; }
    else if (path === "/api/device-download/batch/start" && method === "POST") {
      state.starts.push(route.request().postDataJSON()); state.started = true; body = { batchId: 40 };
    } else if (path === "/api/device-download/batch/start/tcp" && method === "POST") {
      state.tcpStarts.push(route.request().postDataJSON());
      if (state.mode === "refused") { status = 409; body = { error: REFUSAL }; }
      else if (state.mode === "notfound") { status = 404; body = { error: "no explicit TCP batch route on this server" }; }
      else { state.started = true; body = { batchId: 40, transport: "tcp" }; }
    } else if (path === "/api/device-download/batch/status" && method === "GET") {
      if (!state.started) { status = 404; body = { error: "no batch download yet" }; }
      else if (state.mode === "tcp-ok" || state.mode === "null-facts") {
        const connection = state.mode === "tcp-ok" ? CONNECTION : CONNECTION_NULL;
        body = { batchId: 40, state: "running", transport: "tcp", stopRequested: false, devices: [
          { ...ROWS[0], state: "running", downloadId: 41, connection },
          { ...ROWS[1], state: "waiting", downloadId: 42 },
          { ...ROWS[2], state: "notInBatch", reason: { code: "addressPending" } },
        ] };
      } else {
        body = { batchId: 40, state: "running", transport: "udp", stopRequested: false, devices: [
          { ...ROWS[0], state: "running", downloadId: 41 },
          { ...ROWS[1], state: "waiting", downloadId: 42 },
          { ...ROWS[2], state: "notInBatch", reason: { code: "addressPending" } },
        ] };
      }
    } else if (achievementsFixtureAnswer(method, path) !== undefined) body = achievementsFixtureAnswer(method, path);
    else if (busActivityFixtureAnswer(method, path) !== undefined) body = busActivityFixtureAnswer(method, path);
    else { state.unexpected.push(`${method} ${path}`); status = 404; body = { error: "strict TCP batch fixture only" }; }
    return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
  });
  return state;
}

async function openProject(page: Page, language: "en" | "de") {
  const m = language === "en" ? en : de;
  await page.goto("/");
  await page.getByRole("button", { name: m["toolbar.newProject"], exact: true }).first().click();
  await page.getByRole("dialog", { name: m["newProject.title"], exact: true }).getByRole("button", { name: m["newProject.create"], exact: true }).click();
  await page.getByRole("dialog", { name: m["projectWizard.done.title"], exact: true }).getByRole("button", { name: m["projectWizard.done.close"], exact: true }).click();
  await openNavigationSections(page);
  await openExplorerBranches(page);
}

const fill = (m: Messages, key: keyof typeof en, values: Record<string, string | number>) =>
  Object.entries(values).reduce((text, [name, value]) => text.replace(`{${name}}`, String(value)), m[key]);
type Messages = Readonly<Record<keyof typeof en, string>>;

async function openReview(page: Page, m: Messages, state: { plans: number }) {
  const all = page.locator(".pending-programming-panel [data-pending-download-all]");
  await all.scrollIntoViewIfNeeded();
  await all.click();
  const review = page.locator("[data-batch-review]");
  await expect(review).toBeVisible();
  expect(state.plans).toBe(1);
  await page.locator("input[data-download-gateway]").fill(GATEWAY);
  await review.locator("[data-batch-device='1.1.3'] [data-batch-ack]").fill("I accept an untested download to 1.1.3");
  await expect(review.locator("[data-batch-start]")).toBeEnabled();
  return review;
}

async function startBatch(page: Page, m: Messages, review: ReturnType<Page["locator"]>) {
  await review.locator("[data-batch-start]").click();
  const dialog = page.locator(".programming-consent-dialog");
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: m["programmingConsent.batch.confirm.other"].replace("{count}", "2"), exact: true }).click();
}

for (const language of ["en", "de"] as const) {
  const m = language === "en" ? en : de;
  for (const width of [1440, 400]) {
    test(`${language} ${width}: explicit TCP batch start goes only to /batch/start/tcp with the binding, facts per device`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const errors: string[] = []; page.on("pageerror", (error) => errors.push(error.message));
      const state = await intercept(page, language, "tcp-ok"); await openProject(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      const review = await openReview(page, m, state);
      const transport = review.locator('select[name="device-download-batch-transport"]');
      await expect(transport).toHaveValue("udp");
      // Choosing TCP is a local decision: no start request of any kind.
      expect(state.starts.length + state.tcpStarts.length).toBe(0);
      await transport.selectOption("tcp");
      expect(state.plans).toBe(1);
      expect(state.starts.length + state.tcpStarts.length).toBe(0);

      await startBatch(page, m, review);
      expect(state.tcpStarts).toEqual([{ batchId: 40, gateway: GATEWAY,
        binding: { serverIncarnation: "batch-tcp-browser", projectIncarnation: 3, revision: 1 },
        devices: [
          { address: "1.1.2", confirmation: "I confirm download to 1.1.2" },
          { address: "1.1.3", confirmation: "I confirm download to 1.1.3", acceptUntested: "I accept an untested download to 1.1.3" },
        ] }]);
      expect(state.starts, "no legacy UDP batch start").toEqual([]);

      const run = page.locator("[data-batch-run]");
      await expect(run).toHaveAttribute("data-batch-transport", "tcp");
      const facts = run.locator("[data-batch-device='1.1.2'] [data-batch-connection]");
      await expect(facts).toContainText(fill(m, "deviceDownload.actualConnection", {
        transport: "TCP", address: "1.1.2", skipped: 2 }));
      // A row that never launched carries no connection line.
      await expect(run.locator("[data-batch-device='1.1.3'] [data-batch-connection]")).toHaveCount(0);
      expect(errors).toEqual([]);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: an all-null connection sample reads as unavailable, a missing one is hidden`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const state = await intercept(page, language, "null-facts"); await openProject(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      const review = await openReview(page, m, state);
      await review.locator('select[name="device-download-batch-transport"]').selectOption("tcp");
      await startBatch(page, m, review);
      const run = page.locator("[data-batch-run]");
      await expect(run).toHaveAttribute("data-batch-transport", "tcp");
      await expect(run.locator("[data-batch-device='1.1.2'] [data-batch-connection]"))
        .toHaveText(m["deviceDownload.connectionUnavailable"]);
      await expect(run.locator("[data-batch-device='1.1.3'] [data-batch-connection]")).toHaveCount(0);
      expect(state.starts).toEqual([]);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: a pre-connect TCP refusal keeps the review, shows the server detail, never falls back to UDP`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const state = await intercept(page, language, "refused"); await openProject(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      const review = await openReview(page, m, state);
      const transport = review.locator('select[name="device-download-batch-transport"]');
      await transport.selectOption("tcp");
      await startBatch(page, m, review);
      await expect(page.locator("[data-batch-error]")).toHaveText(REFUSAL);
      // The reviewed plan stays; the transport returned to the UDP default.
      await expect(review).toBeVisible();
      await expect(transport).toHaveValue("udp");
      expect(state.tcpStarts).toHaveLength(1);
      expect(state.starts, "no UDP fallback").toEqual([]);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: a missing strict route maps to tcpUnsupported, never a UDP start`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const state = await intercept(page, language, "notfound"); await openProject(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      const review = await openReview(page, m, state);
      await review.locator('select[name="device-download-batch-transport"]').selectOption("tcp");
      await startBatch(page, m, review);
      await expect(page.locator("[data-batch-error]")).toHaveText(m["deviceDownload.tcpUnsupported"]);
      await expect(review).toBeVisible();
      expect(state.tcpStarts).toHaveLength(1);
      expect(state.starts).toEqual([]);
      expect(state.unexpected).toEqual([]);
    });

    test(`${language} ${width}: UDP stays the default batch start without a binding, no connection facts`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const state = await intercept(page, language, "udp"); await openProject(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      const review = await openReview(page, m, state);
      const transport = review.locator('select[name="device-download-batch-transport"]');
      await expect(transport).toHaveValue("udp");
      await startBatch(page, m, review);
      expect(state.starts).toEqual([{ batchId: 40, gateway: GATEWAY, devices: [
        { address: "1.1.2", confirmation: "I confirm download to 1.1.2" },
        { address: "1.1.3", confirmation: "I confirm download to 1.1.3", acceptUntested: "I accept an untested download to 1.1.3" },
      ] }]);
      expect((state.starts[0] as Record<string, unknown>)).not.toHaveProperty("binding");
      expect(state.tcpStarts).toEqual([]);
      const run = page.locator("[data-batch-run]");
      await expect(run).toHaveAttribute("data-batch-transport", "udp");
      await expect(run.locator("[data-batch-connection]")).toHaveCount(0);
      expect(state.unexpected).toEqual([]);
    });
  }
}
