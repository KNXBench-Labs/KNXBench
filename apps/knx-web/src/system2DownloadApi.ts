/** System-2 transport DTOs; execution and recovery remain server-owned. */
import { noteRefusal, request } from "./api";
import type { DeviceDownloadBinding } from "./deviceDownloadTcpApi";
import { validTcpConnection, type TcpConnectionFacts } from "./tcpConnectionFacts";
export interface System2Binding { serverIncarnation: string; projectIncarnation: string; projectRevision: string; deviceId: number }
export interface System2Preview {
  schemaVersion: 1; preparationId: string; binding: System2Binding; address: string; deviceName: string; programId: string; profileId: string;
  configurationSha256: string; planSha256: string; parameterValues: number; groupLinks: number; flagOverrides: number;
  steps: string[]; dataOctets: number; allocationOctets: number; notWrittenOctets: number; warnings: string[];
  confirmationPhrase: string; hypothesisPhrase: string; downloadPhrase: string; releasePhrase: string;
}
export const SYSTEM2_STATES = ["running", "finished", "cancelled", "failed", "interrupted", "restoring", "restored", "restoreFailed"] as const;
/** Closed, typed observation of a refused PID 7 answer; counts only, never raw bytes or text. */
export interface System2FailureDiagnostic {
  run: "download" | "restore"; reason: "zeroElementsWithData" | "elementCount" | "unsupportedWidth";
  object: number; propertyId: 7; elements: number; octets: number;
}
/** Closed final Disconnect-step failure, classified by the executor from the typed operation in flight, never from text. */
export const SYSTEM2_FINAL_CATEGORIES = ["verificationMismatch", "readFailed", "writeFailed"] as const;
export const SYSTEM2_FINAL_STAGES = ["limit", "allocation", "loadedState", "pointer", "programVersion", "verifyModeRead", "verifyModeWrite", "verifyModeReadback"] as const;
export interface System2FinalStepFailure {
  run: "download" | "restore"; category: typeof SYSTEM2_FINAL_CATEGORIES[number]; stage: typeof SYSTEM2_FINAL_STAGES[number];
}
/** What a run provably achieved; derived on the server from the validated journal, never from text. */
export const SYSTEM2_RESULTS = ["inProgress", "nothingWritten", "transferIncomplete", "transferCompleteVerificationNotStarted",
  "transferCompleteVerificationUnfinished", "verified", "unknown"] as const;
export type System2DownloadResult = typeof SYSTEM2_RESULTS[number];
/** What this process's terminal project settlement did; `notRecorded` after restart, select or reopen. */
export const SYSTEM2_SETTLEMENTS = ["notRecorded", "noMutation", "persisted", "sessionOnly", "persistenceFailed", "noProject", "otherProject", "deviceMissing", "unavailable"] as const;
export type System2Settlement = typeof SYSTEM2_SETTLEMENTS[number];
/** Status as the client uses it: wire v1/v2 are normalized (`failureDiagnostics: []`, `downloadResult: "unknown"`), v1-v3 to `finalStepFailures: []`, v1-v4 to `postLoadOctets: []`, v1-v5 to `connection: null`. */
export interface System2Status {
  schemaVersion: 1 | 2 | 3 | 4 | 5 | 6; postLoadOctets: System2PostLoadOctet[]; failureDiagnostics: System2FailureDiagnostic[]; finalStepFailures: System2FinalStepFailure[]; downloadResult: System2DownloadResult;
  /** A recovery was started: `state`, `completedSteps` and `totalSteps` are then the recovery's. */
  restoreAttempted: boolean; downloadCompletedSteps: number; downloadTotalSteps: number | null; projectSettlement: System2Settlement; operationId: string; binding: System2Binding; address: string; deviceName: string; state: typeof SYSTEM2_STATES[number];
  completedSteps: number; totalSteps: number | null; backupAvailable: boolean; recoveryPhrase: string | null;
  downloadPhrase: string | null; releasePhrase: string | null; message: string | null;
  /** Stable kind of the server refusal that ended this run, if any (issue #30); not persisted. */
  refusal: string | null;
  /** False only when the server confirms no write could have been sent, including pre-connect refusals. */
  mutationMayHaveStarted: boolean;
  /** The device prestate differed from the source shape or application; recovery is unavailable. */
  prestateDiffers: boolean; pointerObservations: System2PointerObservation[];
  programVersionObservation: { expected: string; observed: string } | null;
  /** Allocations whose prior memory could not be read: no backup exists for them. */
  prestateUnreadableAllocations: { object: number; address: string; length: number }[];
  /** Transport facts of this process's explicit-TCP operation; null for UDP and for older wires, never inferred. */
  connection: TcpConnectionFacts | null;
}
/** `observed` is eight hex digits, four for a two-octet reply, or "refused"; `operationIndex` is set only for in-procedure read-backs. */
export interface System2PointerObservation {
  run: "download" | "restore"; phase: "prestate" | "inProcedure" | "final"; object: number; operationIndex: number | null; expected: string; observed: string; loadState: string;
}
/**
 * A written octet a verified final step found at its declared post-load value (a firmware-maintained
 * download flag): four hex digit address, two-digit octets, `prestate` null when unreadable. Tolerated, never a failure.
 */
