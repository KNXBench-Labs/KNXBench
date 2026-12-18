/** fetch()-based HTTP client mirroring the Tauri invoke() surface the UI components call. */
import { isIpTunnelTransport, validSerialTarget, type IpTunnelTransport, type SerialTarget } from "./serialTransport";
import { admitSerialCandidates, type SerialCandidates } from "./serialCandidates";
//! fetch()-based replacement for @tauri-apps/api/core's invoke() — same
//! function names and argument shapes the components already called, so
//! swapping the import at each call site is the only change there.
import type { Deletion, DispositionContext, WireChoice } from "./noteDisposition";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { SavedPriorityOmissionView } from "./bindings/SavedPriorityOmissionView";
import type { SavedPriorityUnavailableView } from "./bindings/SavedPriorityUnavailableView";
import type { StatusMetrics } from "./statusMetrics";
import type { AdoptionApplyResponse, AdoptionListing, AdoptionPreviewResponse } from "./pluginData";
import {admitProjectMetadata,type ProjectMetadataView} from "./projectMetadata";
import {admitRecordedDeviceState,type RecordedDeviceStateView} from "./recordedDeviceState";
import {admitProjectPayloads,payloadDownloadPath,type ProjectPayloadCatalogue} from "./projectPayloads";
import { admitImportEvidence, type ImportEvidence } from "./importEvidence";
import {admitSourceReportCatalogue,admitSourceReportEvidence,isSourceReportId,type SourceReportCatalogue,type SourceReportEvidence} from "./sourceReports";
import { admitProjectHistory, historyBinding, type ProjectHistory } from "./projectHistory";
import type { SettingsDiagnostic } from "./settingsStore";
import type { DeviceDetail } from "./bindings/DeviceDetail";
import { admitDeviceCatalog, type DeviceCatalog } from "./deviceList";
import type { DocumentationOptions } from "./documentationOptions";
import type { ProjectSeed } from "./projectSeed";
import { notifySessionExpired } from "./session";
import { admitHistoryPage, assertHistoryBounds, HistoryContractError, type HistoryPage } from "./activityHistory";
import { admitActivitySnapshot, type ActivitySnapshot } from "./liveActivity";
import { gatewayRefusalMessage } from "./gatewayRefusal";
import { projectSavingMessage } from "./projectSaving";
import { parseFlowSnapshot, type FlowSnapshot } from "./flowWire";
import { admitMonitorExportPreview, type MonitorExportRequest, type MonitorExportPreview } from "./monitorExport";

/** Explicit preview of one current installation; response identity must match the request. */
export async function previewMonitorExport(options: MonitorExportRequest): Promise<MonitorExportPreview> {
  return admitMonitorExportPreview(await request<unknown>("/api/project/monitor-export/preview", {
    method: "POST", cache: "no-store", body: JSON.stringify(options),
  }), options);
}
/** Fetch inert ZIP bytes, never navigate directly to an export endpoint. */
export async function downloadMonitorExport(options: MonitorExportRequest, bundleSha256: string): Promise<Blob> {
  if (!/^[a-f0-9]{64}$/.test(bundleSha256)) throw new Error("Invalid monitoring export digest");
  const path = "/api/project/monitor-export/download";
  const response = await fetch(path, {method: "POST", cache: "no-store", headers: {"Content-Type": "application/json"},
    body: JSON.stringify({...options, bundleSha256})});
  if (!response.ok) {
    const body = await response.json().catch(() => null);
    noteRefusal(path, response.status);
    throw requestError(response.status, body?.error ?? `${response.status} ${response.statusText}`, body);
  }
  const length = response.headers.get("content-length");
  if (response.headers.get("content-type") !== "application/zip" ||
    !/^attachment(?:;|$)/i.test(response.headers.get("content-disposition") ?? "") ||
    (length !== null && (!/^\d+$/.test(length) || Number(length) > 64 * 1024 * 1024))) {
    await response.body?.cancel(); throw new Error("Malformed monitoring export download");
  }
  const blob = await response.blob();
  if (blob.size < 4 || blob.size > 64 * 1024 * 1024 || (length !== null && Number(length) !== blob.size)) throw new Error("Incomplete monitoring export download");
  const signature = new Uint8Array(await blob.slice(0, 4).arrayBuffer());
  if (signature[0] !== 80 || signature[1] !== 75 || signature[2] !== 3 || signature[3] !== 4) throw new Error("Invalid monitoring export ZIP");
  if (!globalThis.crypto?.subtle) throw new Error("Monitoring export verification requires secure browser cryptography");
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", await blob.arrayBuffer()));
  const actualSha256 = Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("");
  if (actualSha256 !== bundleSha256) throw new Error("Monitoring export digest mismatch");
  return blob;
}

/**
 * The three endpoints a login screen talks to (ADR-0026). Their own 401 is
 * an *answer* — "that password is wrong" — not a session that ended, so a
 * refusal from one of these must never be published as an expiry: doing so
 * would send `AuthGate` back to the login screen it is already showing, and
 * on the desktop shell would conjure one out of nothing.
 */
const AUTH_PATH_PREFIX = "/api/auth/";

/** UI-04: the partial, volatile live snapshot (ADR-0055); read-only, never waits on a bus lock. */
export async function busActivity(): Promise<ActivitySnapshot> {
  try {
    return admitActivitySnapshot(await request("/api/bus/activity"));
  } catch (error) {
    if (error instanceof SyntaxError) throw new HistoryContractError("malformed");
    throw error;
  }
}

/** Read-only history: no tunnel, retry, restore or bus command is requested. */
export async function activityHistory(after = 0, limit = 50): Promise<HistoryPage> {
  assertHistoryBounds(after, limit);
  try {
    return admitHistoryPage(await request(`/api/bus/history?after=${after}&limit=${limit}`), after, limit);
  } catch (error) {
    if (error instanceof SyntaxError) throw new HistoryContractError("malformed");
    throw error;
  }
}

/**
 * The one place the frontend learns that the server wants a session.
 *
 * Most `/api/` calls funnel through `request()`, which calls this itself.
 * The two that cannot — `installProductPackage`, which needs a streaming
 * body, and `FsPicker.tsx`'s two helpers, which need `FormData` and a raw
 * `Response` — call it by hand, which is why it is exported. Every route
 * they touch sits behind the same `route_layer` as the rest (ADR-0026), so
 * a `fetch` that skips this helper is a 401 that reaches nobody and a modal
 * the user cannot get out of.
 */
export function noteRefusal(path: string, status: number): void {
  if (status === 401 && !path.startsWith(AUTH_PATH_PREFIX)) {
    notifySessionExpired();
  }
}

/** One read-only catalogue batch for the complete open project. */
export async function deviceCatalog(language?: string | null): Promise<DeviceCatalog> {
  return admitDeviceCatalog(await request(`/api/devices${language ? `?language=${encodeURIComponent(language)}` : ""}`));
}

/** Explicit authenticated read of the complete original import report. */
export async function getImportEvidence(): Promise<ImportEvidence> {
  return admitImportEvidence(await request<unknown>("/api/project/import-report"));
}

/** Explicit read of summaries for retained source reports, not merged compatibility. */
export async function getSourceReportCatalogue(): Promise<SourceReportCatalogue> {
  return admitSourceReportCatalogue(await request<unknown>("/api/project/source-reports"));
}
export async function getSourceReport(id: string): Promise<SourceReportEvidence> {
  if (!isSourceReportId(id)) throw new Error("Invalid source report selector");
  return admitSourceReportEvidence(await request<unknown>(`/api/project/source-reports/${id}`),id);
}

/** Read currently modeled project metadata, not original-source or hardware reanalysis. */
export async function getRecordedDeviceState(id:number):Promise<RecordedDeviceStateView> {
 if(!Number.isSafeInteger(id)||id<0||id>4294967295)throw new Error("Invalid device ID");
 const value=admitRecordedDeviceState(await request<unknown>(`/api/devices/${id}/recorded-state`));
 if(value.state.device_id!==id)throw new Error("Recorded device response does not match requested ID");
 return value;
}
export async function getProjectMetadata():Promise<ProjectMetadataView> {
  return admitProjectMetadata(await request<unknown>("/api/project/metadata"));
}

/** Explicit retained payload list; no automatic download or extension execution. */
export async function getProjectPayloads():Promise<ProjectPayloadCatalogue> {
  return admitProjectPayloads(await request<unknown>("/api/project/payloads"));
}
export async function getProjectPayload(catalogue:ProjectPayloadCatalogue,id:number):Promise<Blob> {
  const path=payloadDownloadPath(catalogue,id);const expected=catalogue.records.find(row=>row.id===id)!;
  const response=await fetch(path,{cache:"no-store"});
  if(!response.ok) {
    const body=await response.json().catch(()=>null);noteRefusal(path,response.status);
    throw requestError(response.status,body?.error??`${response.status} ${response.statusText}`,body);
  }
  const length=response.headers.get("content-length");
  if(response.headers.get("content-type")!=="application/octet-stream"||length===null||!/^\d+$/.test(length)||Number(length)!==expected.bytes) {
    await response.body?.cancel();throw new Error("Malformed retained payload download");
  }
  const blob=await response.blob();if(blob.size!==expected.bytes)throw new Error("Incomplete retained payload download");
  return blob;
}

/** Read complete native history metadata, never silently admit a partial page. */
export async function projectHistory(): Promise<ProjectHistory> {
  return admitProjectHistory(await request<unknown>("/api/project/history"));
}
async function historyAction(path: string, view: ProjectHistory, confirmed: boolean, label?: string): Promise<ProjectHistory> {
  return admitProjectHistory(await request<unknown>(path, { method: "POST",
    body: JSON.stringify({ ...historyBinding(view, confirmed), ...(label === undefined ? {} : { label }) }) }));
}
export function createProjectVersion(view: ProjectHistory, label: string): Promise<ProjectHistory> {
  return historyAction("/api/project/history/versions", view, false, label);
}
export function restoreProjectVersion(view: ProjectHistory, id: number, confirmed: boolean): Promise<ProjectHistory> {
  if (!confirmed) return Promise.reject(new Error("Explicit restore confirmation is required."));
  return historyAction(`/api/project/history/versions/${id}/restore`, view, true);
}
export function deleteProjectVersion(view: ProjectHistory, id: number, confirmed: boolean): Promise<ProjectHistory> {
  if (!confirmed) return Promise.reject(new Error("Explicit version deletion confirmation is required."));
  return historyAction(`/api/project/history/versions/${id}/delete`, view, true);
}
export function clearProjectUndo(view: ProjectHistory, confirmed: boolean): Promise<ProjectHistory> {
  if (!confirmed) return Promise.reject(new Error("Explicit undo/redo clearing confirmation is required."));
  return historyAction("/api/project/history/clear-undo", view, true);
}

export async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    headers: init?.body ? { "Content-Type": "application/json" } : undefined,
    ...init,
  });
  if (!response.ok) {
    const body = await response.json().catch(() => null);
    noteRefusal(path, response.status);
    throw requestError(response.status, body?.error ?? `${response.status} ${response.statusText}`, body);
  }
  if (response.headers.get("content-length") === "0") {
    return undefined as T;
  }
  return response.json() as Promise<T>;
}

// A plain `Error` with the HTTP status tacked on — not a subclass, so a
// caller can duck-type `(e as { status?: number }).status` without needing
// an `instanceof` check against a class this module would then have to keep
// exported through every `vi.mock("./api", ...)` factory in the test suite.
// `BusMonitorPanel.tsx`'s mount-time reattach uses this to tell "no session
// exists yet" (`404`) apart from every other failure, which it does not
// silently swallow the same way. `body` is the parsed JSON error body
// (or `null`), for the few routes whose refusal carries more than `error`
// — `diffProject`'s `422` import refusal is one (see `importRefusal`).
function requestError(status: number, message: string, body: unknown = null): Error {
  const error = new Error(message) as Error & { status: number; body: unknown };
  error.status = status;
  error.body = body;
  return error;
}

/**
 * `clientToken` is the opaque per-load id `App.tsx`'s `runLoad` generates
 * with `crypto.randomUUID()` (ADR-0023 fix round 3, F9). The server stores
 * it on the operation and echoes it in every `LoadProgressSnapshot`;
 * `loadProgress.ts`'s `ownsOperation` is exact equality against it, not a
 * fact this module derives.
 */
export function importProject(
  path: string,
  clientToken: string,
  password?: string,
  discardChanges?: boolean,
): Promise<ProjectTree> {
  // AR08: a project password travels only in this request, only when one
  // was entered. It is never logged, stored or echoed by the client.
  // AR18 F1: `discardChanges` is sent only when a human confirmed it.
  return request("/api/project/import", {
    method: "POST",
    body: JSON.stringify({
      path,
      clientToken,
      ...(password ? { password } : {}),
      ...(discardChanges ? { discardChanges: true } : {}),
    }),
  });
}

export function openProject(path: string, clientToken: string, discardChanges?: boolean): Promise<ProjectTree> {
  return request("/api/project/open", {
    method: "POST",
    body: JSON.stringify({ path, clientToken, ...(discardChanges ? { discardChanges: true } : {}) }),
  });
}

/** Whether an open/import rejection is the server's "the open project has
 * unsaved changes" refusal (`409` with kind `projectUnsavedChanges`) —
 * distinct from the other `409`, a load already running. */
export function isUnsavedProjectConflict(e: unknown): boolean {
  const { status, body } = (e ?? {}) as { status?: unknown; body?: { kind?: unknown } | null };
  return status === 409 && body?.kind === "projectUnsavedChanges";
}

/** Revision-bound rename (docs/contracts/revision-bound-writes.md); `409 renameConflict` keeps nothing applied. */
export function renameEntity(kind: "device" | "group_address" | "installation", id: number, name: string,
  tree: ProjectTree, expectedName: string): Promise<ProjectTree> {
  const path = kind === "installation" ? `/api/installations/${id}`
    : `/api/${kind === "device" ? "devices" : "group-addresses"}/${id}/name`;
  return request(path, {
    method: "PATCH", body: JSON.stringify({ name, expectedName,
      serverIncarnation: tree.server_incarnation, snapshotRevision: tree.snapshot_revision,
      projectIncarnation: tree.project_incarnation }),
  });
}

/**
 * "Mark as programmed / not programmed" for all four parts (ADR-0129), bound to
 * the tree that showed the device. One undo step; `409 programmingStale` changes nothing.
 */
export function markDeviceProgramming(deviceId: number, programmed: boolean, tree: ProjectTree): Promise<ProjectTree> {
  return request(`/api/device/${deviceId}/programming`, {
    method: "POST", body: JSON.stringify({ programmed,
      serverIncarnation: tree.server_incarnation, projectIncarnation: tree.project_incarnation,
      snapshotRevision: tree.snapshot_revision }),
  });
}

export interface ImportSelection {
  sourceInstallation: number; targetInstallation: number; devices: number[]; lines: number[];
}
export interface ImportSourceInventory {
  sourceHash: string; sourceReport: unknown;
  installations: { id: number; name: string;
    devices: { id: number; name: string; address: string | null; line: number | null }[];
    lines: { id: number; name: string; address: string; deviceCount: number }[] }[];
}
export interface SelectionPreview {
  sourceHash: string; selection: ImportSelection;
  counts: { devices: number; lines: number; communicationObjects: number; parameters: number; modules: number; groupAddresses: number; buildingParts: number };
  mappings: { kind: string; source: number; target: number; reused: boolean }[];
  sourceReport: unknown; retainedSourceMayContainUnselectedData: boolean; retainedSourceEntries: number; notes: string[];
}
export interface SelectionPreviewResponse { preview: SelectionPreview; confirmationToken: string; }
export interface SelectionRequest { path: string; password?: string; sourceHash: string; selection: ImportSelection; confirmationToken?: string; }
export function inspectImportSource(path: string, password?: string): Promise<ImportSourceInventory> {
  return request("/api/project/import-selection/source", { method: "POST", body: JSON.stringify({ path, ...(password ? { password } : {}) }) });
}
export function previewImportSelection(body: SelectionRequest): Promise<SelectionPreviewResponse> {
  return request("/api/project/import-selection/preview", { method: "POST", body: JSON.stringify(body) });
}
export function applyImportSelection(body: SelectionRequest): Promise<{ preview: SelectionPreview; project: ProjectTree }> {
  return request("/api/project/import-selection/apply", { method: "POST", body: JSON.stringify(body) });
}

