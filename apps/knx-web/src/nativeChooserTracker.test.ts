// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { openFileDialogCount } from "./filePicker";
import { installNativeChooserTracking } from "./nativeChooserTracker";

function click(target: Element): void {
  target.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
  vi.runAllTimers();
}

describe("installNativeChooserTracking", () => {
  let uninstall: () => void;
  let input: HTMLInputElement;
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.innerHTML = '<input id="f" type="file"><input id="t" type="text"><input id="d" type="file" disabled>';
    input = document.getElementById("f") as HTMLInputElement;
    uninstall = installNativeChooserTracking();
  });
  afterEach(() => { uninstall(); vi.useRealTimers(); });

  it("counts a click on a file input until change", () => {
    click(input);
    expect(openFileDialogCount()).toBe(1);
    input.dispatchEvent(new Event("change", { bubbles: true }));
    expect(openFileDialogCount()).toBe(0);
  });

  it("ends on cancel and on window focus, and counts a repeated click once", () => {
    click(input);
    click(input);
    expect(openFileDialogCount()).toBe(1);
    input.dispatchEvent(new Event("cancel", { bubbles: true }));
    expect(openFileDialogCount()).toBe(0);
    click(input);
    window.dispatchEvent(new Event("focus"));
    expect(openFileDialogCount()).toBe(0);
  });

  it("ignores text and disabled inputs and releases on uninstall", () => {
    click(document.getElementById("t")!);
    click(document.getElementById("d")!);
    expect(openFileDialogCount()).toBe(0);
    click(input);
    uninstall();
    expect(openFileDialogCount()).toBe(0);
    uninstall = installNativeChooserTracking();
  });

  it("does not count a cancelled click and releases on later page input", () => {
    input.addEventListener("click", (e) => e.preventDefault());
    click(input);
    expect(openFileDialogCount()).toBe(0);
    const other = document.getElementById("f") as HTMLInputElement;
    other.addEventListener("click", () => undefined);
    uninstall();
    uninstall = installNativeChooserTracking();
    const fresh = document.getElementById("d") as HTMLInputElement;
    fresh.disabled = false;
    click(fresh);
    expect(openFileDialogCount()).toBe(1);
    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(openFileDialogCount()).toBe(0);
  });
});
