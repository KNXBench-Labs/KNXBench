/** Strict explicit-TCP single-device download start and its `connection` metadata admission. */
import { noteRefusal } from "./api";
import { validTcpConnection, type TcpConnectionFacts } from "./tcpConnectionFacts";

/** The project snapshot a TCP download start is bound to; a changed one is refused by the server. */
export type DeviceDownloadBinding = { serverIncarnation: string; projectIncarnation: number; revision: number };

/**
 * A refused or unusable TCP download start. `status` 0 means the answer came but its metadata
 * was not admissible; `connection` carries the failure's facts when the server sent valid ones.
 */
export class DeviceDownloadTcpRefusal extends Error {
  constructor(readonly status: number, readonly detail: string | null, readonly connection: TcpConnectionFacts | null) {
    super(`device-download-tcp-refused (${status})`);
  }
}

/** Calls only the strict sibling: an older server answers 404/405, never a UDP download. */
export async function startDeviceDownloadTcp(input: {
  planId: number; gateway: string; confirmation: string; acceptUntested?: string; binding: DeviceDownloadBinding;
}): Promise<{ downloadId: number; connection: TcpConnectionFacts }> {
  const body: Record<string, unknown> = { planId: input.planId, gateway: input.gateway, confirmation: input.confirmation, binding: input.binding };
  if (input.acceptUntested !== undefined) body.acceptUntested = input.acceptUntested;
  const response = await fetch("/api/device-download/start/tcp", {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body), cache: "no-store",
  });
  if (!response.ok) {
    noteRefusal("/api/device-download/start/tcp", response.status);
    const parsed: unknown = await response.json().catch(() => null);
    const object = parsed && typeof parsed === "object" ? parsed as { error?: unknown; connection?: unknown } : {};
    // Failure facts must be well formed, opened or not; anything else is dropped, never trusted.
    const connection = validTcpConnection(object.connection, false) ? object.connection : null;
    throw new DeviceDownloadTcpRefusal(response.status, typeof object.error === "string" ? object.error.slice(0, 512) : null, connection);
  }
  const value: unknown = await response.json().catch(() => null);
  // A 2xx claiming a start must carry a numeric id and an opened tunnel: no tunnel cannot have downloaded.
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new DeviceDownloadTcpRefusal(0, null, null);
  }
  const object = value as { downloadId?: unknown; connection?: unknown };
  const downloadId = object.downloadId;
  if (typeof downloadId !== "number" || !Number.isSafeInteger(downloadId) || downloadId < 0 || !validTcpConnection(object.connection, true)) {
    throw new DeviceDownloadTcpRefusal(0, null, null);
  }
  return { downloadId, connection: object.connection };
}

/** How a status view's `connection` sample stands: absent, valid facts, or malformed. */
export type TcpStatusConnection = { kind: "absent" } | { kind: "facts"; facts: TcpConnectionFacts } | { kind: "invalid" };

/**
 * Classifies a download-status view's `connection` sample. The sample is taken at disconnect, so an
 * opened tunnel is expected; anything malformed is `invalid`, never silently treated as absent.
 */
export function tcpStatusConnection(view: unknown): TcpStatusConnection {
  if (!view || typeof view !== "object" || Array.isArray(view) || !("connection" in view)) return { kind: "absent" };
  const connection = (view as { connection: unknown }).connection;
  return validTcpConnection(connection, true) ? { kind: "facts", facts: connection } : { kind: "invalid" };
}
