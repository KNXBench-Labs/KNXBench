/** Shares modal focus, background isolation, dismissal and viewport resizing. */
import { useEffect, useRef, useState } from "react";
import type { KeyboardEvent, ReactNode, RefObject } from "react";
import { useTranslate } from "./i18n";
import { canRestoreModalFocus, isolateModalBackground } from "./modalIsolation";
import { useModalForeground } from "./ModalForeground";

const VIEWPORT_PADDING = 16;
const RESIZE_STEP = 24;
const MIN_RESIZE_WIDTH = 320;
const MIN_RESIZE_HEIGHT = 256;

export interface OverlayResize {
  width: number;
  height: number;
}

/**
 * The one modal overlay shell (T31, closing D9 / KNOWN_LIMITATIONS.md §20).
 *
 * Owns what every overlay in this application shares: the
 * `.search-overlay`/`.search-panel` structure, `role="dialog"`, dismissal
 * by backdrop click and by `Escape`, initial focus, a focus trap, and
 * focus restoration on close. It owns nothing about lists — highlight
 * state, arrow-key traversal and `Enter` activation genuinely differ
 * between the Search, Command Palette and Catalog Browser dialogs and
 * stay with them.
 *
 * Decided policy (owner Q16, 23 Nov 2026, WP-49.5): NO page/body scroll lock —
 * the inert/`aria-hidden` background isolation stays as the only mechanism, and
 * the absence of an additional scroll lock is deliberate policy, not an
 * unrestricted modal-pattern claim.
 */
export const FOCUSABLE_SELECTOR = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  '[tabindex]:not([tabindex="-1"])',
  // Natively focusable without a tabindex. Only the first summary of a
  // details element is its disclosure control.
  "details > summary:first-of-type",
  '[contenteditable]:not([contenteditable="false"])',
  "audio[controls]",
  "video[controls]",
].join(", ");

/**
 * Whether the element takes part in layout and, inside a closed disclosure,
 * is that disclosure's own summary. The panel itself is the stop of the walk.
 */
function isTabbable(el: HTMLElement, panel: HTMLElement): boolean {
  if (el.closest("[hidden], [inert], [aria-hidden='true']")) return false;
  const { visibility } = getComputedStyle(el);
  if (visibility === "hidden" || visibility === "collapse") return false;
  for (let node: HTMLElement | null = el, child: HTMLElement | null = null; node && node !== panel; child = node, node = node.parentElement) {
    if (getComputedStyle(node).display === "none") return false;
    // A closed details renders its first summary and nothing else.
    if (node instanceof HTMLDetailsElement && !node.open && child && child !== node.querySelector(":scope > summary")) return false;
  }
  return true;
}