export interface System2PostLoadOctet {
  run: "download" | "restore"; object: number; address: string; written: string; observed: string; prestate: string | null;
}
/** The exact pre-diagnostic status wire: no `failureDiagnostics` key. */
export type System2StatusWireV1 = Omit<System2Status, "schemaVersion" | "postLoadOctets" | "failureDiagnostics" | "finalStepFailures" | "downloadResult" | "restoreAttempted" | "downloadCompletedSteps" | "downloadTotalSteps" | "projectSettlement" | "connection"> & { schemaVersion: 1 };
export type RecoveryTrack = "knxbenchBestEffort" | "externalETS";
export interface System2Start {
  preparationId: string; gateway: string; confirmation: string; hypothesisConfirmation: string; downloadConfirmation: string; releaseConfirmation: string; recoveryTrack: RecoveryTrack;
}
export interface System2Recovery { operationId: string; gateway: string; recoveryConfirmation: string; downloadConfirmation: string; releaseConfirmation: string }
type Check = (value: unknown) => boolean;
const text: Check = (v) => typeof v === "string" && v.length <= 65536;
const nonempty: Check = (v) => text(v) && (v as string).length > 0;
const count: Check = (v) => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
const id: Check = (v) => typeof v === "string" && /^[0-9a-f]{32}$/.test(v);
const digest: Check = (v) => typeof v === "string" && /^[0-9a-f]{64}$/.test(v);
const revision: Check = (v) => typeof v === "string" && /^(0|[1-9][0-9]{0,19})$/.test(v) && BigInt(v) <= 18446744073709551615n;
const strings: Check = (v) => Array.isArray(v) && v.length <= 65536 && v.every(text);
const nullable = (check: Check): Check => (v) => v === null || check(v);
const address: Check = (v) => typeof v === "string" && /^(0|[1-9][0-9]?)\.(0|[1-9][0-9]?)\.(0|[1-9][0-9]{0,2})$/.test(v) && v.split(".").every((part, i) => Number(part) <= (i < 2 ? 15 : 255));
const object = (fields: Record<string, Check>): Check => (v) => {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return false;
  const row = v as Record<string, unknown>;
  return Object.keys(row).length === Object.keys(fields).length && Object.entries(fields).every(([key, check]) => Object.hasOwn(row, key) && check(row[key]));
};
const binding = object({ serverIncarnation: nonempty, projectIncarnation: revision, projectRevision: revision, deviceId: count });
const shared = { schemaVersion: (v: unknown) => v === 1, binding, address, deviceName: text };
const previewCheck = object({ ...shared, preparationId: id, programId: nonempty, profileId: nonempty,
  configurationSha256: digest, planSha256: digest, parameterValues: count, groupLinks: count, flagOverrides: count,
  steps: strings, dataOctets: count, allocationOctets: count, notWrittenOctets: count, warnings: strings,
  confirmationPhrase: nonempty, hypothesisPhrase: nonempty, downloadPhrase: nonempty, releasePhrase: nonempty });
