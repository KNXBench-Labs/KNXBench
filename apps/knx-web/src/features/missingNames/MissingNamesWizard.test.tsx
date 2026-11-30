/** WP-51.3a: the missing-name wizard scans, caps, previews and applies exactly the shown plan. */
// @vitest-environment happy-dom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import MissingNamesWizard from "./MissingNamesWizard";
import { proposal, target } from "./missingNames.test-fixtures";
import { GAP_DETAIL_CODES, type MissingNameProposal, type MissingNameScan } from "./client";
import { renameTree } from "../../rename.fixture";
import type { ProjectTree } from "../../bindings/ProjectTree";
import { settingsStorage, resetSettingsForTests } from "../../settingsStore";
import { resetUiLanguageForTests, saveUiLanguage } from "../../uiLanguage";
import { messages as en } from "../../messages/en";
import { messages as de } from "../../messages/de";

const client = vi.hoisted(() => ({ scanMissingNames: vi.fn(), reevaluateMissingNames: vi.fn(), previewMissingNames: vi.fn(),
  applyMissingNames: vi.fn(), cancelMissingNames: vi.fn() }));
vi.mock("./client", async (actual) => ({ ...(await actual<typeof import("./client")>()), ...client }));
const api = vi.hoisted(() => ({ currentProject: vi.fn() }));
vi.mock("../../api", async (actual) => ({ ...(await actual<typeof import("../../api")>()), ...api }));

let host: HTMLDivElement;
let root: Root;
const updated = vi.fn();
const closed = vi.fn();
const stale = vi.fn();
const BINDING = { serverIncarnation: "srv", projectIncarnation: 3, snapshotRevision: 7 };
const TREE = { ...renameTree(), server_incarnation: "srv", project_incarnation: 3, snapshot_revision: 7 } as ProjectTree;
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((settle) => { resolve = settle; });
  return { promise, resolve };
}
const refusal = (status: number, kind: string, message: string) => Object.assign(new Error(message), { status, kind });

function scan(items: readonly MissingNameProposal[], options: Partial<{ complete: boolean; offset: number; hasMore: boolean;
  persistence: MissingNameScan["persistence"]; readOnly: boolean }> = {}): MissingNameScan {
  const complete = options.complete ?? true;
  return { binding: BINDING, persistence: options.persistence ?? "native-working-history",
    readOnly: options.readOnly ?? false, items, discovery: {
    completeness: complete ? "complete" : "incomplete", offset: options.offset ?? 0, limit: 100, has_more_in_scan: options.hasMore ?? false,
    counts: { entities_scanned: 40, candidates_found_in_scan: items.length, total_candidates: complete ? items.length : null,
      total_by_kind: complete ? {} : null } } };
}
const ITEMS = [proposal("area", 1, "Area 1"), proposal("group_address", 10, "Light"), proposal("device", 5, null)];
const PREVIEW = { token: "shown-token", expiresInSeconds: 300, persistence: "native-working-history" as const,
  readOnly: false, changed: 1,
  rows: [{ target: target("group_address", 10), kind: "group_address" as const, before: "", after: "Light" }], warnings: [] };

beforeEach(() => {
  vi.clearAllMocks();
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  resetSettingsForTests(); resetUiLanguageForTests(); saveUiLanguage(settingsStorage, "en");
  client.scanMissingNames.mockResolvedValue(scan(ITEMS));
  client.previewMissingNames.mockResolvedValue(PREVIEW);
  client.applyMissingNames.mockResolvedValue({ changed: true, nativeGeneration: 4, snapshotRevision: 8, persistence: "native-working-history" });
  api.currentProject.mockResolvedValue({ ...TREE, snapshot_revision: 8 });
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); resetSettingsForTests(); resetUiLanguageForTests(); });

async function render(tree: ProjectTree = TREE, later?: boolean) {
  await act(async () => root.render(<MissingNamesWizard tree={tree} onTreeUpdate={updated} onStale={stale} onClose={closed} later={later} />));
}
const panel = () => document.querySelector(".missing-names-panel") as HTMLElement;
const button = (selector: string) => panel().querySelector<HTMLButtonElement>(selector)!;
const entryBox = (kind: string, index = 0) =>
  panel().querySelectorAll<HTMLInputElement>(`[data-missing-group="${kind}"] li input[type=checkbox]`)[index]!;