function focusableIn(panel: HTMLElement): HTMLElement[] {
  return Array.from(panel.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter((el) => isTabbable(el, panel));
}

/**
 * The dialog's accessible name comes from EXACTLY ONE source (decided contract,
 * owner Q15, 23 Nov 2026, WP-49.5): either a visible `labelledBy` id or a direct
 * `label`. The exclusive union makes an Overlay with neither (or both) a compile
 * error, so the source scan for that case is gone from `overlayNames.test.ts`;
 * that test keeps the runtime dangling-`labelledBy`-id check, which types cannot
 * prove.
 */
export type OverlayName =
  | { label: string; labelledBy?: never }
  | { labelledBy: string; label?: never };

export default function Overlay(props: OverlayName & {
  className?: string;
  initialFocusRef?: RefObject<HTMLElement | null>;
  /** Used only when the opening trigger disappeared with the dismissed draft. */
  restoreFocusRef?: RefObject<HTMLElement | null>;
  /** Opt-in shared dimensions. CSS also caps the panel at the viewport edge. */
  resizable?: OverlayResize;
  onClose: () => void;
  children: ReactNode;
}) {
  const { labelledBy, label, className, initialFocusRef, resizable, onClose, children } = props;
  const panelRef = useRef<HTMLDivElement | null>(null);
  const pointerStartedInsideRef = useRef(false);
  const t = useTranslate();
  const [size, setSize] = useState(() => ({ width: resizable?.width ?? 0, height: resizable?.height ?? 0 }));

  const foreground = useModalForeground();
  const leaseRef = useRef<ReturnType<typeof isolateModalBackground> | null>(null);
  const lastFocusRef = useRef<HTMLElement | null>(null);
  // The opener is read during render: a child's `autoFocus` or mount effect moves focus into the
  // dialog during the commit, before this component's own effect runs.
  const [opener] = useState(() => (typeof document === "undefined" ? null : document.activeElement as HTMLElement | null));

  // Keep the original opener and stack position for the whole retained lifetime.
  // Foreground changes suspend isolation, not the dialog or its draft/operation.
  useEffect(() => {
    const previous = opener;
    const panel = panelRef.current;
    const focus = () => {
      if (!panel) return;
      const candidates = [lastFocusRef.current, initialFocusRef?.current, ...focusableIn(panel), panel];
      for (const target of candidates) {
        if (!target || !panel.contains(target) || !canRestoreModalFocus(target) || !isTabbable(target, panel)) continue;
        target.focus();
        // A remembered or explicit target can become disabled or unfocusable.
        // Keep trying until focus really lands; the panel is the final fallback.
        if (document.activeElement === target) return;
      }
    };
    const lease = panel ? isolateModalBackground(panel, focus, foreground) : null;
    leaseRef.current = lease;
    return () => {
      leaseRef.current = null;
      if (!lease?.release()) return;
      // The body is no focus owner: an opener that was only the body (an automatic open) falls back too.
      const target = previous?.isConnected && previous !== previous.ownerDocument.body ? previous : props.restoreFocusRef?.current;
      if (canRestoreModalFocus(target)) target.focus();
    };
  }, []);

  useEffect(() => { leaseRef.current?.setActive(foreground); }, [foreground]);

  function resizeFromKeyboard(e: KeyboardEvent<HTMLButtonElement>) {
    const delta = {
      ArrowLeft: [-RESIZE_STEP, 0], ArrowRight: [RESIZE_STEP, 0],
      ArrowUp: [0, -RESIZE_STEP], ArrowDown: [0, RESIZE_STEP],
    }[e.key];
    if (!delta || !panelRef.current) return; // Tab and Escape still reach the shared focus trap.
    e.preventDefault();
    e.stopPropagation();
    // Read the rendered box, not the initial prop: native pointer resizing
    // changes the element's used size without updating React state.
    // The application's root CSS zoom scales DOMRect measurements, but style
    // widths and viewport caps are layout pixels. Keep those units together.
    const configuredScale = Number.parseFloat(
      getComputedStyle(document.documentElement).getPropertyValue("--app-ui-scale"),
    );
    const scale = Number.isFinite(configuredScale) && configuredScale > 0 ? configuredScale : 1;
    const box = panelRef.current.getBoundingClientRect();
    const maxWidth = Math.max(1, window.innerWidth / scale - 2 * VIEWPORT_PADDING);
    const maxHeight = Math.max(1, window.innerHeight / scale - 2 * VIEWPORT_PADDING);
    setSize({
      width: Math.min(maxWidth, Math.max(Math.min(MIN_RESIZE_WIDTH, maxWidth), (box.width / scale || size.width) + delta[0])),
      height: Math.min(maxHeight, Math.max(Math.min(MIN_RESIZE_HEIGHT, maxHeight), (box.height / scale || size.height) + delta[1])),
    });
  }

  function handleKeyDown(e: KeyboardEvent<HTMLDivElement>) {
    if (e.key === "Escape") {
      // Decided 23 Nov 2026 (owner Q14, WP-49.5): preventDefault in addition to
      // stopPropagation/onClose, so the browser's own Escape action (e.g. leaving
      // fullscreen) does not also fire. This marks the event for LATER observers
      // only — it does not retroactively inform capture listeners that already ran.
      e.preventDefault();
      e.stopPropagation();
      onClose();
      return;
    }
    if (e.key !== "Tab") return;
    const panel = panelRef.current;
    if (!panel) return;
    const items = focusableIn(panel);
    if (items.length === 0) {
      // Nothing to move to, so Tab must not leave the dialog either.
      e.preventDefault();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    const active = document.activeElement as HTMLElement | null;
    const inside = active !== null && panel.contains(active);
    if (e.shiftKey && (!inside || active === first)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && (!inside || active === last)) {
      e.preventDefault();
      first.focus();
    }
  }

  return (
    <div
      className={resizable ? "search-overlay search-overlay-resizable" : "search-overlay"}
      onPointerDownCapture={(e) => { pointerStartedInsideRef.current = e.target !== e.currentTarget; }}
      onClick={(e) => {
        // A native resize drag can release on the backdrop. Its ensuing click
        // is not an intentional dismissal, even though the click targets us.
        if (e.target === e.currentTarget && !pointerStartedInsideRef.current) onClose();
        pointerStartedInsideRef.current = false;
      }}
    >
      <div
        ref={panelRef}
        className={["search-panel", className, resizable && "search-panel-resizable"].filter(Boolean).join(" ")}
        style={resizable ? { width: `${size.width}px`, height: `${size.height}px` } : undefined}
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        aria-label={label}
        tabIndex={-1}
        onClick={(e) => e.stopPropagation()}
        onFocusCapture={(e) => { if (e.target instanceof HTMLElement) lastFocusRef.current = e.target; }}
        onKeyDown={handleKeyDown}
      >
        {children}
        {resizable && (
          <button
            type="button"
            className="overlay-resize-key"
            aria-label={t("overlay.resizeHandle")}
            title={t("overlay.resizeHandle")}
            onKeyDown={resizeFromKeyboard}
          ><span aria-hidden="true">⤢</span></button>
        )}
      </div>
    </div>
  );
}
