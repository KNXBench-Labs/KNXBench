// @vitest-environment happy-dom
/** Verifies findings display and request ownership across file selections. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import DevconfFindings from "./DevconfFindings";
import type { ComObjectNode } from "./bindings/ComObjectNode";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
vi.mock("./i18n", () => ({ useTranslate: () => (key: string, params?: Record<string, string>) => params ? Object.entries(params).reduce((a, [k, v]) => a.replaceAll(`{${k}}`, v), key) : key }));

let container: HTMLDivElement | null = null;
let root: Root | null = null;
afterEach(() => { act(() => root?.unmount()); container?.remove(); root = null; container = null; vi.unstubAllGlobals(); });

const view = { valid: true, moduleId: "m", moduleVersion: "1", requiresDirectory: true, directory: null, summary: { invalid: 0, unresolved: 2, warnings: 1, resolved: 0 }, omitted: 0,
  findings: [{ class: "unresolved", path: "/a", rule: null, message: "key a unresolved", index: null }, { class: "unresolved", path: "/b", rule: null, message: "key b unresolved", index: null }, { class: "warning", path: "/c", rule: null, message: "deprecated c", index: null }] };

async function show(document: Uint8Array | null, comObjects: ComObjectNode[] = []) {
  container = window.document.createElement("div");
  window.document.body.appendChild(container);
  root = createRoot(container);
  await act(async () => { root!.render(<DevconfFindings document={document} comObjects={comObjects} />); });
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
  it.each(["findings-module", "findings-directory"])("isolates in-flight checks after replacing %s with the same filename", async (input) => {
    const pending = Array.from({ length: 3 }, () => {
      let resolve!: (response: Response) => void;
      let reject!: (error: Error) => void;
      const promise = new Promise<Response>((yes, no) => { resolve = yes; reject = no; });
      return { promise, resolve, reject };
    });
    let next = 0;
    const fetchMock = vi.fn((_url: string, _init: RequestInit) => pending[next++].promise);
    vi.stubGlobal("fetch", fetchMock);
    const resolved = { ...view, directory: { id: "d", version: "1", sha256: "a".repeat(64) },
      summary: { invalid: 0, unresolved: 0, warnings: 0, resolved: 1 },
      findings: [{ class: "resolved", path: "/bindings/0/object_key", rule: null, message: "switch.cmd", index: null }] };
    await show(new TextEncoder().encode("{}"));
    await pick("findings-module", new File(["old"], "m.json"));
    await pick("findings-directory", new File(["old"], "d.json"));
    await click();
    const name = input === "findings-module" ? "m.json" : "d.json";
    await pick(input, new File(["replacement"], name));
    expect(fetchMock.mock.calls[0][1].signal?.aborted).toBe(true);
    await click();
    expect(fetchMock).toHaveBeenCalledTimes(2);
    const wireMember = input === "findings-module" ? "moduleB64" : "directoryB64";
    expect(JSON.parse(fetchMock.mock.calls[1][1].body as string)[wireMember]).toBe("cmVwbGFjZW1lbnQ");
    await act(async () => { pending[0].resolve(new Response(JSON.stringify(view))); });
    expect(container!.querySelector("button")?.disabled).toBe(true);
    expect(container!.querySelector('[data-finding-class="unresolved"]')).toBeNull();
    await pick(input, new File(["newest"], name));
    await click();
    expect(fetchMock).toHaveBeenCalledTimes(3);
    await act(async () => { pending[2].resolve(new Response(JSON.stringify(resolved))); });
    const row = container!.querySelector('[data-finding-class="resolved"] li');
    expect(row?.textContent).toContain("/bindings/0/object_key");
    expect(row?.textContent).toContain("switch.cmd");
    await act(async () => { pending[1].reject(new Error("old refusal")); });
    expect(container!.querySelector('[role="alert"]')).toBeNull();
    expect(container!.querySelector('[data-finding-class="resolved"] li')).toBe(row);
    expect(container!.querySelector("button")?.disabled).toBe(false);
    await pick(input, new File(["again"], name));
    expect(container!.querySelector('[data-finding-class="resolved"]')).toBeNull();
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
    await pick("findings-directory", new File(["replacement"], "d.json"));
    expect(container!.querySelector('[role="alert"]')).toBeNull();
  });
  it("shows linked group addresses next to a resolved key and ignores a non-resolved index", async () => {
    const resolved = { ...view, directory: { id: "d", version: "1", sha256: "a".repeat(64) },
      summary: { invalid: 0, unresolved: 0, warnings: 0, resolved: 1 },
      findings: [{ class: "resolved", path: "/bindings/0/object_key", rule: null, message: "switch.cmd", index: 60 }] };
    vi.stubGlobal("fetch", vi.fn(async () => new Response(JSON.stringify(resolved))));
    await show(new TextEncoder().encode("{}"), [{ id: 1, number: 60, name: null, links: [{ ga_id: 4, address: "2/3/4", name: "Light", direction: "send" }] } as unknown as ComObjectNode]);
    await pick("findings-module", new File(["m"], "m.json"));
    await click();
    expect(container!.querySelector('[data-finding-class="resolved"] li')?.textContent).toContain("2/3/4");
  });
  it("rejects a response whose non-resolved row carries an index", async () => {
    const bad = { ...view, findings: [{ ...view.findings[0], index: 5 }] };
    vi.stubGlobal("fetch", vi.fn(async () => new Response(JSON.stringify(bad))));
    await show(new TextEncoder().encode("{}"));
    await pick("findings-module", new File(["m"], "m.json"));
    await click();
    expect(container!.querySelector('[role="alert"]')).not.toBeNull();
  });
});
