/** Counts native file-input choosers as open dialogs for the wizard auto-open gate. */
import { trackExternalDialog } from "./filePicker";

const isFileInput = (target: EventTarget | null): target is HTMLInputElement =>
  typeof HTMLInputElement !== "undefined" && target instanceof HTMLInputElement && target.type === "file";

/**
 * A browser gives no "chooser opened" event, so a click on a file input starts the count. It ends on
 * `change`, `cancel`, window focus or any later page input; a click that was cancelled opens none.
 * Returns the uninstall function.
 */
export function installNativeChooserTracking(doc: Document = document, win: Window = window): () => void {
  const active = new Map<HTMLInputElement, () => void>();
  const end = (input: HTMLInputElement): void => {
    active.get(input)?.();
    active.delete(input);
  };
  const onClick = (event: Event): void => {
    const input = event.target;
    if (!isFileInput(input) || input.disabled || active.has(input)) return;
    // The default action is final only after every handler ran; a cancelled click opens no chooser.
    win.setTimeout(() => {
      if (event.defaultPrevented || active.has(input) || !input.isConnected) return;
      active.set(input, trackExternalDialog());
    }, 0);
  };
  // An open native chooser is modal: any page input proves none is open, so a count never outlives it.
  const onInput = (): void => { [...active.keys()].forEach(end); };
  const onEnd = (event: Event): void => { if (isFileInput(event.target)) end(event.target); };
  const onFocus = (): void => { [...active.keys()].forEach(end); };
  doc.addEventListener("click", onClick, true);
  doc.addEventListener("change", onEnd, true);
  doc.addEventListener("cancel", onEnd, true);
  win.addEventListener("focus", onFocus);
  doc.addEventListener("pointerdown", onInput, true);
  doc.addEventListener("keydown", onInput, true);
  return () => {
    doc.removeEventListener("click", onClick, true);
    doc.removeEventListener("change", onEnd, true);
    doc.removeEventListener("cancel", onEnd, true);
    win.removeEventListener("focus", onFocus);
    doc.removeEventListener("pointerdown", onInput, true);
    doc.removeEventListener("keydown", onInput, true);
    [...active.keys()].forEach(end);
  };
}
