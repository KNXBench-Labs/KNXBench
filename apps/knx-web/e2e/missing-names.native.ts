/** The missing-names wizard on the real server: apply, Undo, Save As, reopen, Q2 consumers. */
import { openNavigationSections } from "./disclosure-fixture";
import { openFileSubmenu } from "./file-menu";
import { expect, test, type APIRequestContext, type Locator, type Page } from "@playwright/test";
import { createHash } from "node:crypto";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { messages as en } from "../src/messages/en";
import { messages as de } from "../src/messages/de";

const data = process.env.KNX_RENAME_NATIVE_DATA!;
if (!data || process.env.KNX_RENAME_ISOLATED !== "1") throw new Error("Run only through the isolated verification runner.");
type Catalogue = typeof en | typeof de;
// The runner writes this fictional import with only empty or blank names.
const SOURCE = "missing-names.knxproj";
const DEVICE = "Fictional actuator";
const GA = "Fictional switch";
const sourceHash = () => createHash("sha256").update(readFileSync(join(data, SOURCE))).digest("hex");

async function command(page: Page, m: Catalogue, name: string) {
  await page.getByRole("button", { name: m["toolbar.commands"], exact: true }).click();
  const commands = page.getByRole("dialog", { name: m["command.overlayLabel"], exact: true });
  await commands.getByRole("combobox").fill(name);
  await commands.getByRole("option", { name, exact: true }).click();
}
async function open(page: Page, m: Catalogue, kind: "toolbar.openProject" | "toolbar.openNativeProject", file: string) {
  await command(page, m, m[kind]);
  await page.getByRole("dialog", { name: m["fsPicker.open"], exact: true }).getByRole("button", { name: file, exact: true }).click();
  await expect(page.locator(".welcome-card")).toHaveCount(0);
}
async function saveAs(page: Page, m: Catalogue, file: string) {
  await page.locator(".file-menu > summary").click();
  await page.locator(".file-menu-content").getByRole("menuitem", { name: m["toolbar.saveAs"], exact: true }).click();
  const picker = page.getByRole("dialog", { name: m["fsPicker.saveAs"], exact: true });
  await picker.getByPlaceholder(m["fsPicker.filenamePlaceholder"]).fill(file);
  await picker.getByRole("button", { name: m["fsPicker.save"], exact: true }).click();
  await expect(picker).toHaveCount(0);
}
async function candidates(request: APIRequestContext): Promise<number> {
  const scan = await (await request.post("/api/missing-names/scan", { data: { offset: 0, limit: 100 } })).json();
  expect(scan.discovery.completeness).toBe("complete");
  return scan.discovery.counts.total_candidates;
}
/** Project state without any name field or modification flag: IDs, addresses, GA links, parameters, programming state. */
const withoutNames = (value: unknown): unknown => Array.isArray(value) ? value.map(withoutNames)
  : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).filter(([key]) => !/(?:^|_)name$|^is_modified$/.test(key)).map(([key, v]) => [key, withoutNames(v)]))
  : value;
