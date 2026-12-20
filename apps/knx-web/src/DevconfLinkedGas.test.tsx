// @vitest-environment happy-dom
/** Verifies the read-only linked group address display next to resolved key references. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { LinkedGroupAddresses, MAX_LISTED_GAS } from "./DevconfLinkedGas";
import type { ComObjectNode } from "./bindings/ComObjectNode";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
vi.mock("./i18n", () => ({ useTranslate: () => (key: string, params?: Record<string, string>) => params ? `${key}|${Object.values(params).join(",")}` : key }));

let container: HTMLDivElement | null = null;
let root: Root | null = null;
afterEach(() => { act(() => root?.unmount()); container?.remove(); root = null; container = null; });

const link = (id: number) => ({ ga_id: id, address: `1/1/${id}`, name: `GA ${id}`, direction: "send" });
const obj = (id: number, number: number, links: ReturnType<typeof link>[]) => ({ id, number, name: null, links }) as unknown as ComObjectNode;

async function show(index: number | null, comObjects: ComObjectNode[]) {
  container = window.document.createElement("div");
  window.document.body.appendChild(container);
  root = createRoot(container);
  await act(async () => { root!.render(<LinkedGroupAddresses index={index} comObjects={comObjects} />); });
  return container.textContent ?? "";
}

describe("LinkedGroupAddresses", () => {
  it("lists address, name and direction of every linked group address", async () => {
    const text = await show(60, [obj(1, 59, [link(9)]), obj(2, 60, [link(1), link(2)])]);
    expect(text).toContain("1/1/1"); expect(text).toContain("GA 2"); expect(text).toContain("(send)");
    expect(text).not.toContain("1/1/9");
  });
  it("states a missing communication object visibly", async () => {
    const text = await show(70, [obj(1, 60, [link(1)])]);
    expect(text).toContain("deviceConfig.ga.noObject|70");
    expect(container!.querySelector("[data-ga-state='noObject']")).not.toBeNull();
  });
  it("states an object without links visibly", async () => {
    await show(60, [obj(1, 60, [])]);
    expect(container!.querySelector("[data-ga-state='noLinks']")?.textContent).toContain("deviceConfig.ga.noLinks");
  });
  it("shows every object when the number is duplicated", async () => {
    await show(60, [obj(1, 60, [link(1)]), obj(2, 60, [link(2)])]);
    const spans = container!.querySelectorAll("[data-ga-state='linked']");
    expect(spans.length).toBe(2);
    expect(spans[0].textContent).toContain("deviceConfig.ga.duplicate|1,2");
    expect(spans[0].textContent).toContain("1/1/1");
    expect(spans[0].textContent).not.toContain("GA 2");
    expect(spans[1].textContent).toContain("deviceConfig.ga.duplicate|2,2");
    expect(spans[1].textContent).toContain("GA 2");
    expect(spans[1].textContent).not.toContain("1/1/1");
  });
  it("caps a long list and counts the omitted addresses", async () => {
    const many = Array.from({ length: MAX_LISTED_GAS + 5 }, (_, i) => link(i + 1));
    const text = await show(60, [obj(1, 60, many)]);
    expect(container!.querySelectorAll("code").length).toBe(MAX_LISTED_GAS);
    expect(text).toContain("deviceConfig.ga.omitted|5");
  });
  it("renders nothing without a directory index", async () => {
    expect(await show(null, [obj(1, 60, [link(1)])])).toBe("");
  });
});
