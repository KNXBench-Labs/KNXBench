/** Tests shared modal focus, background isolation and viewport resizing. */
// @vitest-environment happy-dom
import { readFileSync } from "node:fs";
import { act, useRef } from "react";
import type { ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import Overlay from "./Overlay";
import { ModalForeground } from "./ModalForeground";

let host: HTMLDivElement | undefined;

afterEach(() => {
  host?.remove();
  host = undefined;
});

async function mount(children: ReactNode) {
  host = document.createElement("div");
  document.body.appendChild(host);
  const root = createRoot(host);
  await act(async () => {
    root.render(children);
  });
  return root;
}

describe("Overlay", () => {
  it("skips descendants of hidden, inert and aria-hidden ancestors for initial focus and Tab wrap", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <div hidden><button>Hidden</button></div>
      <div inert><button>Inert</button></div>
      <div aria-hidden="true"><button>Excluded</button></div>
      <button data-visible="true">Visible</button>
    </Overlay>);
    try {
      const visible = host!.querySelector<HTMLElement>("[data-visible]")!;
      expect(document.activeElement).toBe(visible);
      await act(async () => visible.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true })));
      expect(document.activeElement).toBe(visible);
      await act(async () => visible.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true })));
      expect(document.activeElement).toBe(visible);
    } finally { await act(async () => root.unmount()); }
  });

  it("excludes asynchronously added background content and restores it after close", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}><button>Dialog</button></Overlay>);
    const added = document.createElement("button");
    added.textContent = "Late background";
    try {
      await act(async () => { document.body.appendChild(added); await Promise.resolve(); });
      expect(added.hasAttribute("inert")).toBe(true);
      expect(added.getAttribute("aria-hidden")).toBe("true");
      await act(async () => root.unmount());
      expect(added.hasAttribute("inert")).toBe(false);
      expect(added.hasAttribute("aria-hidden")).toBe(false);
    } finally {
      await act(async () => root.unmount());
      added.remove();
    }
  });

  it("keeps background excluded when a lower dialog unmounts before the top dialog", async () => {
    const outside = document.createElement("button");
    document.body.appendChild(outside);
    outside.focus();
    const lower = await mount(<Overlay label="Lower" onClose={vi.fn()}><button>Lower control</button></Overlay>);
    const upperHost = document.createElement("div");
    document.body.appendChild(upperHost);
    const upper = createRoot(upperHost);
    try {
      await act(async () => upper.render(<Overlay label="Upper" onClose={vi.fn()}><button>Upper control</button></Overlay>));
      expect(upperHost.querySelector('[role="dialog"]')!.closest("[inert], [aria-hidden='true']")).toBeNull();
      await act(async () => {
        lower.unmount();
        // Assert before MutationObserver delivery: it must not repair an
        // already-exposed background after an out-of-order close.
        expect(outside.hasAttribute("inert")).toBe(true);
        expect(outside.getAttribute("aria-hidden")).toBe("true");
      });
      expect(outside.hasAttribute("inert")).toBe(true);
      expect(outside.getAttribute("aria-hidden")).toBe("true");
      await act(async () => upper.unmount());
      expect(outside.hasAttribute("inert")).toBe(false);
      expect(outside.hasAttribute("aria-hidden")).toBe(false);
      expect(document.activeElement).toBe(outside);
    } finally {
      await act(async () => { lower.unmount(); upper.unmount(); });
      upperHost.remove(); outside.remove();
    }
  });

  it("excludes background branches without hiding its ancestors and restores existing attributes on close", async () => {
    const outside = document.createElement("div");
    outside.setAttribute("inert", "preexisting");
    outside.setAttribute("aria-hidden", "false");
    document.body.appendChild(outside);
    const root = await mount(<><main data-background="true"><button>Background</button></main><Overlay label="Test dialog" onClose={vi.fn()}><button>Dialog</button></Overlay></>);
    try {
      const background = host!.querySelector("main")!;
      const panel = host!.querySelector<HTMLElement>('[role="dialog"]')!;
      expect(background.hasAttribute("inert")).toBe(true);
      expect(background.getAttribute("aria-hidden")).toBe("true");
      expect(outside.getAttribute("aria-hidden")).toBe("true");
      expect(panel.closest("[inert], [aria-hidden='true']")).toBeNull();
      expect(document.activeElement).toBe(panel.querySelector("button"));
      await act(async () => root.render(<main><button>Background</button></main>));
      expect(host!.querySelector("main")!.hasAttribute("inert")).toBe(false);
      expect(host!.querySelector("main")!.hasAttribute("aria-hidden")).toBe(false);
      expect(outside.getAttribute("inert")).toBe("preexisting");
      expect(outside.getAttribute("aria-hidden")).toBe("false");
    } finally {
      await act(async () => root.unmount());
      outside.remove();
    }
  });

  it("renders .search-overlay > .search-panel, a dialog, with children inside", async () => {
    const root = await mount(
      <Overlay label="Test dialog" onClose={vi.fn()}>
        <p>payload</p>
      </Overlay>,
    );

    const overlay = host!.querySelector(".search-overlay");
    expect(overlay).not.toBeNull();
    const panel = overlay!.querySelector(".search-panel");
    expect(panel).not.toBeNull();
    expect(panel!.getAttribute("role")).toBe("dialog");
    expect(panel!.getAttribute("aria-modal")).toBe("true");
    expect(panel!.textContent).toContain("payload");

    root.unmount();
  });

  it("sets aria-labelledby when labelledBy is passed", async () => {
    const root = await mount(
      <Overlay onClose={vi.fn()} labelledBy="dialog-title">
        <h2 id="dialog-title">Title</h2>
      </Overlay>,
    );

    const panel = host!.querySelector(".search-panel")!;
    expect(panel.getAttribute("aria-labelledby")).toBe("dialog-title");
    expect(panel.hasAttribute("aria-label")).toBe(false);

    root.unmount();
  });

  it("sets aria-label when label is passed", async () => {
    const root = await mount(
      <Overlay onClose={vi.fn()} label="Settings">
        <p>content</p>
      </Overlay>,
    );

    const panel = host!.querySelector(".search-panel")!;
    expect(panel.getAttribute("aria-label")).toBe("Settings");
    expect(panel.hasAttribute("aria-labelledby")).toBe(false);

    root.unmount();
  });

  it("calls onClose on a backdrop click but not on a click inside the panel", async () => {
    const onClose = vi.fn();
    const root = await mount(
      <Overlay label="Test dialog" onClose={onClose}>
        <button type="button">inside</button>
      </Overlay>,
    );

    const panel = host!.querySelector(".search-panel")!;
    await act(async () => {
      panel.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(onClose).not.toHaveBeenCalled();

    const overlay = host!.querySelector(".search-overlay")!;
    await act(async () => {
      overlay.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(onClose).toHaveBeenCalledTimes(1);

    root.unmount();
  });

  it("does not dismiss a resizable dialog when a pointer drag starts inside and ends on the backdrop", async () => {
    const onClose = vi.fn();
    const root = await mount(
      <Overlay label="Test dialog" onClose={onClose} resizable={{ width: 800, height: 640 }}>
        <p>Resize grip</p>
      </Overlay>,
    );
    const panel = host!.querySelector(".search-panel")!;
    const backdrop = host!.querySelector(".search-overlay")!;
    await act(async () => {
      panel.dispatchEvent(new Event("pointerdown", { bubbles: true }));
      backdrop.dispatchEvent(new Event("pointerup", { bubbles: true }));
      backdrop.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(onClose).not.toHaveBeenCalled();

    await act(async () => {
      backdrop.dispatchEvent(new Event("pointerdown", { bubbles: true }));
      backdrop.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(onClose).toHaveBeenCalledTimes(1);
    root.unmount();
  });

  it("calls onClose on Escape fired from an element inside the panel, and prevents the default (decided, owner Q14, 23 Nov 2026)", async () => {
    const onClose = vi.fn();
    const root = await mount(
      <Overlay label="Escape" onClose={onClose}>
        <input aria-label="field" />
      </Overlay>,
    );

    const input = host!.querySelector("input")!;
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    await act(async () => {
      input.dispatchEvent(event);
    });
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(event.defaultPrevented, "the shell's handled Escape is prevented so the browser default (e.g. exit fullscreen) does not also fire").toBe(true);

    root.unmount();
  });

  it("focuses the element pointed to by initialFocusRef on mount", async () => {
    function Harness() {
      const secondRef = useRef<HTMLInputElement | null>(null);
      return (
        <Overlay label="Test dialog" onClose={vi.fn()} initialFocusRef={secondRef}>
          <input aria-label="first" />
          <input aria-label="second" ref={secondRef} />
        </Overlay>
      );
    }

    const root = await mount(<Harness />);
    const second = host!.querySelector<HTMLInputElement>('input[aria-label="second"]')!;
    expect(document.activeElement).toBe(second);

    root.unmount();
  });

  it("focuses the first focusable element when no initialFocusRef is given", async () => {
    const root = await mount(
      <Overlay label="Test dialog" onClose={vi.fn()}>
        <input aria-label="first" />
        <input aria-label="second" />
      </Overlay>,
    );

    const first = host!.querySelector<HTMLInputElement>('input[aria-label="first"]')!;
    expect(document.activeElement).toBe(first);

    root.unmount();
  });

  it("traps focus: Tab on the last focusable wraps to the first, Shift+Tab on the first wraps to the last", async () => {
    const root = await mount(
      <Overlay label="Test dialog" onClose={vi.fn()}>
        <button type="button">first</button>
        <button type="button">middle</button>
        <button type="button">last</button>
      </Overlay>,
    );

    const buttons = host!.querySelectorAll<HTMLButtonElement>("button");
    const first = buttons[0];
    const last = buttons[2];

    // Initial focus landed on `first`; move it to `last` before exercising Tab.
    await act(async () => {
      last.focus();
    });
    expect(document.activeElement).toBe(last);

    await act(async () => {
      last.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    });
    expect(document.activeElement).toBe(first);

    await act(async () => {
      first.dispatchEvent(
        new KeyboardEvent("keydown", { key: "Tab", bubbles: true, shiftKey: true }),
      );
    });
    expect(document.activeElement).toBe(last);

    root.unmount();
  });

  async function tab(from: Element, shiftKey = false) {
    await act(async () => { from.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", shiftKey, bubbles: true })); });
  }

  it("counts a disclosure summary as a tab stop and keeps the contents of a closed disclosure out", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <button type="button" data-id="first">first</button>
      <details>
        <summary data-id="summary">report</summary>
        <a href="#inside" data-id="inside">inside</a>
        <button type="button" data-id="inside-button">inside button</button>
      </details>
    </Overlay>);
    try {
      const at = (id: string) => host!.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
      expect(document.activeElement).toBe(at("first"));
      // The summary is the last tab stop: Shift+Tab from the first wraps onto it, Tab from it wraps home.
      await tab(at("first"), true);
      expect(document.activeElement).toBe(at("summary"));
      await tab(at("summary"));
      expect(document.activeElement).toBe(at("first"));
    } finally { await act(async () => root.unmount()); }
  });

  it("reaches the controls of a disclosure once it is open", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <button type="button" data-id="first">first</button>
      <details open>
        <summary data-id="summary">report</summary>
        <button type="button" data-id="inside-button">inside button</button>
      </details>
    </Overlay>);
    try {
      const at = (id: string) => host!.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
      await tab(at("first"), true);
      expect(document.activeElement).toBe(at("inside-button"));
      await tab(at("inside-button"));
      expect(document.activeElement).toBe(at("first"));
    } finally { await act(async () => root.unmount()); }
  });

  it("does not count a summary that is not the first summary of its details, nor one outside details", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <button type="button" data-id="first">first</button>
      <summary data-id="loose">loose</summary>
      <details open>
        <summary data-id="real">real</summary>
        <summary data-id="second">second</summary>
      </details>
    </Overlay>);
    try {
      const at = (id: string) => host!.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
      await tab(at("first"), true);
      expect(document.activeElement).toBe(at("real"));
    } finally { await act(async () => root.unmount()); }
  });

  it("skips display:none and visibility:hidden elements", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <button type="button" data-id="first">first</button>
      <button type="button" data-id="last">last</button>
      <div style={{ display: "none" }}><button type="button" data-id="gone">gone</button></div>
      <button type="button" style={{ visibility: "hidden" }} data-id="invisible">invisible</button>
    </Overlay>);
    try {
      const at = (id: string) => host!.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
      await tab(at("first"), true);
      expect(document.activeElement).toBe(at("last"));
    } finally { await act(async () => root.unmount()); }
  });

  it("counts contenteditable regions and media with controls, but not contenteditable=false", async () => {
    const root = await mount(<Overlay label="Test dialog" onClose={vi.fn()}>
      <button type="button" data-id="first">first</button>
      <div contentEditable={false} suppressContentEditableWarning data-id="locked">locked</div>
      <div contentEditable="true" suppressContentEditableWarning data-id="editable">editable</div>
      <audio controls data-id="audio" />
      <video controls data-id="video" />
      <audio data-id="bare-audio" />
    </Overlay>);
    try {
      const at = (id: string) => host!.querySelector<HTMLElement>(`[data-id="${id}"]`)!;
      await tab(at("first"), true);
      expect(document.activeElement).toBe(at("video"));
      await tab(at("video"));
      expect(document.activeElement).toBe(at("first"));
    } finally { await act(async () => root.unmount()); }
  });

  it("restores focus to the previously focused element after unmount", async () => {
    const outside = document.createElement("button");
    outside.textContent = "outside";
    document.body.appendChild(outside);
    outside.focus();
    expect(document.activeElement).toBe(outside);

    const root = await mount(
      <Overlay label="Test dialog" onClose={vi.fn()}>
        <button type="button">inside</button>
      </Overlay>,
    );
    expect(document.activeElement).toBe(host!.querySelector("button"));

    await act(async () => {
      root.unmount();
    });
    expect(document.activeElement).toBe(outside);

    outside.remove();
  });

  // WP-51.6: an automatic open (the missing-name wizard) has only the body as its opener.
  it("leaves focus on the body when the opener was the body and no restoreFocusRef is given", async () => {
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    const root = await mount(<Overlay label="Automatic dialog" onClose={vi.fn()}><button type="button">inside</button></Overlay>);
    expect(document.activeElement).toBe(host!.querySelector("button"));
    await act(async () => { root.unmount(); });
    expect(document.activeElement).toBe(document.body);
  });

  it("restores focus to restoreFocusRef, not the body, when the opener was the body", async () => {
    const fallback = document.createElement("button");
    fallback.textContent = "Commands";
    document.body.appendChild(fallback);
    (document.activeElement as HTMLElement | null)?.blur();
    expect(document.activeElement).toBe(document.body);
    const root = await mount(<Overlay label="Automatic dialog" restoreFocusRef={{ current: fallback }} onClose={vi.fn()}>
      <button type="button">inside</button>
    </Overlay>);
    expect(document.activeElement).toBe(host!.querySelector("button"));
    await act(async () => { root.unmount(); });
    expect(document.activeElement).toBe(fallback);
    fallback.remove();
  });

  it("lets an opted-in dialog resize from the keyboard without losing focus containment or Escape", async () => {
    const outside = document.createElement("button");
    document.body.appendChild(outside);
    outside.focus();
    const onClose = vi.fn();
    const root = await mount(
      <Overlay label="Resizable" onClose={onClose} resizable={{ width: 900, height: 620 }}>
        <input aria-label="first" />
      </Overlay>,
    );
    const panel = host!.querySelector<HTMLElement>(".search-panel")!;
    const handle = host!.querySelector<HTMLButtonElement>(".overlay-resize-key")!;
    expect(panel.classList.contains("search-panel-resizable")).toBe(true);
    expect(host!.querySelector(".search-overlay")?.classList.contains("search-overlay-resizable")).toBe(true);
    expect(handle.getAttribute("aria-label")).toMatch(/resize.*arrow/i);
    expect(document.activeElement).toBe(host!.querySelector("input"));

    vi.spyOn(panel, "getBoundingClientRect")
      .mockReturnValueOnce({ width: 500, height: 300 } as DOMRect)
      .mockReturnValue({ width: 524, height: 300 } as DOMRect);
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true })));
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true })));
    expect(panel.style.width).toBe("524px");
    expect(panel.style.height).toBe("324px");

    handle.focus();
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true })));
    expect(document.activeElement).toBe(host!.querySelector("input"));
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
    expect(onClose).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
    expect(document.activeElement).toBe(outside);
    outside.remove();
  });

  it("uses layout pixels when resizing under application zoom", async () => {
    const previous = document.documentElement.style.getPropertyValue("--app-ui-scale");
    document.documentElement.style.setProperty("--app-ui-scale", "1.5");
    const root = await mount(
      <Overlay label="Test dialog" onClose={vi.fn()} resizable={{ width: 900, height: 620 }}>
        <p>zoomed dialog</p>
      </Overlay>,
    );
    try {
      const panel = host!.querySelector<HTMLElement>(".search-panel")!;
      const handle = host!.querySelector<HTMLButtonElement>(".overlay-resize-key")!;
      vi.spyOn(panel, "getBoundingClientRect")
        .mockReturnValueOnce({ width: 600, height: 450 } as DOMRect)
        .mockReturnValue({ width: 564, height: 450 } as DOMRect);
      await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true })));
      expect(panel.style.width).toBe("376px"); // 600 visual px / 1.5 - 24 layout px
      await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true })));
      expect(panel.style.height).toBe("276px"); // 450 / 1.5 - 24
    } finally {
      await act(async () => root.unmount());
      if (previous) document.documentElement.style.setProperty("--app-ui-scale", previous);
      else document.documentElement.style.removeProperty("--app-ui-scale");
    }
  });

  it("clamps keyboard resizing to the viewport and offers a native pointer grip with contained scrolling", async () => {
    const root = await mount(
      <Overlay label="Bounds" onClose={vi.fn()} resizable={{ width: 900, height: 620 }}>
        <p>long content</p>
      </Overlay>,
    );
    const panel = host!.querySelector<HTMLElement>(".search-panel")!;
    const handle = host!.querySelector<HTMLButtonElement>(".overlay-resize-key")!;
    vi.spyOn(panel, "getBoundingClientRect")
      .mockReturnValueOnce({ width: window.innerWidth - 35, height: window.innerHeight - 35 } as DOMRect)
      .mockReturnValue({ width: window.innerWidth - 32, height: window.innerHeight - 35 } as DOMRect);
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true })));
    expect(panel.style.width).toBe(`${window.innerWidth - 32}px`);
    await act(async () => handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true })));
    expect(panel.style.width).toBe(`${window.innerWidth - 32}px`);
    expect(panel.style.height).toBe(`${window.innerHeight - 32}px`);
    const css = readFileSync("src/styles.css", "utf8");
    const rule = css.match(/\.search-panel-resizable \{([^}]*)\}/)?.[1] ?? "";
    expect(rule).toMatch(/resize:\s*both/);
    expect(rule).toMatch(/overflow:\s*auto/);
    expect(rule).toMatch(/max-width:\s*100%/);
    expect(rule).toMatch(/max-height:\s*100%/);
    await act(async () => root.unmount());
  });

  it("does not call onClose for Escape fired after unmount", async () => {
    const onClose = vi.fn();
    const root = await mount(
      <Overlay label="Test dialog" onClose={onClose}>
        <button type="button">inside</button>
      </Overlay>,
    );

    await act(async () => {
      root.unmount();
    });

    await act(async () => {
      document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(onClose).not.toHaveBeenCalled();
  });
});


