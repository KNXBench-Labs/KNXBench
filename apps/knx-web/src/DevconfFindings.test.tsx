// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import DevconfFindings from "./DevconfFindings";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
vi.mock("./i18n", () => ({ useTranslate: () => (key: string, params?: Record<string, string>) => params ? Object.entries(params).reduce((a, [k, v]) => a.replaceAll(`{${k}}`, v), key) : key }));

let container: HTMLDivElement | null = null;
let root: Root | null = null;
afterEach(() => { act(() => root?.unmount()); container?.remove(); root = null; container = null; vi.unstubAllGlobals(); });

const view = { valid: true, moduleId: "m", moduleVersion: "1", requiresDirectory: true, directory: null, summary: { invalid: 0, unresolved: 2, warnings: 1, resolved: 0 }, omitted: 0,
  findings: [{ class: "unresolved", path: "/a", rule: null, message: "key a unresolved" }, { class: "unresolved", path: "/b", rule: null, message: "key b unresolved" }, { class: "warning", path: "/c", rule: null, message: "deprecated c" }] };

async function show(document: Uint8Array | null) {
  container = window.document.createElement("div");
  window.document.body.appendChild(container);
  root = createRoot(container);
  await act(async () => { root!.render(<DevconfFindings document={document} />); });
}
async function pick(testId: string, file: File) {
  const input = container!.querySelector(`[data-testid="${testId}"]`) as HTMLInputElement;
  Object.defineProperty(input, "files", { value: [file], configurable: true });
  await act(async () => { input.dispatchEvent(new Event("change", { bubbles: true })); });
}
const click = async () => { await act(async () => { (container!.querySelector("button") as HTMLButtonElement).click(); }); for (let i = 0; i < 4; i++) await act(async () => { await new Promise((r) => setTimeout(r, 0)); }); };

describe("DevconfFindings", () => {
  it("renders nothing without a stored document", async () => {
    await show(null);
    expect(container!.innerHTML).toBe("");
  });
  it("needs a module file, then lists findings by class with counts and the missing-directory notice", async () => {
    const fetchMock = vi.fn().mockResolvedValue(new Response(JSON.stringify(view)));
    vi.stubGlobal("fetch", fetchMock);
    await show(new TextEncoder().encode("{}"));
    expect((container!.querySelector("button") as HTMLButtonElement).disabled).toBe(true);
    await pick("findings-module", new File(["{}"], "m.json"));
    await click();
    const text = container!.textContent ?? "";
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).not.toHaveProperty("directoryB64");
    expect(text).toContain("deviceConfig.findings.class.unresolved: 2");
    expect(text).toContain("deviceConfig.findings.class.warning: 1");
    expect(text).toContain("deviceConfig.findings.noDirectory");
    expect(container!.querySelectorAll('[data-finding-class="unresolved"] li')).toHaveLength(2);
    expect(container!.querySelector('[data-finding-class="invalid"]')).toBeNull();
  });
  it("sends an optionally loaded directory and shows server refusals", async () => {
    const fetchMock = vi.fn().mockResolvedValue(new Response(JSON.stringify({ error: "wrong directory", kind: "devconfDirectoryMismatch" }), { status: 422 }));
    vi.stubGlobal("fetch", fetchMock);
    await show(new TextEncoder().encode("{}"));
    await pick("findings-module", new File(["{}"], "m.json"));
    await pick("findings-directory", new File(["{}"], "d.json"));
    await click();
    expect(JSON.parse(fetchMock.mock.calls[0][1].body)).toHaveProperty("directoryB64");
    expect(container!.querySelector('[role="alert"]')?.textContent).toBe("wrong directory");
  });
});
