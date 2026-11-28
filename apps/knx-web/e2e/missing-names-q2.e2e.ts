/** WP-51.3f: Q2 unnamed-device display, 390px fit and focus return of the name wizard. */
import { openExplorerBranches } from "./disclosure-fixture";
import { openFileSubmenu } from "./file-menu";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import { messages as en } from "../src/messages/en";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";
import { proposal, scanBody } from "../src/features/missingNames/missingNames.test-fixtures";

const BLANK_ID = 7;
const unnamed = en["device.unnamed"].replace("{id}", String(BLANK_ID));

function makeTree(): ProjectTree {
  const blank = { id: BLANK_ID, name: "   ", address: "1.1.7", description: null, com_object_count: 0 };
  const named = { id: 8, name: "Fictional actuator", address: "1.1.8", description: null, com_object_count: 0 };
  return {
    schema_version: 13, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
    group_address_style: "ThreeLevel", server_incarnation: "missing-names-q2", project_incarnation: 1, snapshot_revision: 1,
    installations: [{ id: 1, name: "Fictional flat", unassigned: [], buildings: [], group_ranges: [],
      topology: [{ id: 2, name: "Fictional area", address: 1, lines: [{ id: 3, name: "Fictional line", address: 1, devices: [blank, named] }] }],
      group_addresses: [{ id: 500, name: "Fictional light", address: "1/1/1", range: null, dpts: [],
        links: [{ device_id: BLANK_ID, device_name: "   ", device_address: "1.1.7", com_object_id: 20, com_object_number: 1,
          com_object_name: "Switch", direction: "Receive" }] }] }],
  };
}

async function fixture(page: Page, options: { readOnly: boolean; width: number }) {
  const unexpected: string[] = [];
  const applied: string[] = [];
  const tree = makeTree();
  await page.setViewportSize({ width: options.width, height: 900 });
  const appOrigin = new URL(String(test.info().project.use.baseURL)).origin;
  page.on("request", request => { if (new URL(request.url()).origin !== appOrigin) unexpected.push(request.url()); });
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
      uiLanguage: "en", theme: "porcelain", motionLevel: "off", releaseChecksEnabled: false,
      onboardingGuide: { seenStage: "alpha", version: "0.1.0-alpha.9" } } });
    if (path === "/api/settings" && method === "PUT") return ok({ conditionalPatchVersion: 1, schemaVersion: 1, status: "ok", settings: request.postDataJSON().settings });
    if (path === "/api/version") return ok({ version: "0.1.0-alpha.9+missing-names-q2" });
    if (path === "/api/project" && method === "GET") return ok(tree);
    if (path === "/api/project/load-progress") return ok(null);
    if (path === "/api/project/status-metrics" && method === "GET") return ok(statusMetricsFixtureBody(tree));
    if (path === "/api/log") return ok([]);
    if (path === "/api/bus/discover" && method === "POST") return ok({ interfaces: [] });
    if (["/api/product-languages", "/api/catalog/manufacturers", "/api/catalog/items"].includes(path)) return ok([]);
    if (["/api/device-download/status", "/api/device-download/batch/status", "/api/device-address/status"].includes(path)) {
      return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"no fixture operation"}' });
    }
    if (path === "/api/missing-names/scan") {
      return ok(scanBody([proposal("device", BLANK_ID, null, { context: { individual_address: "1.1.7" } })], { readOnly: options.readOnly }));
    }
    if (path.startsWith("/api/missing-names/")) applied.push(path);
    unexpected.push(`${method} ${path}`);
    return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"strict missing-names fixture"}' });
  });
  await page.goto("/?view=editor");
  return { unexpected, applied };
}

async function expectFocusInside(dialog: Locator) {
  await expect.poll(() => dialog.evaluate(node => node.contains(document.activeElement))).toBe(true);
}

async function expectNoOverflow(page: Page, selector: string) {
  const box = await page.locator(selector).evaluate(node => ({
    scrollWidth: node.scrollWidth, clientWidth: node.clientWidth, left: node.getBoundingClientRect().left,
    right: node.getBoundingClientRect().right, viewport: document.documentElement.clientWidth }));
  expect(box.scrollWidth).toBeLessThanOrEqual(box.clientWidth);
  expect(box.left).toBeGreaterThanOrEqual(0);
  expect(box.right).toBeLessThanOrEqual(box.viewport);
}

