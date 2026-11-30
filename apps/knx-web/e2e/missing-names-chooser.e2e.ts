/** WP-51.6: an open native file chooser holds the automatic name wizard until it closes. */
import { expect, test, type FileChooser, type Page, type Route } from "@playwright/test";
import type { ProjectTree } from "../src/bindings/ProjectTree";
import { messages as en } from "../src/messages/en";
import { achievementsFixtureAnswer } from "./achievements-fixture";
import { busActivityFixtureAnswer } from "./bus-activity-fixture";
import { fulfillNoProjectOpen } from "./server-project-fixture";
import { statusMetricsFixtureBody } from "./status-metrics-fixture";
import { proposal, scanBody } from "../src/features/missingNames/missingNames.test-fixtures";

// The tracker starts its count in a zero-delay timer after the click, so the test waits for a later
// zero-delay timer in the page before it answers the scan: an ordering primitive, hence @exclusive.
test.describe("WP-51.6 native file chooser gate", { tag: "@exclusive" }, () => {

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

/**
 * Page-side probes, installed before the app loads: a ledger of the events the tracker listens to
 * (after the chooser click) and a flag set when the body of the scan answer has been parsed.
 */
function installProbes() {
  const state = window as unknown as { __chooserEvents: string[]; __chooserClicked: boolean; __scanParsed: boolean };
  state.__chooserEvents = []; state.__chooserClicked = false; state.__scanParsed = false;
  const note = (where: string) => (event: Event) => {
    const target = event.target as HTMLElement | null;
    if (event.type === "click" && target instanceof HTMLInputElement && target.type === "file") state.__chooserClicked = true;
    else if (state.__chooserClicked) state.__chooserEvents.push(`${where}:${event.type}`);
  };
  for (const type of ["click", "change", "input", "cancel", "pointerdown", "keydown"]) document.addEventListener(type, note("document"), true);
  window.addEventListener("focus", note("window"));
  const json = Response.prototype.json;
  Response.prototype.json = function (this: Response) {
    const parsed = json.call(this) as Promise<unknown>;
    // The scan's admission and the auto-open gate run in microtasks after this one, before any task.
    if (new URL(this.url).pathname === "/api/missing-names/scan") void parsed.then(() => { state.__scanParsed = true; }, () => {});
    return parsed;
  };
}

async function fixture(page: Page) {
  const unexpected: string[] = [];
  const tree = makeTree();
  let loaded = false;
  let arrived!: (route: Route) => void;
  const scan = new Promise<Route>(resolve => { arrived = resolve; });
  const appOrigin = new URL(String(test.info().project.use.baseURL)).origin;
  page.on("request", request => { if (new URL(request.url()).origin !== appOrigin) unexpected.push(request.url()); });
  await page.addInitScript(installProbes);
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
    if (path === "/api/version") return ok({ version: "0.1.0-alpha.9+missing-names-chooser" });
    if (path === "/api/project" && method === "GET") return loaded ? ok(tree) : fulfillNoProjectOpen(route);
    if (path === "/api/fs/list" && method === "GET") return ok([{ name: "fictional-chooser.knxdb", is_dir: false }]);
    // Only a real load runs the automatic check (`finishLoadedProject`); a resumed tree does not.
    if (path === "/api/project/open" && method === "POST") { loaded = true; return ok(tree); }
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
    // Held until the test has a chooser open; answered by `answerScan`.
    if (path === "/api/missing-names/scan" && method === "POST") { arrived(route); return; }
    unexpected.push(`${method} ${path}`);
    return route.fulfill({ status: 404, contentType: "application/json", body: '{"error":"strict missing-names fixture"}' });
  });
  await page.goto("/?view=editor");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.locator("html")).toHaveAttribute("data-theme", "porcelain");
  await page.keyboard.press("Control+Shift+P");
  await page.getByRole("combobox").fill(en["toolbar.openNativeProject"]);
  await page.getByRole("option").filter({ hasText: en["toolbar.openNativeProject"] }).click();
  await page.getByRole("button", { name: "fictional-chooser.knxdb", exact: true }).click();
  await expect(page.locator(".project-explorer")).toBeAttached();
  // The project file browser was an aria-modal dialog; it must be gone so only the chooser can block.
  await expect(page.locator('[aria-modal="true"]')).toHaveCount(0);
  return { unexpected, scan };
}

