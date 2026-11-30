//! Two ways to pick a project file: native OS dialogs
//! (`@tauri-apps/plugin-dialog`, only functional inside the Tauri shell —
//! `window.__TAURI__` marks that) and the server-mount picker
//! (`FsPicker.tsx`) for the plain web build. `App.tsx` calls these
//! instead of choosing between the two itself.
//!
//! Native dialogs start in the desktop shell's default dialog directory
//! (`default_dialog_directory`, the same policy as its Rust-side dialogs), so
//! an AppImage never opens one inside its read-only mount. When the shell
//! reports none or the query fails, the dialog keeps the toolkit default.
//!
//! Every dialog opened here is counted (`openFileDialogCount`) so the missing-name
//! auto-open gate (WP-51.3g) can wait for it; native `<input type="file">` choosers are counted by
//! `nativeChooserTracker.ts` (WP-51.5b) through `trackExternalDialog`.
import { invoke } from "@tauri-apps/api/core";
import { join } from "@tauri-apps/api/path";
import { open as tauriOpen, save as tauriSave } from "@tauri-apps/plugin-dialog";
import { openMountPicker, saveMountPicker } from "./FsPicker";

interface Filter {
  name: string;
  extensions: string[];
}

let openDialogs = 0;
const dialogListeners = new Set<() => void>();

/** Number of picker dialogs (native or server-mount) open right now. */
export function openFileDialogCount(): number {
  return openDialogs;
}

/** Calls `listener` whenever the open-dialog count changes; returns the unsubscribe function. */
export function subscribeFileDialogs(listener: () => void): () => void {
  dialogListeners.add(listener);
  return () => { dialogListeners.delete(listener); };
}

/** Tells every listener, isolating a throwing one so the count and the pick result stay intact. */
function notifyDialogListeners(): void {
  dialogListeners.forEach((listener) => { try { listener(); } catch { /* a bad listener must not break the picker */ } });
}

/** Counts `pick` as an open dialog until it settles; the count never goes below zero. */
async function counted<T>(pick: () => Promise<T>): Promise<T> {
  openDialogs += 1;
  try {
    notifyDialogListeners();
    return await pick();
  } finally {
    openDialogs = Math.max(0, openDialogs - 1);
    notifyDialogListeners();
  }
}

/** Counts a dialog opened elsewhere until the returned function runs; ending twice is harmless. */
export function trackExternalDialog(): () => void {
  openDialogs += 1;
  notifyDialogListeners();
  let ended = false;
  return () => {
    if (ended) return;
    ended = true;
    openDialogs = Math.max(0, openDialogs - 1);
    notifyDialogListeners();
  };
}

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI__" in window;
}

/** The shell's start folder for native dialogs, or null; never throws. */
async function defaultDialogDirectory(): Promise<string | null> {
  try {
    const directory = await invoke<string | null>("default_dialog_directory");
    return typeof directory === "string" && directory !== "" ? directory : null;
  } catch {
    return null;
  }
}

/** `defaultName` inside the start folder, or the bare name as before. */
async function saveDefaultPath(defaultName: string): Promise<string> {
  const directory = await defaultDialogDirectory();
  if (directory === null) return defaultName;
  try {
    return await join(directory, defaultName);
  } catch {
    return defaultName;
  }
}

export function pickOpenPath(filters: Filter[]): Promise<string | null> {
  return counted(() => pickOpenPathUncounted(filters));
}

async function pickOpenPathUncounted(filters: Filter[]): Promise<string | null> {
  if (isTauri()) {
    const directory = await defaultDialogDirectory();
    const path = await tauriOpen(
      directory === null ? { multiple: false, filters } : { multiple: false, filters, defaultPath: directory },
    );
    return typeof path === "string" ? path : null;
  }
  return openMountPicker(filters);
}

export function pickSavePath(filters: Filter[], defaultName: string): Promise<string | null> {
  return counted(() => pickSavePathUncounted(filters, defaultName));
}

async function pickSavePathUncounted(filters: Filter[], defaultName: string): Promise<string | null> {
  if (isTauri()) {
    const path = await tauriSave({ filters, defaultPath: await saveDefaultPath(defaultName) });
    return typeof path === "string" ? path : null;
  }
  return saveMountPicker(defaultName);
}