/** ADR-0136: device pairs of a source archive that could take plug-in bytes. Read-only. */
export function listPluginDataCandidates(path: string, password?: string): Promise<AdoptionListing> {
  return request("/api/project/plugin-data/candidates", { method: "POST", body: JSON.stringify({ path, ...(password ? { password } : {}) }) });
}
/** Bound to the tree it was shown under; the server keeps this one plan for apply. */
export function previewPluginData(body: {
  path: string; password?: string; sourceHash: string; request: { sourceDevice: number; targetDevice: number };
  serverIncarnation: string; projectIncarnation: number; snapshotRevision: number;
}): Promise<AdoptionPreviewResponse> {
  return request("/api/project/plugin-data/preview", { method: "POST", body: JSON.stringify(body) });
}
/** Applies exactly the previewed plan; the token is the only input. */
export function applyPluginData(confirmationToken: string): Promise<AdoptionApplyResponse> {
  return request("/api/project/plugin-data/apply", { method: "POST", body: JSON.stringify({ confirmationToken }) });
}
export function cancelPluginData(confirmationToken: string): Promise<{ cancelled: boolean }> {
  return request("/api/project/plugin-data/cancel", { method: "POST", body: JSON.stringify({ confirmationToken }) });
}

export function currentProject(): Promise<ProjectTree & { has_store_path: boolean }> {
  return request("/api/project");
}

export function statusMetrics(): Promise<StatusMetrics> {
  return request("/api/project/status-metrics");
}

/**
 * What the server is doing inside the one `importProject`/`openProject`
 * call that is still in flight — `GET /api/project/load-progress`, the
 * whole of ADR-0023's transport.
 *
 * `completed`/`total` are both `null` for every phase that has no real
 * count to report, which is most of them; the two that do are counting
 * things they have already finished, never predicting. Nothing here is
 * derived from elapsed time, and the snapshot deliberately carries no
 * timestamp for a caller to be tempted by.
 */
export interface LoadProgressSnapshot {
  /** Monotonic per server run, never reused. Not how a poller tells its
   * own load apart from anyone else's — see `clientToken` for that; this
   * is purely a server-side sequence number. */
  operationId: number;
  kind: "import" | "open";
  /** The file name, never the full path. */
  source: string;
  /** A wire phase name (`loadProgress.ts`'s `LOAD_PHASES`). */
  phase: string;
  completed: number | null;
  total: number | null;
  status: "running" | "succeeded" | "failed";
  /** Set only when `status` is `"failed"` — the same message the POST
   * rejected with, kept for a client that lost that response. */
  error: string | null;
  /** The `clientToken` this operation was started with, or `null` when
   * none was sent. `loadProgress.ts`'s `ownsOperation` is exact equality
   * between this and the token `runLoad` generated for its own load
   * (ADR-0023 fix round 3, F9) — the entire ownership test. */
  clientToken: string | null;
}

/** `null` when this server run has never loaded anything. */
export function loadProgress(): Promise<LoadProgressSnapshot | null> {
  return request("/api/project/load-progress");
}

/**
 * Whether every acknowledged project edit is in the project file (ADR-0166):
 * a user's server answers an edit first and writes it in the background.
 */
export type JournalStatus =
  | { state: "saved" }
  | { state: "saving" }
  | { state: "failed"; message: string };

export function journalStatus(): Promise<JournalStatus> {
  return request("/api/project/journal");
}

/** Runs a failed background write again; answers the state right after. */
export function retryJournal(): Promise<JournalStatus> {
  return request("/api/project/journal/retry", { method: "POST" });
}

/**
 * The three spellings `POST /api/project/new` accepts for
 * `groupAddressStyle` — the same tokens ETS writes into a `.knxproj` and
 * `knx-store` persists, so nothing here needs translating on the way to
 * the server (see `routes.rs`'s `parse_group_address_style`). What the
 * *user* reads is a catalogue entry per member; these are wire values,
 * never labels.
 */
export type GroupAddressStyle = "Free" | "TwoLevel" | "ThreeLevel";

export interface NewProjectOptions {
  name: string;
  installationName: string;
  /** BCP-47 tag the project's own texts are stored under
   * (`knx_core::Language`), unrelated to the UI chrome language. */
  language: string;
  /** Effectively permanent once group addresses exist — nothing in the
   * domain restyles a project afterwards — which is why it is asked for
   * at creation rather than left to a default. */
  groupAddressStyle: GroupAddressStyle;
  /**
   * Throws away the open project's unsaved edits. Only ever `true`
   * because a human read what was at stake and said so: the server
   * refuses with `409` by default precisely so this cannot happen by
   * omission, and re-sending with this flag is the one way past it.
   */
  discardChanges?: boolean;
  /** ADR-0093: the wizard's starting structure, applied together with the
   * new project or refused (`422`, kind `projectSeedInvalid`) without
   * replacing anything. Omitted means none. */
  seed?: ProjectSeed;
}

/**
 * Creates an empty project server-side, replacing whatever is open. The
 * only path to a project that never came from a file — an ETS import or
 * a `.knxdb` open are the other two — and therefore the entry point for
 * installing a device from the product catalogue with no `.knxproj` in
 * sight.
 *
 * Rejects with a `409`-carrying error when the open project has unsaved
 * edits and `discardChanges` was not set; `isUnsavedChangesConflict`
 * below is how a caller tells that apart from a real failure.
 */
export function newProject(options: NewProjectOptions): Promise<ProjectTree> {
  return request("/api/project/new", {
    method: "POST",
    body: JSON.stringify({
      name: options.name,
      installationName: options.installationName,
      language: options.language,
      groupAddressStyle: options.groupAddressStyle,
      // Always explicit, never omitted: `false` on the wire says the same
      // thing as an absent field to the server, and saying it out loud
      // makes "did this request ask to discard anything?" answerable by
      // looking at the body alone.
      discardChanges: options.discardChanges === true,
      ...(options.seed === undefined ? {} : { seed: options.seed }),
    }),
  });
}

/** Whether a `newProject` rejection is the server's "the open project has
 * unsaved changes" refusal (`409`) rather than a failure — the one error
 * a caller must turn into a question for the user instead of a toast. */
export function isUnsavedChangesConflict(e: unknown): boolean {
  return errorStatus(e) === 409;
}

/** Restyle through the existing undoable project command; numeric addresses stay intact. */
export function setGroupAddressStyle(groupAddressStyle: GroupAddressStyle): Promise<ProjectTree> {
  return request("/api/project/group-address-style", {
    method: "POST",
    body: JSON.stringify({ groupAddressStyle }),
  });
}

export function saveProject(): Promise<void> {
  return request("/api/project/save", { method: "POST" });
}

/**
 * `overwrite` is sent only after the user confirmed replacing an existing
 * file; without it the server refuses one with `409 fileExists` and writes
 * nothing (see `isSaveAsFileExists`).
 */
export function saveProjectAs(path: string, overwrite = false): Promise<void> {
  return request("/api/project/save-as", {
    method: "POST",
    body: JSON.stringify(overwrite ? { path, overwrite: true } : { path }),
  });
}

/** Save As named a file that already exists; nothing was written. */
export function isSaveAsFileExists(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 409 && error.body?.kind === "fileExists";
}

// `language` picks which stored translation row `com_objects[].name`/
// `.description` come back as (T33) — same convention as
// `deviceParameters` below, via the same `languageQuery` helper, so the
// two device-detail-adjacent endpoints don't grow separate opinions about
// how an optional language becomes a query string.
export function deviceDetail(deviceId: number, language?: string | null): Promise<DeviceDetail> {
  return request(`/api/device/${deviceId}${languageQuery(language)}`);
}

export function setIndividualAddress(deviceId: number, address: string | null): Promise<ProjectTree> {
  return request("/api/individual-address", {
    method: "POST",
    body: JSON.stringify({ deviceId, address }),
  });
}

export function setComObjectDpt(comObjectId: number, dpt: string | null): Promise<ProjectTree> {
  return request("/api/com-object-dpt", {
    method: "POST",
    body: JSON.stringify({ comObjectId, dpt }),
  });
}

export function setDeviceDescription(
  deviceId: number,
  description: string | null,
): Promise<ProjectTree> {
  return request("/api/device-description", {
    method: "POST",
    body: JSON.stringify({ deviceId, description }),
  });
}

// ADR-0164: `null` removes the description; any string is kept byte-exact.
export function setGroupAddressDescription(
  groupAddressId: number,
  description: string | null,
): Promise<ProjectTree> {
  return request("/api/group-address-description", {
    method: "POST",
    body: JSON.stringify({ groupAddressId, description }),
  });
}

export function setComObjectDescription(
  comObjectId: number,
  description: string | null,
): Promise<ProjectTree> {
  return request("/api/com-object-description", {
    method: "POST",
    body: JSON.stringify({ comObjectId, description }),
  });
}

export type ComFlagName =
  | "Read"
  | "Write"
  | "Transmit"
  | "Update"
  | "Communication"
  | "ReadOnInit";

export function setComObjectFlag(
  comObjectId: number,
  flag: ComFlagName,
  value: boolean,
): Promise<ProjectTree> {
  return request("/api/com-object-flag", {
    method: "POST",
    body: JSON.stringify({ comObjectId, flag, value }),
  });
}

// `null` clears the user's own edit; the captured declaration never changes.
export type ObjectPriorityToken = "Low" | "High" | "Alert";

export function setComObjectPriority(
  comObjectId: number,
  priority: ObjectPriorityToken | null,
): Promise<ProjectTree> {
  return request("/api/com-object-priority", {
    method: "POST",
    body: JSON.stringify({ comObjectId, priority }),
  });
}

// MODEL-01 / ADR-0070: `installationId` names the installation of a
// range-less address; absent keeps the server's first-installation default.
export function createGroupAddress(
  name: string,
  address: string,
  rangeId?: number,
  installationId?: number,
): Promise<ProjectTree> {
  return request("/api/group-addresses", {
    method: "POST",
    body: JSON.stringify({ name, address, rangeId, installationId }),
  });
}

export function deleteGroupAddress(id: number): Promise<ProjectTree> {
  return request(`/api/group-addresses/${id}`, { method: "DELETE" });
}

export function createGroupRange(
  name: string,
  start: string,
  end: string,
  parentId?: number,
  installationId?: number,
): Promise<ProjectTree> {
  return request("/api/group-ranges", {
    method: "POST",
    body: JSON.stringify({ name, start, end, parentId, installationId }),
  });
}

export function deleteGroupRange(id: number): Promise<ProjectTree> {
  return request(`/api/group-ranges/${id}`, { method: "DELETE" });
}

export function renameGroupRange(id: number, name: string): Promise<ProjectTree> {
  return request(`/api/group-ranges/${id}`, { method: "PATCH", body: JSON.stringify({ name }) });
}

export function moveGroupRange(id: number, parentId: number | null): Promise<ProjectTree> {
  return request("/api/move-group-range", {
    method: "POST",
    body: JSON.stringify({ id, parentId }),
  });
}

export function createBuildingPart(
  name: string,
  kind: string,
  parentId?: number,
  installationId?: number,
): Promise<ProjectTree> {
  return request("/api/building-parts", {
    method: "POST",
    body: JSON.stringify({ name, kind, parentId, installationId }),
  });
}

export function deleteBuildingPart(id: number): Promise<ProjectTree> {
  return request(`/api/building-parts/${id}`, { method: "DELETE" });
}

export function renameBuildingPart(id: number, name: string): Promise<ProjectTree> {
  return request(`/api/building-parts/${id}`, {
    method: "PATCH",
    body: JSON.stringify({ name }),
  });
}

export function moveBuildingPart(id: number, parentId: number | null): Promise<ProjectTree> {
  return request("/api/move-building-part", {
    method: "POST",
    body: JSON.stringify({ id, parentId }),
  });
}

export function moveDeviceToBuildingPart(
  deviceId: number,
  partId: number | null,
): Promise<ProjectTree> {
  return request("/api/move-device-to-building-part", {
    method: "POST",
    body: JSON.stringify({ deviceId, partId }),
  });
}

// `direction` is `"Send"` or `"Receive"` — the same strings
// `ComObjectNode.links[].direction` already carries (both sides format
// `knx_core::Direction`'s `Debug` form), so a link read from the Inspector
// can be passed straight back to `unlinkComObject` unchanged.
export function linkComObject(
  comObjectId: number,
  gaId: number,
  direction: string,
): Promise<ProjectTree> {
  return request("/api/group-links", {
    method: "POST",
    body: JSON.stringify({ comObjectId, gaId, direction }),
  });
}

export function unlinkComObject(
  comObjectId: number,
  gaId: number,
  direction: string,
): Promise<ProjectTree> {
  return request("/api/group-links", {
    method: "DELETE",
    body: JSON.stringify({ comObjectId, gaId, direction }),
  });
}

export function createArea(name: string, address: number, installationId?: number): Promise<ProjectTree> {
  return request("/api/areas", { method: "POST", body: JSON.stringify({ name, address, installationId }) });
}

// MODEL-02 / ADR-0071: an explicit repair keeps exactly the named slot and
// removes every other placement (one undo step); the server refuses when
// nothing is ambiguous or the slot is not a current placement.
export type PlacementKeep = { lineId: number } | { unassignedInstallationId: number };

export function repairDevicePlacement(deviceId: number, keep: PlacementKeep): Promise<ProjectTree> {
  const body = "lineId" in keep
    ? { deviceId, keepLineId: keep.lineId }
    : { deviceId, keepUnassignedInstallationId: keep.unassignedInstallationId };
  return request("/api/repair/device-placement", { method: "POST", body: JSON.stringify(body) });
}

export function repairLineOwner(lineId: number, keepAreaId: number): Promise<ProjectTree> {
  return request("/api/repair/line-owner", { method: "POST", body: JSON.stringify({ lineId, keepAreaId }) });
}

export function deleteArea(id: number): Promise<ProjectTree> {
  return request(`/api/areas/${id}`, { method: "DELETE" });
}

export function renameArea(id: number, name: string): Promise<ProjectTree> {
  return request(`/api/areas/${id}`, { method: "PATCH", body: JSON.stringify({ name }) });
}

export function createLine(
  areaId: number,
  name: string,
  address: number,
  mediumRef: string,
): Promise<ProjectTree> {
  return request("/api/lines", {
    method: "POST",
    body: JSON.stringify({ areaId, name, address, mediumRef }),
  });
}

export function deleteLine(id: number): Promise<ProjectTree> {
  return request(`/api/lines/${id}`, { method: "DELETE" });
}

export function renameLine(id: number, name: string): Promise<ProjectTree> {
  return request(`/api/lines/${id}`, { method: "PATCH", body: JSON.stringify({ name }) });
}

export function moveLineToArea(id: number, areaId: number): Promise<ProjectTree> {
  return request("/api/move-line-to-area", {
    method: "POST",
    body: JSON.stringify({ id, areaId }),
  });
}

export function moveDeviceToLine(deviceId: number, lineId: number | null): Promise<ProjectTree> {
  return request("/api/move-device", {
    method: "POST",
    body: JSON.stringify({ deviceId, lineId }),
  });
}

// Server-only DTOs (`apps/knx-server/src/routes.rs`'s `CatalogManufacturerDto`/
// `CatalogItemDto`) — not `knx-projection` types, so no `ts-rs` binding exists
// for them; hand-written to match the JSON shape, same as every request
// body's plain object literal above.
export interface CatalogManufacturer {
  id: string;
  name: string | null;
}

