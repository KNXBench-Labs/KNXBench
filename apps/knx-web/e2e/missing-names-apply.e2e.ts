/** WP-51.4b: browser acceptance of the empty-name wizard Apply, Undo, session-only notice and stale refusal. */
import { openExplorerBranches } from "./disclosure-fixture";
import { openFileSubmenu } from "./file-menu";
import { expect, test, type Page } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import { messages as en } from "../src/messages/en";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";
import { proposal, scanBody } from "../src/features/missingNames/missingNames.test-fixtures";

const BLANK_ID = 7;
const NAMED = "Fictional switch actuator";
const unnamed = en["device.unnamed"].replace("{id}", String(BLANK_ID));

type Mode = "apply" | "stale";

function makeTree(named: boolean, revision = named ? 8 : 7): ProjectTree {
  const name = named ? NAMED : "   ";
  const blank = { id: BLANK_ID, name, address: "1.1.7", description: null, com_object_count: 0 };
  return {
    schema_version: 13, errors: 0, warnings: 0, can_undo: named, can_redo: false, is_modified: named,
    group_address_style: "ThreeLevel", server_incarnation: "srv", project_incarnation: 3, snapshot_revision: revision,
    installations: [{ id: 1, name: "Fictional flat", unassigned: [], buildings: [], group_ranges: [],
      topology: [{ id: 2, name: "Fictional area", address: 1, lines: [{ id: 3, name: "Fictional line", address: 1, devices: [blank] }] }],
      group_addresses: [{ id: 500, name: "Fictional light", address: "1/1/1", range: null, dpts: [],
        links: [{ device_id: BLANK_ID, device_name: name, device_address: "1.1.7", com_object_id: 20, com_object_number: 1,
          com_object_name: "Switch", direction: "Receive" }] }] }],
  };
}

async function fixture(page: Page, options: { persistence: "native-working-history" | "session-only"; mode: Mode }) {
  const unexpected: string[] = [];
  const calls: string[] = [];
  const state = { named: false, undone: false };
  const appOrigin = new URL(String(test.info().project.use.baseURL)).origin;
  page.on("request", request => { if (new URL(request.url()).origin !== appOrigin) unexpected.push(request.url()); });
  await page.setViewportSize({ width: 1440, height: 900 });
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
    if (path === "/api/version") return ok({ version: "0.1.0-alpha.9+missing-names-apply" });
    if (path === "/api/project" && method === "GET") return ok(makeTree(state.named, state.named ? 8 : state.undone ? 9 : 7));
    if (path === "/api/project/load-progress") return ok(null);
    if (path === "/api/project/status-metrics" && method === "GET") return ok(statusMetricsFixtureBody(makeTree(state.named)));
    if (path === "/api/device-system2/status" && method === "GET") return ok(null);
    if (path === "/api/devices" && method === "GET") {
      return ok({ schemaVersion: 1, serverIncarnation: "srv", snapshotRevision: state.named ? 8 : state.undone ? 9 : 7, devices: [] });
    }
    if (path === "/api/log") return ok([]);
    if (path === "/api/bus/discover" && method === "POST") return ok({ interfaces: [] });
    if (["/api/product-languages", "/api/catalog/manufacturers", "/api/catalog/items"].includes(path)) return ok([]);
    if (["/api/device-download/status", "/api/device-download/batch/status", "/api/device-address/status"].includes(path)) {
      return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"no fixture operation"}' });
    }
    if (path === "/api/missing-names/scan") {
      return ok(scanBody([proposal("device", BLANK_ID, NAMED, { context: { individual_address: "1.1.7" } })], { persistence: options.persistence }));
    }
    if (path === "/api/missing-names/preview") {
      calls.push(path);
      return ok({ token: "tok", expiresInSeconds: 120, persistence: options.persistence, readOnly: false,
        preview: { rows: [{ target: { kind: "device", id: BLANK_ID }, kind: "device", before: "   ", after: NAMED }], changed: 1, warnings: [] } });
    }
    if (path === "/api/missing-names/cancel") return ok({});
    if (path === "/api/missing-names/apply") {
      calls.push(path);
      if (options.mode === "stale") {
        return route.fulfill({ status: 409, contentType: "application/json",
          body: JSON.stringify({ error: "The project changed.", kind: "missingNameStale" }) });
      }
      state.named = true;
      return ok({ changed: true, nativeGeneration: options.persistence === "session-only" ? null : 2, snapshotRevision: 8, persistence: options.persistence });
    }
    if (path === "/api/undo" && method === "POST") {
      calls.push(path);
      state.named = false;
      state.undone = true;
      return ok(makeTree(false, 9)); // a real undo advances the snapshot revision
    }
    unexpected.push(`${method} ${path}`);
    return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"strict missing-names fixture"}' });
  });
  await page.goto("/?view=editor");
  return { unexpected, calls };
}

