/** WP-51.4l: keyboard-only focus, Escape and narrow-viewport acceptance of the name wizard. */
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import { messages as en } from "../src/messages/en";
import { messages as de } from "../src/messages/de";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";
import { proposal, scanBody } from "../src/features/missingNames/missingNames.test-fixtures";

type Language = "en" | "de";
const catalogues = { en, de } as const;
const PROPOSED = "Fictional switch actuator";
const TYPED = "Fictional dimmer";

function makeTree(): ProjectTree {
  const device = (id: number) => ({ id, name: "   ", address: `1.1.${id}`, description: null, com_object_count: 0 });
  return {
    schema_version: 13, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
    group_address_style: "ThreeLevel", server_incarnation: "srv", project_incarnation: 3, snapshot_revision: 7,
    installations: [{ id: 1, name: "Fictional flat", unassigned: [], buildings: [], group_ranges: [],
      topology: [{ id: 2, name: "Fictional area", address: 1, lines: [{ id: 3, name: "Fictional line", address: 1,
        devices: [device(7), device(8)] }] }],
      group_addresses: [] }],
  };
}

async function fixture(page: Page, options: { language: Language; width: number }) {
  const unexpected: string[] = [];
  const calls: string[] = [];
  const previewBodies: string[] = [];
  const tree = makeTree();
  const appOrigin = new URL(String(test.info().project.use.baseURL)).origin;
  page.on("request", request => { if (new URL(request.url()).origin !== appOrigin) unexpected.push(request.url()); });
  await page.setViewportSize({ width: options.width, height: 900 });
  await page.route("**/api/**", route => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    const method = request.method();
    const ok = (body: unknown) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
    const achievements = achievementsFixtureAnswer(method, path);
    if (achievements !== undefined) return ok(achievements);
    const busActivity = busActivityFixtureAnswer(method, path);
    if (busActivity !== undefined) return ok(busActivity);
    if (path === "/api/auth/status") return ok({ required: false, authenticated: true });
    if (path === "/api/settings" && method === "GET") return ok({ conditionalPatchVersion: 1, schemaVersion: 1, status: "ok", settings: {
      uiLanguage: options.language, theme: "porcelain", motionLevel: "off", releaseChecksEnabled: false,
      onboardingGuide: { seenStage: "alpha", version: "0.1.0-alpha.9" } } });
    if (path === "/api/settings" && method === "PUT") return ok({ conditionalPatchVersion: 1, schemaVersion: 1, status: "ok", settings: request.postDataJSON().settings });
    if (path === "/api/version") return ok({ version: "0.1.0-alpha.9+missing-names-keyboard" });
    if (path === "/api/project" && method === "GET") return ok(tree);
    if (path === "/api/project/load-progress") return ok(null);
    if (path === "/api/project/status-metrics" && method === "GET") return ok(statusMetricsFixtureBody(tree));
    if (path === "/api/device-system2/status" && method === "GET") return ok(null);
    if (path === "/api/devices" && method === "GET") return ok({ schemaVersion: 1, serverIncarnation: "srv", snapshotRevision: 7, devices: [] });
    if (path === "/api/log") return ok([]);
    if (path === "/api/bus/discover" && method === "POST") return ok({ interfaces: [] });
    if (["/api/product-languages", "/api/catalog/manufacturers", "/api/catalog/items"].includes(path)) return ok([]);
    if (["/api/device-download/status", "/api/device-download/batch/status", "/api/device-address/status"].includes(path)) {
      return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"no fixture operation"}' });
    }
    if (path === "/api/missing-names/scan") {
      return ok(scanBody([
        proposal("device", 7, PROPOSED, { context: { individual_address: "1.1.7" } }),
        proposal("device", 8, null, { context: { individual_address: "1.1.8" } }),
      ], { persistence: "native-working-history" }));
    }
    if (path === "/api/missing-names/preview") {
      calls.push(path);
      previewBodies.push(request.postData() ?? "");
      return ok({ token: "tok", expiresInSeconds: 120, persistence: "native-working-history", readOnly: false,
        preview: { rows: (request.postDataJSON().entries as { target: unknown; name: string }[]).map(entry => ({
          target: entry.target, kind: "device", before: "   ", after: entry.name })), changed: 1, warnings: [] } });
    }
    if (path === "/api/missing-names/cancel") { calls.push(path); return ok({}); }
    if (path === "/api/missing-names/apply") {
      calls.push(path);
      return ok({ changed: true, nativeGeneration: 2, snapshotRevision: 8, persistence: "native-working-history" });
    }
    unexpected.push(`${method} ${path}`);
    return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"strict missing-names fixture"}' });
  });
  await page.goto("/?view=editor");
  return { unexpected, calls, previewBodies };
}