const nameInput = (kind: string, index = 0) =>
  panel().querySelectorAll<HTMLInputElement>(`[data-missing-group="${kind}"] .missing-names-name`)[index]!;
async function click(element: HTMLElement) { await act(async () => element.click()); }
async function type(input: HTMLInputElement, text: string) {
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

describe("MissingNamesWizard", () => {
  it("returns focus to the dialog when a busy scan disables the focused in-dialog button", async () => {
    await render();
    const pending = deferred<MissingNameScan>();
    client.scanMissingNames.mockReturnValueOnce(pending.promise);
    const again = [...panel().querySelectorAll<HTMLButtonElement>("button")].find((b) => b.textContent === "Search again")!;
    await act(async () => { again.focus(); });
    expect(document.activeElement).toBe(again);
    // Clicking starts the scan; the button turns disabled and the browser drops focus to the body.
    await act(async () => { again.click(); again.blur(); });
    expect(again.disabled).toBe(true);
    await act(async () => pending.resolve(scan(ITEMS)));
    expect(panel().closest("[role=dialog]")!.contains(document.activeElement)).toBe(true);
  });

  it("does not steal focus from an element outside the dialog", async () => {
    const pending = deferred<MissingNameScan>();
    client.scanMissingNames.mockReturnValueOnce(pending.promise);
    await render();
    const outside = document.createElement("button"); document.body.append(outside);
    outside.focus();
    await act(async () => pending.resolve(scan(ITEMS)));
    expect(document.activeElement).toBe(outside);
    outside.remove();
  });

  it("starts every mount from the fresh scan; typed drafts do not survive a close (51.5c)", async () => {
    await render();
    await type(nameInput("device"), "Hall sensor");
    expect(nameInput("device").value).toBe("Hall sensor");
    await act(async () => root.render(<></>));
    expect(document.querySelector(".missing-names-panel")).toBeNull();
    await render();
    expect(nameInput("device").value).toBe("");
    expect(client.scanMissingNames).toHaveBeenCalledTimes(2);
  });

  it("is a named dialog that groups entries with context, ID and provenance", async () => {
    await render();
    const dialog = panel().closest("[role=dialog]") ?? panel();
    expect(dialog.getAttribute("aria-labelledby")).toBe("missing-names-title");
    expect(panel().textContent).toContain("3 unnamed objects");
    expect(panel().querySelector("[data-incomplete]")).toBeNull();
    expect([...panel().querySelectorAll("[data-missing-group]")].map((group) => group.getAttribute("data-missing-group")))
      .toEqual(["area", "device", "group_address"].filter((kind) => panel().querySelector(`[data-missing-group="${kind}"]`)));
    expect(nameInput("group_address").value).toBe("Light");
    expect(nameInput("device").value).toBe("");
    expect(nameInput("device").placeholder).toBe("Type a name");
    expect(panel().textContent).toContain("No proposal: type a name");
    expect(panel().textContent).toContain("Proposed from the project");
  });

  it("labels an incomplete scan without a full total and pages through it", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan(ITEMS, { complete: false, hasMore: true }));
    await render();
    expect(panel().querySelector("[data-incomplete]")?.textContent).toBe("incomplete");
    expect(panel().textContent).toContain("3 unnamed objects found so far (40 objects checked)");
    client.scanMissingNames.mockResolvedValueOnce(scan([proposal("line", 2, "Line 2")], { complete: false, offset: 3 }));
    await click([...panel().querySelectorAll<HTMLButtonElement>(".missing-names-pages button")].at(-1)!);
    expect(client.scanMissingNames).toHaveBeenLastCalledWith({ offset: 3 });
    expect(nameInput("line").value).toBe("Line 2");
  });

  it("previews only the selected entries, then applies the shown token and re-reads the project", async () => {
    await render();
    expect(button("[data-missing-preview]").disabled).toBe(true);
    await click(entryBox("group_address"));
    await type(nameInput("group_address"), "Light kitchen");
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).toHaveBeenCalledWith(BINDING, [{ target: target("group_address", 10), name: "Light kitchen" }]);
    expect(panel().querySelector("[data-preview-row]")).not.toBeNull();
    expect(client.applyMissingNames).not.toHaveBeenCalled();
    await click(button("[data-missing-confirm]"));
    expect(client.applyMissingNames).toHaveBeenCalledWith("shown-token");
    expect(updated).toHaveBeenCalledWith(expect.objectContaining({ snapshot_revision: 8 }));
    expect(panel().textContent).toContain("1 object was named.");
  });

  it("caps the selection at 256 and never submits 257", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan(Array.from({ length: 257 }, (_, i) => proposal("group_address", i + 1, `GA ${i}`))));
    await render();
    await click(panel().querySelector<HTMLInputElement>('[data-missing-group="group_address"] h4 input')!);
    expect(panel().querySelector("[data-too-many]")?.textContent).toContain("Clear 1 to continue");
    expect(button("[data-missing-preview]").disabled).toBe(true);
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).not.toHaveBeenCalled();
    await click(entryBox("group_address", 0));
    expect(panel().querySelector("[data-too-many]")).toBeNull();
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames.mock.calls[0]![1]).toHaveLength(256);
  });

  it("warns about duplicate names without blocking the preview", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan([proposal("group_address", 1, "Light"), proposal("group_address", 2, "Light")]));
    await render();
    await click(entryBox("group_address", 0)); await click(entryBox("group_address", 1));
    expect(panel().querySelectorAll("[data-duplicate]").length).toBeGreaterThan(0);
    expect(nameInput("group_address", 1).value).toBe("Light");
    expect(button("[data-missing-preview]").disabled).toBe(false);
  });

  it("re-evaluates dependents after a parent name changes", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [target("group_address", 10)],
      proposals: [proposal("group_address", 10, "Area 9 Light")] });
    await render();
    expect(panel().querySelector("[data-missing-reevaluate]")).toBeNull();
    await type(nameInput("area"), "Area 9");
    await click(button("[data-missing-reevaluate]"));
    expect(client.reevaluateMissingNames.mock.calls[0]![0]).toEqual(BINDING);
    expect(client.reevaluateMissingNames.mock.calls[0]![1]).toEqual([target("area", 1)]);
    expect(nameInput("group_address").value).toBe("Area 9 Light");
    expect(panel().querySelector("[data-recheck=updated]")).not.toBeNull();
    expect(panel().querySelector("[data-missing-reevaluate]")).toBeNull();
  });

  it("deselecting a selected parent blocks the preview until Re-evaluate, which sends no unselected parent (51.4i)", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [target("group_address", 10)],
      proposals: [proposal("group_address", 10, "Light", { gaps: [{ gap: "unselected_parent", parent: target("area", 1) }] })] });
    await render();
    await click(entryBox("area"));
    await click(entryBox("group_address"));
    await click(button("[data-missing-reevaluate]"));
    expect(client.reevaluateMissingNames.mock.calls[0]![2]).toEqual([{ target: target("area", 1), name: "Area 1" }]);
    await click(entryBox("area"));
    expect(entryBox("area").checked).toBe(false);
    expect(button("[data-missing-preview]").disabled).toBe(true);
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).not.toHaveBeenCalled();
    await click(button("[data-missing-reevaluate]"));
    expect(client.reevaluateMissingNames.mock.calls[1]![1]).toEqual([target("area", 1)]);
    expect(client.reevaluateMissingNames.mock.calls[1]![2]).toEqual([]);
    expect(nameInput("group_address").value).toBe("Light");
    expect(button("[data-missing-preview]").disabled).toBe(false);
  });

  it("selecting a parent also needs Re-evaluate, and the parent's draft name is then sent (51.4i)", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [], proposals: [] });
    await render();
    await click(entryBox("group_address"));
    expect(button("[data-missing-preview]").disabled).toBe(false);
    await click(entryBox("area"));
    expect(button("[data-missing-preview]").disabled).toBe(true);
    await click(button("[data-missing-reevaluate]"));
    expect(client.reevaluateMissingNames.mock.calls[0]![2]).toEqual([{ target: target("area", 1), name: "Area 1" }]);
    expect(button("[data-missing-preview]").disabled).toBe(false);
  });

  it("keeps a manually edited child through a parent change and submits that edit (51.4i)", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [target("group_address", 10)],
      proposals: [proposal("group_address", 10, "Area 9 Light")] });
    await render();
    await type(nameInput("group_address"), "My light");
    await type(nameInput("area"), "Area 9");
    await click(button("[data-missing-reevaluate]"));
    expect(nameInput("group_address").value).toBe("My light");
    expect(panel().querySelector("[data-recheck=kept]")).not.toBeNull();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).toHaveBeenCalledWith(BINDING, [{ target: target("group_address", 10), name: "My light" }]);
  });

  it("blocks the preview after a parent edit until Re-evaluate has run", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [], proposals: [] });
    await render();
    await click(entryBox("group_address"));
    expect(button("[data-missing-preview]").disabled).toBe(false);
    await type(nameInput("area"), "Area 9");
    expect(button("[data-missing-preview]").disabled).toBe(true);
    expect(panel().textContent).toContain(en["missingNames.reevaluateHint"]);
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).not.toHaveBeenCalled();
    await click(button("[data-missing-reevaluate]"));
    expect(button("[data-missing-preview]").disabled).toBe(false);
  });

  it("re-proposes a dependent child on a page loaded only after Re-evaluate", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan([proposal("area", 1, "Area 1")], { hasMore: true }));
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [target("group_address", 20)],
      proposals: [proposal("group_address", 20, "Area 9 Light")] });
    await render();
    await type(nameInput("area"), "Area 9");
    await click(button("[data-missing-reevaluate]"));
    client.scanMissingNames.mockResolvedValueOnce(scan([proposal("group_address", 20, "Light")], { offset: 1 }));
    await click([...panel().querySelectorAll<HTMLButtonElement>(".missing-names-pages button")].at(-1)!);
    expect(nameInput("group_address").value).toBe("Area 9 Light");
    expect(panel().querySelector("[data-recheck=updated]")).not.toBeNull();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).toHaveBeenCalledWith(BINDING, [{ target: target("group_address", 20), name: "Area 9 Light" }]);
  });

  it("shows the provenance and gaps of the re-evaluated proposal", async () => {
    client.reevaluateMissingNames.mockResolvedValue({ invalidated_targets: [target("group_address", 10)],
      proposals: [proposal("group_address", 10, null, { gaps: [{ gap: "unselected_parent", parent: target("area", 1) }] })] });
    await render();
    const entry = () => panel().querySelector('[data-missing-group="group_address"] li')!;
    expect(entry().textContent).toContain("Proposed from the project");
    expect(entry().querySelector(".missing-names-gaps")).toBeNull();
    await type(nameInput("area"), "Area 9");
    await click(button("[data-missing-reevaluate]"));
    expect(entry().textContent).toContain("No proposal: type a name");
    expect(entry().textContent).not.toContain("Proposed from the project");
    expect(entry().querySelector(".missing-names-gaps")?.textContent).toContain("which is not selected");
  });

  it("cancels the shown preview when Apply answers stale", async () => {
    client.applyMissingNames.mockRejectedValueOnce(refusal(409, "missingNameStale", "stale"));
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    expect(client.cancelMissingNames).not.toHaveBeenCalled();
    await click(button("[data-missing-confirm]"));
    expect(client.cancelMissingNames).toHaveBeenCalledTimes(1);
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
    expect(stale).toHaveBeenCalled();
    expect(panel().querySelector("[data-preview-row]")).toBeNull();
    expect(updated).not.toHaveBeenCalled();
  });

  it("reports a stale preview, tells the caller and applies nothing", async () => {
    client.previewMissingNames.mockRejectedValueOnce(refusal(409, "missingNameStale", "stale"));
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    expect(stale).toHaveBeenCalled();
    expect(panel().querySelector("[role=alert]")?.textContent).toContain("The project changed");
    expect(button("[data-missing-preview]").disabled).toBe(true);
  });

  it("shows a refusal and cancels the shown preview", async () => {
    client.applyMissingNames.mockRejectedValueOnce(refusal(409, "missingNameTargetNotBlank", "not blank"));
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await click(button("[data-missing-confirm]"));
    expect(panel().querySelector("[role=alert]")?.textContent).toContain("got a name in the meantime");
    expect(panel().querySelector("[data-preview-row]")).toBeNull();
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
    expect(updated).not.toHaveBeenCalled();
  });

  it("shows an invalid-name refusal of the preview and offers nothing to apply", async () => {
    client.previewMissingNames.mockRejectedValueOnce(refusal(422, "missingNameInvalidName", "not allowed"));
    await render();
    await click(entryBox("group_address"));
    await type(nameInput("group_address"), "Bell\u0007");
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).toHaveBeenCalledTimes(1);
    expect(panel().querySelector("[role=alert]")?.textContent).toContain(en["missingNames.refusal.invalidName"]);
    expect(panel().querySelector("[data-preview-row]")).toBeNull();
    expect(client.applyMissingNames).not.toHaveBeenCalled();
    expect(updated).not.toHaveBeenCalled();
  });

  it("says when names only last for the session", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan(ITEMS, { persistence: "session-only" }));
    await render();
    expect(panel().querySelector("[data-session-only]")).not.toBeNull();
  });

  it("reviews a read-only project but never previews or applies it (Q17)", async () => {
    client.scanMissingNames.mockResolvedValueOnce(scan(ITEMS, { readOnly: true }));
    await render();
    expect(panel().querySelector("[data-read-only]")?.textContent).toBe(en["missingNames.readOnly"]);
    await click(entryBox("group_address"));
    expect(entryBox("group_address").checked).toBe(true);
    expect(button("[data-missing-preview]").disabled).toBe(true);
    expect(button("[data-missing-confirm]").disabled).toBe(true);
    await click(button("[data-missing-preview]"));
    expect(client.previewMissingNames).not.toHaveBeenCalled();
    expect(client.applyMissingNames).not.toHaveBeenCalled();
  });

  it("shows the read-only note and refusal in German", async () => {
    saveUiLanguage(settingsStorage, "de");
    client.scanMissingNames.mockResolvedValueOnce(scan(ITEMS, { readOnly: true }));
    await render();
    expect(panel().querySelector("[data-read-only]")?.textContent).toBe(de["missingNames.readOnly"]);
  });

  it("explains a read-only refusal of the apply", async () => {
    client.applyMissingNames.mockRejectedValueOnce(refusal(409, "missingNameReadOnly", "read-only"));
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await click(button("[data-missing-confirm]"));
    expect(panel().querySelector("[role=alert]")?.textContent).toContain(en["missingNames.refusal.readOnly"]);
    expect(updated).not.toHaveBeenCalled();
  });

  it("closes on Escape without applying and cancels the shown preview", async () => {
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await act(async () => { panel().dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })); });
    expect(closed).toHaveBeenCalled();
    expect(client.applyMissingNames).not.toHaveBeenCalled();
    act(() => root.unmount());
    root = createRoot(host);
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
  });

  it("shows Later only when the later prop is set", async () => {
    await render();
    expect(panel().querySelector("[data-missing-later]")).toBeNull();
    await render(TREE, true);
    expect(button("[data-missing-later]").textContent).toBe("Later");
  });

  it("closes on Later and cancels the shown preview", async () => {
    await render(TREE, true);
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await click(button("[data-missing-later]"));
    expect(closed).toHaveBeenCalledTimes(1);
    expect(client.applyMissingNames).not.toHaveBeenCalled();
    act(() => root.unmount());
    root = createRoot(host);
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
  });

  it("discards and cancels a preview that answers after the project changed", async () => {
    const pending = deferred<typeof PREVIEW>();
    client.previewMissingNames.mockReturnValueOnce(pending.promise);
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await render({ ...TREE, snapshot_revision: 8 });
    await act(async () => pending.resolve(PREVIEW));
    expect(panel().querySelector("[data-preview-row]")).toBeNull();
    expect(button("[data-missing-confirm]").disabled).toBe(true);
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
    expect(panel().querySelector("[role=alert]")?.textContent).toContain("The project changed");
    expect(client.applyMissingNames).not.toHaveBeenCalled();
  });

  it("cancels a preview that answers after the dialog closed", async () => {
    const pending = deferred<typeof PREVIEW>();
    client.previewMissingNames.mockReturnValueOnce(pending.promise);
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    act(() => root.unmount());
    root = createRoot(host);
    expect(client.cancelMissingNames).not.toHaveBeenCalled();
    await act(async () => pending.resolve(PREVIEW));
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
    expect(client.applyMissingNames).not.toHaveBeenCalled();
  });

  it("retires the preview when a name is edited", async () => {
    await render();
    await click(entryBox("group_address"));
    await click(button("[data-missing-preview]"));
    await type(nameInput("group_address"), "Other");
    expect(client.cancelMissingNames).toHaveBeenCalledWith("shown-token");
    expect(button("[data-missing-confirm]").disabled).toBe(true);
  });

  it("has every key in German", () => {
    const keys = Object.keys(en).filter((key) => key.startsWith("missingNames."));
    expect(keys.length).toBeGreaterThan(50);
    expect(keys.filter((key) => !(key in de))).toEqual([]);
  });
});

