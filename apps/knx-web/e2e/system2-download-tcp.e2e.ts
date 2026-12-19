/** Explicit-TCP System-2 lane: strict TCP routes, binding and connection facts. */
// Every `/api/**` request is answered here; anything not listed is recorded as
// unexpected and fails the case, so no bus route can reach a server. Modeled on
// `system2-download.e2e.ts` (System-2 review flow) and `batch-download-tcp.e2e.ts`
// (strict TCP lane shape).
import { expect, test, type Page } from "@playwright/test";
import { messages as de } from "../src/messages/de";
import { dismissToasts, openProject } from "./communication-fixture";
import { preview, status, tcpStatus, tcpConnection, tcpConnectionUnopened, FIXTURE_INCARNATION } from "../src/system2DownloadTestFixtures";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import type { System2Status } from "../src/system2DownloadApi";
import { messages as en } from "../src/messages/en";
import { answerBundleRoute, bundleLog } from "./report-problem-fixture";

const GATEWAY = "192.0.2.1:3671";
const BINDING = { serverIncarnation: FIXTURE_INCARNATION, projectIncarnation: 1, revision: 1 };
const REFUSAL = "the project changed since this review; prepare again";
// The tree's snapshot must match the binding the panel sends; the preview's own
// binding must match the tree's incarnation or the panel refuses it locally.
const tree: ProjectTree = { schema_version: 1, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
  group_address_style: "ThreeLevel", server_incarnation: FIXTURE_INCARNATION, project_incarnation: BINDING.projectIncarnation, snapshot_revision: BINDING.revision,
  installations: [{ id: 1, name: "Installation", buildings: [], unassigned: [], group_addresses: [], group_ranges: [], topology: [{ id: 2, name: "Area", address: 1, lines: [{ id: 3, name: "Line", address: 1, devices: [{ id: 10, name: "Configured button", address: "1.1.67", description: null, com_object_count: 0 }] }] }] }] };

type Mode = "tcp-ok" | "null-facts" | "refused" | "notfound" | "udp";

async function intercept(page: Page, language: "en" | "de", mode: Mode) {
  const unexpected: string[] = [];
  const state = { projectOpen: false, starts: [] as unknown[], tcpStarts: [] as unknown[], tcpRecovers: [] as unknown[], recovers: [] as unknown[], started: false, recoverable: false, udpStatus: false, bundle: bundleLog() };
  await page.route("**/api/**", async (route) => {
    if (await answerBundleRoute(route, state.bundle)) return;
    const request = route.request(); const path = new URL(request.url()).pathname; const method = request.method();
    const json = (body: unknown, code = 200) => route.fulfill({ status: code, contentType: "application/json", body: JSON.stringify(body) });
    if (path === "/api/auth/status") return json({ required: false, authenticated: true });
    if (path === "/api/settings" && method === "GET") return json({ schemaVersion: 1, conditionalPatchVersion: 1, status: "ok", settings: { uiLanguage: language, theme: "porcelain", onboardingGuide: { seenStage: "alpha", version: "0.1.0-alpha.20" } } });
    if (path === "/api/version") return json({ version: "0.1.0-alpha.20" });
    if (path === "/api/project" && method === "GET") return state.projectOpen ? json(tree) : json({ error: "no project open" }, 400);
    if (path === "/api/project/new" && method === "POST") { state.projectOpen = true; return json(tree); }
    if (path === "/api/bus/discover") return json({ interfaces: [] });
    if (path === "/api/bus/activity") return json({ serverIncarnation: FIXTURE_INCARNATION, coverage: "partial", historyState: "disabled", sessions: [], oneShot: [], oneShotDropped: 0, busyLocks: [], untracked: [] });
    if (path === "/api/device-readiness") return json({ devices: [], counts: {} });
    if (path === "/api/device-download/status") return json({ error: "no ordinary download" }, 404);
    if (path === "/api/device-download/batch/status") return json({ error: "no batch download yet" }, 404);
    if (path === "/api/product-languages" && method === "GET") return json([]);
    if (method === "GET" && ["/api/achievements", "/api/project/status-metrics", "/api/bus/monitor/telegrams"].includes(path)) return json({ error: "Not available in this isolated fixture" }, 404);
    if (path === "/api/device-system2/status" && method === "GET") {
      if (!state.started) return json(null);
      const base: System2Status = mode === "tcp-ok" ? tcpStatus : mode === "null-facts"
        ? { ...tcpStatus, connection: tcpConnectionUnopened } : { ...status, connection: null };
      if (state.udpStatus) return json({ ...status, state: "failed", connection: null });
      if (state.recoverable) return json({ ...base, state: "interrupted", backupAvailable: true, mutationMayHaveStarted: true,
        recoveryPhrase: "Recover original actual state", downloadPhrase: preview.downloadPhrase, releasePhrase: preview.releasePhrase });
      return json({ ...base, state: "running" });
    }
    if (path === "/api/device-system2/report" && method === "GET") return json({ error: "no report in this fixture" }, 404);
    if (path.startsWith("/api/device-system2/") && method === "POST") {
      if (path === "/api/device-system2/prepare") return json(preview);
      if (path === "/api/device-system2/start") { state.starts.push(request.postDataJSON()); state.started = true; return json({ ...status, connection: null }); }
      if (path === "/api/device-system2/start/tcp") {
        state.tcpStarts.push(request.postDataJSON());
        if (mode === "refused") return json({ error: REFUSAL, kind: "system2ContextChanged" }, 409);
        if (mode === "notfound") return json({ error: "no explicit TCP route on this server" }, 404);
        state.started = true;
        return json(mode === "null-facts" ? { ...tcpStatus, connection: tcpConnectionUnopened } : tcpStatus);
      }
      if (path === "/api/device-system2/recover") { state.recovers.push(request.postDataJSON()); state.started = true; return json({ ...status, state: "restored", connection: null }); }
      if (path === "/api/device-system2/recover/tcp") {
        state.tcpRecovers.push(request.postDataJSON());
        if (mode === "refused") return json({ error: REFUSAL, kind: "system2ContextChanged", connection: tcpConnectionUnopened }, 409);
        state.started = true; state.recoverable = false;
        return json({ ...tcpStatus, state: "restoring", recoveryPhrase: null, downloadPhrase: null, releasePhrase: null });
      }
      if (path === "/api/device-system2/cancel") return json({ ...status, state: "cancelled", connection: null });
    }
    if (method === "GET" && ["/api/recent-projects", "/api/catalog", "/api/manufacturers", "/api/product-databases", "/api/notes", "/api/library", "/api/project/sources"].includes(path)) return json([]);
    unexpected.push(`${method} ${path}`); return json({ error: "strict TCP System-2 fixture only" }, 404);
  });
  return { state, unexpected };
}

