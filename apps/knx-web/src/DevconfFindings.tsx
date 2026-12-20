/** Read-only findings view: checks the stored document against a module and optional directory. */
import { useLayoutEffect, useRef, useState } from "react";
import { useTranslate } from "./i18n";
import type { ComObjectNode } from "./bindings/ComObjectNode";
import { LinkedGroupAddresses } from "./DevconfLinkedGas";
import { FINDING_CLASSES, MAX_DIRECTORY_BYTES, MAX_MODULE_BYTES, validateDevconf, type DevconfValidation, type FindingClass } from "./features/devconf/validateClient";

const COUNT_KEY: Record<FindingClass, "invalid" | "unresolved" | "warnings" | "resolved"> = { invalid: "invalid", unresolved: "unresolved", warning: "warnings", resolved: "resolved" };

async function readFile(file: File, limit: number): Promise<Uint8Array | null> {
  if (file.size > limit) return null;
  return new Uint8Array(await file.arrayBuffer());
}

/** The parent keys this view by the stored document's identity and revision. */
export default function DevconfFindings({ document, comObjects }: { document: Uint8Array | null; comObjects: readonly ComObjectNode[] }) {
  const t = useTranslate();
  const [moduleFile, setModuleFile] = useState<File | null>(null);
  const [directoryFile, setDirectoryFile] = useState<File | null>(null);
  const [result, setResult] = useState<DevconfValidation | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const active = useRef<AbortController | null>(null);
  useLayoutEffect(() => () => active.current?.abort(), []);
  if (!document) return null;

  const selectionChanged = () => {
    active.current?.abort();
    active.current = null;
    setBusy(false); setError(null); setResult(null);
  };

  const run = async () => {
    if (!moduleFile || active.current) return;
    const request = new AbortController();
    active.current = request;
    const { signal } = request;
    setBusy(true); setError(null); setResult(null);
    try {
      const module = await readFile(moduleFile, MAX_MODULE_BYTES);
      if (signal.aborted) return;
      const directory = directoryFile ? await readFile(directoryFile, MAX_DIRECTORY_BYTES) : null;
      if (signal.aborted) return;
      if (!module || (directoryFile && !directory)) { setError(t("deviceConfig.findings.tooLarge")); return; }
      const checked = await validateDevconf({ module, document, directory }, undefined, signal);
      if (!signal.aborted) setResult(checked);
    } catch (e) {
      if (!signal.aborted) setError(e instanceof Error ? e.message : String(e));
    } finally {
      if (!signal.aborted) { active.current = null; setBusy(false); }
    }
  };

  return (
    <section className="device-config-findings" aria-label={t("deviceConfig.findings.heading")}>
      <h4>{t("deviceConfig.findings.heading")}</h4>
      <p>{t("deviceConfig.findings.intro")}</p>
      <label>{t("deviceConfig.findings.moduleFile")}
        <input type="file" accept=".json,application/json" data-testid="findings-module" onChange={(e) => { selectionChanged(); setModuleFile(e.target.files?.[0] ?? null); }} />
      </label>
      <label>{t("deviceConfig.findings.directoryFile")}
        <input type="file" accept=".json,application/json" data-testid="findings-directory" onChange={(e) => { selectionChanged(); setDirectoryFile(e.target.files?.[0] ?? null); }} />
      </label>
      <button type="button" disabled={busy || !moduleFile} onClick={() => void run()}>{t("deviceConfig.findings.check")}</button>
      {error && <p role="alert">{error}</p>}
      {result && (
        <div className="device-config-findings-result" role="status">
          <p>{t("deviceConfig.findings.module", { id: result.moduleId, version: result.moduleVersion })}</p>
          {result.requiresDirectory && !result.directory && <p className="device-config-notice">{t("deviceConfig.findings.noDirectory")}</p>}
          {result.directory && <p>{t("deviceConfig.findings.directory", { id: result.directory.id, version: result.directory.version })}</p>}
          <ul className="device-config-findings-counts">
            {FINDING_CLASSES.map((c) => <li key={c}>{t(`deviceConfig.findings.class.${c}`)}: {result.summary[COUNT_KEY[c]]}</li>)}
          </ul>
          {FINDING_CLASSES.map((c) => {
            const items = result.findings.filter((f) => f.class === c);
            return items.length === 0 ? null : (
              <div key={c} data-finding-class={c}>
                <h5>{t(`deviceConfig.findings.class.${c}`)}</h5>
                <ul>{items.map((f, i) => <li key={i}><code>{f.path || "/"}</code> {f.message}{f.class === "resolved" && <LinkedGroupAddresses index={f.index} comObjects={comObjects} />}</li>)}</ul>
              </div>
            );
          })}
          {result.omitted > 0 && <p>{t("deviceConfig.findings.omitted", { count: String(result.omitted) })}</p>}
        </div>
      )}
    </section>
  );
}