const hex8: Check = (v) => typeof v === "string" && /^[0-9a-f]{8}$/.test(v);
const hex4: Check = (v) => typeof v === "string" && /^[0-9a-f]{4}$/.test(v);
const hexBytes: Check = (v) => typeof v === "string" && /^([0-9a-f]{2}){0,64}$/.test(v);
const flag: Check = (v) => typeof v === "boolean";
const token: Check = (v) => typeof v === "string" && /^[A-Za-z0-9]{1,64}$/.test(v);
const observation = object({ run: (v) => v === "download" || v === "restore", phase: (v) => v === "prestate" || v === "inProcedure" || v === "final", object: (v) => count(v) && (v as number) <= 255,
  operationIndex: nullable(count), expected: hex8, observed: (v) => v === "refused" || hex8(v) || hex4(v), loadState: nonempty });
const observations: Check = (v) => Array.isArray(v) && v.length <= 256 && v.every(observation) &&
  v.every((o: { phase: string; operationIndex: number | null }) => (o.phase === "inProcedure") === (o.operationIndex !== null));
const unreadable = object({ object: (v) => count(v) && (v as number) <= 255, address: (v) => typeof v === "string" && /^[0-9a-f]{4}$/.test(v),
  length: (v) => count(v) && (v as number) > 0 && (v as number) <= 65535 });
const unreadables: Check = (v) => Array.isArray(v) && v.length <= 256 && v.every(unreadable);
const u8: Check = (v) => count(v) && (v as number) <= 255;
const diagnostic = object({ run: (v) => v === "download" || v === "restore",
  reason: (v) => v === "zeroElementsWithData" || v === "elementCount" || v === "unsupportedWidth",
  object: u8, propertyId: (v) => v === 7, elements: u8, octets: (v) => count(v) && (v as number) <= 4294967295 });
// The Net seam fixes these relations: (0, data) -> zero; (0, empty) succeeds; (1, 2|4) succeeds; other counts -> elementCount.
const consistent = (d: System2FailureDiagnostic) => d.reason === "zeroElementsWithData" ? d.elements === 0 && d.octets > 0 :
  d.reason === "elementCount" ? d.elements >= 2 : d.elements === 1 && d.octets !== 2 && d.octets !== 4;
// At most one per run, download before restore.
const diagnostics: Check = (v) => Array.isArray(v) && v.length <= 2 && v.every((d) => diagnostic(d) && consistent(d)) &&
  (v.length < 2 || (v[0].run === "download" && v[1].run === "restore"));
// Allowed pairs: a mismatch needs a comparison; the one write is restoring Verify Mode; every other stage reads.
const finalPair = (f: System2FinalStepFailure) => f.category === "verificationMismatch" ? ["allocation", "loadedState", "programVersion", "verifyModeReadback"].includes(f.stage) :
  f.category === "writeFailed" ? f.stage === "verifyModeWrite" : f.stage !== "verifyModeWrite";
const finalFailure = object({ run: (v) => v === "download" || v === "restore", category: (v) => SYSTEM2_FINAL_CATEGORIES.some((c) => c === v),
  stage: (v) => SYSTEM2_FINAL_STAGES.some((s) => s === v) });
// At most one per run, download before restore.
const finalFailures: Check = (v) => Array.isArray(v) && v.length <= 2 && v.every((f) => finalFailure(f) && finalPair(f)) &&
  (v.length < 2 || (v[0].run === "download" && v[1].run === "restore"));