export interface CatalogItem {
  id: string;
  manufacturerId: string;
  name: string | null;
  number: string | null;
  visibleDescription: string | null;
  productRefId: string | null;
  hardware2programRefId: string | null;
  // AR10 slice 2b: the stored language that answered `name` /
  // `visibleDescription` (`de-DE` for `de`), `null` for the package's own
  // text, whose declared language is `sourceLanguage` (`null` if undeclared).
  nameLanguage: string | null;
  visibleDescriptionLanguage: string | null;
  sourceLanguage: string | null;
  /** Additive provenance metadata; absent on older servers. */
  details?: CatalogItemDetails;
}

export interface CatalogItemDetails {
  applicationProgramId: string | null;
  applicationName: string | null;
  applicationVersion: string | null;
  catalogSectionId: string | null;
  /** Section display name; absent on servers older than this field. */
  catalogSectionName?: string | null;
  /** Declared mask version (e.g. `MV-0701`); absent on older servers. */
  maskVersion?: string | null;
  /** Comma-separated medium types (e.g. `TP1`); absent on older servers. */
  mediumTypes?: string | null;
  sourceNames: string[];
}

/** What removing one placement means; saved projects that are not open are not checked. */
export interface CatalogCleanupImpact {
  /** No placement of this exact product + application pair is left afterwards. */
  lastPlacementForBinding: boolean;
  /** Devices of the open project bound to this exact pair. */
  openProjectDevices: number;
}

export type CatalogCleanupItem = CatalogItem & { impact: CatalogCleanupImpact };

export interface CatalogCleanupPreview {
  token: string;
  items: CatalogCleanupItem[];
}

/** The catalogue changed since the preview: nothing was removed, preview again. */
export function isCatalogueCleanupStale(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 409 && error.body?.kind === "catalogueCleanupStale";
}

export function previewCatalogCleanup(itemIds: string[]): Promise<CatalogCleanupPreview> {
  return request("/api/catalog/cleanup/preview", { method: "POST", body: JSON.stringify({ itemIds }) });
}

export function applyCatalogCleanup(itemIds: string[], token: string): Promise<{ removedItemIds: string[]; backup: string }> {
  return request("/api/catalog/cleanup/apply", { method: "POST", body: JSON.stringify({ itemIds, token, confirmed: true }) });
}

export interface CatalogInstallMember {
  path: string;
  // Not a taxonomy to switch on: the server already qualifies the one role
  // that could be misread as a passed check ("Signature (stored, not
  // verified)" — KNOWN_LIMITATIONS.md §85). Display it, don't parse it.
  role: string;
  sha256: string;
  size: number;
}

export interface CatalogInstallCount {
  category:
    | "archive_member"
    | "product"
    | "application_program"
    | "parameter"
    | "communication_object"
    | "dynamic_node"
    | "module"
    | "baggage_index"
    | "baggage"
    | "unknown_construct"
    | "master_section"
    | "master_subtree"
    | "datapoint_type";
  disposition:
    | "read"
    | "stored"
    | "deduplicated"
    | "retained-but-uninterpreted"
    | "unsupported"
    | "dropped";
  count: number;
}

export interface CatalogUnknownConstruct {
  xpath: string;
  kind: "Element" | "Attribute";
  name: string;
  occurrences: number;
  sample: string | null;
}

export interface CatalogInstallDiagnostic {
  kind:
    | "unsupported-master-section"
    | "unsupported-master-subtree"
    | "master-identity-collision"
    | "malformed-master-declaration"
    | "unresolved-baggage-declaration"
    | "undeclared-baggage-payload";
  archivePath: string;
  xmlPath: string;
  detail: string;
  occurrences: number;
}

export interface CatalogInstallFacts {
  counts: CatalogInstallCount[];
  unknownConstructs: CatalogUnknownConstruct[];
  unknownOccurrences: number;
  diagnostics: CatalogInstallDiagnostic[];
}

export interface CatalogInstallReport {
  sha256: string;
  scheme: number;
  skipped: boolean;
  members: CatalogInstallMember[];
  unknown: number;
  conflicts: number;
  translations: { program: number; catalog: number; hardware: number; master: number };
  droppedDatapointTypes: number;
  facts: CatalogInstallFacts | null;
}

export interface CreationDiagnostic {
  kind:
    | "programlessProduct"
    | "ambiguousDpt"
    | "comObjectRefMissing"
    | "programRefMissing"
    | "dynamicOrModuleNotEvaluated";
  catalogItemId?: string;
  refId?: string;
  alternatives?: string[];
  programRef?: string;
  programId?: string;
  /** Ready-to-display English sentence built server-side. The UI no
   * longer prefers this: `CatalogBrowser.tsx`'s `describeCreationDiagnostic`
   * re-composes the sentence from the structured fields above so it can
   * render in the active UI language, and only falls back to this raw
   * string for a `kind` it doesn't recognise yet (see that function's own
   * comment, the D4 exception). */
  detail: string;
}

export interface CreateDeviceResponse {
  tree: ProjectTree;
  diagnostics: CreationDiagnostic[];
  /** Additive batch result; older servers may omit it for single-device responses. */
  items?: CreatedCatalogDevice[];
  /** ADR-0069: true when the server answered a resend from its record without applying it again. */
  replayed?: boolean;
}

export interface CreatedCatalogDevice {
  index: number;
  deviceId: number;
  name: string;
  /** MODEL-04: the address the server allocated, `null`/absent when none was requested. */
  address?: string | null;
  diagnostics: CreationDiagnostic[];
}

export function catalogManufacturers(): Promise<CatalogManufacturer[]> {
  return request("/api/catalog/manufacturers");
}

export function catalogItems(
  manufacturer?: string,
  search?: string,
  language?: string | null,
): Promise<CatalogItem[]> {
  const params = new URLSearchParams();
  if (manufacturer) params.set("manufacturer", manufacturer);
  if (search) params.set("search", search);
  if (language) params.set("language", language);
  const qs = params.toString();
  return request(`/api/catalog/items${qs ? `?${qs}` : ""}`);
}

// `ProductLanguageDto` (apps/knx-server/src/routes.rs) — server-local, no
// `ts-rs` binding, hand-written to match its `#[serde(rename_all =
// "camelCase")]` shape, same convention as `CatalogManufacturer`/
// `CatalogItem` above. `rows` is a plain count, not a completeness
// judgement — the Settings panel's label just reports it verbatim.
export interface ProductLanguage {
  language: string;
  rows: number;
}

// Returns `[]` when no product database is installed (the server's own
// doc comment on `product_languages`), not an error — callers render that
// as "no languages available" rather than treating it as a failed fetch.
export function productLanguages(): Promise<ProductLanguage[]> {
  return request("/api/product-languages");
}

/// What the running build is: `<version>[+g<sha>]`, straight from
/// `knx-server`'s `version_string()` and therefore from its manifest plus
/// the commit the build knew about. Carries no crate name — the About
/// dialog puts the *application's* name in front of it. Fetched rather
/// than imported from `package.json`, which versions the frontend package
/// and nothing else.
export function serverVersion(signal?: AbortSignal): Promise<{ version: string }> {
  return request("/api/version", signal ? { signal } : undefined);
}

/**
 * `GET /api/auth/status`'s answer (ADR-0026). `required` decides whether a
 * login screen may exist at all — the desktop shell runs with
 * authentication off and answers `{ required: false, authenticated: true }`,
 * which is the branch that keeps a password prompt off a machine that never
 * had one. The call deliberately does not refresh the session's idle clock,
 * so asking is free and changes nothing.
 */
export interface AuthStatus {
  required: boolean;
  authenticated: boolean;
}

export function authStatus(): Promise<AuthStatus> {
  return request("/api/auth/status");
}

/**
 * `POST /api/auth/login`. Resolves once the session cookie is set (the
 * cookie is `HttpOnly`, so nothing here can read it and nothing here needs
 * to); rejects with status 401 for a wrong password — after the server's
 * deliberate penalty delay, which is why the caller must not let a second
 * attempt start while this one is in flight — or 400 if this server has no
 * password configured at all.
 *
 * The password goes in the body and nowhere else: never a query string,
 * never a header, never a log line.
 */
export function login(password: string): Promise<{ authenticated: boolean }> {
  return request("/api/auth/login", {
    method: "POST",
    body: JSON.stringify({ password }),
  });
}

/** `POST /api/auth/logout`. Idempotent, and answers 200 even with no session. */
export function logout(): Promise<{ authenticated: boolean }> {
  return request("/api/auth/logout", { method: "POST" });
}

/// Uses multipart directly rather than `request()`: setting JSON's
/// `Content-Type` on a FormData request would remove the required boundary.
export async function installProductPackage(file: File): Promise<CatalogInstallReport> {
  const form = new FormData();
  form.append("file", file);
  return postForm("/api/catalog/install", form);
}

/** A multipart POST: FormData sets its own boundary, so it bypasses `request()`'s JSON header. */
async function postForm<T>(path: string, form: FormData): Promise<T> {
  const response = await fetch(path, { method: "POST", body: form });
  if (!response.ok) {
    const body = await response.json().catch(() => null);
    noteRefusal(path, response.status);
    throw requestError(response.status, body?.error ?? `${response.status} ${response.statusText}`, body);
  }
  return response.json() as Promise<T>;
}

// ADR-0118 / docs/contracts/catalogue-update.md: previewed, backed-up
// catalogue updates. The server keeps no upload: apply sends the same file
// again with the preview's token.
export interface CatalogueProgramUpdate {
  id: string; manufacturerId: string; name: string | null; applicationNumber: string | null; applicationVersion: string | null;
  status: "new" | "newVersion" | "alreadyInstalled";
  installedVersions: { id: string; applicationVersion: string | null }[];
}
export interface CatalogueUpdatePreview {
  sourceName: string; packageSha256: string; packageAlreadyInstalled: boolean; programs: CatalogueProgramUpdate[];
  productsAdded: number; hardware2programsAdded: number; idConflicts: number; catalogueFingerprint: string; token: string;
  /** Present for a vendor ZIP of product packages (ADR-0140); `programs` then spans every inner package. */
  wrapper?: CatalogueWrapperPreview | null;
}
/** Inner packages of a vendor ZIP and the members that are reported but never stored. */
export interface CatalogueWrapperPreview {
  packages: { path: string; sha256: string; alreadyInstalled: boolean }[];
  /** `appleDouble`: macOS file metadata (RFC 1740 magic), even when named like a `.knxprod`. */
  otherMembers: { path: string; size: number; sha256: string; kind: "file" | "appleDouble" }[];
}
export interface CatalogueUpdatePreviewAnswer { applied: false; preview: CatalogueUpdatePreview }
/** One entry per installed package: the file itself (`path` null) or each inner package of a vendor ZIP. */
export interface CatalogueAppliedPackage { path: string | null; report: CatalogInstallReport }
export interface CatalogueUpdateApplied { applied: true; preview: CatalogueUpdatePreview; backup: string; packages: CatalogueAppliedPackage[] }
/** `identity` is opaque: which file the name was when listed; a deletion must present it (B5). */
export interface CatalogueBackup { name: string; bytes: number; modifiedUnixSeconds: number; identity: string }
export async function previewCatalogUpdate(file: File): Promise<CatalogueUpdatePreviewAnswer> {
  const form = new FormData();
  form.append("file", file);
  return postForm("/api/catalog/update/preview", form);
}
export async function applyCatalogUpdate(file: File, token: string): Promise<CatalogueUpdateApplied> {
  const form = new FormData();
  form.append("token", token);
  form.append("file", file);
  return postForm("/api/catalog/update/apply", form);
}
export function catalogBackups(): Promise<{ backups: CatalogueBackup[] }> {
  return request("/api/catalog/backups");
}
/** Restores a backup the server listed; the server accepts no other name. */
export function restoreCatalogBackup(name: string): Promise<{ restored: string }> {
  return request("/api/catalog/restore", { method: "POST", body: JSON.stringify({ name }) });
}
/** Deletes the listed backup the user confirmed; a file changed since the listing is kept (409). */
export function deleteCatalogBackup(name: string, identity: string): Promise<{ deleted: string }> {
  return request("/api/catalog/backups/delete", { method: "POST", body: JSON.stringify({ name, identity, confirmed: true }) });
}
/** The backup is no longer the file that was listed: list again, nothing was deleted. */
/** Goal B3: one stored `BusAccess`/`IPConfig` record; values hidden unless `revealed`. */
export interface StoredRecordField {
  name: string; part: "attribute" | "parameter"; known: boolean;
  value: string | null;
  hidden: { class: "empty" | "ipv4Address" | "macAddress" | "guid" | "number" | "text"; length: number } | null;
}
export interface StoredRecord {
  recordId: string; element: string; status: "read" | "tooLarge" | "notWellFormed"; revealed: boolean;
  owner: { kind: "line" | "device" | "unattributed"; id: number | null; address: string | null; name: string | null;
    reason: "notKeyed" | "noMatch" | "severalMatches" | null };
  source: { sourcePath: string; xpath: string; size: number; sha256: string };
  fields: StoredRecordField[];
  /** Child element names kept but not read, and `parameterNotSplit`. */
  unread: string[];
}
export interface StoredBusAccess { records: StoredRecord[] }
/** Read-only; every endpoint value comes back hidden. */
export function storedBusAccess(): Promise<StoredBusAccess> {
  return request("/api/project/stored-bus-access");
}
/** The one record's values, on the user's explicit request. Nothing is written or connected. */
export function revealStoredBusAccess(recordId: string): Promise<StoredRecord> {
  return request("/api/project/stored-bus-access/reveal", { method: "POST", body: JSON.stringify({ recordId }) });
}
/** The record is no longer in the open project: read the list again. */
export function isStoredBusAccessChanged(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 404 && error.body?.kind === "storedBusAccessChanged";
}
export function isCatalogueBackupChanged(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 409 && error.body?.kind === "catalogueBackupChanged";
}
/** The catalogue or the file changed since the preview: preview again. */
export function isCatalogueUpdateStale(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 409 && error.body?.kind === "catalogueUpdateStale";
}

/** ADR-0094 (L3): what importing a legacy ETS3 product database (`.vd3`–`.vd5`) did. */
export interface LegacyInstallReport {
  payloadSha256: string;
  originalSha256: string;
  /** `LX` plus eight hex digits: the id namespace of this database's content. */
  namespace: string;
  /** The same content was already imported; only the file name was recorded. */
  skipped: boolean;
  programs: string[];
  catalogItems: number;
  parameters: number;
  parameterRefs: number;
  comObjectRefs: number;
  translations: number;
  /** Server-composed English detail; `kind` is the stable token. */
  diagnostics: { kind: string; detail: string }[];
  /** Which password opened the file; the password itself never comes back. */
  password: "none" | "given" | "remembered";
  /** The given password is now the remembered one. */
  remembered: boolean;
  rememberProblem: string | null;
}

/**
 * `POST /api/catalog/install-legacy`. Without `password` the server tries
 * the one remembered password; `remember` keeps a given one, but only after
 * it opened the file. The password travels only in this request.
 */
export async function installLegacyProductDatabase(
  file: File,
  password?: string,
  remember = false,
): Promise<LegacyInstallReport> {
  const form = new FormData();
  if (password) form.append("password", password);
  if (remember) form.append("remember", "true");
  form.append("file", file);
  const path = "/api/catalog/install-legacy";
  const response = await fetch(path, { method: "POST", body: form });
  if (!response.ok) {
    const body = await response.json().catch(() => null);
    noteRefusal(path, response.status);
    throw requestError(response.status, body?.error ?? `${response.status} ${response.statusText}`, body);
  }
  return response.json() as Promise<LegacyInstallReport>;
}

/** `GET`/`DELETE /api/legacy-password`: the one remembered legacy password, never its value. */
export interface LegacyPasswordStatus {
  /** The server has a configuration directory to remember a password in. */
  available: boolean;
  remembered: boolean;
  /** Why the remembered file cannot be used, for example too open permissions. */
  problem: string | null;
  /** Only after forgetting: there was one. */
  forgot?: boolean;
}

