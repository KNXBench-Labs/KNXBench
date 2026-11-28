/** Runs the once-per-project-session missing-name check after a project load (WP-51.3b). */
import { useEffect, useRef, useState } from "react";
import { autoOpenKey, createAutoOpenTracker, hasEligibleCandidates, shouldAutoOpen, type AutoOpenTree } from "./autoOpen";
import { scanMissingNames } from "./client";
import { openFileDialogCount, subscribeFileDialogs } from "../../filePicker";

/** What blocks an automatic open right now; read when the scan answers, not when it started. */
export type AutoOpenGate = Readonly<{ overlayOpen: boolean; saving: boolean }>;

export type MissingNamesAutoOpenOptions = Readonly<{
  /** Key of the project the App shows now, or null without one. */
  currentKey: () => string | null;
  gate: () => AutoOpenGate;
  /** Opens the wizard in its automatic form (with the Later button). */
  open: () => void;
  scan?: typeof scanMissingNames;
  /** Open picker dialogs (default: the shared `filePicker` counter) and its change feed. */
  fileDialogs?: Readonly<{ count: () => number; subscribe: (listener: () => void) => () => void }>;
}>;

/**
 * Returns the check to run when a project lands. The cheap one-item scan is
 * silent on every failure; its answer opens the wizard only if the same
 * project is still shown, nothing else is open or saving, the project is not
 * read-only (Q17), no picker dialog is open (51.3g: it then waits for the last one to close), and this project session has not opened it automatically before.
 */
export function useMissingNamesAutoOpen(options: MissingNamesAutoOpenOptions): (tree: AutoOpenTree) => void {
  const latest = useRef(options);
  latest.current = options;
  const [tracker] = useState(createAutoOpenTracker);
  const mounted = useRef(true);
  useEffect(() => { mounted.current = true; return () => { mounted.current = false; }; }, []);
  const check = useRef((tree: AutoOpenTree) => {
    const key = autoOpenKey(tree);
    const scan = latest.current.scan ?? scanMissingNames;
    let pending: Promise<Awaited<ReturnType<typeof scanMissingNames>>>;
    try { pending = scan({ offset: 0, limit: 1 }); } catch { return; }
    const dialogs = latest.current.fileDialogs ?? { count: openFileDialogCount, subscribe: subscribeFileDialogs };
    const attempt = (readOnly: boolean | undefined): boolean => {
      const now = latest.current;
      if (!mounted.current || now.currentKey() !== key) return true;
      const { overlayOpen, saving } = now.gate();
      const fileDialogsOpen = dialogs.count();
      if (!shouldAutoOpen({ key, openedFor: tracker.openedFor(), overlayOpen, saving, readOnly, fileDialogsOpen })) {
        // Only a file dialog is worth waiting for; other blockers keep today's give-up rule.
        return !(fileDialogsOpen > 0 && !overlayOpen && !saving && tracker.openedFor() !== key && !readOnly);
      }
      tracker.markOpened(key);
      now.open();
      return true;
    };
    void pending.then((result) => {
      if (!mounted.current || latest.current.currentKey() !== key || !hasEligibleCandidates(result)) return;
      if (attempt(result.readOnly)) return;
      const unsubscribe = dialogs.subscribe(() => { if (dialogs.count() === 0 && attempt(result.readOnly)) unsubscribe(); });
    }, () => {});
  });
  return check.current;
}