const statusFields: Record<string, Check> = { ...shared, operationId: id, state: (v) => SYSTEM2_STATES.some((state) => state === v),
  completedSteps: count, totalSteps: nullable(count), backupAvailable: (v) => typeof v === "boolean", recoveryPhrase: nullable(nonempty),
  downloadPhrase: nullable(nonempty), releasePhrase: nullable(nonempty), message: nullable(text), refusal: nullable(token),
  mutationMayHaveStarted: flag, prestateDiffers: flag, pointerObservations: observations,
  programVersionObservation: nullable(object({ expected: hexBytes, observed: hexBytes })),
  prestateUnreadableAllocations: unreadables };
// Strict version route: v1 is the old keyset, v2 requires the diagnosis list; neither may borrow the other's keys.
const statusV1 = object({ ...statusFields, schemaVersion: (v: unknown) => v === 1 });
const statusV2 = object({ ...statusFields, schemaVersion: (v: unknown) => v === 2, failureDiagnostics: diagnostics });
const result: Check = (v) => SYSTEM2_RESULTS.some((r) => r === v);
const v3Fields: Record<string, Check> = { ...statusFields, failureDiagnostics: diagnostics, downloadResult: result,
  restoreAttempted: flag, downloadCompletedSteps: count, downloadTotalSteps: nullable(count), projectSettlement: (v) => SYSTEM2_SETTLEMENTS.some((x) => x === v) };
const statusV3 = object({ ...v3Fields, schemaVersion: (v: unknown) => v === 3 });
// v4 requires the final-step list; v1-v3 may not carry it.
const statusV4 = object({ ...v3Fields, schemaVersion: (v: unknown) => v === 4, finalStepFailures: finalFailures });
const hex2: Check = (v) => typeof v === "string" && /^[0-9a-f]{2}$/.test(v);
const postLoadOctet = object({ run: (v) => v === "download" || v === "restore", object: u8, address: hex4, written: hex2, observed: hex2, prestate: nullable(hex2) });
// A tolerated octet differs from what was written, appears once per run and, in a restore (which refuses
// unreadable allocations), has a prestate; download entries precede restore entries.
const postLoadOctets: Check = (v) => Array.isArray(v) && v.length <= 256 &&
  v.every((o: System2PostLoadOctet) => postLoadOctet(o) && o.observed !== o.written && (o.run === "download" || o.prestate !== null)) &&
  new Set(v.map((o: System2PostLoadOctet) => `${o.run}/${o.object}/${o.address}`)).size === v.length &&
  v.every((o: System2PostLoadOctet, i: number) => i === 0 || o.run === "restore" || v[i - 1].run === "download");
// v5 adds the post-load octet list; v1-v4 may not carry it.
const statusV5 = object({ ...v3Fields, schemaVersion: (v: unknown) => v === 5, finalStepFailures: finalFailures, postLoadOctets });
// v6 adds the transport `connection` facts; v1-v5 may not carry the key. The facts key is an
// exact four-key object, never a subset or superset of the shared validator's field checks.
const connectionFacts: Check = (v) => validTcpConnection(v, false) &&
  Object.keys(v as object).length === 4 &&
  ["requestedTransport", "actualTransport", "assignedAddress", "skippedFramesBeforeDisconnect"].every((k) => Object.hasOwn(v as object, k));