// WP-51.4m: recipe outcomes as the server sends them (details are the server's own text).
const NO_TEXT = "no associated nonblank text";
const RECIPE_ITEMS = [
  proposal("project", 0, null, { gaps: [{ gap: "missing", kind: "project_descriptive_text", detail: NO_TEXT }] }),
  proposal("building_part", 101, "7 Room", { sources: [
    { kind: "building_part_number", source_target: target("building_part", 101), value: "7" },
    { kind: "building_part_type", source_target: target("building_part", 101), value: "Room" }] }),
  proposal("building_part", 102, null, { gaps: [{ gap: "missing", kind: "building_part_number", detail: NO_TEXT }] }),
  proposal("area", 1, "Area 3", { sources: [{ kind: "topology_address", source_target: target("area", 1), value: "Area 3" }] }),
  proposal("group_range", 1, "1/0–1/255", { sources: [
    { kind: "group_range_span", source_target: target("group_range", 1), value: "1/0–1/255" }] }),
  proposal("device", 1, null, { gaps: [
    { gap: "missing", kind: "product_designation", detail: NO_TEXT },
    { gap: "missing", kind: "building_location_path", detail: "device has no location" },
    { gap: "missing", kind: "device_description", detail: NO_TEXT }] }),
  proposal("device", 2, "Actuator", {
    sources: [{ kind: "product_designation", source_target: target("device", 2), value: "Actuator" }],
    gaps: [{ gap: "missing", kind: "building_location_path", detail: "device has no location" }] }),
  proposal("group_address", 1, null, { gaps: [
    { gap: "missing", kind: "function_context", detail: "no complete function/role/location context" },
    { gap: "missing", kind: "group_address_description", detail: NO_TEXT }] }),
  proposal("group_address", 2, null, { gaps: [{ gap: "ambiguous", kind: "function_context", detail: "contradictory evidence",
    candidates: ["House / Kitchen – Light – SwitchOnOff", "House / Kitchen – Heating – SwitchOnOff"] }] }),
];
const entry = (kind: string, index = 0) => panel().querySelectorAll<HTMLElement>(`[data-missing-group="${kind}"] li.missing-names-entry`)[index]!;
const gapLines = (kind: string, index = 0) => [...entry(kind, index).querySelectorAll("[data-missing-gap]")].map((gap) => gap.textContent);
const sourceLines = (kind: string, index = 0) => [...entry(kind, index).querySelectorAll("[data-missing-source]")]
  .map((source) => source.textContent!.trim());