export function legacyPasswordStatus(): Promise<LegacyPasswordStatus> {
  return request("/api/legacy-password");
}

export function forgetLegacyPassword(): Promise<LegacyPasswordStatus> {
  return request("/api/legacy-password", { method: "DELETE" });
}

/** MODEL-04: opt-in catalog batch options; all are part of the replay fingerprint. */
export interface CatalogCreateOptions {
  allocateAddresses: boolean;
  uniqueNames: boolean;
  /** ADR-0093: installation of a line-less device; must agree with line and part. */
  installationId?: number;
  /** ADR-0093: building part (e.g. room) every new device is placed in, same undo step. */
  buildingPartId?: number;
  /** ADR-0093: the preview's names/addresses; a mismatch is refused with `409`. */
  expected?: ExpectedCatalogDevice[];
}

export interface ExpectedCatalogDevice {
  name: string;
  address?: string | null;
}

/** `POST /api/devices/preview`: what a create would do now; nothing is changed. */
export interface CatalogPreview {
  items: { index: number; name: string; address: string | null }[];
  diagnostics: CreationDiagnostic[];
  installationId: number | null;
}

export interface CatalogPreviewRequest {
  lineId: number | null;
  catalogItemId: string;
  name: string;
  quantity: number;
  allocateAddresses: boolean;
  uniqueNames: boolean;
  installationId?: number;
  buildingPartId?: number;
}

export function previewDevices(body: CatalogPreviewRequest): Promise<CatalogPreview> {
  return request("/api/devices/preview", {
    method: "POST",
    body: JSON.stringify({ ...(body.lineId === null ? {} : { lineId: body.lineId }),
      catalogItemId: body.catalogItemId, name: body.name,
      ...(body.quantity === 1 ? {} : { quantity: body.quantity }),
      ...(body.allocateAddresses ? { allocateAddresses: true } : {}),
      ...(body.uniqueNames ? { uniqueNames: true } : {}),
      ...(body.installationId === undefined ? {} : { installationId: body.installationId }),
      ...(body.buildingPartId === undefined ? {} : { buildingPartId: body.buildingPartId }) }),
  });
}

/** Whether a create was refused because the project changed since its preview. */
export function isPreviewStale(e: unknown): boolean {
  const error = e as { status?: unknown; body?: { kind?: unknown } } | null;
  return error?.status === 409 && error.body?.kind === "catalogPreviewStale";
}

export function createDevice(
  lineId: number | null,
  catalogItemId: string,
  name: string,
  quantity = 1,
  requestId?: string,
  options: CatalogCreateOptions = { allocateAddresses: false, uniqueNames: false },
): Promise<CreateDeviceResponse> {
  return request("/api/devices", {
    method: "POST",
    body: JSON.stringify({ ...(lineId === null ? {} : { lineId }), catalogItemId, name,
      ...(quantity === 1 ? {} : { quantity }), ...(requestId === undefined ? {} : { requestId }),
      // Both default to false on the server; only a chosen option travels.
      ...(options.allocateAddresses ? { allocateAddresses: true } : {}),
      ...(options.uniqueNames ? { uniqueNames: true } : {}),
      ...(options.installationId === undefined ? {} : { installationId: options.installationId }),
      ...(options.buildingPartId === undefined ? {} : { buildingPartId: options.buildingPartId }),
      ...(options.expected === undefined ? {} : { expected: options.expected }) }),
  });
}

export function deleteDevice(id: number): Promise<ProjectTree> {
  return request(`/api/devices/${id}`, { method: "DELETE" });
}

export function batchDeleteDevices(ids: number[]): Promise<ProjectTree> {
  return request("/api/devices/batch-delete", {
    method: "POST",
    body: JSON.stringify({ ids }),
  });
}

export function batchDeleteGroupAddresses(ids: number[]): Promise<ProjectTree> {
  return request("/api/group-addresses/batch-delete", {
    method: "POST",
    body: JSON.stringify({ ids }),
  });
}

/**
 * ADR-0138: applies the user's choice for every note a delete would strand
 * together with the delete, as one undo step, bound to the snapshot named in
 * the `noteDispositionRequired` refusal. A changed project is a `409`
 * `noteDispositionStale`; an incomplete or invalid choice a `422`.
 */
export function deleteWithNotes(context: DispositionContext, deletion: Deletion, choices: WireChoice[]): Promise<ProjectTree> {
  return request("/api/project/delete-with-notes", {
    method: "POST",
    body: JSON.stringify({ ...context, delete: deletion, choices }),
  });
}

export function batchMoveDevicesToLine(
  deviceIds: number[],
  lineId: number | null,
): Promise<ProjectTree> {
  return request("/api/devices/batch-move-line", {
    method: "POST",
    body: JSON.stringify({ deviceIds, lineId }),
  });
}

export function batchMoveDevicesToBuildingPart(
  deviceIds: number[],
  buildingPartId: number | null,
): Promise<ProjectTree> {
  return request("/api/devices/batch-move-building-part", {
    method: "POST",
    body: JSON.stringify({ deviceIds, buildingPartId }),
  });
}

// `CsvProblemDto` (apps/knx-server/src/routes.rs) — server-local, no
// `ts-rs` binding, hand-written to match its `#[serde(rename_all =
// "camelCase")]` JSON shape. Doubles as an export warning and an import
// row-level problem, same as the Rust side reuses one type for both.
export interface CsvProblem {
  row: number | null;
  severity: "error" | "warning";
  detail: string;
}

export interface CsvExportReport {
  warnings: CsvProblem[];
}

// "KNXBench group-address CSV v1" (crates/knx-csv, design
// docs/superpowers/specs/2026-09-10-csv-group-address-exchange-design.md)
// — a format this project defines and owns, not an ETS export. `path` is a
// fresh write target resolved server-side, like every route that writes a
// file the user named.
// MODEL-01: `installationId` names the source installation; absent means the
// first one.
export function exportGroupAddressesCsv(path: string, installationId?: number): Promise<CsvExportReport> {
  return request("/api/group-addresses/csv-export", {
    method: "POST",
    body: JSON.stringify({ path, installationId }),
  });
}

export interface IgnoredColumn {
  name: string;
  reason: "readOnly" | "unknown";
}

export interface CsvDestructiveChange {
  row: number;
  action: "readdress" | "delete" | "clearDescription";
  id: number;
  sourceAddress: number;
  targetAddress: number | null;
  affectedLinks: Array<{ comObject: number; direction: "send" | "receive" }>;
}

export interface CsvImportReport {
  separator: string;
  rowsRead: number;
  created: number;
  updated: number;
  readdressed: number;
  deleted: number;
  unchanged: number;
  // Optional so an older server's report without the field stays valid.
  descriptionsCleared?: number;
  destructiveChanges: CsvDestructiveChange[];
  ignoredColumns: IgnoredColumn[];
  problems: CsvProblem[];
}

export interface CsvImportResponse {
  tree: ProjectTree;
  report: CsvImportReport;
  applied: boolean;
  confirmationToken: string | null;
}

// A file that parses but contains a row-level error rejects with a 400
// (`request()` throws, `tree` never reaches the caller) and leaves the
// open project untouched — see `import_group_addresses_csv` in
// apps/knx-server/src/routes.rs.
// MODEL-01: `installationId` names the target installation. The server binds
// it into the confirmation token, so preview and confirmation must name the
// same one.
// KL-038b: the file's encoding is the user's explicit choice, never guessed;
// absent means UTF-8. The token also binds it, so both requests must agree.
// `clearBlankDescriptions` makes a blank Description cell remove an existing
// description; each removal is a destructive change the token also binds.
export type CsvImportEncoding = "utf-8" | "windows-1252";

export function importGroupAddressesCsv(
  path: string,
  confirmationToken?: string,
  installationId?: number,
  encoding?: CsvImportEncoding,
  clearBlankDescriptions?: boolean,
): Promise<CsvImportResponse> {
  return request("/api/group-addresses/csv-import", {
    method: "POST",
    body: JSON.stringify({
      path,
      ...(confirmationToken ? { confirmationToken } : {}),
      installationId,
      ...(encoding ? { encoding } : {}),
      ...(clearBlankDescriptions ? { clearBlankDescriptions } : {}),
    }),
  });
}

// `DocumentationWarningDto`/`DocumentationExportReportDto`
// (apps/knx-server/src/routes.rs) — server-local, no `ts-rs` binding,
// hand-written to match their `#[serde(rename_all = "camelCase")]` JSON
// shape (a no-op here: every field is already a single word). The export
// itself writes a self-contained "project documentation" HTML file —
// never an "ETS report", since no ETS-produced sample exists anywhere in
// this repository to be compatible with.
export interface ReportWarning {
  location: string;
  detail: string;
}

export interface DocumentationExportReport {
  warnings: ReportWarning[];
}

// `DocumentationPreviewReportDto` (apps/knx-server/src/routes.rs): the same
// self-contained HTML the export writes, returned instead of written.
export interface DocumentationPreview {
  html: string;
  warnings: ReportWarning[];
}

// Without `options` the server falls back to all sections in English.
export function exportDocumentation(
  path: string,
  options?: DocumentationOptions,
): Promise<DocumentationExportReport> {
  return request("/api/project/documentation-export", {
    method: "POST",
    body: JSON.stringify({ path, ...options }),
  });
}

export function previewDocumentation(options: DocumentationOptions): Promise<DocumentationPreview> {
  return request("/api/project/documentation-preview", {
    method: "POST",
    body: JSON.stringify(options),
  });
}

// `LogEntry` (apps/knx-server/src/session_log.rs) — server-local, no
// `ts-rs` binding, hand-written to match its `#[serde(rename_all =
// "camelCase")]` JSON shape (same pattern as `CatalogInstallReport` above).
export interface LogEntry {
  timestamp: string;
  severity: "error" | "warning" | "info";
  source: string;
  message: string;
  location: string | null;
  detail: string | null;
  diagnostic?: SettingsDiagnostic;
}

export function getSessionLog(): Promise<LogEntry[]> {
  return request("/api/log");
}

// ---------------------------------------------------------------------
// `POST /api/project/diff` (T14) DTOs (`apps/knx-server/src/routes.rs`,
// search for "diff"). `knx_diff::*` has no `ts-rs` binding (the crate
// deliberately does not derive `Serialize` — its own module doc), so
// every interface below is hand-written to match its DTO's
// `#[serde(rename_all = "camelCase")]` shape, same convention as
// `CsvProblem` above. `EntityTable<K, F>`/`EntityChange<K, F>`/
// `AmbiguityNote<K>` mirror `EntityTableDto`/`EntityChangeDto`/
// `AmbiguityNoteDto`, generic there for the same reason they are generic
// here. Devices get their own non-generic `DeviceTable`/`DeviceChange`,
// mirroring `DeviceTableDto`/`DeviceChangeDto` — nesting a device's
// communication objects/parameters inside a `Fields` type shared by a
// generic `EntityChange` would duplicate the nested diff meaninglessly,
// the same reasoning `knx-diff` itself and `routes.rs` both record.
// ---------------------------------------------------------------------

// `MatchKindDto` — mirrors `knx_diff::MatchKind`.
export type MatchKind = "etsId" | "naturalKey";

// `EntityStatusDto` — mirrors `knx_diff::EntityStatus`, an installation's
// own added/removed/matched status.
export type EntityStatus = "added" | "removed" | "matched";

// `FieldChangeDto` — mirrors `knx_diff::FieldChange`, one changed
// scalar field with its old and new value already stringified.
export interface FieldChange {
  field: string;
  left: string;
  right: string;
}

// `EntityChangeDto<K, F>` — mirrors `knx_diff::EntityChange<K, F>`.
export interface EntityChange<K, F> {
  key: K;
  matchedBy: MatchKind;
  left: F;
  right: F;
  changedFields: string[];
  fieldChanges: FieldChange[];
}

// `AmbiguityNoteDto<K>` — mirrors `knx_diff::AmbiguityNote<K>`: a key
// that matched more than one candidate on at least one side, so it could
// not be placed in `changed` and instead sits in both `added`/`removed`.
export interface AmbiguityNote<K> {
  key: K;
  leftCandidates: number;
  rightCandidates: number;
}

// `EntityTableDto<K, F>` — mirrors `knx_diff::EntityTable<K, F>`, used
// for every entity kind except devices.
export interface EntityTable<K, F> {
  added: [K, F][];
  removed: [K, F][];
  changed: EntityChange<K, F>[];
  ambiguous: AmbiguityNote<K>[];
}

// `AreaKeyDto`/`AreaFieldsDto` — mirror `knx_diff::AreaKey`/`AreaFields`.
export interface AreaKey {
  address: number;
}

export interface AreaFields {
  name: string;
  completion: string;
}

// `LineKeyDto`/`LineFieldsDto` — mirror `knx_diff::LineKey`/`LineFields`.
export interface LineKey {
  areaAddress: number;
  lineAddress: number;
}

export interface LineFields {
  name: string;
  mediumRef: string;
  domainAddress: string | null;
  domainAddressIsChecked: boolean | null;
  ipRoutingMulticastAddress: string | null;
  multicastTtl: number | null;
  completion: string;
  area: AreaKey | null;
}

// `BuildingPartKeyDto`/`BuildingPartFieldsDto` — mirror
// `knx_diff::BuildingPartKey`/`BuildingPartFields`.
export interface BuildingPartKey {
  path: string[];
}

export interface BuildingPartFields {
  name: string;
  number: string | null;
  kind: string;
  completion: string;
  defaultLine: LineKey | null;
}

// `DeviceKeyDto` — mirrors `knx_diff::DeviceKey`.
export interface DeviceKey {
  etsId: string | null;
  address: string | null;
}

// `CommissioningStateDto` — mirrors `knx_core::CommissioningState`.
export interface CommissioningState {
  completion: string;
  individualAddressLoaded: boolean;
  applicationProgramLoaded: boolean;
  parametersLoaded: boolean;
  communicationPartLoaded: boolean;
  mediumConfigLoaded: boolean;
  lastModified: string | null;
  lastDownload: string | null;
  broken: boolean;
}

// `DeviceFieldsDto` — mirrors `knx_diff::DeviceFields`.
export interface DeviceFields {
  name: string;
  description: string | null;
  address: string | null;
  productRef: string;
  programRef: string;
  commissioning: CommissioningState;
  line: LineKey | null;
  building: BuildingPartKey | null;
}

// `GroupRangeKeyDto`/`GroupRangeFieldsDto` — mirror
// `knx_diff::GroupRangeKey`/`GroupRangeFields`.
export interface GroupRangeKey {
  start: number;
  end: number;
}

export interface GroupRangeFields {
  name: string;
  start: number;
  end: number;
  parent: GroupRangeKey | null;
}

// `GroupAddressKeyDto`/`GroupAddressFieldsDto` — mirror
// `knx_diff::GroupAddressKey`/`GroupAddressFields`.
export interface GroupAddressKey {
  etsId: string | null;
  address: string;
}

export interface GroupAddressFields {
  name: string;
  central: boolean;
  unfiltered: boolean;
  range: GroupRangeKey | null;
}

// `ComObjectKeyDto` — mirrors `knx_diff::ComObjectKey`.
export interface ComObjectKey {
  device: DeviceKey;
  number: number;
}

// `ComObjectLinkDto` — one `ComObjectFields::links` entry: a group
// address plus the direction it is used in ("Send"/"Receive", `Direction`'s
// `Debug` form, same convention `ProjectTree`'s own group links use).
export interface ComObjectLink {
  groupAddress: GroupAddressKey;
  direction: string;
}