describe("retained modal foreground", () => {
  it("falls back when a remembered control becomes disabled while suspended", async () => {
    function Retained({ active, disabled }: { active: boolean; disabled: boolean }) {
      return <><main><button>Page</button></main><ModalForeground active={active}><div hidden={!active}>
        <Overlay label="Test dialog" onClose={vi.fn()}><button disabled={disabled}>Remembered</button><button>Available</button></Overlay>
      </div></ModalForeground></>;
    }
    const root = await mount(<Retained active disabled={false} />);
    try {
      expect(document.activeElement?.textContent).toBe("Remembered");
      await act(async () => root.render(<Retained active={false} disabled />));
      await act(async () => host!.querySelector<HTMLButtonElement>("main button")!.focus());
      await act(async () => root.render(<Retained active disabled />));
      expect(document.activeElement?.textContent).toBe("Available");
      expect(host!.querySelector("main")!.closest("[inert]")).not.toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("suspends a retained stack, preserves draft/focus/order, and restores its original opener", async () => {
    const outside = document.createElement("button");
    document.body.appendChild(outside);
    outside.focus();
    function Stack({ active, upper = true }: { active: boolean; upper?: boolean }) {
      return <><main><button>Page</button></main><ModalForeground active={active}>
        <div hidden={!active}>
          <Overlay label="Lower" onClose={vi.fn()}><input aria-label="Lower draft" defaultValue="kept" /></Overlay>
          {upper && <Overlay label="Upper" onClose={vi.fn()}><input aria-label="Upper draft" defaultValue="kept too" /><button>Last</button></Overlay>}
        </div>
      </ModalForeground></>;
    }
    const root = await mount(<Stack active />);
    const globalHost = document.createElement("div");
    const globalRoot = createRoot(globalHost);
    try {
      const lower = host!.querySelector<HTMLInputElement>('[aria-label="Lower draft"]')!;
      const upper = host!.querySelector<HTMLInputElement>('[aria-label="Upper draft"]')!;
      const last = host!.querySelector<HTMLButtonElement>('[aria-label="Upper"] button')!;
      await act(async () => last.focus());
      expect(document.activeElement).toBe(last);
      await act(async () => root.render(<Stack active={false} />));
      expect(host!.querySelector("main")!.closest("[inert]")).toBeNull();
      expect(document.activeElement?.closest("[hidden]")).toBeNull();
      expect(host!.querySelector('[aria-label="Upper draft"]')).toBe(upper);
      // A normal global modal still isolates the foreground page while this stack is paused.
      document.body.appendChild(globalHost);
      await act(async () => globalRoot.render(<Overlay label="Global" onClose={vi.fn()}><button>Global control</button></Overlay>));
      expect(host!.closest("[inert]")).not.toBeNull();
      await act(async () => root.render(<Stack active />));
      expect(document.activeElement).toBe(globalHost.querySelector("button"));
      expect(last.closest("[inert]")).not.toBeNull();
      await act(async () => globalRoot.unmount()); globalHost.remove();
      expect(host!.closest("[inert]")).toBeNull();
      expect(document.activeElement).toBe(last);
      expect(host!.querySelector("main")!.closest("[inert]")).not.toBeNull();
      expect(lower.closest("[inert]")).not.toBeNull();
      expect(last.closest("[inert]")).toBeNull();
      expect(upper.value).toBe("kept too"); expect(lower.value).toBe("kept");
      await act(async () => last.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true })));
      expect(document.activeElement).toBe(upper);
      await act(async () => root.render(<Stack active upper={false} />));
      expect(document.activeElement).toBe(lower);
      expect(host!.querySelector("main")!.closest("[inert]")).not.toBeNull();
      await act(async () => root.unmount());
      expect(outside.closest("[inert]")).toBeNull();
      expect(document.activeElement).toBe(outside);
    } finally {
      await act(async () => { globalRoot.unmount(); root.unmount(); });
      globalHost.remove(); outside.remove();
    }
  });

  it("keeps nested scopes inactive until both owners foreground them", async () => {
    function Scopes({ outer, inner }: { outer: boolean; inner: boolean }) {
      return <><main><button>Page</button></main><ModalForeground active={outer}>
        <ModalForeground active={inner}><Overlay label="Test dialog" onClose={vi.fn()}><button>Dialog</button></Overlay></ModalForeground>
      </ModalForeground></>;
    }
    const root = await mount(<Scopes outer={false} inner />);
    try {
      expect(host!.querySelector("main")!.closest("[inert]")).toBeNull();
      await act(async () => root.render(<Scopes outer inner={false} />));
      expect(host!.querySelector("main")!.closest("[inert]")).toBeNull();
      await act(async () => root.render(<Scopes outer inner />));
      expect(host!.querySelector("main")!.closest("[inert]")).not.toBeNull();
      await act(async () => root.render(<Scopes outer={false} inner />));
      expect(host!.querySelector("main")!.closest("[inert]")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
});


it("resumes modal stack order by opening time rather than retained DOM order", async () => {
  function Stack({ active, upper = false }: { active: boolean; upper?: boolean }) {
    return <><main><button>Page</button></main><ModalForeground active={active}><div hidden={!active}>
      {upper && <Overlay key="upper" label="Upper" onClose={vi.fn()}><button>Upper control</button></Overlay>}
      <Overlay key="lower" label="Lower" onClose={vi.fn()}><button>Lower control</button></Overlay>
    </div></ModalForeground></>;
  }
  const root = await mount(<Stack active />);
  try {
    await act(async () => root.render(<Stack active upper />));
    const upper = host!.querySelector<HTMLElement>('[aria-label="Upper"] button')!;
    expect(document.activeElement).toBe(upper);
    await act(async () => root.render(<Stack active={false} upper />));
    await act(async () => root.render(<Stack active upper />));
    expect(document.activeElement).toBe(upper);
    expect(upper.closest("[inert]")).toBeNull();
    expect(host!.querySelector('[aria-label="Lower"]')!.closest("[inert]")).not.toBeNull();
    // Removing a paused upper owner must leave the retained lower lease resumable.
    await act(async () => root.render(<Stack active={false} />));
    expect(host!.querySelector("main")!.closest("[inert]")).toBeNull();
    await act(async () => root.render(<Stack active />));
    expect(document.activeElement).toBe(host!.querySelector('[aria-label="Lower"] button'));
  } finally { await act(async () => root.unmount()); }
});
