/** Stateless device-config validation client: strict admission of the findings response. */
export type FindingClass = "invalid" | "unresolved" | "warning" | "resolved";
export type DevconfFinding = Readonly<{ class: FindingClass; path: string; rule: string | null; message: string; index: number | null }>;
export type DevconfSummary = Readonly<{ invalid: number; unresolved: number; warnings: number; resolved: number }>;
export type DevconfValidation = Readonly<{
  valid: boolean;
  moduleId: string;
  moduleVersion: string;
  requiresDirectory: boolean;
  directory: Readonly<{ id: string; version: string; sha256: string }> | null;
  summary: DevconfSummary;
  findings: readonly DevconfFinding[];
  omitted: number;
}>;
export type ValidateInput = Readonly<{ module: Uint8Array; document: Uint8Array; directory?: Uint8Array | null }>;
export const FINDING_CLASSES: readonly FindingClass[] = ["invalid", "unresolved", "warning", "resolved"];
export const MAX_MODULE_BYTES = 256 * 1024;
export const MAX_DOCUMENT_BYTES = 1024 * 1024;
export const MAX_DIRECTORY_BYTES = 256 * 1024;
const MAX_FINDINGS = 10000;
const MAX_WIRE_BYTES = 4 * 1024 * 1024;

export class DevconfValidateError extends Error {
  constructor(message: string, readonly kind: string | null = null, readonly status: number | null = null) { super(message); this.name = "DevconfValidateError"; }
}

const record = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);
const keys = (v: Record<string, unknown>, expected: readonly string[]) => Object.keys(v).length === expected.length && expected.every((k) => Object.hasOwn(v, k));
const count = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
const str = (v: unknown, limit: number): v is string => typeof v === "string" && v.length <= limit;

export function encodeBytes(bytes: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function admit(value: unknown): DevconfValidation {
  const bad = () => new DevconfValidateError("Unsupported or malformed device configuration validation response");
  if (!record(value) || !keys(value, ["valid", "moduleId", "moduleVersion", "requiresDirectory", "directory", "summary", "findings", "omitted"])) throw bad();
  const s = value.summary;
  if (typeof value.valid !== "boolean" || !str(value.moduleId, 64) || !str(value.moduleVersion, 24) || typeof value.requiresDirectory !== "boolean" || !count(value.omitted)) throw bad();
  if (!record(s) || !keys(s, ["invalid", "unresolved", "warnings", "resolved"]) || ![s.invalid, s.unresolved, s.warnings, s.resolved].every(count)) throw bad();
  const d = value.directory;
  if (d !== null && (!record(d) || !keys(d, ["id", "version", "sha256"]) || !str(d.id, 128) || !str(d.version, 64) || !str(d.sha256, 64))) throw bad();
  if (!Array.isArray(value.findings) || value.findings.length > MAX_FINDINGS) throw bad();
  for (const f of value.findings) {
    if (!record(f) || !keys(f, ["class", "path", "rule", "message", "index"]) || !(f.index === null || (typeof f.index === "number" && Number.isSafeInteger(f.index))) || (f.class !== "resolved" && f.index !== null) || !FINDING_CLASSES.includes(f.class as FindingClass) || !str(f.path, 2048) || !(f.rule === null || str(f.rule, 256)) || !str(f.message, 4096)) throw bad();
  }
  return value as unknown as DevconfValidation;
}

/** Posts the three files as base64url; the server stores nothing and touches no project, bus or device. */
export async function validateDevconf(input: ValidateInput, transport: typeof fetch = fetch, signal?: AbortSignal): Promise<DevconfValidation> {
  if (input.module.length > MAX_MODULE_BYTES || input.document.length > MAX_DOCUMENT_BYTES || (input.directory?.length ?? 0) > MAX_DIRECTORY_BYTES) throw new DevconfValidateError("Input exceeds the size limit", "devconfTooLarge");
  const payload: Record<string, string> = { moduleB64: encodeBytes(input.module), documentB64: encodeBytes(input.document) };
  if (input.directory) payload.directoryB64 = encodeBytes(input.directory);
  const response = await transport("/api/devconf/validate", { method: "POST", credentials: "same-origin", signal, headers: { "Content-Type": "application/json" }, body: JSON.stringify(payload) });
  const text = await response.text();
  if (text.length > MAX_WIRE_BYTES) throw new DevconfValidateError("Response too large");
  let json: unknown;
  try { json = JSON.parse(text); } catch { json = null; }
  if (!response.ok) throw new DevconfValidateError(record(json) && typeof json.error === "string" ? json.error : `Validation request failed (${response.status})`, record(json) && typeof json.kind === "string" ? json.kind : null, response.status);
  return admit(json);
}