async function structure(request: APIRequestContext) {
  const project = await (await request.get("/api/project")).json();
  const links = JSON.stringify(project).match(/"links":\[\{/g)?.length ?? 0;
  expect(links, "the fictional device must be linked to the GA").toBeGreaterThan(0);
  return withoutNames(project.installations);
}
const tree = async (request: APIRequestContext) => JSON.stringify(await (await request.get("/api/project")).json());

/** Selects every entry, names the device and GA, fills each empty name and returns kind → names. */
async function selectAll(dialog: Locator, edit?: { proposed: Map<string, string> }): Promise<Map<string, string>> {
  await expect(dialog.locator("[data-missing-entry]").first()).toBeVisible();
  for (const group of await dialog.locator("[data-missing-group]").all()) {
    const all = group.locator("h4 input[type=checkbox]");
    if (!await all.isChecked()) await all.check();
  }
  await dialog.locator('[data-missing-name^="device:"]').fill(DEVICE);
  await dialog.locator('[data-missing-name^="group_address:"]').fill(GA);
  for (let round = 0; round < 3; round += 1) {
    for (const input of await dialog.locator("[data-missing-name]").all()) {
      if (!(await input.inputValue()).trim()) await input.fill(`Fictional ${await input.getAttribute("data-missing-name")}`);
    }
    const reevaluate = dialog.locator("[data-missing-reevaluate]");
    if (!await reevaluate.isVisible()) break;
    await reevaluate.click();
  }
  if (edit) {
    // 51.4q: overwrite every proposal with a typed name; a parent's edit needs Re-evaluate before the next preview.
    for (const input of await dialog.locator("[data-missing-name]").all()) {
      const key = (await input.getAttribute("data-missing-name"))!;
      const value = await input.inputValue();
      if (value !== (key.startsWith("device:") ? DEVICE : key.startsWith("group_address:") ? GA : `Fictional ${key}`)) edit.proposed.set(key, value);
    }
    for (let round = 0; round < 4; round += 1) {
      for (const input of await dialog.locator("[data-missing-name]").all()) {
        const key = (await input.getAttribute("data-missing-name"))!;
        const typed = key.startsWith("device:") ? DEVICE : key.startsWith("group_address:") ? GA : `Edited ${key}`;
        if (await input.inputValue() !== typed) await input.fill(typed);
      }
      const reevaluate = dialog.locator("[data-missing-reevaluate]");
      if (!await reevaluate.isVisible()) break;
      await reevaluate.click();
    }
  }
  const names = new Map<string, string>();
  for (const input of await dialog.locator("[data-missing-name]").all()) names.set((await input.getAttribute("data-missing-name"))!, await input.inputValue());
  return names;
}
async function apply(m: Catalogue, dialog: Locator, names: Map<string, string>) {
  await dialog.locator("[data-missing-preview]").click();
  await expect(dialog.locator("[data-preview-row]")).toHaveCount(names.size);
  await dialog.locator("[data-missing-confirm]").click();
  await expect(dialog.locator(".missing-names-done")).toHaveText(m["missingNames.applied.other"].replace("{count}", String(names.size)));
  await dialog.getByRole("button", { name: m["missingNames.close"], exact: true }).click();
  await expect(dialog).toHaveCount(0);
}
async function expectNames(page: Page, m: Catalogue, request: APIRequestContext, names: Map<string, string>, id: number) {
  const current = await tree(request);
  // The server scan finds no candidate left: every applied kind now has a name.
  expect(await candidates(request)).toBe(0);
  // The project tree carries these kinds by stored name (area, line and range rows show derived labels).
  for (const [key, name] of names) {
    if (/^(?:installation|building_part|device|group_address):/.test(key)) expect(current).toContain(JSON.stringify(name));
  }
  // Q2: the device shows its new name next to its physical address, in the explorer and in the GA workspace.
  await openNavigationSections(page);
  await expect(page.getByText(DEVICE).first()).toBeVisible();
  await expect(page.locator("body")).toContainText("1.1.7");
  const nav = page.getByRole("navigation", { name: m["workbench.navigation"], exact: true });
  if (!await nav.isVisible()) await page.locator(".workbench-panel-controls").getByRole("button", { name: m["workbench.navigation"], exact: true }).click();
  await nav.getByRole("button", { name: m["workbench.addresses"], exact: true }).click();
  for (const button of await page.locator("[data-ga-expand-all]").all()) await button.click();
  await expect(page.locator(".ga-workspace")).toContainText(GA);
  await expectConsumers(page, m, request, true, id);
}

/** The device 1.1.7 as the API reports it: id, stored name and address. */
async function device117(request: APIRequestContext): Promise<{ id: number; name: string; address: string }> {
  const project = await (await request.get("/api/project")).json();
  const found = project.installations.flatMap((i: any) => i.topology.flatMap((a: any) => a.lines.flatMap((l: any) => l.devices))).filter((d: any) => d.address === "1.1.7");
  expect(found).toHaveLength(1);
  return found[0];
}
async function openWorkspace(page: Page, m: Catalogue, key: "workbench.devices" | "workbench.addresses" | "workbench.topology") {
  await openNavigationSections(page);
  const nav = page.getByRole("navigation", { name: m["workbench.navigation"], exact: true });
  if (!await nav.isVisible()) await page.locator(".workbench-panel-controls").getByRole("button", { name: m["workbench.navigation"], exact: true }).click();
  await nav.getByRole("button", { name: m[key], exact: true }).click();
}
/** Q2 (51.4d, 51.4f): topology node, device list, device editor and GA add-member picker show the name (or unnamed fallback) with 1.1.7. */
async function expectConsumers(page: Page, m: Catalogue, request: APIRequestContext, named: boolean, id: number) {
  const device = await device117(request);
  expect(device.id).toBe(id);
  expect(device.name.trim() === "").toBe(!named);
  const label = named ? DEVICE : m["device.unnamed"].replace("{id}", String(id));
  // Topology: the diagram node for the device shows the label next to 1.1.7.
  await openWorkspace(page, m, "workbench.topology");
  const node = page.locator(".topology-line .diagram-device").filter({ hasText: "1.1.7" });
  await expect(node).toHaveCount(1);
  await expect(node.locator("strong")).toHaveText(label);
  // Device list: the row with physical address 1.1.7 carries the label.
  await openWorkspace(page, m, "workbench.devices");
  const row = page.locator(`.devices-table tr[data-rename-kind="device"][data-rename-id="${id}"]`);
  await expect(row).toContainText(label);
  await expect(row).toContainText("1.1.7");
  // Device editor: the Inspector opened from the row shows heading and address.
  await row.locator("button.table-select", { hasText: label }).click();
  const editor = page.locator(".inspector");
  await expect(editor.getByRole("heading", { name: label, exact: true }).first()).toBeVisible();
  // The editor splits the address into the prefix "1.1." and the editable device number "7".
  await expect(editor).toContainText("1.1.");
  await expect(editor.getByLabel(m["inspector.address.deviceOctet"], { exact: true })).toHaveValue("7");
  // GA selection: the add-member device picker lists the device.
  await openWorkspace(page, m, "workbench.addresses");
  for (const button of await page.locator("[data-ga-expand-all]").all()) await button.click();
  await page.locator(".ga-workspace td button").filter({ hasText: /^\d+\/\d+\/\d+$/ }).first().click();
  // GA member list: the linked communication object lists the device with its label and address.
  const member = page.locator(".address-links-panel .ga-member-device");
  await expect(member).toHaveCount(1);
  await expect(member).toContainText(label);
  await expect(member).toContainText("1.1.7");
  await page.locator(".ga-member-add-open").first().click();
  const option = page.locator("select[data-ga-member-device] option", { hasText: "1.1.7" });
  await expect(option).toHaveCount(1);
  await expect(option).toHaveText(new RegExp(`^1\\.1\\.7 — ${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`));
}
async function start(page: Page, request: APIRequestContext, language: "en" | "de", width: number) {
  const reset = await request.post("/api/project/new", { data: { name: "Isolated reset", discardChanges: true } }); expect(reset.ok()).toBe(true);
  const settings = await request.put("/api/settings", { data: { settings: {
    uiLanguage: language, theme: language === "en" ? "graphite" : "porcelain", motionLevel: "off", uiScale: 1,
    autosaveEnabled: false, achievementsEnabled: false, onboardingGuide: { seenStage: "alpha", version: "0.1.0-alpha.6" },
  } } }); expect(settings.ok()).toBe(true);
  const errors: string[] = []; const writes: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("request", (r) => { if (!["GET", "HEAD"].includes(r.method())) writes.push(`${r.method()} ${new URL(r.url()).pathname}`); });
  await page.setViewportSize({ width, height: 900 }); await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  return { errors, writes };
}
function finish(writes: string[], errors: string[], applies: number) {
  // Same rule as rename.native.ts: no bus write, download or address write may start.
  expect(writes.filter((w) => /\/api\/(?:bus\/(?:write|monitor\/start|monitor\/stop)|device-download\/(?:start|plan)|device-address\/start)/.test(w))).toEqual([]);
  expect(writes.filter((w) => w === "POST /api/missing-names/apply")).toHaveLength(applies);
  expect(errors).toEqual([]);
}
function record(label: string, names: Map<string, string>) {
  const kinds: Record<string, number> = {};
  for (const key of names.keys()) { const kind = key.split(":")[0]; kinds[kind] = (kinds[kind] ?? 0) + 1; }
  console.log(`${label} named kinds: ${JSON.stringify(kinds)}`);
  if (process.env.KNX_RENAME_CAPTURE) writeFileSync(join(process.env.KNX_RENAME_CAPTURE, `${label}.json`), JSON.stringify(Object.fromEntries(names), null, 2));
}

test("en native .knxdb: every edited proposal is applied as typed, survives Undo, save and reopen", async ({ page, request }) => {
  test.setTimeout(150_000);
  const m = en;
  const target = "missing-names-edited-en.knxdb"; rmSync(join(data, target), { force: true });
  const before = sourceHash();
  const { errors, writes } = await start(page, request, "en", 1440);
  await open(page, m, "toolbar.openProject", SOURCE);
  const auto = page.getByRole("dialog", { name: m["missingNames.title"], exact: true });
  await expect(auto.locator("[data-missing-entry]").first()).toBeVisible();
  await auto.locator("[data-missing-later]").click();
  const total = await candidates(request);
  await saveAs(page, m, target);
  const { id } = await device117(request);
  const base = await structure(request);
  await page.locator(".file-menu > summary").click();
  await openFileSubmenu(page, "history");
  await page.getByRole("menuitem", { name: m["missingNames.palette"], exact: true }).click();
  const dialog = page.getByRole("dialog", { name: m["missingNames.title"], exact: true });
  const proposed = new Map<string, string>();
  const names = await selectAll(dialog, { proposed });
  expect(names.size).toBe(total);
  // Every field now holds the typed name, none still holds an offered proposal.
  for (const [key, name] of names) {
    expect(name).toBe(key.startsWith("device:") ? DEVICE : key.startsWith("group_address:") ? GA : `Edited ${key}`);
    expect(proposed.get(key)).not.toBe(name);
  }
  console.log(`edited proposals: ${proposed.size} of ${names.size}`);
  await apply(m, dialog, names);
  await expectNames(page, m, request, names, id);
  expect(await structure(request)).toEqual(base);
  const current = await tree(request);
  for (const old of proposed.values()) if (old) expect(current).not.toContain(JSON.stringify(old));
  const toolbar = page.locator(".workbench-toolbar");
  await toolbar.getByRole("button", { name: m["toolbar.undo"], exact: true }).click();
  await expect.poll(() => candidates(request)).toBe(total);
  await toolbar.getByRole("button", { name: m["toolbar.redo"], exact: true }).click();
  await expect.poll(() => candidates(request)).toBe(0);
  await page.locator('[data-crt-surface="save"]').click();
  await expect.poll(async () => JSON.parse(await tree(request)).is_modified).toBe(false);
  await page.reload(); await open(page, m, "toolbar.openNativeProject", target);
  await expectNames(page, m, request, names, id);
  expect(sourceHash()).toBe(before);
  finish(writes, errors, 1);
});

for (const [language, width] of [["en", 1440], ["de", 400]] as const) {
  test(`${language} native .knxdb: apply, Undo, save, reopen, Undo after reopen at ${width}px`, async ({ page, request }) => {
    test.setTimeout(150_000);
    const m = language === "en" ? en : de;
    const target = `missing-names-native-${language}.knxdb`; rmSync(join(data, target), { force: true });
    const before = sourceHash();
    const { errors, writes } = await start(page, request, language, width);
    await open(page, m, "toolbar.openProject", SOURCE);
    // 51.3b: the wizard opens by itself after the import; Later leaves every name empty.
    const auto = page.getByRole("dialog", { name: m["missingNames.title"], exact: true });
    await expect(auto.locator("[data-missing-entry]").first()).toBeVisible();
    await auto.locator("[data-missing-later]").click();
    await expect(auto).toHaveCount(0);
    const total = await candidates(request);
    expect(total).toBeGreaterThan(0);
    await saveAs(page, m, target);
    const { id, address } = await device117(request);
    expect(address).toBe("1.1.7");
    await expectConsumers(page, m, request, false, id);
    const base = await structure(request);

    await page.locator(".file-menu > summary").click();
    await openFileSubmenu(page, "history");
    await page.getByRole("menuitem", { name: m["missingNames.palette"], exact: true }).click();
    const dialog = page.getByRole("dialog", { name: m["missingNames.title"], exact: true });
    const names = await selectAll(dialog);
    expect(names.size).toBe(total);
    await expect(dialog.locator("[data-session-only]")).toHaveCount(0);
    if (process.env.KNX_RENAME_CAPTURE) await page.screenshot({ path: join(process.env.KNX_RENAME_CAPTURE, `missing-names-${language}-${width}.png`) });
    await apply(m, dialog, names);
    record(`missing-names-native-${language}`, names);
    await expectNames(page, m, request, names, id);
    expect(await structure(request)).toEqual(base);

    // One step: Undo brings every empty name back, Redo every name again.
    const toolbar = page.locator(".workbench-toolbar");
    await toolbar.getByRole("button", { name: m["toolbar.undo"], exact: true }).click();
    await expect.poll(() => candidates(request)).toBe(total);
    await expectConsumers(page, m, request, false, id);
    expect(await structure(request)).toEqual(base);
    await toolbar.getByRole("button", { name: m["toolbar.redo"], exact: true }).click();
    await expect.poll(() => candidates(request)).toBe(0);
    await page.locator('[data-crt-surface="save"]').click();
    await expect.poll(async () => JSON.parse(await tree(request)).is_modified).toBe(false);

    await page.reload(); await open(page, m, "toolbar.openNativeProject", target);
    await expectNames(page, m, request, names, id);
    // The native working history survives the reopen: Undo still removes every name.
    await toolbar.getByRole("button", { name: m["toolbar.undo"], exact: true }).click();
    await expect.poll(() => candidates(request)).toBe(total);
    await expectConsumers(page, m, request, false, id);
    expect(await structure(request)).toEqual(base);
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
    expect(sourceHash()).toBe(before);
    finish(writes, errors, 1);
  });

  test(`${language} session-only import: apply, notice, Save As, reopen at ${width}px`, async ({ page, request }) => {
    test.setTimeout(150_000);
    const m = language === "en" ? en : de;
    const target = `missing-names-session-${language}.knxdb`; rmSync(join(data, target), { force: true });
    const before = sourceHash();
    const { errors, writes } = await start(page, request, language, width);
    await open(page, m, "toolbar.openProject", SOURCE);
    const dialog = page.getByRole("dialog", { name: m["missingNames.title"], exact: true });
    await expect(dialog.locator("[data-session-only]")).toHaveText(m["missingNames.sessionOnly"]);
    const total = await candidates(request);
    const { id } = await device117(request);
    const base = await structure(request);
    const names = await selectAll(dialog);
    expect(names.size).toBe(total);
    await apply(m, dialog, names);
    record(`missing-names-session-${language}`, names);
    await expectNames(page, m, request, names, id);
    expect(await structure(request)).toEqual(base);
    expect(sourceHash()).toBe(before);

    // Undo inside the session-only project restores the blank state; Redo brings the names back (no second Apply).
    const toolbar = page.locator(".workbench-toolbar");
    await toolbar.getByRole("button", { name: m["toolbar.undo"], exact: true }).click();
    await expect.poll(() => candidates(request)).toBe(total);
    await expectConsumers(page, m, request, false, id);
    expect(await structure(request)).toEqual(base);
    expect(sourceHash()).toBe(before);
    await toolbar.getByRole("button", { name: m["toolbar.redo"], exact: true }).click();
    await expect.poll(() => candidates(request)).toBe(0);
    await expectNames(page, m, request, names, id);

    await saveAs(page, m, target);
    await expect.poll(async () => JSON.parse(await tree(request)).is_modified).toBe(false);
    await page.reload(); await open(page, m, "toolbar.openNativeProject", target);
    await expectNames(page, m, request, names, id);
    expect(await structure(request)).toEqual(base);
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(1);
    // Q14: the source .knxproj is never written.
    expect(sourceHash()).toBe(before);
    finish(writes, errors, 1);
  });
}