const statusV6 = object({ ...v3Fields, schemaVersion: (v: unknown) => v === 6, finalStepFailures: finalFailures, postLoadOctets, connection: (v) => v === null || connectionFacts(v) });
const statusCheck: Check = (v) => {
  const version = (v as { schemaVersion?: unknown } | null)?.schemaVersion;
  return version === 6 ? statusV6(v) : version === 5 ? statusV5(v) : version === 4 ? statusV4(v) : version === 3 ? statusV3(v) : version === 2 ? statusV2(v) : statusV1(v);
};
function checked<T>(value: unknown, check: Check): T {
  if (!check(value)) throw new Error("Invalid System-2 response; operation outcome is not confirmed.");
  return value as T;
}
function checkedStatus(value: unknown): System2Status {
  const row = checked<System2Status>(value, statusCheck);
  // Older wires carry no journal-derived result: it is unknown, never inferred from the state.
  const legacy = { downloadResult: "unknown" as const, restoreAttempted: false, downloadCompletedSteps: row.completedSteps, downloadTotalSteps: row.totalSteps, projectSettlement: "notRecorded" as const };
  // Older wires carry no transport facts: the connection is null, never inferred from the state.
  const olderConnection: { connection: TcpConnectionFacts | null } = { connection: null };
  // Older wires carry no final-step classification: none is inferred.
  if (row.schemaVersion === 1) return checkedStatusBody({ ...row, ...legacy, ...olderConnection, failureDiagnostics: [], finalStepFailures: [], postLoadOctets: [] });
  if (row.schemaVersion === 2) return checkedStatusBody({ ...row, ...legacy, ...olderConnection, finalStepFailures: [], postLoadOctets: [] });
  if (row.schemaVersion === 3) return checkedStatusBody({ ...row, ...olderConnection, finalStepFailures: [], postLoadOctets: [] });
  if (row.schemaVersion === 4) return checkedStatusBody({ ...row, ...olderConnection, postLoadOctets: [] });
  if (row.schemaVersion === 5) return checkedStatusBody({ ...row, ...olderConnection });
  return checkedStatusBody(row);
}
/** The strict TCP routes answer schema v6 only: an older version is never normalised to success. */
function checkedStatusV6(value: unknown): System2Status {
  return checkedStatusBody(checked<System2Status>(value, statusV6));
}
function checkedStatusBody(row: System2Status): System2Status {
  if (row.totalSteps !== null && row.completedSteps > row.totalSteps) throw new Error("Invalid System-2 checkpoint counts.");
  if (row.downloadTotalSteps !== null && row.downloadCompletedSteps > row.downloadTotalSteps) throw new Error("Invalid System-2 download counts.");
  if (row.recoveryPhrase === null ? row.downloadPhrase !== null || row.releasePhrase !== null : row.downloadPhrase === null || row.releasePhrase === null) {
    throw new Error("Invalid System-2 original-operation recovery acknowledgements.");
  }
  // A differing prestate is never a recovery source. Evidence implies the flag; the
  // flag alone may also stand for a placeholder serial, which the DTO never carries.
  const differs = row.pointerObservations.some((o) => o.phase === "prestate") || row.programVersionObservation !== null ||
    row.prestateUnreadableAllocations.length > 0;
  if ((differs && !row.prestateDiffers) || (row.prestateDiffers && row.recoveryPhrase !== null)) {
    throw new Error("Invalid System-2 prestate observations.");
  }
  // Mirrors the server's own rules: a run that failed or was cancelled is never verified,
  // and "nothing written" cannot stand beside a possible write.
  if ((row.downloadResult === "verified" && (row.state === "failed" || row.state === "cancelled" || row.state === "running")) ||
    (row.downloadResult === "nothingWritten" && row.mutationMayHaveStarted)) {
    throw new Error("Invalid System-2 download result.");
  }
  // Producer-proven relations of the final-step list (never a terminal `state`: a live
  // supervisor reports `running` + `inProgress` beside a journalled download entry).
  if (row.finalStepFailures.some((f) => f.run === "restore") && !row.restoreAttempted) throw new Error("Invalid System-2 final-step failures.");
  if (row.postLoadOctets.some((o) => o.run === "restore") && !row.restoreAttempted) throw new Error("Invalid System-2 post-load octets.");
  if (row.finalStepFailures.some((f) => f.run === "download") && row.downloadResult !== "inProgress" && row.downloadResult !== "transferCompleteVerificationUnfinished") {
    throw new Error("Invalid System-2 final-step failures.");
  }
  return row;
}
/**
 * The stable `kind` of a definitive server refusal (`4xx`) thrown by `request()`,
 * or `null` (lost response, server error, malformed body). Display only: the
 * outcome stays unknown to the client, and nothing is ever resent.
 */