// `ComObjectFieldsDto` — mirrors `knx_diff::ComObjectFields`.
export interface ComObjectFields {
  text: string | null;
  description: string | null;
  dpt: string | null;
  read: boolean | null;
  write: boolean | null;
  transmit: boolean | null;
  update: boolean | null;
  communication: boolean | null;
  readOnInit: boolean | null;
  links: ComObjectLink[];
  moduleInstance: string | null;
  savedPriority: SavedPriorityFields;
  // The user's own priority edit (exact token), null when unedited.
  priorityEdit: string | null;
}

// `SavedPriorityFieldsDto` — the compared captured saved-instance priority:
// exact literal, omission kind or reason; not effective or wire priority.
export type SavedPriorityFields =
  | { status: "declared"; raw: string }
  | { status: "absent"; omission: SavedPriorityOmissionView }
  | { status: "unavailable"; reason: SavedPriorityUnavailableView };

// `ParameterKeyDto`/`ParameterFieldsDto` — mirror
// `knx_diff::ParameterKey`/`ParameterFields`.
export interface ParameterKey {
  device: DeviceKey;
  etsId: string;
}

export interface ParameterFields {
  raw: string;
}

// `DeviceTableDto` — devices' own, non-generic table (see module comment
// above for why).
export interface DeviceTable {
  added: [DeviceKey, DeviceFields][];
  removed: [DeviceKey, DeviceFields][];
  changed: DeviceChange[];
  ambiguous: AmbiguityNote<DeviceKey>[];
}

// `DeviceChangeDto` — a changed device, plus its nested communication
// object and parameter diffs.
export interface DeviceChange {
  key: DeviceKey;
  matchedBy: MatchKind;
  left: DeviceFields;
  right: DeviceFields;
  changedFields: string[];
  fieldChanges: FieldChange[];
  comObjects: EntityTable<ComObjectKey, ComObjectFields>;
  parameters: EntityTable<ParameterKey, ParameterFields>;
}

// `FunctionKeyDto`/`FunctionFieldsDto` — mirror `knx_diff::FunctionKey`/
// `FunctionFields` (ADR-0124). `etsId` is null for a Function made in
// KNXBench; `location` is the listing building part's root-first path.
export interface FunctionKey {
  etsId: string | null;
  location: string[];
  name: string;
}

export interface FunctionMemberFields {
  address: string;
  name: string;
  role: string | null;
}

export interface FunctionFields {
  name: string;
  functionType: string | null;
  number: string | null;
  comment: string | null;
  description: string | null;
  completion: string;
  location: BuildingPartKey;
  members: FunctionMemberFields[];
}

// `InstallationDiffDto` — mirrors `knx_diff::InstallationDiff`.
export interface InstallationDiff {
  id: number;
  status: EntityStatus;
  fieldChanges: FieldChange[];
  areas: EntityTable<AreaKey, AreaFields>;
  lines: EntityTable<LineKey, LineFields>;
  devices: DeviceTable;
  groupRanges: EntityTable<GroupRangeKey, GroupRangeFields>;
  groupAddresses: EntityTable<GroupAddressKey, GroupAddressFields>;
  buildings: EntityTable<BuildingPartKey, BuildingPartFields>;
  functions: EntityTable<FunctionKey, FunctionFields>;
}

// `InputKindDto` — which format the comparison file was read as.
export type ComparisonInputKind = "knxdb" | "knxproj";

// `ComparisonImportDto` — what the comparison input brought with it.
// `importReport` is the full ETS import report exactly as the server
// serialized it (snake_case, the JSON `knx diff` prints); the panel shows
// `importDiagnostics`, the same report flattened into session-log entries.
// Both are `null`/empty for a `.knxdb`.
export interface ComparisonImport {
  inputKind: ComparisonInputKind;
  importReport: unknown;
  importDiagnostics: LogEntry[];
}

// `ProjectDiffResponseDto` — `ProjectDiffDto` (mirrors
// `knx_diff::ProjectDiff`) flattened next to `ComparisonImport`, the whole
// response body of `POST /api/project/diff`.
export interface ProjectDiffReport extends ComparisonImport {
  infoChanges: FieldChange[];
  installations: InstallationDiff[];
}

// Compares the server's live, possibly edited, in-memory project against
// the `.knxdb` or `.knxproj` file at `path` — "what would Save change",
// never a comparison of two files on disk, and never an ETS-parity claim
// (design spec `docs/superpowers/specs/2026-09-10-project-diff-design.md`
// §7). The server detects the input kind from the extension and names it
// in `inputKind`. A `.knxproj` with error-level import diagnostics rejects
// with a `422`; `importRefusal` reads its report back off the error.
export function diffProject(path: string): Promise<ProjectDiffReport> {
  return request("/api/project/diff", {
    method: "POST",
    body: JSON.stringify({ path }),
  });
}

// The import report a refused comparison carries (`ImportRefusedDto`), or
// `null` for every other failure.
export function importRefusal(error: unknown): ComparisonImport | null {
  const { status, body } = (error ?? {}) as { status?: number; body?: Partial<ComparisonImport> | null };
  if (status !== 422 || !body || !Array.isArray(body.importDiagnostics) || !body.inputKind) return null;
  return {
    inputKind: body.inputKind,
    importReport: body.importReport ?? null,
    importDiagnostics: body.importDiagnostics,
  };
}

// ---------------------------------------------------------------------
// `/api/bus/*` (T15 task 3, `apps/knx-server/src/bus_routes.rs`) DTOs.
// Server-local, no `ts-rs` binding — same hand-written convention as
// `LogEntry` above, field names matching that file's `#[serde(rename_all
// = "camelCase")]` DTO structs exactly (design spec
// `docs/superpowers/specs/2026-09-11-group-monitor-design.md` §4.3 states
// the wire shape in prose; where its JSON *examples* disagree with the
// actual Rust — the DPT text below is the one confirmed case — the Rust
// wins, per that file's own doc comment on `WriteRequest`).
// ---------------------------------------------------------------------

// `DecodedValueDto` (bus_routes.rs, struct `DecodedValueDto`) — D4's
// `dpt` accompanies both successful values and failed decodes. For an
// unresolved result, `reason` distinguishes no session project from no assigned DPT.
// For an error, `reason` distinguishes a codec that does not implement the resolved
// type from a supported type with invalid payload bytes; old responses may
// lack it, so consumers must keep a generic failure fallback.
export interface BusDecodedValue {
  kind: "value" | "unresolved" | "conflict" | "error";
  dpt?: string;
  reason?: "noProject" | "notInProject" | "noDpt" | "programDefaultCleared" | "unsupportedDpt" | "decodeFailed";
  /** Dotted references retained with a cleared-default diagnostic; never used to decode. */
  programDefaultDpts?: string[];
  text: string;
  error?: string;
}

// `TelegramRowDto` (bus_routes.rs, struct `TelegramRowDto`). `service` is
// typed as a plain `string`, not a literal union of
// `ApplicationService`'s four variant names: `bus.rs`'s
// `push_closed_marker` also pushes a row with `service: "SessionClosed"`,
// a synthetic marker outside that enum on purpose (its own doc comment:
// "cannot be mistaken for real bus traffic by anything that later renders
// this row") — a union typed to only the four real services would make
// that marker a type error the moment it arrived.
export interface BusTelegramRow {
  seq: number;
  timestamp: string;
  source: string;
  destination: string;
  destinationName: string | null;
  service: string;
  rawPayload: string | null;
  decoded: BusDecodedValue | null;
  // Additive `TelegramRowDto::control`: older servers may omit the field.
  // `repeated` is null outside L_Data.ind; a session marker has null control.
  control?: { priority: string; repeated: boolean | null; hopCount: number } | null;
  // Additive AR20 fields (TELEGRAM_FLOW_VISUALIZATION §10.1), absent on older
  // servers. `null` source/destination/generation only on the session marker.
  // Read through `flowWire.rowFlowFacts`, which refuses out-of-range values.
  sourceRaw?: number | null;
  destinationRaw?: number | null;
  observedAgeMs?: number | null;
  flowGeneration?: string | null;
}

// `StartResponse` (bus_routes.rs).
export interface BusMonitorStartResponse {
  serial?: SerialTarget;
  /** The IP transport the session really runs on; absent from older servers and for serial. */
  transport?: IpTunnelTransport;
  /** TCP only: cumulative frames the stream decoder skipped (unknown service or above the receive cap). */
  skippedFrames?: number;
  sessionId: number;
  serverIncarnation: string;
  assignedAddress: string;
}

/** TCP starts always echo `transport: "tcp"` and no serial target. */
export interface TcpBusMonitorStartResponse extends BusMonitorStartResponse { transport: "tcp"; skippedFrames: number }

/** Serial starts always echo the exact admitted transport target. */
export interface SerialBusMonitorStartResponse extends BusMonitorStartResponse { serial: SerialTarget }

// `StopResponse` (bus_routes.rs). `serverIncarnation` scopes the reusable
// numeric id, as it does on start/poll. `warning` is `skip_serializing_if`
// there, hence optional here — present for a serial cleanup failure or
// drain panic/cancellation after the session has stopped (its doc comment:
// "a panic surfaced by the server and then swallowed by the UI is worse
// than not surfacing it at all"). This is the one field the design spec's
// §4.3 prose does not mention at all; it was added on review during task
// 3 and is real on the wire.
export interface BusMonitorStopResponse {
  sessionId: number;
  serverIncarnation: string;
  telegramCount: number;
  droppedCount: number;
  warning?: string;
  /** TCP only: cumulative skipped frames, read just before the disconnect request was sent. */
  skippedFrames?: number;
}

// `TelegramsResponse` (bus_routes.rs). `droppedBefore` is the buffer's
// running total at response time, not scoped to `since` — the caller
// compares it against what it already knew to notice a fresh gap (see
// `BusMonitorPanel.tsx`).
export interface BusMonitorTelegramsResponse {
  serial?: SerialTarget;
  /** The observed IP transport; absent from older servers and for serial. */
  transport?: IpTunnelTransport;
  /** Required exactly when `transport` is "tcp": cumulative frames the stream decoder skipped. Not dropped rows. */
  skippedFrames?: number;
  sessionId: number;
  serverIncarnation: string;
  /** Authoritative interpretation comparison; absent on legacy servers. */
  contextStatus?: "current" | "stale" | "unavailable";
  projectOpen?: boolean | null;
  status: "active" | "closed";
  nextSince: number;
  droppedBefore: number;
  telegrams: BusTelegramRow[];
  /** AR20: the session's current flow-context generation (decimal string). */
  flowGeneration?: string;
}

// `WriteRequest`/`WriteResponse` (bus_routes.rs). `writeBusValue()` is
// task 5's compose form's own binding; the DTO is hand-written here
// alongside its three siblings since all four routes share this file's
// provenance comment and none of the other three has anywhere better to
// live either.
//
// `decodedEcho` (task 27) reuses `BusDecodedValue` — `WriteResponse`'s
// field is that same DTO on the wire (`decoded_echo: DecodedValueDto` in
// Rust) — decoded from the bytes the write actually sent, never from the
// request's own `value`, so it always carries `kind: "value" | "error"`
// in practice (the DPT this route decodes against is always already
// resolved by the time it runs, never `"unresolved"`/`"conflict"`).
export interface BusWriteResponse {
  encodedPayload: string;
  service: "GroupValueWrite";
  decodedEcho: BusDecodedValue;
  /** Over TCP a successful send is the socket accepting the frame, not a device's confirmation. */
  transport?: IpTunnelTransport;
}

export type DptInputFormat = "canonical" | "decimal" | "hexadecimal" | "binary" | "text";

// `DiscoveredInterfaceDto`/`DiscoverResponse` (bus_routes.rs, T25). One
// entry per KNX-compatible interface that answered the multicast
// `SEARCH_REQUEST`. `controlEndpoint` is the `host:port` shape
// `startBusMonitor` wants. The monitor separates it into host and port
// fields without changing this wire contract.
export interface BusDiscoveredInterface {
  controlEndpoint: string;
  individualAddress: string;
  friendlyName: string;
  supportsTunnelling: boolean;
  deviceInfo?: {
    medium: number;
    status: number;
    projectInstallationId: number;
    serialNumber: number[];
    routingMulticast: string;
    macAddress: number[];
  } | null;
}

export interface BusDiscoverResponse {
  interfaces: BusDiscoveredInterface[];
}

export interface LineScanRequest {
  gateway: string;
  area: number;
  line: number;
  firstDevice: number;
  lastDevice: number;
  excluded: string[];
  responseTimeoutMs: number;
  interProbePauseMs: number;
}

export interface LineScanEstimate {
  candidateCount: number;
  omittedAddresses: string[];
  responseTimeoutMs: number;
  vacantConfirmations: number;
  interProbePauseMs: number;
  worstCaseMs: number;
}

export type LineScanOutcome =
  | { kind: "occupied"; maskVersion: number | null }
  | { kind: "occupiedBusy" }
  | { kind: "occupiedSilent" }
  | { kind: "vacant" }
  | { kind: "indeterminate" }
  | { kind: "selfAddress" };

export interface LineScanResult {
  address: string;
  outcome: LineScanOutcome;
}

export interface LineScanStartResponse extends BoundBusSession {
  transport: IpTunnelTransport;
  skippedFrames: number | null;
  estimate: LineScanEstimate;
}

export interface LineScanResultsResponse extends BoundBusSession {
  transport: IpTunnelTransport;
  skippedFrames: number | null;
  disconnectConfirmed: boolean | null;
  cleanupError: string | null;
  status: "running" | "completed" | "cancelled" | "failed";
  error: string | null;
  nextSince: number;
  completedCount: number;
  totalCount: number;
  omittedAddresses: string[];
  excludedAddresses: string[];
  results: LineScanResult[];
}

export interface LineScanComparison {
  unexpected: string[];
  missing: string[];
  excludedInProject: string[];
}

/** An action answer states no transport or a known one; anything else is malformed. */
function admitActionTransport<T extends { transport?: IpTunnelTransport }>(answer: T): T {
  if (answer?.transport !== undefined && !isIpTunnelTransport(answer.transport)) throw new Error("Malformed session transport.");
  return answer;
}

export async function readBusValue(identity: BoundBusSession, destination: string): Promise<{ service: "GroupValueRead"; transport?: IpTunnelTransport }> {
  if (!isBoundBusSession(identity)) throw new Error("Malformed bus session identity; nothing was sent.");
  return admitActionTransport(await request<{ service: "GroupValueRead"; transport?: IpTunnelTransport }>("/api/bus/read", { method: "POST", body: JSON.stringify({ sessionId: identity.sessionId, serverIncarnation: identity.serverIncarnation, destination }) }));
}

/** Serial UI sends only on this distinct route; an older server cannot ignore its binding. */
export async function writeBoundBusValue(identity: BoundBusSession, destination: string, dpt: string | null,
  value: string, inputFormat: DptInputFormat | null): Promise<BusWriteResponse> {
  if (!isBoundBusSession(identity)) throw new Error("Malformed bus session identity; nothing was sent.");
  return admitActionTransport(await request<BusWriteResponse>("/api/bus/write-bound", {method:"POST",body:JSON.stringify({sessionId:identity.sessionId,serverIncarnation:identity.serverIncarnation,destination,dpt,inputFormat,value})}));
}

/** A skipped-frame counter is a nonnegative safe integer; anything else is malformed, never zero. */
const isSkippedCount = (value: unknown): value is number => typeof value === "number" && Number.isSafeInteger(value) && value >= 0;

/** The UDP start states no transport or exactly "udp", and never a serial target or a TCP counter. */
export async function startBusMonitor(gateway: string): Promise<BusMonitorStartResponse> {
  const started = await request<BusMonitorStartResponse>("/api/bus/monitor/start", { method: "POST", body: JSON.stringify({ gateway }) });
  if (started?.serial !== undefined || started?.skippedFrames !== undefined
      || (started?.transport !== undefined && started.transport !== "udp")) {
    throw new Error("UDP start returned an inconsistent transport.");
  }
  return started;
}

