/** WP-51.4n: per-class browser check that an edited proposal is what preview and Apply submit. */
import { expect, test, type Page } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import { messages as en } from "../src/messages/en";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";
import { NAME_TARGET_KINDS, targetKey, type NameTargetKind } from "../src/features/missingNames/client";
import { PARENT_KINDS } from "../src/features/missingNames/drafts";
import { proposal, scanBody } from "../src/features/missingNames/missingNames.test-fixtures";

const ID = 4;
const PROPOSED = "Fictional proposal";
const EDITED = "Fictional edited name";

function makeTree(): ProjectTree {
  return {
    schema_version: 13, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
    group_address_style: "ThreeLevel", server_incarnation: "srv", project_incarnation: 3, snapshot_revision: 7,
    installations: [{ id: 1, name: "Fictional flat", unassigned: [], buildings: [], group_ranges: [],
      topology: [], group_addresses: [] }],
  };
}

async function fixture(page: Page, kind: NameTargetKind) {
  const unexpected: string[] = [];
  const calls: string[] = [];
  const previewEntries: { target: unknown; name: string }[][] = [];
  const tree = makeTree();
  const offered = proposal(kind, ID, PROPOSED);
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
    if (path === "/api/version") return ok({ version: "0.1.0-alpha.9+missing-names-preview-edit" });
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
    if (path === "/api/missing-names/scan") return ok(scanBody([offered], { persistence: "native-working-history" }));
    if (path === "/api/missing-names/reevaluate") { calls.push(path); return ok({ invalidated_targets: [], proposals: [] }); }
    if (path === "/api/missing-names/preview") {
      calls.push(path);
      const entries = request.postDataJSON().entries as { target: unknown; name: string }[];
      previewEntries.push(entries);
      return ok({ token: "tok", expiresInSeconds: 120, persistence: "native-working-history", readOnly: false,
        preview: { rows: entries.map(entry => ({ target: entry.target, kind, before: "", after: entry.name })),
          changed: entries.length, warnings: [] } });
    }
    if (path === "/api/missing-names/cancel") { calls.push(path); return ok({}); }
    if (path === "/api/missing-names/apply") {
      calls.push(path);
      expect(request.postDataJSON()).toEqual({ token: "tok", confirmed: true });
      return ok({ changed: true, nativeGeneration: 2, snapshotRevision: 8, persistence: "native-working-history" });
    }
    unexpected.push(`${method} ${path}`);
    return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"strict missing-names fixture"}' });
  });
  await page.goto("/?view=editor");
  return { unexpected, calls, previewEntries, key: targetKey(offered.candidate.target), target: offered.candidate.target };
}

for (const kind of NAME_TARGET_KINDS) {
  test(`WP-51.4n: an edited ${kind} proposal is previewed and applied as typed`, async ({ page }) => {
    const f = await fixture(page, kind);
    await expect(page.locator(".project-explorer")).toBeAttached();
    await page.keyboard.press("Control+Shift+P");
    await page.getByRole("combobox").fill(en["missingNames.palette"]);
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: en["missingNames.title"] });
    const input = dialog.locator(`[data-missing-name="${f.key}"]`);
    await expect(input).toHaveValue(PROPOSED);
    await dialog.locator("[data-missing-entry] input[type=checkbox]").first().check();
    await input.fill(EDITED);
    // A parent's edit invalidates child proposals, so its preview waits for Re-evaluate.
    if (PARENT_KINDS.has(kind)) {
      await expect(dialog.locator("[data-missing-preview]")).toBeDisabled();
      await dialog.locator("[data-missing-reevaluate]").click();
    }
    await dialog.locator("[data-missing-preview]").click();
    await expect(dialog.locator("[data-preview-row]")).toHaveCount(1);
    await expect(dialog.locator("[data-preview-row]")).toContainText(EDITED);
    await dialog.locator("[data-missing-confirm]").click();
    await expect(dialog.locator(".missing-names-done")).toBeVisible();
    expect(f.previewEntries).toEqual([[{ target: f.target, name: EDITED }]]);
    const expected = PARENT_KINDS.has(kind) ? ["/api/missing-names/reevaluate"] : [];
    expect(f.calls).toEqual([...expected, "/api/missing-names/preview", "/api/missing-names/apply"]);
    expect(f.unexpected).toEqual([]);
  });
}