export function refusalKind(error: unknown): string | null {
  const { status, body } = (error ?? {}) as { status?: unknown; body?: { kind?: unknown } | null };
  const kind = body?.kind;
  return typeof status === "number" && status >= 400 && status < 500 && token(kind) ? kind as string : null;
}
const post = (action: string, body: unknown) => request<unknown>(`/api/device-system2/${action}`, { method: "POST", body: JSON.stringify(body) });
export async function prepareSystem2(deviceId: number): Promise<System2Preview> {
  return checked(await post("prepare", { deviceId, sourceMode: "retainedSources" }), previewCheck);
}
export async function getSystem2Status(): Promise<System2Status | null> {
  const value = await request<unknown>("/api/device-system2/status");
  return value === null ? null : checkedStatus(value);
}
export const startSystem2 = async (body: System2Start): Promise<System2Status> => checkedStatus(await post("start", body));
export const cancelSystem2 = async (operationId: string): Promise<System2Status> => checkedStatus(await post("cancel", { operationId }));
export const recoverSystem2 = async (body: System2Recovery): Promise<System2Status> => checkedStatus(await post("recover", body));

/**
 * A refused or unusable strict explicit-TCP System-2 start/recover. `status` 0 means the answer
 * came but its status body was not admissible; `connection` carries the failure's facts when
 * the server sent valid ones. Never resent, never a UDP fallback.
 */
export class System2TcpRefusal extends Error {
  constructor(readonly status: number, readonly detail: string | null, readonly connection: TcpConnectionFacts | null) {
    super(`device-system2-tcp-refused (${status})`);
  }
}

/**
 * Posts only the strict sibling `/start/tcp`: the exact legacy body plus the project binding.
 * An older server answers 404/405, never a UDP start. A 2xx must be a v6 status; anything
 * else, including an older schema version, is a status-0 refusal.
 */
export async function startSystem2Tcp(body: System2Start, binding: DeviceDownloadBinding): Promise<System2Status> {
  return postTcpStatus({ ...body, binding }, "/api/device-system2/start/tcp");
}

/** Strict explicit-TCP sibling of `recoverSystem2`: the legacy body plus the project binding. */
export async function recoverSystem2Tcp(body: System2Recovery, binding: DeviceDownloadBinding): Promise<System2Status> {
  return postTcpStatus({ ...body, binding }, "/api/device-system2/recover/tcp");
}