async function openSystem2(page: Page, language: "en" | "de") {
  const m: Record<keyof typeof en, string> = language === "en" ? en : de;
  await openProject(page, language); await dismissToasts(page, language);
  await page.keyboard.press("Control+Shift+P");
  await page.getByRole("combobox").fill(m["toolbar.busMonitor"]);
  await page.getByRole("combobox").press("Enter");
  await page.getByRole("button", { name: m["deviceDownload.title"], exact: true }).click();
  await page.locator("[data-download-device]").selectOption("10");
  await page.locator("[data-download-gateway]").fill(GATEWAY);
  await page.locator("[data-download-mode]").selectOption("system2");
}

async function prepareAndFill(page: Page) {
  await page.locator("[data-system2-prepare]").click();
  const shown = page.locator("[data-system2-preview]"); await expect(shown).toContainText(preview.configurationSha256);
  await page.locator("[data-system2-track]").selectOption("knxbenchBestEffort");
  for (const [key, phrase] of Object.entries({ confirmation: preview.confirmationPhrase, hypothesisConfirmation: preview.hypothesisPhrase, downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await page.locator(`[data-system2-phrase='${key}']`).fill(phrase);
  await expect(page.locator("[data-system2-start]")).toBeEnabled();
}

async function confirmStart(page: Page, m: Record<keyof typeof en, string>) {
  await page.locator("[data-system2-start]").click();
  const consent = page.locator(".programming-consent-dialog"); await expect(consent).toBeVisible();
  await consent.getByRole("button", { name: m["programmingConsent.confirm"], exact: true }).click();
}

const START_BODY = { preparationId: preview.preparationId, gateway: GATEWAY, confirmation: preview.confirmationPhrase,
  hypothesisConfirmation: preview.hypothesisPhrase, downloadConfirmation: preview.downloadPhrase,
  releaseConfirmation: preview.releasePhrase, recoveryTrack: "knxbenchBestEffort" };

for (const language of ["en", "de"] as const) {
  const m = language === "en" ? en : de;
  for (const width of [1440, 400]) {
    test(`${language} ${width}: explicit TCP System-2 start goes only to /start/tcp with the binding and shows the connection facts`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const errors: string[] = []; page.on("pageerror", (error) => errors.push(error.message));
      const { state, unexpected } = await intercept(page, language, "tcp-ok");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      const transport = page.locator("[data-system2-transport]");
      await expect(transport).toHaveValue("udp");
      // Choosing TCP is a local decision: no start request of any kind.
      expect(state.starts.length + state.tcpStarts.length).toBe(0);
      await transport.selectOption("tcp");
      expect(state.starts.length + state.tcpStarts.length).toBe(0);

      await confirmStart(page, m);
      await expect.poll(() => state.tcpStarts).toEqual([{ ...START_BODY, binding: BINDING }]);
      expect(state.starts, "no legacy UDP start").toEqual([]);

      const facts = page.locator("[data-system2-connection]");
      await expect(facts).toContainText(m["system2.actualConnection"]
        .replace("{transport}", "TCP").replace("{address}", tcpConnection.assignedAddress).replace("{skipped}", String(tcpConnection.skippedFramesBeforeDisconnect)));
      expect(errors).toEqual([]); expect(unexpected).toEqual([]);
    });

    test(`${language} ${width}: an all-null connection sample reads as unavailable, a UDP run shows no facts`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const { state, unexpected } = await intercept(page, language, "null-facts");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      await page.locator("[data-system2-transport]").selectOption("tcp");
      await confirmStart(page, m);
      await expect(page.locator("[data-system2-connection]")).toHaveText(m["system2.connectionUnavailable"]);
      expect(state.starts).toEqual([]); expect(state.tcpStarts).toHaveLength(1);
      // A later UDP-run status carries connection null: the line disappears.
      state.udpStatus = true;
      await page.locator("[data-system2-refresh]").click();
      await expect(page.locator("[data-system2-connection]")).toHaveCount(0);
      expect(state.starts).toEqual([]);
      expect(unexpected).toEqual([]);
    });

    test(`${language} ${width}: a pre-connect TCP refusal keeps the review, shows the server detail, never falls back to UDP`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const { state, unexpected } = await intercept(page, language, "refused");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      const transport = page.locator("[data-system2-transport]");
      await transport.selectOption("tcp");
      await confirmStart(page, m);
      await expect(page.locator("[data-system2-tcp-error]")).toHaveText(REFUSAL);
      await expect(page.locator("[data-system2-unknown]")).toBeVisible();
      // The start was refused, so the local preview was already consumed before sending;
      // what stays is the unknown-outcome notice, and no legacy UDP start was sent.
      expect(state.tcpStarts).toHaveLength(1);
      expect(state.starts, "no UDP fallback").toEqual([]);
      expect(unexpected).toEqual([]);
    });

    test(`${language} ${width}: a missing strict route maps to tcpUnsupported, never a UDP start`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const { state, unexpected } = await intercept(page, language, "notfound");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      await page.locator("[data-system2-transport]").selectOption("tcp");
      await confirmStart(page, m);
      await expect(page.locator("[data-system2-tcp-error]")).toHaveText(m["system2.tcpUnsupported"]);
      expect(state.tcpStarts).toHaveLength(1);
      expect(state.starts).toEqual([]);
      expect(unexpected).toEqual([]);
    });

    test(`${language} ${width}: UDP stays the default start without the TCP choice, no binding sent, no connection facts`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const { state, unexpected } = await intercept(page, language, "udp");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      await expect(page.locator("[data-system2-transport]")).toHaveValue("udp");
      await confirmStart(page, m);
      await expect.poll(() => state.starts).toEqual([START_BODY]);
      expect((state.starts[0] as Record<string, unknown>)).not.toHaveProperty("binding");
      expect(state.tcpStarts).toEqual([]);
      await expect(page.locator("[data-system2-connection]")).toHaveCount(0);
      expect(unexpected).toEqual([]);
    });

    test(`${language} ${width}: explicit TCP recovery goes only to /recover/tcp with the binding, never to UDP /recover`, async ({ page }) => {
      await page.setViewportSize({ width, height: 1000 });
      const { state, unexpected } = await intercept(page, language, "tcp-ok");
      await openSystem2(page, language);
      await page.addStyleTag({ content: ".toast-stack { display: none !important; }" });
      await prepareAndFill(page);
      await page.locator("[data-system2-transport]").selectOption("tcp");
      await confirmStart(page, m);
      await expect(page.locator("[data-system2-connection]")).toBeVisible();
      state.recoverable = true;
      await page.locator("[data-system2-refresh]").click();
      const recoveryTransport = page.locator("[data-system2-recovery-transport]");
      await expect(recoveryTransport).toHaveValue("udp");
      for (const [key, phrase] of Object.entries({ recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await page.locator(`[data-system2-recovery='${key}']`).fill(phrase);
      await recoveryTransport.selectOption("tcp");
      expect(state.tcpRecovers.length + state.recovers.length).toBe(0);
      await page.locator("[data-system2-recover]").click();
      const consent = page.locator(".programming-consent-dialog"); await expect(consent).toBeVisible();
      await consent.getByRole("button", { name: m["programmingConsent.confirm"], exact: true }).click();
      await expect.poll(() => state.tcpRecovers.length).toBe(1);
      expect(state.tcpRecovers).toEqual([{ operationId: tcpStatus.operationId, gateway: GATEWAY, recoveryConfirmation: "Recover original actual state",
        downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase, binding: BINDING }]);
      expect(state.recovers, "no legacy UDP recover").toEqual([]);
      await expect(page.locator("[data-system2-connection]")).toBeVisible();
      expect(unexpected).toEqual([]);
    });
  }
}
