/** Same-instance offline support preview and separately consented bounded identity acquisition. */
import { noteRefusal } from "./api";
import type { ProjectContext } from "./diagnosticBundleShape";
import type { DeviceDownloadBinding } from "./deviceDownloadTcpApi";
import { validTcpConnection, type TcpConnectionFacts } from "./tcpConnectionFacts";

export interface SupportInput {
  programId?: string;
  firmware?: string;
  mask?: number;
  functionalCheck?: "not-checked" | "works-as-configured" | "does-not-work-as-configured";
  includeContext: boolean;
  contextRights: boolean;
}
export interface SupportPreview {
  token: string;
  digest: string;
  report: Record<string, unknown>;
  summary: string;
  localAddress: string | null;
  mask: number | null;
  profile: string;
  reads: string[];
  deadlineSeconds: number;
}

/** A refused or unusable explicit-TCP diagnose; `connection` holds the failure's valid facts, else null. */
export class SupportTcpRefusal extends Error {
  constructor(readonly status: number, readonly connection: TcpConnectionFacts | null) {
    super(`support-diagnose-tcp-refused (${status})`);
  }
}

async function post(path: string, body: unknown, signal?: AbortSignal): Promise<SupportPreview> {
  const response = await fetch(path, {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body), signal, cache: "no-store",
  });
  if (!response.ok) {
    noteRefusal(path, response.status);
    throw Object.assign(new Error("support-request-refused"), { status: response.status });
  }
  return checkPreview(await response.json());
}

function checkPreview(payload: unknown): SupportPreview {
  if (typeof payload !== "object" || payload === null) throw new Error("support-response-invalid");
  const value = payload as Partial<SupportPreview>;
  if (typeof value.token !== "string" || !/^[a-f0-9]{64}$/.test(value.token)
    || typeof value.digest !== "string" || !/^[a-f0-9]{64}$/.test(value.digest)
    || typeof value.summary !== "string" || value.report === null || typeof value.report !== "object" || Array.isArray(value.report)
    || !Array.isArray(value.reads) || !value.reads.every((read) => typeof read === "string")
    || typeof value.profile !== "string" || !(value.localAddress === null || typeof value.localAddress === "string")
    || !(value.mask === null || (typeof value.mask === "number" && Number.isInteger(value.mask) && value.mask >= 0 && value.mask <= 65535))
    || typeof value.deadlineSeconds !== "number" || !Number.isInteger(value.deadlineSeconds) || value.deadlineSeconds < 0) {
    throw new Error("support-response-invalid");
  }
  return value as SupportPreview;
}

export function previewSupport(
  input: SupportInput, deviceId: number | null, context: ProjectContext | undefined,
  downloadId: number | undefined, address: string | undefined, signal?: AbortSignal,
): Promise<SupportPreview> {
  return post("/api/support/preview", { input, deviceId, context, downloadId, address }, signal);
}

export function diagnoseSupport(token: string, gateway: string, signal?: AbortSignal): Promise<SupportPreview> {
  return post("/api/support/diagnose", { token, gateway, consent: true }, signal);
}

/**
 * Explicit-TCP identity read: calls only the strict sibling route, so an older server answers
 * 404/405 and never reads over UDP. The 2xx answer must carry an opened tunnel's facts.
 */
export async function diagnoseSupportTcp(
  token: string, gateway: string, binding: DeviceDownloadBinding, signal?: AbortSignal,
): Promise<SupportPreview & { connection: TcpConnectionFacts }> {
  const path = "/api/support/diagnose/tcp";
  const response = await fetch(path, {
    method: "POST", headers: { "content-type": "application/json" }, cache: "no-store", signal,
    body: JSON.stringify({ token, gateway, consent: true, binding }),
  });
  if (!response.ok) {
    noteRefusal(path, response.status);
    const parsed: unknown = await response.json().catch(() => null);
    const facts = parsed && typeof parsed === "object" && !Array.isArray(parsed) ? (parsed as { connection?: unknown }).connection : undefined;
    throw new SupportTcpRefusal(response.status, validTcpConnection(facts, false) ? facts : null);
  }
  const payload: unknown = await response.json().catch(() => null);
  let preview: SupportPreview;
  try { preview = checkPreview(payload); } catch { throw new SupportTcpRefusal(0, null); }
  const connection = (payload as { connection?: unknown }).connection;
  if (!validTcpConnection(connection, true)) throw new SupportTcpRefusal(0, null);
  return { ...preview, connection };
}