/** A distinct route makes older servers fail closed instead of opening IP. */
export async function startSerialBusMonitor(target: SerialTarget): Promise<SerialBusMonitorStartResponse> {
  if (!validSerialTarget(target)) throw new Error("Invalid serial target; nothing was sent.");
  const started = await request<SerialBusMonitorStartResponse>("/api/bus/monitor/start-serial", { method: "POST", body: JSON.stringify(target) });
  if (!validSerialTarget(started?.serial) || started.serial.path !== target.path
      || started.serial.source !== target.source || started.serial.mode !== target.mode
      || started.assignedAddress !== target.source) throw new Error("Serial start returned an inconsistent target.");
  if (started.transport !== undefined || started.skippedFrames !== undefined) throw new Error("Serial start must not state an IP transport.");
  return started;
}

/**
 * A distinct strict route: a server without it answers 404 and nothing is
 * opened, so an explicit TCP request can never become a UDP session.
 */
export async function startTcpBusMonitor(gateway: string): Promise<TcpBusMonitorStartResponse> {
  const started = await request<TcpBusMonitorStartResponse>("/api/bus/monitor/start-tcp", { method: "POST", body: JSON.stringify({ gateway }) });
  if (started?.transport !== "tcp" || started.serial !== undefined || !isSkippedCount(started.skippedFrames)) {
    throw new Error("TCP start returned an inconsistent transport.");
  }
  return started;
}

function admitStop(stopped: BusMonitorStopResponse): BusMonitorStopResponse {
  if (stopped?.skippedFrames !== undefined && !isSkippedCount(stopped.skippedFrames)) throw new Error("Malformed skipped-frame count.");
  return stopped;
}

export async function stopBusMonitor(): Promise<BusMonitorStopResponse> {
  return admitStop(await request<BusMonitorStopResponse>("/api/bus/monitor/stop", { method: "POST" }));
}

/** WP-26: the session a bound stop names. Ids restart per process, hence the incarnation. */
export interface BoundBusSession {
  sessionId: number;
  serverIncarnation: string;
}

/** Required action provenance; unknown serial metadata is never the legacy IP contract. */
export type GroupActionSession =
  | { kind: "ip"; identity: BoundBusSession }
  | { kind: "serial"; identity: BoundBusSession; mode: SerialTarget["mode"] }
  | { kind: "tcp"; identity: BoundBusSession }
  | { kind: "unverified"; identity: BoundBusSession };


/** A safe positive id and an unpadded base64url incarnation, exactly as the server issues them. */
export function isBoundBusSession(value: unknown): value is BoundBusSession {
  if (value === null || typeof value !== "object") return false;
  const { sessionId, serverIncarnation } = value as Record<string, unknown>;
  return Number.isSafeInteger(sessionId) && (sessionId as number) >= 1
    && typeof serverIncarnation === "string" && /^[A-Za-z0-9_-]{1,256}$/.test(serverIncarnation);
}

// A separate route, never the legacy `/stop` with a query: an older server
// ignores the query there and would stop whatever session it holds. Without
// the route the request fails (404/405); nothing falls back to `/stop`.
export async function stopBoundBusMonitor(identity: BoundBusSession): Promise<BusMonitorStopResponse> {
  if (!isBoundBusSession(identity)) throw new Error("The bus session identity is malformed; nothing was sent.");
  const query = `sessionId=${identity.sessionId}&serverIncarnation=${encodeURIComponent(identity.serverIncarnation)}`;
  const stopped = await request<BusMonitorStopResponse>(`/api/bus/monitor/stop-bound?${query}`, { method: "POST" });
  if (stopped?.sessionId !== identity.sessionId || stopped.serverIncarnation !== identity.serverIncarnation) {
    throw new Error("The bound stop answered for another bus session.");
  }
  return admitStop(stopped);
}

// `since` defaults to `0` server-side too (`TelegramsQuery.since:
// Option<u64>`) — always sent explicitly here so a caller never has to
// remember that omitting it means "from the start."
export async function pollBusTelegrams(since: number, contextOnly = false): Promise<BusMonitorTelegramsResponse> {
  const response = await request<BusMonitorTelegramsResponse>(`/api/bus/monitor/telegrams?since=${since}${contextOnly ? "&contextOnly=true" : ""}`);
  if (response.serial !== undefined && !validSerialTarget(response.serial)) throw new Error("Malformed serial session target.");
  if (response.transport !== undefined && (!isIpTunnelTransport(response.transport) || response.serial !== undefined)) {
    throw new Error("Malformed session transport.");
  }
  // A TCP session states its counter; every other session states none. Never read a gap as zero.
  if (response.transport === "tcp" ? !isSkippedCount(response.skippedFrames) : response.skippedFrames !== undefined) {
    throw new Error("Malformed skipped-frame count.");
  }
  return response;
}

/** AR20: configured participants of one session generation, validated; read-only. */
export async function fetchFlowSnapshot(sessionId: number, generation: string): Promise<FlowSnapshot> {
  const body = await request<unknown>(
    `/api/bus/monitor/flow-snapshot?sessionId=${sessionId}&generation=${encodeURIComponent(generation)}`,
  );
  return parseFlowSnapshot(body);
}

// `POST`, matching the route (`bus_routes.rs`'s `discover_interfaces`):
// the search puts a multicast datagram on the network, and a `GET` would
// be fair game for prefetching. An empty `interfaces` array is a normal
// success, never an error — see `busDiscovery.ts`.
export function discoverBusInterfaces(): Promise<BusDiscoverResponse> {
  return request("/api/bus/discover", { method: "POST" });
}

/** Explicit passive filesystem listing; no IP discovery, port probe or connection. */
export async function listSerialCandidates(): Promise<SerialCandidates> {
  return admitSerialCandidates(await request<unknown>("/api/bus/serial-candidates", { method: "GET", cache: "no-store" }));
}

export function estimateLineScan(requestBody: LineScanRequest): Promise<LineScanEstimate> {
  return request("/api/bus/scan/estimate", {
    method: "POST",
    body: JSON.stringify(requestBody),
  });
}

/** Required runtime provenance: a missing counter is not a measurement of zero. */
function admitScanProvenance(value: unknown, expected?: BoundBusSession): asserts value is LineScanStartResponse {
  if (!isBoundBusSession(value)) throw new Error("Malformed line scan identity.");
  const row = value as unknown as Record<string, unknown>;
  if (!isIpTunnelTransport(row.transport)
    || (row.transport === "udp" ? row.skippedFrames !== null
      : !Number.isSafeInteger(row.skippedFrames) || (row.skippedFrames as number) < 0)) {
    throw new Error("Malformed line scan transport or skipped-frame count.");
  }
    if (expected && (value.sessionId !== expected.sessionId || value.serverIncarnation !== expected.serverIncarnation
      || ("transport" in expected && row.transport !== expected.transport))) {
    throw new Error("Line scan session changed; the reply does not belong to this scan.");
  }
}
const scanInteger = (value: unknown): value is number => Number.isSafeInteger(value) && (value as number) >= 0;
const scanStrings = (value: unknown): value is string[] => Array.isArray(value) && value.every(item => typeof item === "string");

export function admitLineScanResults(value: unknown, expected?: BoundBusSession): LineScanResultsResponse {
  admitScanProvenance(value, expected);
  const row = value as unknown as Record<string, unknown>;
  const running = row.status === "running";
  if (typeof row.status !== "string" || !["running", "completed", "cancelled", "failed"].includes(row.status)
    || !(row.error === null || typeof row.error === "string")
    || !(row.cleanupError === null || typeof row.cleanupError === "string")
    || (running ? row.disconnectConfirmed !== null || row.cleanupError !== null
      : typeof row.disconnectConfirmed !== "boolean" || (row.disconnectConfirmed ? row.cleanupError !== null : typeof row.cleanupError !== "string"))
    || !scanInteger(row.nextSince) || !scanInteger(row.completedCount) || !scanInteger(row.totalCount)
    || row.nextSince !== row.completedCount || row.completedCount > row.totalCount
    || !scanStrings(row.omittedAddresses) || !scanStrings(row.excludedAddresses)
    || !Array.isArray(row.results) || row.results.length > row.completedCount
    || !row.results.every(result => result && typeof result.address === "string" && result.outcome
      && ["occupied", "occupiedBusy", "occupiedSilent", "vacant", "indeterminate", "selfAddress"].includes(result.outcome.kind)
      && (result.outcome.kind !== "occupied" || result.outcome.maskVersion === null
        || (scanInteger(result.outcome.maskVersion) && result.outcome.maskVersion <= 65535)))) {
    throw new Error("Malformed line scan results or cleanup metadata; actions are blocked.");
  }
  return value as unknown as LineScanResultsResponse;
}

function scanBinding(identity: BoundBusSession): string {
  if (!isBoundBusSession(identity)) throw new Error("Malformed line scan identity; nothing was changed.");
  return `sessionId=${identity.sessionId}&serverIncarnation=${identity.serverIncarnation}`;
}

export async function startLineScan(requestBody: LineScanRequest, transport: IpTunnelTransport = "udp"): Promise<LineScanStartResponse> {
  if (!isIpTunnelTransport(transport)) throw new Error("Malformed line scan transport.");
  const answer = await request<unknown>(transport === "tcp" ? "/api/bus/scan/start-tcp" : "/api/bus/scan/start", {
    method: "POST", body: JSON.stringify(requestBody),
  });
  admitScanProvenance(answer);
  if (answer.transport !== transport) throw new Error("Line scan opened a different transport; no fallback is allowed.");
  const estimate = answer.estimate;
  if (!estimate || !scanInteger(estimate.candidateCount) || !scanStrings(estimate.omittedAddresses)
    || !scanInteger(estimate.responseTimeoutMs) || !scanInteger(estimate.vacantConfirmations)
    || !scanInteger(estimate.interProbePauseMs) || !scanInteger(estimate.worstCaseMs)) {
    throw new Error("Malformed line scan estimate in start reply.");
  }
  return answer;
}

export async function pollLineScan(since: number, identity?: BoundBusSession): Promise<LineScanResultsResponse> {
  const expected = identity === undefined ? "" : `&${scanBinding(identity)}`;
  return admitLineScanResults(await request<unknown>(`/api/bus/scan/results?since=${since}${expected}`), identity);
}

export async function cancelLineScan(identity: BoundBusSession): Promise<LineScanResultsResponse> {
  return admitLineScanResults(await request<unknown>(`/api/bus/scan/cancel-bound?${scanBinding(identity)}`, { method: "POST" }), identity);
}

// ---- Download to a device (KNXBench → device over the bus; ADR-0045) ----

/** One memory segment the plan writes: `written` of its `size` octets. */
export interface DeviceDownloadSegment {
  id: string;
  address: number;
  size: number;
  written: number;
}

/** What `POST /api/device-download/plan` prepared. Nothing is sent yet. */
export interface DeviceDownloadPlan {
  planId: number;
  address: string;
  deviceId: number;
  deviceName: string;
  programId: string;
  maskVersion: number;
  manufacturer: number;
  parameterValues: number;
  groupLinks: number;
  segments: DeviceDownloadSegment[];
  dataOctets: number;
  steps: string[];
  /** The phrase `start` demands; names this device and this scope. */
  confirmationPhrase: string;
  /** `inferences`: the rules the plan rests on where the documents are
   * silent (ADR-0086), each `rule: detail (reference)`. */
  support: { level: "verified" | "untested"; evidence: string | null; inferences: string[] };
  untestedAcknowledgement: string | null;
  /** What to know before writing that does not stop the write (ADR-0120),
   * each `rule: detail (reference)`. */
  warnings: string[];
  /** `true` for a CP §3.9.2.4 partial download (KL-142). */
  partial: boolean;
  /** Application writes the partial download does not make, as `[address, octets]`. */
  notWritten: [number, number][];
  /** The scope this plan writes; absent from an older server. */
  scope?: DeviceDownloadScopeCode;
  /** `true` when the request asked for `scope: "changes"` and this is what it resolved to. */
  scopeFromChanges?: boolean;
  /** What the device's programming flags advise; absent from an older server. */
  scopeAdvice?: DeviceDownloadScopeAdvice;
}

export type DeviceDownloadScopeCode = "complete" | "parameters" | "groupAddresses" | "both";

/** The smallest download the project's programming flags advise: hints, never device evidence. */
export interface DeviceDownloadScopeAdvice {
  basis: "projectFlags";
  write: DeviceDownloadScopeCode | "nothing";
  /** No memory download writes the individual address. */
  address: "current" | "pending" | "missing";
  /** No KNXBench download writes the medium configuration. */
  mediumPending: boolean;
  /** Every part marked programmed and an address present; still the project's belief. */
  fullyProgrammed: boolean;
}

/** The parts of a partial download; absent from the request means complete. */
export interface DeviceDownloadParts {
  parameters: boolean;
  groupAddresses: boolean;
}

export type DeviceDownloadEvent =
  | { kind: "backupTaken"; regions: number; octets: number }
  | { kind: "stepStarted"; number: number; of: number; step: string }
  | {
      kind: "dataWritten";
      number: number;
      address: number;
      octets: number[];
      written: number;
      of: number;
    }
  | { kind: "stepDone"; number: number; observed: string | null }
  /** The transfer finished written; the read-only check starts. */
  | { kind: "postDownloadCheckStarted" };

export type DeviceDownloadWritten = "yes" | "no" | "partially";

export type DeviceDownloadStatus =
  | { state: "running" }
  | {
      state: "finished";
      written: DeviceDownloadWritten;
      restart: "acknowledged" | "notInPlan" | "unconfirmed";
      restartNote: string | null;
      /** The read-only check after the transfer; absent from an older
       * server, which reads as not checked (`postDownloadCheck.ts`). */
      postDownloadCheck?: unknown;
    }
  | {
      state: "failed";
      written: DeviceDownloadWritten;
      /** The last step that started (1-based), as the report's outcome says. */
      stoppedInStep: number | null;
      /** The server's own text: local to this computer, never in a report. */
      error: string;
      hint?: string | null;
      /** DIAG-02's payload-free diagnostic; admitted by `downloadFailure.ts`. */
      failure: unknown;
    };

export interface DeviceDownloadStatusResponse {
  downloadId: number;
  address: string;
  deviceName: string;
  steps: number;
  dataOctets: number;
  status: DeviceDownloadStatus;
  nextSince: number;
  events: DeviceDownloadEvent[];
  backupFile: string | null;
}

// Offline GET /api/device-readiness (device_readiness_routes.rs). Codes and
// categories remain open strings so a new server value stays visible.
export interface DeviceReadinessRow {
  address: string | null;
  name: string;
  programRef: string;
  readiness: string;
  category: string | null;
  detail: string | null;
  steps: number | null;
  octets: number | null;
}

export interface DeviceReadinessResponse {
  devices: DeviceReadinessRow[];
  counts: Record<string, number>;
}

/** Omit the selector for the full report; a selected id is never a full-project fallback. */
export function getDeviceReadiness(deviceId?: number): Promise<DeviceReadinessResponse> {
  return request(`/api/device-readiness${deviceId === undefined ? "" : `?deviceId=${deviceId}`}`);
}

// POST /api/device-compare (device_compare_routes.rs): read-only management
// tunnel. This UI requests the complete plan, without optional `partial`.
export interface DeviceCompareResponse {
  observationToken?: string | null;
  observationExpiresInSeconds?: number | null;
  decoded?: import("./deviceComparisons").DecodedComparisonRow[];
  address: string;
  deviceName: string;
  programId: string;
  written: boolean;
  partial: boolean;
  mask: number;
  manufacturer: number;
  loadStates: { machine: string; state: string }[];
  octets: number;
  differingOctets: number;
  same: boolean;
  changes: { address: number; segment: string | null; device: number[]; project: number[] }[];
}

export function compareDevice(address: string, gateway: string, binding?: import("./deviceComparisons").ComparisonBinding): Promise<DeviceCompareResponse> {
  return request("/api/device-compare", { method: "POST", body: JSON.stringify({ address, gateway, ...(binding ? { binding } : {}) }) });
}