test("WP-51.3f Q2: a blank device name shows as Unnamed device (ID n) with its address in explorer, search and GA links", async ({ page }) => {
  const f = await fixture(page, { readOnly: true, width: 1440 });
  await openExplorerBranches(page);
  const row = page.locator(".project-explorer").getByText(unnamed, { exact: false }).first();
  await expect(row).toBeVisible();
  await expect(page.locator(".project-explorer")).toContainText("1.1.7");
  await expect(page.locator(".project-explorer")).toContainText("Fictional actuator");

  await page.keyboard.press("Control+k");
  const overlay = page.locator(".search-overlay");
  await expect(overlay).toBeVisible();
  await overlay.getByRole("combobox").or(overlay.locator("input")).first().fill("1.1.7");
  await expect(overlay).toContainText(unnamed);
  await expect(overlay).toContainText("1.1.7");
  await page.keyboard.press("Escape");
  await expect(overlay).toHaveCount(0);

  const ga = page.locator('[data-rename-kind="group_address"][data-rename-id="500"]').first();
  await ga.click();
  const links = page.locator(".inspector .ga-members-compact");
  await expect(links).toBeVisible();
  const member = links.locator(".ga-member-device").first();
  await expect(member).toContainText(unnamed);
  await expect(member).toContainText("1.1.7");
  expect(f.unexpected).toEqual([]);
});

test("WP-51.3f Q4/Q17: the wizard fits 390px, takes focus, returns it, and offers no Apply when read-only", async ({ page }) => {
  const f = await fixture(page, { readOnly: true, width: 390 });
  await openExplorerBranches(page);
  const fileMenu = page.locator(".file-menu > summary");
  await fileMenu.click();
  await openFileSubmenu(page, "history");
  await page.getByRole("menuitem", { name: en["missingNames.palette"], exact: true }).click();
  const dialog = page.getByRole("dialog", { name: en["missingNames.title"] });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText(en["missingNames.readOnly"]);
  await expectFocusInside(dialog);
  await expectNoOverflow(page, ".missing-names-panel");
  const confirm = dialog.locator("[data-missing-confirm]");
  await expect(confirm).toBeDisabled();
  await expect(dialog.locator("[data-missing-preview]")).toBeDisabled();
  const buttons = dialog.getByRole("button");
  const buttonCount = await buttons.count();
  expect(buttonCount).toBeGreaterThan(0);
  for (let index = 0; index < buttonCount; index++) {
    const bounds = await buttons.nth(index).boundingBox();
    expect(bounds).not.toBeNull();
    if (!bounds) continue;
    expect(bounds.x).toBeGreaterThanOrEqual(0);
    expect(bounds.x + bounds.width).toBeLessThanOrEqual(390);
  }
  await dialog.getByRole("button", { name: en["missingNames.close"], exact: true }).click();
  await expect(dialog).toHaveCount(0);
  await expect(fileMenu).toBeFocused();
  expect(f.applied).toEqual([]);
  expect(f.unexpected).toEqual([]);
});

test("WP-51.3f Q4: a writable project's wizard keeps focus inside, Escape closes it and returns focus to File", async ({ page }) => {
  const f = await fixture(page, { readOnly: false, width: 390 });
  await openExplorerBranches(page);
  const fileMenu = page.locator(".file-menu > summary");
  await fileMenu.click();
  await openFileSubmenu(page, "history");
  await page.getByRole("menuitem", { name: en["missingNames.palette"], exact: true }).click();
  const dialog = page.getByRole("dialog", { name: en["missingNames.title"] });
  await expect(dialog).toBeVisible();
  await expect(dialog).not.toContainText(en["missingNames.readOnly"]);
  await expectNoOverflow(page, ".missing-names-panel");
  for (let i = 0; i < 12; i++) {
    await page.keyboard.press("Tab");
    await expectFocusInside(dialog);
  }
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(fileMenu).toBeFocused();
  expect(f.unexpected).toEqual([]);
});