async function postTcpStatus(body: unknown, path: string): Promise<System2Status> {
  const response = await fetch(path, {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body), cache: "no-store",
  });
  if (!response.ok) {
    noteRefusal(path, response.status);
    const parsed: unknown = await response.json().catch(() => null);
    const object = parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? parsed as { error?: unknown; connection?: unknown } : {};
    // Failure facts must be well formed, opened or not; anything else is dropped, never trusted.
    const connection = validTcpConnection(object.connection, false) ? object.connection : null;
    throw new System2TcpRefusal(response.status, typeof object.error === "string" ? object.error.slice(0, 512) : null, connection);
  }
  const value: unknown = await response.json().catch(() => null);
  if (!value || typeof value !== "object" || Array.isArray(value)) {
    throw new System2TcpRefusal(0, null, null);
  }
  // The strict route answers schema v6 only; a malformed or older 2xx is a status-0 refusal, never a fallback to the UDP route.
  try {
    return checkedStatusV6(value);
  } catch {
    throw new System2TcpRefusal(0, null, validTcpConnection((value as { connection?: unknown }).connection, false)
      ? (value as { connection: TcpConnectionFacts }).connection : null);
  }
}
/** Privacy-safe summary of an ended run: no address, name, parameter, path, phrase or journal text. */
export interface System2Report {
  /** Format 4 adds `postLoadOctets` (run and object only, never bytes); format 3 has no such key. */
  format: 3 | 4; postLoadOctets?: { run: "download" | "restore"; object: number }[]; kind: "knxbench-system2-download-summary"; support: string; evidence: "local-journal-only";
  /** The download's own frozen outcome and counters; a recovery never rewrites them. */
  download: { outcome: Exclude<typeof SYSTEM2_STATES[number], "running" | "restoring">; result: Exclude<System2DownloadResult, "inProgress">; completedSteps: number; totalSteps: number | null };
  recovery: { outcome: Exclude<typeof SYSTEM2_STATES[number], "running" | "restoring">; completedSteps: number; totalSteps: number | null } | null;
  mutationPossible: boolean; prestateDiffers: boolean; failureDiagnostics: System2FailureDiagnostic[]; finalStepFailures: System2FinalStepFailure[];
  /** Build that executed the run when it was recorded; unknown for older operations. Never the exporting build. */
  executionBuild: { state: "recorded"; version: string } | { state: "unknown" };
  exporterBuild: string;
}
const ended: Check = (v) => SYSTEM2_STATES.some((s) => s === v && s !== "running" && s !== "restoring");
// The closed build vocabulary of `GET /api/version`: MAJOR.MINOR.PATCH[-prerelease][+g<hex sha>]. No paths, no free text.
const buildText: Check = (v) => typeof v === "string" && v.length <= 64 && /^\d{1,9}\.\d{1,9}\.\d{1,9}(-[0-9A-Za-z.-]+)?(\+g[0-9a-f]{1,40})?$/.test(v);
const section = (fields: Record<string, Check>) => object({ outcome: ended, completedSteps: count, totalSteps: nullable(count), ...fields });
const executionBuild: Check = (v) => object({ state: (x) => x === "unknown" })(v) || object({ state: (x) => x === "recorded", version: buildText })(v);
const reportFields: Record<string, Check> = { kind: (v) => v === "knxbench-system2-download-summary", support: nonempty,
  evidence: (v) => v === "local-journal-only", download: section({ result: (v) => result(v) && v !== "inProgress" }), recovery: nullable(section({})),
  mutationPossible: flag, prestateDiffers: flag, failureDiagnostics: diagnostics, finalStepFailures: finalFailures, executionBuild, exporterBuild: buildText };
const reportPostLoad: Check = (v) => Array.isArray(v) && v.length <= 256 && v.every(object({ run: (r) => r === "download" || r === "restore", object: u8 }));
const reportCheck: Check = (v) => object({ ...reportFields, format: (f) => f === 3 })(v) ||
  object({ ...reportFields, format: (f) => f === 4, postLoadOctets: reportPostLoad })(v);
const inRange = (s: { completedSteps: number; totalSteps: number | null }) => s.totalSteps === null || s.completedSteps <= s.totalSteps;
export async function getSystem2Report(operationId: string): Promise<System2Report> {
  if (!id(operationId)) throw new Error("Invalid System-2 operation id.");
  const row = checked<System2Report>(await request<unknown>(`/api/device-system2/report?operationId=${operationId}`), reportCheck);
  if (!inRange(row.download) || (row.recovery !== null && !inRange(row.recovery)) ||
    (row.download.result === "verified" && (row.download.outcome === "failed" || row.download.outcome === "cancelled")) ||
    (row.download.result === "nothingWritten" && row.mutationPossible) ||
    // A final-step entry belongs to a run that reached the final step: the download's to an unfinished verification, the restore's to a recovery.
    (row.finalStepFailures.some((f) => f.run === "download") && row.download.result !== "transferCompleteVerificationUnfinished") ||
    (row.finalStepFailures.some((f) => f.run === "restore") && row.recovery === null) ||
    ((row.postLoadOctets ?? []).some((o) => o.run === "restore") && row.recovery === null)) throw new Error("Invalid System-2 report.");
  return row;
}