/** TCP is a strict sibling: never retry an unsupported server over UDP. */
export interface TcpComparisonConnection {
  requestedTransport: "tcp";
  actualTransport: "tcp" | null;
  assignedAddress: string | null;
  skippedFramesBeforeDisconnect: number | null;
}
export type TcpDeviceCompareResponse = DeviceCompareResponse & { connection: TcpComparisonConnection };
export async function compareDeviceTcp(address: string, gateway: string, binding: import("./deviceComparisons").ComparisonBinding): Promise<TcpDeviceCompareResponse> {
  // Route/metadata admission lives in the comparison queue (`admitTcpConnection`), not here.
  return request<TcpDeviceCompareResponse>("/api/device-compare/tcp", { method: "POST", body: JSON.stringify({ address, gateway, binding }) });
}

// Device Object PID_SERVICE_CONTROL bit 2 (ADR-0051): separate debug-only
// procedure, never called by download or address-programming paths.
export interface ServiceControlReading {
  address: string;
  raw: string;
  mask: string;
  individualAddressWriteEnabled: boolean;
}

export interface ServiceControlWriteResponse {
  before: ServiceControlReading;
  after: string;
  individualAddressWriteEnabled: boolean;
  written: boolean;
  backupPath: string | null;
}

export function readServiceControl(address: string, gateway: string): Promise<ServiceControlReading> {
  const query = new URLSearchParams({ address, gateway });
  return request(`/api/device/service-control?${query}`);
}

export function writeServiceControl(
  address: string, gateway: string, enable: boolean, confirmation: string,
): Promise<ServiceControlWriteResponse> {
  return request("/api/device/service-control", {
    method: "POST",
    body: JSON.stringify({ address, gateway, enable, confirmation }),
  });
}

/** `"changes"`: the server resolves the scope from the device's programming flags. */
export function planDeviceDownload(address: string, scope?: DeviceDownloadParts | "changes"): Promise<DeviceDownloadPlan> {
  return request("/api/device-download/plan", {
    method: "POST",
    body: JSON.stringify(scope === undefined ? { address }
      : scope === "changes" ? { address, scope: "changes" } : { address, partial: scope }),
  });
}

export function startDeviceDownload(
  planId: number,
  gateway: string,
  confirmation: string,
  acceptUntested?: string,
): Promise<{ downloadId: number }> {
  return request("/api/device-download/start", {
    method: "POST",
    body: JSON.stringify({ planId, gateway, confirmation, acceptUntested }),
  });
}

export function pollDeviceDownload(
  since: number,
  downloadId?: number,
): Promise<DeviceDownloadStatusResponse> {
  const expected = downloadId === undefined ? "" : `&downloadId=${downloadId}`;
  return request(`/api/device-download/status?since=${since}${expected}`);
}

/** Why a pending device takes no part in a batch (ADR-0172 §1). */
export type DeviceDownloadBatchExclusion =
  | { code: "noAddress" | "excluded" | "nothingToDownload" | "addressPending" | "system2" }
  | { code: "unsupported"; category: string; detail: string }
  | { code: "noPostDownloadCheck"; detail: string };

/** One reviewed device of `POST /api/device-download/batch/plan`. Nothing is sent. */
export type DeviceDownloadBatchReviewRow = { deviceId: number; address: string | null; name: string } & (
  | {
      status: "inBatch";
      planId: number;
      programId: string;
      scope: DeviceDownloadScopeCode;
      steps: number;
      dataOctets: number;
      support: "verified" | "untested";
      inferences: string[];
      warnings: string[];
      confirmationPhrase: string;
      untestedAcknowledgement: string | null;
    }
  | { status: "notInBatch"; reason: DeviceDownloadBatchExclusion }
);

export interface DeviceDownloadBatchReview {
  batchId: number;
  devices: DeviceDownloadBatchReviewRow[];
}

/** One device to write in `batch/start`: its phrase and, for `untested`, its acknowledgement. */
export interface DeviceDownloadBatchStartDevice {
  address: string;
  confirmation: string;
  acceptUntested?: string;
}

export type DeviceDownloadBatchNotStarted = "earlierDevice" | "stopRequest" | "serverStop" | "runEnded";

/** How a finished device's restart ended (server `Restart`). */
export type DeviceDownloadBatchRestart = "acknowledged" | "notInPlan" | "unconfirmed";

/** Why a finished device stopped the batch (server `Doubt`). */
export type DeviceDownloadBatchDoubt =
  | "notWritten" | "restartUnconfirmed" | "checkNotChecked" | "checkUnsupported" | "checkNotPerformed"
  | "checkInterrupted" | "checkNotReached" | "checkReachUnknown" | "identityUnavailable" | "identityMismatch"
  | "loadStateDiffers" | "loadStateUnknown";

/**
 * Connection facts of a launched explicit-TCP batch device, sampled at disconnect; present only on
 * launched states of a TCP batch. Read through `tcpStatusConnection` in `deviceDownloadTcpApi.ts`.
 */
export type DeviceDownloadBatchConnection = unknown;

/** Where one device of a batch stands (ADR-0172 §7 and its amendment). */
export type DeviceDownloadBatchDeviceState =
  | { state: "waiting" | "running"; downloadId: number; connection?: DeviceDownloadBatchConnection }
  | { state: "done"; downloadId: number; written: DeviceDownloadWritten; restart: DeviceDownloadBatchRestart;
      /** The single download's check record; read through `postDownloadCheck.ts` where shown. */
      postDownloadCheck?: unknown; connection?: DeviceDownloadBatchConnection }
  | { state: "unconfirmed"; downloadId: number; doubt: DeviceDownloadBatchDoubt; written: DeviceDownloadWritten;
      restart: DeviceDownloadBatchRestart; restartNote: string | null; postDownloadCheck?: unknown;
      connection?: DeviceDownloadBatchConnection }
  | { state: "failed"; downloadId: number; written: DeviceDownloadWritten; stoppedInStep: number | null; error: string;
      hint: string | null; kind: string | null; backupFile: string | null; connection?: DeviceDownloadBatchConnection }
  | { state: "stopped"; downloadId: number; backupFile: string | null; connection?: DeviceDownloadBatchConnection }
  | { state: "notStarted"; downloadId: number; reason: DeviceDownloadBatchNotStarted }
  | { state: "notInBatch"; reason: DeviceDownloadBatchExclusion }
  | { state: "deselected" };

export type DeviceDownloadBatchStatusRow = { deviceId: number; address: string | null; name: string } & DeviceDownloadBatchDeviceState;

export interface DeviceDownloadBatchStatus {
  batchId: number;
  state: "running" | "ended";
  /** The transport this batch runs over; always present, `"udp"` for legacy batches. */
  transport: "udp" | "tcp";
  stopRequested: boolean;
  devices: DeviceDownloadBatchStatusRow[];
}

/** Reviews every pending device for one batch; nothing is sent and no tunnel opens. */
export function planDeviceDownloadBatch(): Promise<DeviceDownloadBatchReview> {
  return request("/api/device-download/batch/plan", { method: "POST", body: JSON.stringify({}) });
}

/** Starts the reviewed batch with exactly `devices`; one wrong phrase refuses all of it. */
export function startDeviceDownloadBatch(
  batchId: number, gateway: string, devices: DeviceDownloadBatchStartDevice[],
): Promise<{ batchId: number }> {
  return request("/api/device-download/batch/start", {
    method: "POST",
    body: JSON.stringify({ batchId, gateway, devices }),
  });
}

/** The last batch's per-device results; 404 before any batch. */
export function pollDeviceDownloadBatch(batchId?: number): Promise<DeviceDownloadBatchStatus> {
  return request(`/api/device-download/batch/status${batchId === undefined ? "" : `?batchId=${batchId}`}`);
}

/** Stop after the device in progress; never stops a device mid-download. */
export function stopDeviceDownloadBatch(batchId: number): Promise<{ stop: "afterThisDevice" | "ended" }> {
  return request("/api/device-download/batch/stop", { method: "POST", body: JSON.stringify({ batchId }) });
}

/** A tester's report of one download (ADR-0121, format 1). No project or
 * device name and no address; the parameter values written are included. */
export interface DeviceDownloadReport {
  kind: "knxbench-download-report";
  format: number;
  knxbenchVersion: string;
  program: {
    id: string;
    name: string | null;
    applicationVersion: string | null;
    sourceSha256: string | null;
    manufacturer: string;
    mask: string;
  };
  scope: "complete" | "partial-parameters" | "partial-group-addresses" | "partial-both";
  support: "verified" | "untested";
  inferences: string[];
  warnings: string[];
  plan: { steps: number; dataOctets: number; groupLinks: number };
  outcome: {
    completed: boolean;
    written: "yes" | "no" | "partially";
    restart: "acknowledged" | "notInPlan" | "unconfirmed" | null;
    stoppedInStep: number | null;
  } | null;
  /** Additive in format 1; absent in an older report: not checked. */
  postDownloadCheck?: unknown;
  /** Additive in format 1 (DIAG-02): a stopped run's cause; absent before. */
  failure?: unknown;
  parameterValues: Record<string, string>;
}

/** `GET /api/device-download/report`: the report and the ways to send it. */
export interface DeviceDownloadReportResponse {
  report: DeviceDownloadReport;
  fileName: string;
  /** Short text for an issue or a mail; the values stay in the file. */
  summary: string;
  /** The download-report issue form with program, version and outcome filled in. */
  issueUrl: string;
  /** A mail to issue@knxbench.com with the summary as body. */
  mailto: string;
}

/** The report of the last download once it and its cleanup ended: 404 when
 * there is none or it was replaced, 409 while it is still finishing. */
export function getDeviceDownloadReport(downloadId: number): Promise<DeviceDownloadReportResponse> {
  return request(`/api/device-download/report?downloadId=${downloadId}`);
}

// ---- Programming an individual address (MP §2.3 on the button loop; ADR-0046) ----

/** Read-only view of the server's recovery gate; a true value is not write permission. */
export interface AddressProgrammingAvailability {
  startAvailable: boolean;
  reason: string | null;
}

export function addressProgrammingAvailability(): Promise<AddressProgrammingAvailability> {
  return request("/api/device-address/availability");
}

/** What `start` will demand for a new address. Nothing is sent. */
export interface AddressProgrammingPhrase {
  address: string;
  confirmationPhrase: string;
  defaultWaitSeconds: number;
  maxWaitSeconds: number;
}

export type AddressProgrammingEvent =
  | { kind: "round"; number: number; inProgrammingMode: string[] }
  | { kind: "found"; currentAddress: string };

/** `noNeed`: the device already had the address. `unconfirmed`: written, but silent at the new address. */
export type AddressWritten = "yes" | "noNeed" | "no" | "unconfirmed";

export type AddressProgrammingStatus =
  | { state: "waiting"; rounds: number; inProgrammingMode: string[] }
  | { state: "programming"; previousAddress: string }
  | { state: "finished"; written: AddressWritten; previousAddress: string; wasFree: boolean }
  | { state: "stopped"; rounds: number }
  | { state: "failed"; written: AddressWritten; step: number | null; error: string };

export interface AddressProgrammingStatusResponse {
  programmingId: number;
  address: string;
  waitSeconds: number;
  status: AddressProgrammingStatus;
  nextSince: number;
  events: AddressProgrammingEvent[];
}

export function addressProgrammingPhrase(address: string): Promise<AddressProgrammingPhrase> {
  return request(`/api/device-address/phrase?address=${encodeURIComponent(address)}`);
}

export function startAddressProgramming(
  address: string,
  gateway: string,
  confirmation: string,
  waitSeconds: number,
): Promise<{ programmingId: number }> {
  return request("/api/device-address/start", {
    method: "POST",
    body: JSON.stringify({ address, gateway, confirmation, waitSeconds }),
  });
}

export function pollAddressProgramming(
  since: number,
  programmingId?: number,
): Promise<AddressProgrammingStatusResponse> {
  const expected = programmingId === undefined ? "" : `&programmingId=${programmingId}`;
  return request(`/api/device-address/status?since=${since}${expected}`);
}

export function stopAddressProgramming(programmingId: number): Promise<{ stopping: boolean }> {
  return request("/api/device-address/stop", {
    method: "POST",
    body: JSON.stringify({ programmingId }),
  });
}

export function compareLineScan(identity: BoundBusSession): Promise<LineScanComparison> {
  return request(`/api/bus/scan/comparison-bound?${scanBinding(identity)}`);
}

export function reconcileLineScan(
  identity: BoundBusSession,
  unexpected: string[],
  missing: string[],
): Promise<ProjectTree> {
  return request(`/api/bus/scan/reconcile-bound?${scanBinding(identity)}`, {
    method: "POST",
    body: JSON.stringify({ unexpected, missing }),
  });
}

export function writeBusValue(
  destination: string,
  dpt: string | null,
  value: string,
  inputFormat: DptInputFormat | null,
): Promise<BusWriteResponse> {
  return request("/api/bus/write", {
    method: "POST",
    body: JSON.stringify({ destination, dpt, inputFormat, value }),
  });
}

// ---------------------------------------------------------------------
// `/api/device/{id}/parameters` (T18 slice 3, task 4). `ParameterPanelDto`
// and its nested DTOs (`apps/knx-server/src/routes.rs`) are server-local
// (`#[derive(Serialize)]`, not `ts-rs` — that file's own doc comment on
// `ParameterPanelDto` names the coordinator's ruling on DTO placement),
// so these are hand-written to match the `#[serde(rename_all =
// "camelCase")]` wire shape, same convention as `CsvProblem`/
// `CreationDiagnostic` above. `displayOrder` rides along for completeness
// but is informational only (design D22) — nothing here sorts by it; the
// server already returns `sections`/`fields` in the order the panel must
// render them.
// ---------------------------------------------------------------------

export interface ModuleScope {
  /** ADR-0063: outermost-first evaluation path ending in `moduleNode`; absent
   * on older servers. Response-local identity only: not a durable ETS or
   * module-instance ID and never a write target (`moduleScope.ts`). */
  nodeChain?: number[];
  moduleNode: number;
  moduleId: string | null;
  moduleDefId: string;
}

export interface EnumOption {
  value: string;
  text: string | null;
  /** AR10: the stored language that answered `text`; `null` = the package's own text. */
  language: string | null;
}

/** A 1-based declared grid position (ADR-0137); never derived from labels. */
export interface ParameterGridCell {
  row: number;
  column: number;
}

/** One declared `Row`/`Column`; values verbatim from the product data. */
export interface ParameterGridAxis {
  id: string;
  text: string | null;
  textParameterRefId: string | null;
  /** ADR-0177: provenance when the caption was resolved from the text parameter. */
  textFill?: import("./bindings/TextFill").TextFill | null;
  /** Columns only, e.g. `40%`. */
  width?: string | null;
  /** Rows only; `Row/@CollapseIfEmpty`, applied by the matrix plan when truthy and the row holds no field or label. */
  collapseIfEmpty?: string | null;
}

/** An activated separator placed in a declared cell, original text. */
export interface ParameterGridLabel {
  textFill?: import("./bindings/TextFill").TextFill | null;
  row: number;
  column: number;
  text: string;
}

/** A declaration that could not be placed; `kind` may be newer than this build. */
export interface ParameterGridIssue {
  kind: string;
  element: string;
  reference: string | null;
  cell: string | null;
}

/**
 * ADR-0137: one group's declared layout. Only `version === 1` with
 * `status === "grid"` is rendered as a matrix; any other status or version
 * keeps the row view and is reported, never guessed.
 */
export interface ParameterGroupLayout {
  groupKey: string;
  version: number;
  declaredLayout: string | null;
  status: string;
  rows: ParameterGridAxis[];
  columns: ParameterGridAxis[];
  labels: ParameterGridLabel[];
  issues: ParameterGridIssue[];
}