/**
 * Opens a chooser from a bare file input appended to the body. It is not an app control: the app's
 * own file inputs all sit inside an aria-modal dialog, which blocks the gate without the tracker.
 */
async function openChooser(page: Page): Promise<FileChooser> {
  await page.evaluate(() => {
    const input = document.createElement("input");
    input.type = "file"; input.setAttribute("data-probe-chooser", ""); input.setAttribute("aria-label", "Probe file");
    document.body.appendChild(input);
  });
  const input = page.locator("[data-probe-chooser]");
  expect(await input.evaluate(node => node.closest("[aria-modal]") === null)).toBe(true);
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), input.click()]);
  // The tracker's zero-delay timer was queued by the click; this later one runs after it.
  await page.evaluate(() => new Promise<void>(resolve => { setTimeout(resolve, 0); }));
  return chooser;
}

/** Answers the held scan and waits until its answer has reached the auto-open gate. */
async function answerScan(page: Page, scan: Promise<Route>) {
  expect(await page.evaluate(() => document.querySelector('[aria-modal="true"]') === null)).toBe(true);
  await (await scan).fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(scanBody([
    proposal("device", 7, "Fictional switch actuator", { context: { individual_address: "1.1.7" } }),
    proposal("device", 8, null, { context: { individual_address: "1.1.8" } }),
  ], { persistence: "native-working-history" })) });
  await page.waitForFunction(() => (window as unknown as { __scanParsed: boolean }).__scanParsed);
  // Two posted-message tasks: the gate ran before the first; a render it scheduled commits before the second.
  await page.evaluate(async () => {
    for (let round = 0; round < 2; round++) await new Promise<void>(resolve => {
      const channel = new MessageChannel(); channel.port1.onmessage = () => resolve(); channel.port2.postMessage(0);
    });
  });
}

const wizard = (page: Page) => page.getByRole("dialog", { name: en["missingNames.title"] });
const events = (page: Page) => page.evaluate(() => (window as unknown as { __chooserEvents: string[] }).__chooserEvents);

async function expectHeldThenOpened(page: Page, release: (chooser: FileChooser) => Promise<void>) {
  const f = await fixture(page);
  const chooser = await openChooser(page);
  await answerScan(page, f.scan);
  await expect(wizard(page)).toHaveCount(0);
  await release(chooser);
  await expect(wizard(page)).toBeVisible();
  await expect(wizard(page).locator("[data-missing-later]")).toHaveText(en["missingNames.later"]);
  expect(f.unexpected).toEqual([]);
}

test("a scan answered while the chooser is open opens no wizard; an empty selection opens it", async ({ page }) => {
  await expectHeldThenOpened(page, chooser => chooser.setFiles([]));
  // What headless Chromium delivered after the chooser click for an empty selection (no `cancel`).
  expect(await events(page)).toEqual(["document:input", "document:change"]);
});

test("choosing a file closes the chooser and opens the held wizard", async ({ page }) => {
  await expectHeldThenOpened(page, chooser => chooser.setFiles({ name: "fictional.txt", mimeType: "text/plain", buffer: Buffer.from("x") }));
  expect(await events(page)).toEqual(["document:input", "document:change"]);
});

test("a key press after the chooser opened proves it closed and opens the held wizard", async ({ page }) => {
  await expectHeldThenOpened(page, () => page.keyboard.press("Shift"));
  expect(await events(page)).toEqual(["document:keydown"]);
});

test("a scan answered after the chooser closed opens the wizard at once", async ({ page }) => {
  const f = await fixture(page);
  const chooser = await openChooser(page);
  await chooser.setFiles([]);
  await answerScan(page, f.scan);
  await expect(wizard(page)).toBeVisible();
  expect(f.unexpected).toEqual([]);
});

});