/** Opens the wizard with the keyboard only: the command palette, a typed query and Enter. */
async function openWithKeyboard(page: Page, language: Language) {
  const t = catalogues[language];
  await expect(page.locator(".project-explorer")).toBeAttached();
  await page.keyboard.press("Control+Shift+P");
  const input = page.getByRole("combobox");
  await expect(input).toBeFocused();
  await input.fill(t["missingNames.palette"]);
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog", { name: t["missingNames.title"] });
  await expect(dialog).toBeVisible();
  await expect(dialog.locator("[data-missing-entry]")).toHaveCount(2);
  return dialog;
}

const insideDialog = (dialog: Locator) => dialog.evaluate(node => node.contains(document.activeElement));

/** Presses Tab (or Shift+Tab) until the target has focus; every stop must stay inside the dialog. */
async function tabTo(page: Page, dialog: Locator, target: Locator, options: { back?: boolean; limit?: number } = {}) {
  const limit = options.limit ?? 40;
  for (let step = 0; step <= limit; step++) {
    if (await target.evaluate(node => node === document.activeElement)) return;
    await page.keyboard.press(options.back ? "Shift+Tab" : "Tab");
    expect(await insideDialog(dialog)).toBe(true);
  }
  throw new Error(`keyboard never reached the target within ${limit} Tab presses`);
}

/**
 * The palette that opened the wizard is gone, so focus returns to the surviving Commands button (not the
 * body, where Chromium's next Tab would leave the page), and one Tab must reach a real page control (the
 * page is no longer inert and nothing stays trapped).
 */
async function expectKeyboardUsableAfterClose(page: Page) {
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.locator(".command-entry")).toBeFocused();
  await page.keyboard.press("Tab");
  expect(await page.evaluate(() => document.activeElement !== document.body && document.activeElement?.closest("[inert]") === null)).toBe(true);
}

async function expectNoOverflow(page: Page) {
  const box = await page.locator(".missing-names-panel").evaluate(node => ({
    scrollWidth: node.scrollWidth, clientWidth: node.clientWidth,
    left: node.getBoundingClientRect().left, right: node.getBoundingClientRect().right,
    viewport: document.documentElement.clientWidth }));
  expect(box.scrollWidth).toBeLessThanOrEqual(box.clientWidth);
  expect(box.left).toBeGreaterThanOrEqual(0);
  expect(box.right).toBeLessThanOrEqual(box.viewport);
}

/** Every dialog action is inside the viewport, or reachable by scrolling the panel, never clipped sideways. */
async function expectActionsReachable(dialog: Locator, width: number) {
  const buttons = dialog.locator(".missing-names-actions button");
  for (let index = 0; index < await buttons.count(); index++) {
    const box = await buttons.nth(index).boundingBox();
    expect(box).not.toBeNull();
    if (!box) continue;
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(width);
  }
}