/** Evaluated display owner; neither this identity nor its caption is a write target. */
export interface ParameterContainer {
  scope: ModuleScope | null;
  nodeId: number;
  elementId: string | null;
  kind: string;
  label: string | null;
  labelFill?: import("./bindings/TextFill").TextFill | null;
}

export interface ParameterGroup {
  key: string;
  label: string | null;
  labelFill?: import("./bindings/TextFill").TextFill | null;
  /** Absent on older servers; null for unavailable or ambiguous ownership. */
  container?: ParameterContainer | null;
}

export interface ParameterField {
  /** Structural presentation metadata; absent on older servers. */
  group?: ParameterGroup | null;
  controlsComObjects?: boolean;
  /** Declared grid cell (ADR-0137); absent on older servers. */
  cell?: ParameterGridCell | null;
  /** `ParameterRefRef/@IndentLevel` (1 to 8) when declared consistently; presentation only. */
  indentLevel?: number | null;
  /** Unit text shown after the value (`SuffixText`, WP-02); never part of `value`. Absent on older servers. */
  suffixText?: string | null;
  /** Stored language of `suffixText`'s translation; `null` for the package's own text. */
  suffixTextLanguage?: string | null;
  /** Exact configured object IDs; absent on older servers (no inferred mapping). */
  controlledComObjectIds?: number[];
  etsId: string;
  name: string | null;
  // AR10 (`b6a94c24`): the stored language identifier whose translation
  // `name`/`text` is (`de-DE` for a requested `de`); `null` when it is the
  // package's own text, which is in the panel's `sourceLanguage`.
  nameLanguage: string | null;
  text: string | null;
  textLanguage: string | null;
  kind: string;
  value: string | null;
  valueSource: string;
  editable: boolean;
  min: string | null;
  max: string | null;
  enumOptions: EnumOption[];
  displayOrder: number | null;
  access: string | null;
  /** ADR-0139: the most restrictive `Access` an enclosing `ParameterBlock`
   * declares on the path that activated this field, verbatim; `null` when
   * none restricts it. Absent on older servers. */
  blockAccess?: string | null;
  // The `etsId` a write must actually name (T18 slice 4, design D43):
  // `null` exactly when `editable` is `false`, otherwise the id `POST`
  // has to send — `etsId` above for an unscoped field, a module-qualified
  // id for an editable module-scoped one. `ParameterPanel.tsx` writes
  // this, never `etsId`.
  writeEtsId: string | null;
}

/**
 * ADR-0139: one activated `ParameterSeparator`, display only. Every string
 * is the program's own, untranslated like group labels.
 */
export interface ParameterSeparator {
  textFill?: import("./bindings/TextFill").TextFill | null;
  /** Index in the section's `fields` it stands before; `fields.length` after the last. */
  position: number;
  group: ParameterGroup | null;
  elementId: string | null;
  /** `null` for a ruler. */
  text: string | null;
  /** `Headline`, `Information`, `Error`, `HorizontalRuler`, or a newer token, verbatim. */
  uiHint: string | null;
  /** The separator's own `Access`, verbatim. */
  access: string | null;
  /** As `ParameterField.blockAccess`. */
  blockAccess: string | null;
}

export interface ParameterSection {
  scope: ModuleScope | null;
  fields: ParameterField[];
  /** ADR-0139: absent on older servers. */
  separators?: ParameterSeparator[];
  /** ADR-0137: absent on servers that do not report layouts. */
  groupLayouts?: ParameterGroupLayout[];
  /** `button-literal-passive-v1`: absent on older servers. Display only. */
  passiveLabels?: ParameterPassiveLabel[];
  /** `nested-block-cell-passive-v1`: absent on older servers. Display only. */
  nestedCells?: ParameterNestedCell[];
}

/**
 * `nested-block-cell-passive-v1`: an activated nested `ParameterBlock`'s own
 * `@Cell` in its parent grid, shown as a passive cell caption when `text` is
 * present. Never an editor or write target; the nested block's contents stay
 * in the row view.
 */
export interface ParameterNestedCell {
  elementId: string;
  text?: string;
  cell: ParameterGridCell;
  /** The parent grid block; the server always sends it. */
  group: ParameterGroup;
  /** As `ParameterField.blockAccess`. */
  blockAccess: string | null;
}

/**
 * `button-literal-passive-v1`: an activated source `Button`'s literal text at
 * its declared cell, shown as plain text. Never an action, editor or write
 * target; handler data is not part of the wire shape. Unknown `kind`s are newer.
 * WP-05m `button-label-fill-provenance-v1`: `textFill` carries the shown text's
 * provenance (overlay translation or positional placeholder fill) like any
 * caption; `undefined` on older servers.
 */
export interface ParameterPassiveLabel {
  kind: "buttonLiteral" | "inlineHeading" | (string & {});
  elementId: string;
  text: string;
  textFill?: import("./bindings/TextFill").TextFill | null;
  /** `null` for `inlineHeading`, which renders in the row view, not a grid cell. */
  cell: ParameterGridCell | null;
  /** The nearest grid block; the server always sends it, so there is no ungrouped label. */
  group: ParameterGroup;
  /** As `ParameterField.blockAccess`. */
  blockAccess: string | null;
}

export interface StaleParameter {
  etsId: string;
  raw: string;
}

/**
 * Every `kind` `ParameterDiagnosticKindDto` (`apps/knx-server/src/routes.rs`)
 * can serialize, mirrored here by hand the same way `CreationDiagnostic`'s
 * `kind` union is (no ts-rs binding for this DTO). None of these carry a
 * dynamic value of their own — see that Rust type's doc comment — so
 * `ParameterPanel.tsx`'s `describeParameterDiagnosticMessage` only ever
 * needs the tag itself, never a payload field.
 */
export type ParameterDiagnosticKind =
  | "objectReferenceAmbiguous"
  | "objectDptUnresolved"
  | "parametersUnreadable"
  | "duplicateUnscopedValue"
  | "duplicateModuleScopedValue"
  | "duplicateModuleId"
  | "noModuleInstanceMatch"
  | "ambiguousModuleInstance"
  | "malformedModuleInstanceId"
  | "noBranchMatched"
  | "unparsableTest"
  | "unresolvedParamRef"
  | "nonNumericValue"
  | "unexpectedTypeNoneShape"
  | "unrecognizedNode"
  | "refBelowSkippedNode"
  | "moduleDefNotFound"
  | "moduleCycleDetected"
  | "moduleNestingTooDeep"
  | "moduleExpansionBudgetExhausted"
  | "missingValue"
  | "moduleWithoutId"
  | "moduleArgumentNotBound"
  | "unsupportedModuleArgumentKind"
  | "unresolvedTextPlaceholder"
  // ADR-0168: a hidden controller is set by an `Assign` KNXBench does not run.
  | "assignedControllerDiffers"
  // ADR-0061 / ADR-0062, adopted with ADR-0080 by the UI owner (2026-10-05).
  | "unsupportedControlKind"
  | "evaluationWorkBudgetExhausted"
  // ADR-0080: why a field is not writable.
  | "parameterAccessReadOnly"
  | "manufacturerCalculation"
  | "writeAuthorityUnavailable"
  // ADR-0139: an enclosing block's `Access` refuses the write.
  | "parameterBlockAccessRestricted"
  // button-literal-passive-v1: the program's source labels could not be bound.
  | "passiveLabelsUnbound";

export interface ParameterDiagnostic {
  scope: ModuleScope | null;
  /** Same trust boundary as `CreationDiagnostic.kind` (D4 exception,
   * `CatalogBrowser.tsx`): this type is a promise about the wire shape
   * this build's server sends, not something TS enforces at the network
   * boundary. A future server release adding a twenty-third diagnostic would
   * hand an older frontend a `kind` outside this union at runtime; that
   * frontend's `describeParameterDiagnosticMessage` falls back to
   * `message` verbatim (English) rather than rendering nothing. */
  kind: ParameterDiagnosticKind;
  /** Server-evaluated diagnostic class (`routes.rs`): a non-matching
   * selection branch is informational; potential data-loss/unsupported
   * cases stay warnings. Unknown/missing wire values fail closed as warnings
   * in the UI rather than hiding a diagnostic. */
  severity: "info" | "warning";
  /** KNOWN_LIMITATIONS.md §66: the banner headline, now translatable —
   * `ParameterPanel.tsx` renders it through `describeParameterDiagnosticMessage`,
   * not verbatim. This field is the untranslated fallback for an
   * unrecognised `kind` only. */
  message: string;
  /** Always English, deliberately: carries the dynamic ids/counts a
   * translated sentence would have nowhere to put, and exists for
   * copy-pasting into a bug report (the "Copy details" button), not for
   * reading in the active UI language — see KNOWN_LIMITATIONS.md §66's
   * boundary rule. */
  detail: string;
}

// The read model (`GET`) and a successful write's response (`POST`) ride
// the same DTO — design D24's "same response, no second `GET`".
export interface ParameterPanel {
  programId: string | null;
  /** `ApplicationProgram/@DefaultLanguage`, verbatim (AR10): the language of
   * every label whose language marker is `null`; `null` when undeclared. */
  sourceLanguage: string | null;
  sections: ParameterSection[];
  stale: StaleParameter[];
  /** Stored module-instance evidence; activation not evaluated, never writable. */
  instanceValues?: StaleParameter[];
  diagnostics: ParameterDiagnostic[];
  // The server's own freshly rebuilt tree (T3 fix round 1, item 6) — `null`
  // from the plain `GET`, which runs no command and has nothing fresher to
  // offer; always present on a successful `POST`, since `apply()` on the
  // server already built it from the genuine post-write `CommandStack`.
  tree: ProjectTree | null;
  /** Why `programId` is `null` for a device that names a program
   * (ADR-0128, GitHub #21); absent or `null` otherwise. */
  unresolvedProgram?: UnresolvedProgram | null;
  /** ADR-0173: the comparison with the values of the device's last
   * completed download. Present on `GET`; absent from a write's response and
   * from older servers. Never a device read. */
  lastDownload?: LastDownload;
}

/** Whether a device's last-download baseline can be compared (ADR-0173 §4). */
export type LastDownloadState =
  | "usable"
  | "absent"
  | "otherProgram"
  | "productUnavailable"
  | "currentUnreadable";

/** The comparison of a device's current parameter values with the values its
 * last completed download wrote. `at` and `differing` only for `usable`. */
export interface LastDownload {
  state: LastDownloadState;
  /** RFC 3339 UTC time the download's settlement recorded the baseline. */
  at?: string;
  /** Every `ParameterRef` whose effective value differs, by id; `null` for a
   * side without a value. */
  differing?: { refId: string; downloaded: string | null; current: string | null }[];
  /** WP-37: every module-scoped ref whose value differs, ordered by
   * `(moduleId, refId)`; `null` for a side without a value. */
  scopedDiffering?: { moduleId: string; refId: string; downloaded: string | null; current: string | null }[];
}

/** A device's program reference no installed application program answers. */
export interface UnresolvedProgram {
  /** The device's `Hardware2ProgramRefId`, verbatim. */
  programRef: string;
  /** Whether the server has a product database at all. */
  productDatabase: boolean;
  /** Manufacturer files the project names that the product database lacks. */
  missingFiles: number;
}

/** What restoring manufacturer files from an original `.knxproj` did. */
export interface ManufacturerFileRestore {
  installed: string[];
  alreadyInstalled: number;
  /** Same path as the project's file, other bytes: not installed. */
  mismatched: string[];
  notInArchive: string[];
  failed: { sourcePath: string; reason: string }[];
  /** Files the product database still lacks afterwards. */
  stillMissing: number;
}

/**
 * Installs the open project's missing manufacturer files from its original
 * `.knxproj` at `path` (server-side path). Only files whose checksum matches
 * the project's manifest are installed; the project itself is unchanged.
 */
export function restoreManufacturerFiles(path: string): Promise<ManufacturerFileRestore> {
  return request("/api/project/manufacturer-files/restore", {
    method: "POST",
    body: JSON.stringify({ path }),
  });
}

// `language` selects which stored translation row the server substitutes
// into a field's `text` (empty/omitted means the package's untranslated
// default) — it never changes which parameters exist or what a write
// stores, only the wording the read model comes back with. Built the same
// way `catalogItems` above builds its optional query string, so the two
// don't drift into two different conventions for the same thing.
function languageQuery(language?: string | null): string {
  const params = new URLSearchParams();
  if (language) params.set("language", language);
  const qs = params.toString();
  return qs ? `?${qs}` : "";
}

export function deviceParameters(
  deviceId: number,
  language?: string | null,
): Promise<ParameterPanel> {
  return request(`/api/device/${deviceId}/parameters${languageQuery(language)}`);
}

/**
 * Read-only source evidence for one parameter reference
 * (`docs/contracts/parameter-editor-host.md`). Returned as `unknown` on
 * purpose: `parameterSourceHost.ts` checks the shape and the identity
 * before any of it may reach an editor.
 */
export function parameterEditorSource(deviceId: number, etsId: string): Promise<unknown> {
  return request(`/api/device/${deviceId}/parameter-editor-source?etsId=${encodeURIComponent(etsId)}`);
}

/**
 * Goal A2 binding for one parameter write: the snapshot the shown panel was
 * read under plus that field's `value` exactly as received (`null` included).
 * The server answers `409 parameterWriteConflict` when either moved.
 */
export interface ParameterWriteBinding {
  serverIncarnation: string;
  projectIncarnation: number;
  snapshotRevision: number;
  expectedValue: string | null;
}

export function setParameterValue(
  deviceId: number,
  etsId: string,
  raw: string,
  language: string | null | undefined,
  binding: ParameterWriteBinding,
): Promise<ParameterPanel> {
  return request(`/api/device/${deviceId}/parameters${languageQuery(language)}`, {
    method: "POST",
    body: JSON.stringify({ etsId, raw, serverIncarnation: binding.serverIncarnation,
      projectIncarnation: binding.projectIncarnation, snapshotRevision: binding.snapshotRevision,
      expectedValue: binding.expectedValue }),
  });
}


export function undo(): Promise<ProjectTree> {
  return request("/api/undo", { method: "POST" });
}

export function redo(): Promise<ProjectTree> {
  return request("/api/redo", { method: "POST" });
}

export interface ValidationHint {
  kind: string;
  detail: string;
  syntax: string;
  example: string;
}

/** Parsed only for the additive parser-error envelope; other 422 responses
 * (such as import diagnostics) keep their existing contract. */
export function validationHint(e: unknown): ValidationHint | null {
  if (errorStatus(e) !== 422 || !(e instanceof Error)) return null;
  const body = (e as Error & { body?: unknown }).body;
  if (typeof body !== "object" || body === null) return null;
  const fields = body as Record<string, unknown>;
  if (["kind", "detail", "syntax", "example"].some((key) => typeof fields[key] !== "string")) return null;
  return { kind: fields.kind as string, detail: fields.detail as string, syntax: fields.syntax as string, example: fields.example as string };
}

/// Unwraps the message from an error thrown by `request()` (or anything
/// else `Error`-shaped); falls back to `String(e)` for non-`Error` throws.
/// Caller-readable syntax is appended only for structured parser refusals;
/// the untouched server detail remains on `Error.message` and `body.detail`.
export function errorMessage(e: unknown): string {
  if (!(e instanceof Error)) return String(e);
  const refusal = gatewayRefusalMessage(e) ?? projectSavingMessage(e);
  if (refusal) return refusal;
  const hint = validationHint(e);
  return hint ? `${e.message} — ${hint.syntax}: ${hint.example}` : e.message;
}

/// The HTTP status `request()` attached to an error it threw (see
/// `requestError`), or `undefined` for anything that did not come from
/// `request()` at all (a thrown non-`Error`, a bug elsewhere). Duck-typed
/// rather than an `instanceof` check against an exported error class — see
/// `requestError`'s own comment on why.
export function errorStatus(e: unknown): number | undefined {
  if (e instanceof Error && "status" in e && typeof (e as { status: unknown }).status === "number") {
    return (e as { status: number }).status;
  }
  return undefined;
}