async function selectAndPreview(page: Page) {
  await openExplorerBranches(page);
  await page.locator(".file-menu > summary").click();
  await openFileSubmenu(page, "history");
  await page.getByRole("menuitem", { name: en["missingNames.palette"], exact: true }).click();
  const dialog = page.getByRole("dialog", { name: en["missingNames.title"] });
  await expect(dialog).toBeVisible();
  const entry = dialog.locator(`[data-missing-entry]`).first();
  await expect(entry).toContainText("1.1.7");
  await expect(dialog.locator('[data-missing-name="device:7"]')).toHaveValue(NAMED);
  await entry.getByRole("checkbox").setChecked(true);
  await dialog.locator("[data-missing-preview]").click();
  await expect(dialog.locator('[data-preview-row="device:7"]')).toContainText(NAMED);
  return dialog;
}

test("WP-51.4b: Apply names the device everywhere with its address, Undo restores the fallback", async ({ page }) => {
  const f = await fixture(page, { persistence: "native-working-history", mode: "apply" });
  const dialog = await selectAndPreview(page);
  await expect(dialog.locator("[data-session-only]")).toHaveCount(0);
  await expect(page.locator(".project-explorer")).toContainText(unnamed);
  await dialog.locator("[data-missing-confirm]").click();
  await expect(dialog.getByRole("status")).toContainText(en["missingNames.applied.one"].replace("{count}", "1"));
  await dialog.getByRole("button", { name: en["missingNames.close"], exact: true }).click();
  await expect(dialog).toHaveCount(0);

  const explorer = page.locator(".project-explorer");
  await expect(explorer).toContainText(NAMED);
  await expect(explorer).toContainText("1.1.7");
  await expect(explorer).not.toContainText(unnamed);

  await page.keyboard.press("Control+Shift+P");
  await page.getByRole("combobox").fill(en["workbench.devices"]);
  await page.getByRole("combobox").press("Enter");
  const table = page.locator(".devices-workspace .devices-table");
  await expect(table).toContainText(NAMED);
  await expect(table).toContainText("1.1.7");
  await expect(table).not.toContainText(unnamed);

  await page.locator('[data-rename-kind="group_address"][data-rename-id="500"]').first().click();
  const member = page.locator(".inspector .ga-members-compact .ga-member-device").first();
  await expect(member).toContainText(NAMED);
  await expect(member).toContainText("1.1.7");

  await page.getByRole("button", { name: en["toolbar.undo"], exact: true }).click();
  await expect(page.locator(".project-explorer")).toContainText(unnamed);
  await expect(member).toContainText(unnamed);
  await expect(member).toContainText("1.1.7");
  await expect(table).toContainText(unnamed);
  await expect(table).toContainText("1.1.7");
  await expect(page.locator(".project-explorer")).toContainText(unnamed);
  await expect(page.locator(".project-explorer")).toContainText("1.1.7");
  await expect(page.getByRole("button", { name: en["toolbar.undo"], exact: true })).toBeDisabled();
  expect(f.calls).toEqual(["/api/missing-names/preview", "/api/missing-names/apply", "/api/undo"]);
  expect(f.unexpected).toEqual([]);
});

test("WP-51.4b: a session-only project shows the save notice before and after the preview", async ({ page }) => {
  const f = await fixture(page, { persistence: "session-only", mode: "apply" });
  const dialog = await selectAndPreview(page);
  const notice = dialog.locator("[data-session-only]");
  await expect(notice).toHaveText(en["missingNames.sessionOnly"]);
  await dialog.locator("[data-missing-confirm]").click();
  await expect(dialog.getByRole("status")).toContainText(en["missingNames.applied.one"].replace("{count}", "1"));
  await expect(notice).toBeVisible();
  expect(f.calls).toEqual(["/api/missing-names/preview", "/api/missing-names/apply"]);
  expect(f.unexpected).toEqual([]);
});

test("WP-51.4b: a stale Apply is refused visibly and renames nothing", async ({ page }) => {
  const f = await fixture(page, { persistence: "native-working-history", mode: "stale" });
  const dialog = await selectAndPreview(page);
  await dialog.locator("[data-missing-confirm]").click();
  const alert = dialog.getByRole("alert");
  await expect(alert).toContainText(en["missingNames.stale"]);
  await expect(dialog.locator("[data-preview-row]")).toHaveCount(0);
  await expect(dialog.locator("[data-missing-confirm]")).toBeDisabled();
  await expect(dialog.getByRole("status")).toHaveCount(0);
  await dialog.getByRole("button", { name: en["missingNames.close"], exact: true }).click();
  await expect(page.locator(".project-explorer")).toContainText(unnamed);
  await expect(page.locator(".project-explorer")).not.toContainText(NAMED);
  await expect(page.getByRole("button", { name: en["toolbar.undo"], exact: true })).toBeDisabled();
  expect(f.calls).toEqual(["/api/missing-names/preview", "/api/missing-names/apply"]);
  expect(f.unexpected).toEqual([]);
});