for (const language of ["en", "de"] as const) for (const width of [1440, 390]) {
  const t = catalogues[language];
  const label = `${language} ${width}px`;

  test(`WP-51.4l (${label}): select, edit, invalid-name focus, preview and confirm with the keyboard only`, async ({ page }) => {
    const f = await fixture(page, { language, width });
    const dialog = await openWithKeyboard(page, language);
    await expectNoOverflow(page);
    expect(await insideDialog(dialog)).toBe(true);

    const select = dialog.getByRole("checkbox", { name: t["missingNames.select"].replace("{label}", `${t["missingNames.kind.device"]} device:8`) });
    const name = dialog.locator('[data-missing-name="device:8"]');
    const preview = dialog.locator("[data-missing-preview]");
    const confirm = dialog.locator("[data-missing-confirm]");
    await expect(preview).toBeDisabled();

    // Select with Space; a selected manual entry without a name is invalid.
    await tabTo(page, dialog, select);
    await page.keyboard.press("Space");
    await expect(select).toBeChecked();
    const hint = dialog.locator(".field-error").filter({ hasText: t["missingNames.problem.blank"] });
    await expect(hint).toBeVisible();
    await expect(name).toHaveAttribute("aria-invalid", "true");
    await expect(preview).toBeDisabled();

    // Error focus: Tab moves to the invalid field, which keeps focus while the user types.
    await tabTo(page, dialog, name);
    await expect(name).toBeFocused();
    await page.keyboard.type(TYPED);
    await expect(name).toHaveValue(TYPED);
    await expect(name).toBeFocused();
    await expect(name).toHaveAttribute("aria-invalid", "false");
    await expect(hint).toHaveCount(0);

    // Clearing it again puts the error back on the still-focused field and keeps Preview off.
    await page.keyboard.press("Control+A");
    await page.keyboard.press("Delete");
    await expect(name).toBeFocused();
    await expect(name).toHaveAttribute("aria-invalid", "true");
    await expect(hint).toBeVisible();
    await expect(preview).toBeDisabled();
    await page.keyboard.type(TYPED);

    // Preview with Enter. Disabled buttons are skipped by Tab.
    await tabTo(page, dialog, preview);
    await expectActionsReachable(dialog, width);
    await page.keyboard.press("Enter");
    const row = dialog.locator('[data-preview-row="device:8"]');
    await expect(row).toContainText(TYPED);
    expect(f.previewBodies).toHaveLength(1);
    expect(f.previewBodies[0]).toContain(TYPED);
    expect(f.previewBodies[0]).not.toContain(PROPOSED);
    // The Preview button vanished with focus on it: focus came back into the dialog, not the body.
    expect(await insideDialog(dialog)).toBe(true);
    await expect(confirm).toBeEnabled();
    await expect(dialog.getByRole("button", { name: t["missingNames.back"], exact: true })).toBeVisible();

    // Confirm with Enter, then close with Enter on Close.
    await tabTo(page, dialog, confirm);
    await expectActionsReachable(dialog, width);
    expect(f.calls).not.toContain("/api/missing-names/apply");
    await page.keyboard.press("Enter");
    await expect(dialog.getByRole("status")).toContainText(t["missingNames.applied.one"].replace("{count}", "1"));
    expect(f.calls.filter(call => call === "/api/missing-names/apply")).toHaveLength(1);
    expect(await insideDialog(dialog)).toBe(true);
    const close = dialog.getByRole("button", { name: t["missingNames.close"], exact: true });
    await tabTo(page, dialog, close);
    await page.keyboard.press("Enter");
    await expect(dialog).toHaveCount(0);
    await expectKeyboardUsableAfterClose(page);
    expect(f.unexpected).toEqual([]);
  });

  test(`WP-51.4l (${label}): Tab and Shift+Tab wrap, Escape closes without applying and returns focus`, async ({ page }) => {
    const f = await fixture(page, { language, width });
    const dialog = await openWithKeyboard(page, language);
    const focusable = dialog.locator("button:not([disabled]), input:not([disabled])");
    const first = focusable.first();
    const last = focusable.last();

    // Tab from the last control wraps to the first; Shift+Tab from the first wraps to the last.
    await tabTo(page, dialog, last);
    await page.keyboard.press("Tab");
    await expect(first).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(last).toBeFocused();
    for (let i = 0; i < 25; i++) {
      await page.keyboard.press("Tab");
      expect(await insideDialog(dialog)).toBe(true);
    }
    for (let i = 0; i < 25; i++) {
      await page.keyboard.press("Shift+Tab");
      expect(await insideDialog(dialog)).toBe(true);
    }
    await expectNoOverflow(page);

    // Escape at the preview level: the one dialog level closes, the shown preview is cancelled, nothing is applied.
    const select = dialog.getByRole("checkbox", { name: t["missingNames.select"].replace("{label}", `${t["missingNames.kind.device"]} device:7`) });
    await tabTo(page, dialog, select);
    await page.keyboard.press("Space");
    await tabTo(page, dialog, dialog.locator("[data-missing-preview]"));
    await page.keyboard.press("Enter");
    await expect(dialog.locator('[data-preview-row="device:7"]')).toContainText(PROPOSED);
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    expect(f.calls).toEqual(["/api/missing-names/preview", "/api/missing-names/cancel"]);
    await expectKeyboardUsableAfterClose(page);

    // Re-open: the drafts are gone, nothing was named, Escape on the plain list closes it too.
    const again = await openWithKeyboard(page, language);
    await expect(again.locator("[data-missing-preview]")).toBeDisabled();
    await page.keyboard.press("Escape");
    await expect(again).toHaveCount(0);
    expect(f.calls).not.toContain("/api/missing-names/apply");
    expect(f.unexpected).toEqual([]);
  });
}