describe("MissingNamesWizard recipe provenance and gaps (WP-51.4m)", () => {
  it("names every missing or ambiguous input and every contributing source in English", async () => {
    client.scanMissingNames.mockResolvedValue(scan(RECIPE_ITEMS));
    await render();
    // Q10: no usable basis — manual input, each missing input named on its own line.
    expect(nameInput("device").value).toBe("");
    expect(nameInput("device").placeholder).toBe("Type a name");
    expect(entry("device").textContent).toContain("No proposal: type a name");
    expect(sourceLines("device")).toEqual([]);
    expect(gapLines("device")).toEqual(["Missing: Product designation (no associated nonblank text)",
      "Missing: Location (device has no location)", "Missing: Device description (no associated nonblank text)"]);
    // Q10: product alone without a location, with the missing location still shown.
    expect(nameInput("device", 1).value).toBe("Actuator");
    expect(entry("device", 1).textContent).toContain("Proposed from the project");
    expect(sourceLines("device", 1)).toEqual(["Product designation: Actuator"]);
    expect(gapLines("device", 1)).toEqual(["Missing: Location (device has no location)"]);
    // Q11: DPT alone is no basis; conflicting context is manual and says so.
    expect(nameInput("group_address").value).toBe("");
    expect(gapLines("group_address")).toEqual(["Missing: Function context (no complete function/role/location context)",
      "Missing: Group address description (no associated nonblank text)"]);
    expect(nameInput("group_address", 1).value).toBe("");
    expect(entry("group_address", 1).textContent).toContain("No proposal: type a name");
    expect(gapLines("group_address", 1)).toEqual(["Ambiguous: Function context (contradictory evidence)"]);
    // Q12: number plus type, or manual when the number is missing.
    expect(nameInput("building_part").value).toBe("7 Room");
    expect(sourceLines("building_part")).toEqual(["Building part number: 7", "Building part type: Room"]);
    expect(gapLines("building_part")).toEqual([]);
    expect(nameInput("building_part", 1).value).toBe("");
    expect(gapLines("building_part", 1)).toEqual(["Missing: Building part number (no associated nonblank text)"]);
    // Q15: address-derived names and the manual project name.
    expect(sourceLines("area")).toEqual(["Topology address: Area 3"]);
    expect(sourceLines("group_range")).toEqual(["Range span: 1/0–1/255"]);
    expect(nameInput("project").value).toBe("");
    expect(gapLines("project")).toEqual(["Missing: Project description (no associated nonblank text)"]);
    // Raw wire identifiers never reach the user.
    expect(panel().textContent).not.toMatch(/product_designation|function_context|building_part_number|topology_address/);
  });

  it("names the inputs in German as well", async () => {
    saveUiLanguage(settingsStorage, "de");
    client.scanMissingNames.mockResolvedValue(scan(RECIPE_ITEMS));
    await render();
    expect(nameInput("device").placeholder).toBe("Namen eingeben");
    expect(entry("device").textContent).toContain("Kein Vorschlag: Namen eingeben");
    expect(gapLines("device")).toEqual(["Fehlt: Produktbezeichnung (no associated nonblank text)",
      "Fehlt: Ort (device has no location)", "Fehlt: Gerätebeschreibung (no associated nonblank text)"]);
    expect(sourceLines("device", 1)).toEqual(["Produktbezeichnung: Actuator"]);
    expect(gapLines("group_address")).toEqual(["Fehlt: Funktionskontext (no complete function/role/location context)",
      "Fehlt: Gruppenadressbeschreibung (no associated nonblank text)"]);
    expect(gapLines("group_address", 1)).toEqual(["Mehrdeutig: Funktionskontext (contradictory evidence)"]);
    expect(sourceLines("building_part")).toEqual(["Gebäudeteilnummer: 7", "Gebäudeteiltyp: Room"]);
    expect(gapLines("building_part", 1)).toEqual(["Fehlt: Gebäudeteilnummer (no associated nonblank text)"]);
    expect(sourceLines("area")).toEqual(["Topologieadresse: Area 3"]);
    expect(sourceLines("group_range")).toEqual(["Bereichsspanne: 1/0–1/255"]);
    expect(gapLines("project")).toEqual(["Fehlt: Projektbeschreibung (no associated nonblank text)"]);
  });

  // WP-51.4o: a coded reason is localized; an unknown or absent code keeps the server's English text.
  it("renders every gap detail code in German", async () => {
    saveUiLanguage(settingsStorage, "de");
    const items = GAP_DETAIL_CODES.map((code, index) => proposal("device", index + 1, null, { gaps: [
      { gap: "insufficient", kind: "building_location_path", detail: `english ${code}`, detail_code: code }] }));
    client.scanMissingNames.mockResolvedValue(scan(items));
    await render();
    GAP_DETAIL_CODES.forEach((code, index) => {
      const german = de[`missingNames.gapDetail.${code}` as keyof typeof de];
      expect(german, code).toBeTruthy();
      expect(gapLines("device", index), code).toEqual([`Zu wenig Daten: Ort (${german})`]);
    });
  });

  it("falls back to the English detail for an unknown code", async () => {
    saveUiLanguage(settingsStorage, "de");
    client.scanMissingNames.mockResolvedValue(scan([proposal("device", 1, null, { gaps: [
      { gap: "missing", kind: "building_location_path", detail: "future reason", detail_code: "future_code" },
      { gap: "ambiguous", kind: "function_context", detail: "contradictory evidence", detail_code: "contradictory_evidence",
        candidates: [] }] })]));
    await render();
    expect(gapLines("device")).toEqual(["Fehlt: Ort (future reason)", "Mehrdeutig: Funktionskontext (widersprüchliche Angaben)"]);
  });

  it("keeps an evidence kind this client does not know visible as sent", async () => {
    const unknown = { kind: "future_kind", source_target: null, value: "v" } as unknown as MissingNameProposal["provenance"]["sources"][number];
    client.scanMissingNames.mockResolvedValue(scan([proposal("area", 1, "Area 3", { sources: [unknown] })]));
    await render();
    expect(sourceLines("area")).toEqual(["future_kind: v"]);
  });
});
