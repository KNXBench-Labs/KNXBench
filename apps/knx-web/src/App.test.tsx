/** Tests for App's log-tab reachability, language-aware device fetches, and document language. */
// @vitest-environment happy-dom
//
// KNOWN_LIMITATIONS.md #36, part A: the Log tab used to be unreachable
// without an open project, even though `GET /api/log` deliberately works
// with none (a failed import with nothing loaded still leaves a trail).
// These two tests pin the fix: the "Log" button is always enabled, and
// opening it renders `LogPanel` regardless of whether a project is open —
// while, with a project open, the tab still swaps into the same
// `.workspace` slot Inspector/Dashboard use, exactly as before.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { version as packageVersion } from "../package.json";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { DeviceNode } from "./bindings/DeviceNode";
import type { DeviceDetail } from "./bindings/DeviceDetail";
import type { LogEntry } from "./api";
import type { BoundDeviceComparison } from "./deviceComparisons";
import type { MissingNameScan } from "./features/missingNames/client";
const comparisonAdoption = vi.hoisted(() => ({ previewComparisonAdoption: vi.fn(), applyComparisonAdoption: vi.fn() }));
vi.mock("./comparisonAdoptionApi", async (original) => ({ ...await original<typeof import("./comparisonAdoptionApi")>(), ...comparisonAdoption }));
import { messages as enMessages } from "./messages/en";
import { messages as deMessages } from "./messages/de";
import { PRODUCT_LANGUAGE_STORAGE_KEY, resetProductLanguageForTests, useProductLanguage } from "./productLanguage";
import { resetUiLanguageForTests, saveUiLanguage } from "./uiLanguage";

import { catalogueJobsApi } from "./catalogueJobsApi";
import { admission as activityAdmission, status as activityCatalogueStatus } from "./catalogueJobsFixtures";
import type { Status as CatalogueActivityStatus } from "./catalogueJobsTypes";
import type { BundlePreview, BundleQuery } from "./diagnosticBundleShape";
const reportApi = vi.hoisted(() => ({ previewBundle: vi.fn(), sectionText: vi.fn(), exportBundle: vi.fn(), deleteRecordings: vi.fn() }));
vi.mock("./diagnosticBundleApi", async (original) => ({ ...(await original<typeof import("./diagnosticBundleApi")>()), ...reportApi }));
const reportDownload = vi.hoisted(() => vi.fn());
vi.mock("./localJsonDownload", () => ({ downloadLocalBlob: reportDownload }));

const apiMock = vi.hoisted(() => ({
  importProject: vi.fn(),
  compareDevice: vi.fn(),
  projectHistory: vi.fn(),
  restoreProjectVersion: vi.fn(),
  // ADR-0094 (L3): Settings asks whether a legacy password is remembered.
  legacyPasswordStatus: vi.fn().mockResolvedValue({ available: true, remembered: false, problem: null }),
  forgetLegacyPassword: vi.fn(),
  // F14: `openNativeProject`'s own function, distinct from `importProject`
  // above — the "shows the banner" test below pins that the `.knxdb`
  // button reaches this one and not its ETS-import sibling.
  openProject: vi.fn(),
  // The welcome screen's third button (the from-scratch launcher) calls
  // this through `NewProjectDialog`; every other test here renders that
  // dialog not at all, so an unconfigured `vi.fn()` is enough for them.
  newProject: vi.fn(),
  saveProject: vi.fn().mockResolvedValue(undefined),
  saveProjectAs: vi.fn().mockResolvedValue(undefined),
  getSessionLog: vi.fn().mockResolvedValue([]),
  productLanguages: vi.fn().mockResolvedValue([]),
  deviceDetail: vi.fn(),
  deviceCatalog: vi.fn().mockResolvedValue({ schemaVersion: 1, serverIncarnation: null, snapshotRevision: null, devices: [] }),
  // Only the "edit-triggered refetch races a language reply" regression
  // test below drives this — it needs `handleTreeUpdate`'s own fetch to
  // fire from a real command, and `undo` is the cheapest one on the
  // toolbar.
  undo: vi.fn(),
  redo: vi.fn(),
  // The File menu's Compare entry (stage 4, item 4's keyboard walk).
  diffProject: vi.fn(),
  // The File menu's documentation entry opens a dialog that previews on
  // mount; a promise that never settles keeps that dialog inert.
  previewDocumentation: vi.fn(() => new Promise(() => {})),
  // `Inspector` renders `ParameterPanel` unconditionally once a device's
  // detail has loaded (see `Inspector.tsx`'s own comment on why), and
  // `ParameterPanel` fetches on mount — every test in the T33 describe
  // block below selects a device, so this needs a resolvable default the
  // same way `getSessionLog`/`productLanguages` already get one.
  deviceParameters: vi.fn().mockResolvedValue({ programId: null, sections: [], stale: [], diagnostics: [] }),
  // `BusMonitorPanel` asks for the current session on mount (see its
  // reattach effect); the palette-reachability tests below render it, and
  // a 404 is the "no session yet" answer that leaves the connect form up.
  pollBusTelegrams: vi.fn().mockRejectedValue(new Error("no session")),
  // Reads a real `status` like `api.ts`'s does; errors without one stay 404.
  errorStatus: vi.fn((error: unknown) => (error as { status?: unknown } | null)?.status === undefined
    ? 404 : (error as { status: number }).status),
  // ADR-0023's progress poll. `null` is the honest default for a server
  // that has loaded nothing, and the answer every test here wants except
  // the two that drive a load on purpose.
  loadProgress: vi.fn().mockResolvedValue(null),
  // ADR-0166: the status bar asks whether background journal writes are done.
  journalStatus: vi.fn().mockResolvedValue({ state: "saved" }),
  retryJournal: vi.fn().mockResolvedValue({ state: "saved" }),
  currentProject: vi.fn(),
  // Overview reads storage metadata separately; keep unrelated shell tests
  // pending at its explicit loading state.
  statusMetrics: vi.fn(() => new Promise(() => {})),
  // `CatalogBrowser` fires both of these on mount. The help tests below
  // open it for real (it is the third dialog F1 has to replace), and an
  // unconfigured `vi.fn()` returns `undefined`, on which the component
  // promptly calls `.then`.
  catalogManufacturers: vi.fn().mockResolvedValue([]),
  catalogItems: vi.fn().mockResolvedValue([]),
  // T28/F5: `AboutDialog` asks the server which build this is the moment
  // it mounts, rather than reading a constant the frontend would have to
  // remember to bump.
  serverVersion: vi.fn().mockResolvedValue({ version: "0.0.0-test" }),
  // T25: `App` starts one interface search in the background on mount.
  // An empty result is the honest default for a test machine with no KNX
  // installation on its network, and it keeps the search out of every
  // test here that is about something else.
  discoverBusInterfaces: vi.fn().mockResolvedValue({ interfaces: [] }),
  // WP-26: the status bar reads the activity snapshot; it never starts or stops on its own.
  busActivity: vi.fn().mockResolvedValue({
    serverIncarnation: "process-a", coverage: "partial", historyState: "disabled", sessions: [], oneShot: [],
    oneShotDropped: 0, busyLocks: [], untracked: ["groupWrite", "serialAddress"],
  }),
  startBusMonitor: vi.fn(),
  stopBusMonitor: vi.fn(),
  stopBoundBusMonitor: vi.fn(),
  moveDeviceToLine: vi.fn(),
  moveDeviceToBuildingPart: vi.fn(),
  setDeviceDescription: vi.fn(),
}));

const filePickerMock = vi.hoisted(() => ({
  pickOpenPath: vi.fn(),
  pickSavePath: vi.fn(),
  // T28/F4: `quit.ts`'s `canQuit()` is `isTauri()` and nothing else, and
  // `App` asks it on every render to decide whether the File menu carries
  // a Quit item. This suite replaces `./filePicker` wholesale, so the
  // export has to be here or every render in the file throws. `false` is
  // the default because these tests are a browser, not the desktop shell;
  // the T28 block below flips it for the two tests that care.
  isTauri: vi.fn(() => false),
  // WP-51.3g: the auto-open hook reads the shared dialog counter.
  openFileDialogCount: vi.fn(() => 0),
  subscribeFileDialogs: vi.fn(() => () => {}),
}));

vi.mock("./api", () => ({
  ...apiMock,
  errorMessage: (error: unknown) => (error instanceof Error ? error.message : String(error)),
  isUnsavedChangesConflict: (error: unknown) =>
    error instanceof Error && (error as Error & { status?: number }).status === 409,
  // Same predicate as `api.ts`'s: a Save As onto an existing file.
  isSaveAsFileExists: (error: unknown) => {
    const { status, body } = (error ?? {}) as { status?: unknown; body?: { kind?: unknown } | null };
    return status === 409 && body?.kind === "fileExists";
  },
  // Same predicate as `api.ts`'s; App only reaches it after a failed load.
  isUnsavedProjectConflict: (error: unknown) => {
    const { status, body } = (error ?? {}) as { status?: unknown; body?: { kind?: unknown } | null };
    return status === 409 && body?.kind === "projectUnsavedChanges";
  },
}));

vi.mock("./filePicker", () => ({ ...filePickerMock }));

// The notes editor's default HTTP client captures `fetch` when its module
// loads, before this file's per-test stub exists; replace the factory so
// the workbench's notes view talks to an in-memory client instead.
const notesClientMock = vi.hoisted(() => ({
  read: vi.fn(),
  preview: vi.fn(),
  apply: vi.fn(),
  cancel: vi.fn().mockResolvedValue(undefined),
}));
const noteTargetsMock = vi.hoisted(() => vi.fn());
const instructionClientMock = vi.hoisted(() => ({
  read: vi.fn(() => new Promise(() => {})),
  preview: vi.fn(),
  apply: vi.fn(),
  cancel: vi.fn().mockResolvedValue(undefined),
}));
vi.mock("./features/rtf/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./features/rtf/client")>()),
  createInstructionClient: () => instructionClientMock,
}));
const missingNamesScanMock = vi.hoisted(() => vi.fn(() => new Promise(() => {})));
vi.mock("./features/missingNames/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./features/missingNames/client")>()),
  scanMissingNames: missingNamesScanMock,
}));
vi.mock("./features/notes/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("./features/notes/client")>()),
  createNotesClient: () => notesClientMock,
  createNoteTargetsReader: () => noteTargetsMock,
}));

// T28/F4: `quit.ts` imports this lazily, so only the tests that actually
// press Quit ever reach it — but the mock has to be declared up here all
// the same, and a real `getCurrentWindow()` outside the shell throws.
// §132: `onCloseRequested` records the handler App registers, so a test can
// play the window manager's × by calling `tauriCloseRequested`.
const tauriWindowMock = vi.hoisted(() => {
  const mock = {
    destroy: vi.fn().mockResolvedValue(undefined),
    // Approved Quit still traverses native close-requested. Its one-shot
    // approval must avoid reopening the just-dismissed unsaved dialog.
    close: vi.fn(async () => { mock.closeHandler?.({ preventDefault: () => {} }); }),
    closeHandler: null as null | ((event: { preventDefault: () => void }) => void),
    onCloseRequested: vi.fn(async (handler: (event: { preventDefault: () => void }) => void) => {
      mock.closeHandler = handler;
      return () => {
        if (mock.closeHandler === handler) mock.closeHandler = null;
      };
    }),
  };
  return mock;
});

/** Plays the window manager's close; returns whether the window may close. */
function tauriCloseRequested(): boolean {
  let prevented = false;
  tauriWindowMock.closeHandler?.({ preventDefault: () => { prevented = true; } });
  return !prevented;
}
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => tauriWindowMock }));

import App from "./App";
import type { SessionControls } from "./session";
import { subscribeAchievementEvents, type AchievementEvent } from "./achievementEvents";
import { publishProjectContext, readProjectContext } from "./busContext";
import { resetSettingsForTests, setSetting, settingsStorage } from "./settingsStore";

// F9's client half: every load generates its own token via
// `crypto.randomUUID()` before the POST. Pinning it to a fixed value
// here lets each test below say, plainly, which snapshots are ours and
// which belong to a stranger.
const OWN_CLIENT_TOKEN = "11111111-1111-1111-1111-111111111111";
vi.spyOn(crypto, "randomUUID").mockReturnValue(OWN_CLIENT_TOKEN);

let host: HTMLDivElement | undefined;

beforeEach(() => {
  // Startup jokes intentionally depend on local wall-clock time. Freeze only
  // Date (not timers) so unrelated App assertions behave the same at noon,
  // midnight, and on CI runners in another timezone.
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date("2026-02-03T12:00:00Z"));
  // Every mount asks for the server's open project (ADR-0127); by default
  // there is none, exactly as the real server answers.
  apiMock.currentProject.mockRejectedValue(noProjectOpen());
  // Most `/api/` calls in this file go through the mocked `./api`; two
  // modules talk HTTP by themselves: the achievement tracker (ADR-0089) and
  // the settings record's server-confirmed reads (`settingsStore.ts`, used
  // by the Settings panel). happy-dom's real `fetch` would reach whatever
  // listens on localhost:3000, so every request is refused here — the same
  // answer as an unreachable server, which both handle — and any other URL
  // is recorded as a leak.
  unexpectedFetches.length = 0;
  vi.stubGlobal("fetch", vi.fn(async (input: RequestInfo | URL) => {
    const url = String(input);
    if (!EXPECTED_SELF_FETCHES.some((path) => url.includes(path))) unexpectedFetches.push(url);
    throw new TypeError(`no network in unit tests: ${url}`);
  }));
});

const unexpectedFetches: string[] = [];
const EXPECTED_SELF_FETCHES = ["/api/achievements", "/api/settings"];

afterEach(() => {
  vi.unstubAllGlobals();
  host?.remove();
  host = undefined;
  // App publishes accepted server lifetimes to the same origin-wide record
  // companion windows consume. A test's synthetic process identity must not
  // become the next test's persisted browser history.
  window.localStorage.clear();
  vi.clearAllMocks();
  apiMock.getSessionLog.mockResolvedValue([]);
  apiMock.productLanguages.mockResolvedValue([]);
  apiMock.deviceParameters.mockResolvedValue({ programId: null, sections: [], stale: [], diagnostics: [] });
  // `clearAllMocks` keeps implementations, including a queued
  // `mockResolvedValueOnce`, so the §96 test's first-snapshot answer
  // would otherwise leak to whoever runs next.
  apiMock.loadProgress.mockReset();
  apiMock.loadProgress.mockResolvedValue(null);
  apiMock.currentProject.mockReset();
  resetSettingsForTests();
  resetProductLanguageForTests();
  document.documentElement.style.removeProperty("--app-ui-scale");
  document.documentElement.removeAttribute("lang");
  document.title = "";
  resetUiLanguageForTests();
  vi.useRealTimers();
  // Last, so a failure here cannot skip the cleanup above.
  expect(unexpectedFetches, "App must not reach the network outside the mocked api").toEqual([]);
});

function baseTree(): ProjectTree {
  return {
    schema_version: 11,
    errors: 0,
    warnings: 0,
    can_undo: false,
    can_redo: false,
    is_modified: false,
    group_address_style: "ThreeLevel",
    installations: [],
  };
}

function treeAt(tree: ProjectTree, snapshotRevision: number): ProjectTree {
  return { ...tree, snapshot_revision: snapshotRevision } as ProjectTree;
}

function treeFromProcess(
  tree: ProjectTree,
  serverIncarnation: string,
  snapshotRevision: number,
): ProjectTree {
  return {
    ...tree,
    server_incarnation: serverIncarnation,
    snapshot_revision: snapshotRevision,
  } as ProjectTree;
}

// T33: one unassigned device, just enough tree for `ProjectExplorer` to
// render a clickable row without needing a full area/line topology — the
// device-detail-language fetch this exercises doesn't care where in the
// tree the device sits.
function deviceNode(): DeviceNode {
  return { id: 42, name: "Device D", address: null, description: null, com_object_count: 0 };
}

function treeWithDevice(): ProjectTree {
  return {
    ...baseTree(),
    installations: [
      {
        id: 1,
        name: "Installation",
        topology: [],
        buildings: [],
        unassigned: [deviceNode()],
        group_addresses: [],
        group_ranges: [],
      },
    ],
  };
}

function treeWithDragTargets(): ProjectTree {
  const device = { ...deviceNode(), id: 1, name: "Device A" };
  return {
    ...baseTree(),
    installations: [{
      id: 1,
      name: "Installation",
      topology: [{
        id: 10,
        name: "Area A",
        address: 1,
        lines: [{ id: 11, name: "Line A", address: 1, devices: [device] }],
      }],
      buildings: [{ id: 501, name: "Room A", kind: "Room", children: [], devices: [] }],
      unassigned: [],
      group_addresses: [],
      group_ranges: [],
    }],
  };
}

class TestDataTransfer {
  private readonly values = new Map<string, string>();
  dropEffect: DataTransfer["dropEffect"] = "none";
  effectAllowed: DataTransfer["effectAllowed"] = "uninitialized";
  get types(): string[] { return [...this.values.keys()]; }
  setData(format: string, data: string): void { this.values.set(format, data); }
  getData(format: string): string { return this.values.get(format) ?? ""; }
}

function deviceDetailFixture(): DeviceDetail {
  return { id: 42, name: "Device D", description: null, address: null, com_objects: [],
    product: { product_ref: null, program_ref: null, catalog: null, resolution: "NoReference" } };
}

function entry(overrides: Partial<LogEntry>): LogEntry {
  return {
    timestamp: "2026-09-10T12:00:00Z",
    severity: "info",
    source: "open",
    message: "opened project",
    location: null,
    detail: null,
    ...overrides,
  };
}

async function renderApp(manifestVersion?: string, session?: SessionControls, editorReturn = false) {
  host = document.createElement("div");
  document.body.appendChild(host);
  const root = createRoot(host);
  await act(async () => {
    root.render(<App manifestVersion={manifestVersion} session={session} editorReturn={editorReturn} />);
  });
  return root;
}

/**
 * Mounts the way a freshly started server answers (nothing open), then puts
 * back whatever later `GET /api/project` answer the test configured and
 * forgets the mount's own read. For tests about saves and loads that
 * count their snapshot reads; resuming itself is tested above (ADR-0127).
 */
async function renderAppOnFreshServer(): Promise<Root> {
  const configured = apiMock.currentProject.getMockImplementation();
  apiMock.currentProject.mockImplementation(() => Promise.reject(noProjectOpen()));
  const root = await renderApp();
  if (configured) apiMock.currentProject.mockImplementation(configured);
  apiMock.currentProject.mockClear();
  return root;
}

/** What the real server answers to `GET /api/project` with nothing open. */
function noProjectOpen(): Error {
  return Object.assign(new Error("no project open"), { status: 400 });
}

describe("DIAG-03 actual App report lifetime", () => {
  beforeEach(() => { (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true; });
  afterEach(() => { (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = false; });
  const bound = (): ProjectTree => ({ ...baseTree(), can_undo: true, server_incarnation: "report-server", project_incarnation: 1, snapshot_revision: 1 });
  const response = (query: BundleQuery): BundlePreview => ({
    review: { fingerprint: "a".repeat(64), context: { serverIncarnation: "report-server", projectIncarnation: 1, revision: 1 } },
    problemType: query.problemType, recordingEnabled: false, operationRecordingId: null, deviceId: null,
    offers: [], sections: [{ key: "environment", kind: "environment", label: null, bytes: 2, entries: 1,
      markers: { addresses: false, names: false, parameterValues: false, networkAddresses: false }, notes: [], files: ["environment.json"] }],
    totalBytes: 2, exceedsMailHint: false, fileName: "report.zip", mailDraft: "mailto:issue@knxbench.com", recordings: [],
  });
  const reportClick = async (selector: string) => {
    const target = document.querySelector<HTMLElement>(selector); expect(target).not.toBeNull();
    await act(async () => target!.click());
  };
  async function openReport() {
    apiMock.currentProject.mockResolvedValue(bound());
    reportApi.previewBundle.mockImplementation(async (q: BundleQuery) => response(q));
    reportDownload.mockReset();
    const root = await renderApp();
    await reportClick("[data-report-problem-open=menu]");
    await reportClick("[data-report-next]");
    return root;
  }
  for (const change of ["revision", "project", "server"] as const) for (const pending of ["preview", "text", "zip"] as const) {
    it(`${change} withdraws the real App wizard and rejects late ${pending}`, async () => {
      let release!: (v: never) => void;
      const promise = new Promise((resolve) => { release = resolve; });
      const root = await openReport();
      try {
        if (pending === "preview") {
          reportApi.previewBundle.mockReturnValueOnce(promise);
          await reportClick(".project-wizard-step-link");
          await reportClick("[data-report-next]");
        } else if (pending === "text") {
          reportApi.sectionText.mockReturnValueOnce(promise);
          await reportClick("[data-report-next]"); await reportClick("[data-report-show=environment]");
        } else {
          reportApi.exportBundle.mockReturnValueOnce(promise);
          await reportClick("[data-report-next]"); await reportClick("[data-report-next]");
          await reportClick("[data-report-consent]"); await reportClick("[data-report-save]");
        }
        const next = { ...bound(), ...(change === "revision" ? { snapshot_revision: 2 }
          : change === "project" ? { project_incarnation: 2, snapshot_revision: 2 } : { server_incarnation: "report-restarted", snapshot_revision: 2 }) };
        apiMock.undo.mockResolvedValueOnce(next);
        await act(async () => findButton(enMessages["toolbar.undo"]).click());
        expect(document.querySelector(".report-problem")).toBeNull();
        await act(async () => release((pending === "preview" ? response({ problemType: "userInterface" })
          : pending === "text" ? "foreign old text" : { blob: new Blob(["PK"]), fileName: "old.zip" }) as never));
        expect(reportDownload).not.toHaveBeenCalled();
        expect(document.querySelector("[data-report-mail]")).toBeNull();
      } finally { await act(async () => root.unmount()); }
    });
  }
  for (const language of ["en", "de"] as const) it(`${language}: projectless manual identity read hands off once with separate report consent`, async () => {
    setSetting("uiLanguage", language); resetUiLanguageForTests();
    const calls: { path: string; body: Record<string, unknown> }[] = [];
    const support = { token: "b".repeat(64), digest: "c".repeat(64), report: { support: "unknown" }, summary: "Bounded identity result", localAddress: "1.1.67", mask: null, profile: "descriptor-only-v1", reads: ["DeviceDescriptorRead type 0"], deadlineSeconds: 30 };
    vi.stubGlobal("fetch", vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const path = String(input);
      if (path.startsWith("/api/support/")) { calls.push({ path, body: JSON.parse(String(init?.body)) }); return new Response(JSON.stringify(support), { status: 200, headers: { "content-type": "application/json" } }); }
      if (!EXPECTED_SELF_FETCHES.some((p) => path.includes(p))) unexpectedFetches.push(path);
      throw new Error("mocked only");
    }));
    reportApi.previewBundle.mockImplementation(async (q: BundleQuery) => response(q));
    const root = await renderApp();
    try {
      const entry = document.querySelector<HTMLButtonElement>("[data-identity-read-open]"); expect(entry).not.toBeNull();
      await act(async () => entry!.click());
      expect(calls).toEqual([]);
      const input = async (selector: string, value: string) => act(async () => {
        const field = document.querySelector<HTMLInputElement>(selector)!;
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(field, value);
        field.dispatchEvent(new Event("input", { bubbles: true }));
      });
      await input("[data-support-local-address]", "16.1.67");
      expect(document.querySelector<HTMLButtonElement>("[data-support-preview]")!.disabled).toBe(true);
      await input("[data-support-local-address]", "1.1.67"); await reportClick("[data-support-preview]");
      expect(calls).toEqual([{ path: "/api/support/preview", body: { input: { includeContext: false, contextRights: false, functionalCheck: "not-checked" }, deviceId: null, address: "1.1.67" } }]);
      expect(document.querySelector("[data-report-save]")).toBeNull();
      await input("[data-support-gateway]", "192.0.2.10:3671");
      expect(document.querySelector<HTMLButtonElement>("[data-support-read]")!.disabled).toBe(true);
      await reportClick("[data-support-live-consent]"); await reportClick("[data-support-read]");
      expect(calls[1]).toEqual({ path: "/api/support/diagnose", body: { token: support.token, gateway: "192.0.2.10:3671", consent: true } });
      await reportClick("[data-report-problem-open=support-read]");
      expect(document.querySelector("[data-identity-read-dialog]")).toBeNull();
      expect(reportApi.previewBundle).toHaveBeenLastCalledWith(expect.objectContaining({ problemType: "deviceReading", operation: { relatedKey: "supportToken", relatedValue: support.token } }));
      expect(reportApi.previewBundle.mock.calls.at(-1)![0]).not.toHaveProperty("deviceId");
      await reportClick("[data-report-next]"); await reportClick("[data-report-next]");
      expect(document.querySelector<HTMLInputElement>("[data-report-consent]")!.checked).toBe(false);
      expect(document.querySelector<HTMLButtonElement>("[data-report-save]")!.disabled).toBe(true);
      expect(calls.map((c) => c.path)).toEqual(["/api/support/preview", "/api/support/diagnose"]);
    } finally { await act(async () => root.unmount()); }
  });

  it("an equal accepted App tree refresh preserves preview and consent", async () => {
    const root = await openReport();
    try {
      await reportClick("[data-report-next]"); await reportClick("[data-report-next]"); await reportClick("[data-report-consent]");
      apiMock.undo.mockResolvedValueOnce({ ...bound() });
      await act(async () => findButton(enMessages["toolbar.undo"]).click());
      expect(document.querySelector<HTMLInputElement>("[data-report-consent]")?.checked).toBe(true);
    } finally { await act(async () => root.unmount()); }
  });
});

describe("every editor mount resumes the server project (ADR-0127)", () => {
  it("resumes after a reload and says so, without reopening or importing", async () => {
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), is_modified: false, has_store_path: true });
    const root = await renderApp();
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    expect(host!.querySelector(".toast--fun")?.textContent).toContain("Welcome back.");
    expect(host!.querySelector(".toast--fun")?.textContent).not.toContain("unsaved");
    expect(apiMock.openProject).not.toHaveBeenCalled();
    expect(apiMock.importProject).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("names unsaved changes in the notice when the server project has them", async () => {
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), is_modified: true, has_store_path: true });
    const root = await renderApp();
    expect(host!.querySelector(".toast--fun")?.textContent).toContain("unsaved changes included");
    await act(async () => root.unmount());
  });

  it("words the notice in the language active when it appears, not at mount", async () => {
    let finish!: (tree: ProjectTree & { has_store_path: boolean }) => void;
    apiMock.currentProject.mockReturnValue(new Promise(resolve => { finish = resolve; }));
    const root = await renderApp();
    // The settings record lands between the mount and the server's answer.
    await act(async () => setSetting("uiLanguage", "de"));
    await act(async () => finish({ ...treeWithDevice(), is_modified: false, has_store_path: true }));
    expect(host!.querySelector(".toast--fun")?.textContent).toContain(deMessages["resume.notice"]);
    await act(async () => root.unmount());
  });

  it("resumes the current tree and its saved-file authority on the companion's return, silently", async () => {
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), is_modified: true, has_store_path: true });
    const root = await renderApp(undefined, undefined, true);
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    expect(host!.querySelector(".toast--fun")).toBeNull();
    await act(async () => { host!.querySelector<HTMLButtonElement>('button[data-crt-surface="save"]')!.click(); });
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(filePickerMock.pickSavePath).not.toHaveBeenCalled();
    expect(apiMock.openProject).not.toHaveBeenCalled();
    expect(apiMock.importProject).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("does not invent a save destination for an unsaved server project", async () => {
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), is_modified: true, has_store_path: false });
    filePickerMock.pickSavePath.mockResolvedValue(null);
    const root = await renderApp();
    await act(async () => { host!.querySelector<HTMLButtonElement>('button[data-crt-surface="save"]')!.click(); });
    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(1);
    expect(apiMock.saveProject).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("leaves the welcome screen usable and quiet when no server project is open", async () => {
    apiMock.currentProject.mockRejectedValue(noProjectOpen());
    const root = await renderApp();
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    expect(host!.querySelector(".welcome-workspace")).not.toBeNull();
    expect(host!.querySelector(".toast")).toBeNull();
    await act(async () => root.unmount());
  });

  it("ignores a resume answer that arrives after the editor unmounted", async () => {
    let finish!: (tree: ProjectTree & { has_store_path: boolean }) => void;
    apiMock.currentProject.mockReturnValue(new Promise(resolve => { finish = resolve; }));
    const root = await renderApp();
    expect(host!.querySelector(".welcome-workspace")).not.toBeNull();
    await act(async () => root.unmount());
    await act(async () => finish({ ...treeWithDevice(), has_store_path: true }));
    expect(apiMock.openProject).not.toHaveBeenCalled();
  });

  it("reports a failed resume instead of claiming a project is open", async () => {
    apiMock.currentProject.mockRejectedValue(Object.assign(new Error("resume refused"), { status: 500 }));
    const root = await renderApp();
    expect(host!.textContent).toContain("resume refused");
    expect(host!.querySelector(".welcome-workspace")).not.toBeNull();
    await act(async () => root.unmount());
  });
});

describe("App brand", () => {
  it("uses the text-free local logo while keeping one accessible brand label", async () => {
    const root = await renderApp();
    const brand = host!.querySelector<HTMLAnchorElement>(".workbench-brand")!;
    const logo = brand.querySelector<HTMLImageElement>("img");
    expect(logo).not.toBeNull();
    expect(logo!.getAttribute("src")).toContain("knxbench-mark.png");
    expect(logo!.getAttribute("alt")).toBe("");
    expect(logo!.getAttribute("width")).toBe("44");
    expect(logo!.getAttribute("height")).toBe("34");
    expect(brand.textContent).toBe("KNXBench");
    await act(async () => root.unmount());
  });
});

describe("App manifest version", () => {
  it("uses package.json for the footer and document title by default", async () => {
    const root = await renderApp();

    expect(host!.querySelector(".workbench-status > span:last-child")?.textContent)
      .toBe(`v${packageVersion}`);
    expect(document.title).toBe(`KNXBench ${packageVersion}`);

    await act(async () => root.unmount());
  });

  it("shows the injected manifest version at the right edge of the footer", async () => {
    const root = await renderApp("98.76.54-test");

    expect(host!.querySelector(".workbench-status > span:last-child")?.textContent)
      .toBe("v98.76.54-test");

    await act(async () => root.unmount());
  });

  it("sets the document title from the injected manifest version", async () => {
    const root = await renderApp("98.76.54-test");

    expect(document.title).toBe("KNXBench 98.76.54-test");

    await act(async () => root.unmount());
  });
});

describe("App — ISSUE-04 last-saved status", () => {
  it("uses the selected UI language and advances only after a successful save", async () => {
    saveUiLanguage(settingsStorage, "de");
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    const first = "2026-02-03T10:20:00Z";
    const second = "2026-02-03T11:45:00Z";
    const dirty = treeAt({ ...baseTree(), is_modified: true, last_saved_at: first }, 1);
    apiMock.openProject.mockResolvedValueOnce(dirty);
    const root = await renderAppOnFreshServer();
    const status = () => host!.querySelector(".workbench-status-saved")?.textContent;
    const germanTime = (iso: string) => new Intl.DateTimeFormat("de", {
      dateStyle: "short", timeStyle: "medium",
    }).format(new Date(iso));

    await act(async () => {
      host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(status()).toContain(germanTime(first));

    apiMock.saveProject.mockRejectedValueOnce(new Error("disk full"));
    await act(async () => {
      findButton("Speichern").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(status()).toContain(germanTime(first));
    expect(status()).not.toContain(germanTime(second));

    apiMock.currentProject.mockResolvedValueOnce(treeAt({ ...dirty, is_modified: false, last_saved_at: second }, 2));
    await act(async () => {
      findButton("Speichern").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(status()).toContain(germanTime(second));
    expect(status()).not.toContain(germanTime(first));
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });
});

/** Answers F1's open-over-unsaved-edits dialog with "discard". */
async function confirmReplaceDiscard() {
  const discard = Array.from(document.querySelectorAll<HTMLButtonElement>(".replace-confirm button"))
    .find((b) => b.textContent === enMessages["replace.discard"]);
  if (!discard) throw new Error("the replace-confirm dialog is not open");
  await act(async () => discard.click());
  await act(async () => {});
}

function findButton(text: string): HTMLButtonElement {
  const button = Array.from(host!.querySelectorAll("button")).find((b) => b.textContent === text);
  if (!button) throw new Error(`button "${text}" not found`);
  return button;
}

describe("App — bounded workbench zoom", () => {
  function zoomKey(key: string, target: EventTarget = window): KeyboardEvent {
    const event = new KeyboardEvent("keydown", { key, ctrlKey: true, bubbles: true, cancelable: true });
    target.dispatchEvent(event);
    return event;
  }

  it("uses Ctrl+Plus, Ctrl+Minus and Ctrl+0 without stealing editable-field keys", async () => {
    const root = await renderApp();
    await act(async () => { zoomKey("+"); });
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1.1");
    await act(async () => { zoomKey("-"); });
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1");
    await act(async () => { zoomKey("+"); zoomKey("0"); });
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1");
    const input = document.createElement("input");
    host!.append(input);
    input.focus();
    let editableEvent!: KeyboardEvent;
    await act(async () => { editableEvent = zoomKey("+", input); });
    expect(editableEvent.defaultPrevented).toBe(false);
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1");
    input.remove();
    await act(async () => root.unmount());
  });

  it("clamps persisted and repeatedly changed zoom to safe bounds", async () => {
    setSetting("uiScale", 20);
    const root = await renderApp();
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1.5");
    for (let i = 0; i < 12; i++) await act(async () => { zoomKey("-"); });
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("0.8");
    await act(async () => { zoomKey("0"); });
    expect(document.documentElement.style.getPropertyValue("--app-ui-scale")).toBe("1");
    await act(async () => root.unmount());
  });
});

describe("App — remembered workbench geometry", () => {
  it("stacks the inspector before enlarged saved widths can clip it", async () => {
    const original = Object.getOwnPropertyDescriptor(window, "innerWidth")!;
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 1280 });
    try {
      setSetting("navigationPaneWidth", 480);
      setSetting("inspectorPaneWidth", 700);
      setSetting("uiScale", 1.5);
      const root = await renderApp();
      expect(host!.querySelector(".workbench")?.classList.contains("workbench--stacked-inspector")).toBe(true);
      await act(async () => root.unmount());
    } finally {
      Object.defineProperty(window, "innerWidth", original);
    }
  });

  it("keeps a resized navigation pane across hide/show and remount; clamps both persisted widths", async () => {
    setSetting("navigationPaneWidth", 10000);
    setSetting("inspectorPaneWidth", -1);
    let root = await renderApp();
    const navigation = () => host!.querySelector<HTMLElement>(".workbench-pane-left")!;
    const inspector = () => host!.querySelector<HTMLElement>(".workbench-pane-right")!;
    expect(navigation().style.width).toBe("480px");
    expect(inspector().style.width).toBe("280px");
    const resizer = navigation().querySelector<HTMLElement>('[role="separator"]')!;
    await act(async () => resizer.dispatchEvent(new KeyboardEvent("keydown", { key: "Home", bubbles: true })));
    expect(navigation().style.width).toBe("200px");
    await act(async () => findButton("Navigation").click());
    expect(host!.querySelector(".workbench-pane-left")).toBeNull();
    await act(async () => findButton("Navigation").click());
    expect(navigation().style.width).toBe("200px");
    await act(async () => root.unmount());
    host?.remove();
    root = await renderApp();
    expect(navigation().style.width).toBe("200px");
    expect(inspector().style.width).toBe("280px");
    await act(async () => root.unmount());
  });
});

async function expandExplorer() {
  const explorer = host!.querySelector<HTMLElement>(".project-explorer")!;
  expect(explorer).not.toBeNull();
  const section = explorer.closest(".navigation-section")!;
  const toggle = section.querySelector<HTMLButtonElement>(".navigation-section-toggle")!;
  if (toggle.getAttribute("aria-expanded") === "false") await act(async () => toggle.click());
  await act(async () => explorer.querySelector<HTMLButtonElement>(".explorer-toolbar button:first-child")!.click());
}

function treeLabel(text: string): HTMLElement {
  const label = Array.from(host!.querySelectorAll<HTMLElement>(".tree-label"))
    .find((candidate) => candidate.textContent === text);
  if (!label) throw new Error(`tree label "${text}" not found`);
  return label;
}

async function dragTreeLabel(sourceText: string, targetText: string): Promise<void> {
  await expandExplorer();
  const transfer = new TestDataTransfer();
  for (const [text, type] of [
    [sourceText, "dragstart"],
    [targetText, "dragover"],
    [targetText, "drop"],
  ] as const) {
    const event = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(event, "dataTransfer", { value: transfer });
    await act(async () => treeLabel(text).dispatchEvent(event));
  }
}

async function openDragProject(): Promise<ReturnType<typeof createRoot>> {
  filePickerMock.pickOpenPath.mockResolvedValue("/tmp/drag.knxproj");
  apiMock.importProject.mockResolvedValue(treeWithDragTargets());
  const root = await renderApp();
  await act(async () => {
    findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
  });
  await act(async () => {});
  return root;
}

describe("App — drag-and-drop announcement", () => {
  it("announces a successful line drop through the existing status toast", async () => {
    apiMock.moveDeviceToLine.mockResolvedValueOnce(treeWithDragTargets());
    const root = await openDragProject();

    await dragTreeLabel("Device A", "Line 1: Line A");

    expect([...host!.querySelectorAll('[role="status"]')]
      .some((toast) => toast.textContent?.includes("Device A moved to line Line 1: Line A."))).toBe(true);
    await act(async () => root.unmount());
  });

  it("announces a successful building-part drop in the active German UI", async () => {
    apiMock.moveDeviceToBuildingPart.mockResolvedValueOnce(treeWithDragTargets());
    const root = await openDragProject();
    await act(async () => setSetting("uiLanguage", "de"));

    await dragTreeLabel("Device A", "Room A (Raum)");

    expect([...host!.querySelectorAll('[role="status"]')]
      .some((toast) => toast.textContent?.includes("Device A wurde nach Room A verschoben."))).toBe(true);
    await act(async () => root.unmount());
  });

  it("reports a rejected drop as an alert and keeps the old tree visible", async () => {
    apiMock.moveDeviceToLine.mockRejectedValueOnce(new Error("move refused"));
    const root = await openDragProject();

    await dragTreeLabel("Device A", "Line 1: Line A");

    expect(host!.querySelector('[role="alert"]')?.textContent).toContain("move refused");
    expect(treeLabel("Device A")).toBeTruthy();
    await act(async () => root.unmount());
  });
});

// Ported from the Codex ux-feedback branch (AP1, 219e4c3e): unread errors stay
// until answered, and the Explorer's counts open the same log findings.
describe("App — unread errors and Explorer import counts", () => {
  it("opens the matching import errors from the Explorer footer count", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue({ ...treeWithDevice(), errors: 1, warnings: 1, import_report_available: true });
    apiMock.getSessionLog.mockResolvedValue([
      entry({ severity: "error", source: "import:validate", message: "broken element", location: "0.xml/Device" }),
      entry({ severity: "warning", source: "import:unknown", message: "unknown element" }),
    ]);
    const root = await renderApp();
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    const count = host!.querySelector<HTMLButtonElement>(".project-explorer footer .import-errors button")!;
    expect(count.textContent).toBe("1 import error — data may be missing or incorrect");
    await act(async () => count.click());
    await act(async () => {});
    const scope = host!.querySelector<HTMLElement>(".log-panel .log-panel-import-scope")!;
    expect(scope.textContent).toContain("Showing 1 import error, as counted in the project status.");
    expect(document.activeElement).toBe(scope);
    expect([...host!.querySelectorAll(".log-entry-message")].map((n) => n.textContent)).toEqual(["broken element"]);
    await act(async () => root.unmount());
  });

  it("keeps a failed import's error card through the next import and a selection", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockRejectedValueOnce(new Error("first refusal")).mockResolvedValueOnce(treeWithDevice());
    const root = await renderApp();
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    const errorCards = () => [...host!.querySelectorAll(".toast--error")].map((card) => card.textContent ?? "");
    expect(errorCards()).toHaveLength(1);
    expect(errorCards()[0]).toContain("first refusal");
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    await expandExplorer();
    expect(treeLabel("Device D")).toBeTruthy();
    expect(errorCards()).toHaveLength(1);
    await act(async () => treeLabel("Device D").click());
    await act(async () => {});
    expect(errorCards()).toHaveLength(1);
    expect(errorCards()[0]).toContain("first refusal");
    await act(async () => root.unmount());
  });
});

// WP-25: a native reopen restores the stored import findings into the log
// server-side (`session_log::from_historical_report`); the counters must lead
// to exactly those entries, and a legacy project must offer no empty list.
describe("App — import findings after reopening a native project (WP-25)", () => {
  const restoredLog = () => [
    entry({ severity: "info", source: "open", message: "opened /p.knxdb" }),
    entry({ severity: "info", source: "open", message: "restored 3 import finding(s) from the stored import report; their times are those of this opening, not of the import" }),
    entry({ severity: "error", source: "import:validate", message: "restored error" }),
    entry({ severity: "warning", source: "import:unknown", message: "restored warning one" }),
    entry({ severity: "warning", source: "import:conflict", message: "restored warning two" }),
  ];
  const reopen = async (tree: ProjectTree, log: LogEntry[]) => {
    apiMock.openProject.mockResolvedValueOnce(tree);
    apiMock.getSessionLog.mockResolvedValue(log);
    const root = await renderAppOnFreshServer();
    await act(async () => {
      host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    return root;
  };
  const listed = () => [...host!.querySelectorAll(".log-entry-message")].map((n) => n.textContent).filter((t) => !/^Loaded|^Geladen/.test(t ?? "")).sort();

  for (const language of ["en", "de"] as const) {
    const m = language === "de" ? deMessages : enMessages;
    it(`${language}: the warning counter of a reopened project lists its restored findings once`, async () => {
      saveUiLanguage(settingsStorage, language);
      filePickerMock.pickOpenPath.mockResolvedValue("/p.knxdb");
      const root = await reopen({ ...baseTree(), errors: 1, warnings: 2, import_report_available: true, import_report_historical: true }, restoredLog());
      const link = host!.querySelector<HTMLButtonElement>(".dashboard .dashboard-finding-link--warning")!;
      expect(link.textContent).toBe(`${m["dashboard.showInLog"]}2`);
      await act(async () => link.click());
      await act(async () => {});
      const expectedCount = m["logPanel.importScope.warnings.other"].replace("{count}", "2");
      expect(host!.querySelector(".log-panel-import-scope [role=status]")?.textContent).toBe(m["logPanel.importScope.match"].replace("{findings}", expectedCount));
      expect(listed()).toEqual(["restored warning one", "restored warning two"]);
      await act(async () => root.unmount());
    });

    it(`${language}: severity filters narrow the restored list without breaking the explanation`, async () => {
      saveUiLanguage(settingsStorage, language);
      filePickerMock.pickOpenPath.mockResolvedValue("/p.knxdb");
      const root = await reopen({ ...baseTree(), errors: 1, warnings: 2, import_report_available: true, import_report_historical: true }, restoredLog());
      await act(async () => host!.querySelector<HTMLButtonElement>(".dashboard .dashboard-finding-link--error")!.click());
      await act(async () => {});
      expect(listed()).toEqual(["restored error"]);
      // Unticking errors empties the list; the scope note still says what is counted and found.
      const errorBox = host!.querySelectorAll<HTMLInputElement>(".log-panel-filter input")[0];
      await act(async () => errorBox.click());
      expect(listed()).toEqual([]);
      expect(host!.querySelector(".log-panel-import-scope [role=status]")?.textContent).toBe(m["logPanel.importScope.match"].replace("{findings}", m["logPanel.importScope.errors.one"].replace("{count}", "1")));
      await act(async () => root.unmount());
    });

    it(`${language}: a capped log that holds fewer findings than counted says so`, async () => {
      saveUiLanguage(settingsStorage, language);
      filePickerMock.pickOpenPath.mockResolvedValue("/p.knxdb");
      const root = await reopen({ ...baseTree(), errors: 0, warnings: 9, import_report_available: true, import_report_historical: true }, restoredLog());
      await act(async () => host!.querySelector<HTMLButtonElement>(".dashboard .dashboard-finding-link--warning")!.click());
      await act(async () => {});
      const findings = m["logPanel.importScope.warnings.other"].replace("{count}", "9");
      const entries = m["logPanel.importScope.entries.other"].replace("{count}", "2");
      expect(host!.querySelector(".log-panel-import-scope [role=status]")?.textContent).toBe(m["logPanel.importScope.mismatch"].replace("{findings}", findings).replace("{entries}", entries));
      await act(async () => root.unmount());
    });

    it(`${language}: a legacy project without a stored report has no counter link and says why`, async () => {
      saveUiLanguage(settingsStorage, language);
      filePickerMock.pickOpenPath.mockResolvedValue("/p.knxdb");
      const root = await reopen({ ...baseTree(), errors: 0, warnings: 0, import_report_available: false, import_report_historical: false }, [entry({ severity: "info", source: "open", message: "opened /p.knxdb" })]);
      expect(host!.querySelector(".dashboard .dashboard-finding-link--warning")).toBeNull();
      expect(host!.querySelector(".dashboard .dashboard-finding-link--error")).toBeNull();
      expect(host!.querySelector(".dashboard-import-state")?.textContent).toBe(m["dashboard.importState.unavailable"]);
      await act(async () => root.unmount());
    });
  }
});

describe("App — Log tab reachability (KNOWN_LIMITATIONS.md #36, part A)", () => {
  it("opens the matching import warnings from the project status, then the whole log again", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue({ ...baseTree(), warnings: 2, import_report_available: true });
    apiMock.getSessionLog.mockResolvedValue([
      entry({ severity: "warning", source: "import:unknown", message: "unknown element" }),
      entry({ severity: "warning", source: "import:unsupported", message: "unsupported thing" }),
      entry({ severity: "info", source: "import", message: "imported project" }),
    ]);
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    const link = host!.querySelector<HTMLButtonElement>(".dashboard .dashboard-finding-link--warning")!;
    expect(link.textContent).toBe(`${enMessages["dashboard.showInLog"]}2`);
    await act(async () => link.click());
    await act(async () => {});
    expect(host!.querySelector(".dashboard")).toBeNull();
    const scope = host!.querySelector<HTMLElement>(".log-panel .log-panel-import-scope")!;
    expect(scope.textContent).toContain("Showing 2 import warnings, as counted in the project status.");
    expect(document.activeElement).toBe(scope);
    const listed = () => [...host!.querySelectorAll(".log-entry-message")].map((n) => n.textContent).sort();
    expect(listed()).toEqual(["unknown element", "unsupported thing"]);
    // The narrowing was a one-off request: leaving and reopening the Log
    // shows every entry again. Clicking the active sidebar entry stays put.
    await act(async () => findButton(enMessages["workbench.overview"]).click());
    await act(async () => findButton("Log").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    expect(host!.querySelector(".log-panel-import-scope")).toBeNull();
    // Server entries plus this session's own "Loaded …" notification.
    expect(listed()).toEqual(["Loaded project.knxproj.", "imported project", "unknown element", "unsupported thing"]);
    root.unmount();
  });

  it("is reachable with no project open: the Log button is enabled and clicking it renders the panel", async () => {
    apiMock.getSessionLog.mockResolvedValue([
      entry({ message: "a failed import with nothing open" }),
    ]);
    const root = await renderApp();

    const logButton = findButton("Log");
    expect(logButton.disabled).toBe(false);

    await act(async () => {
      logButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // GET /api/log resolves asynchronously inside LogPanel's own effect.
    await act(async () => {});

    expect(host!.querySelector(".log-panel")).not.toBeNull();
    expect(host!.textContent).toContain("a failed import with nothing open");
    // No project is open, so the Explorer has nothing to show — the Log
    // tab is the only thing in the workspace slot, per the brief.
    expect(host!.querySelector(".project-explorer")).toBeNull();

    root.unmount();
  });

  it("with a project open, the Log tab still swaps into the same slot as Inspector/Dashboard", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    apiMock.getSessionLog.mockResolvedValue([entry({ message: "opened ok" })]);
    const root = await renderApp();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    expect(host!.querySelector(".project-explorer")).not.toBeNull();

    const logButton = findButton("Log");
    expect(logButton.disabled).toBe(false);
    await act(async () => {
      logButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    expect(host!.querySelector(".log-panel")).not.toBeNull();
    expect(host!.querySelector(".project-explorer")).not.toBeNull();
    expect(host!.textContent).toContain("opened ok");

    // Select a project view explicitly to leave the Log.
    await act(async () => {
      findButton(enMessages["workbench.overview"]).click();
    });
    expect(host!.querySelector(".log-panel")).toBeNull();

    root.unmount();
  });
});

describe("App — diagnostic navigation is idempotent (#23)", () => {
  for (const language of ["en", "de"] as const) {
    const messages = language === "de" ? deMessages : enMessages;
    for (const projectOpen of [false, true]) {
      for (const panel of ["monitor", "log"] as const) {
        it(`${language}: repeated ${panel} selection stays active with project ${projectOpen ? "open" : "closed"}`, async () => {
          vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
          saveUiLanguage(settingsStorage, language);
          if (projectOpen) apiMock.currentProject.mockResolvedValue(baseTree());
          const root = await renderApp();
          try {
            const topology = findButton(messages["workbench.topology"]);
            await act(async () => topology.click());
            const label = panel === "monitor" ? "toolbar.busMonitor" : "toolbar.log";
            const otherLabel = panel === "monitor" ? "toolbar.log" : "toolbar.busMonitor";
            const selector = panel === "monitor" ? ".bus-monitor-panel" : ".log-panel";
            const button = findButton(messages[label]);
            await act(async () => button.click());
            const mountedPanel = host!.querySelector(selector);
            expect(mountedPanel).not.toBeNull();
            const reads = apiMock.getSessionLog.mock.calls.length;
            const polls = apiMock.pollBusTelegrams.mock.calls.length;
            for (let i = 0; i < 3; i++) {
              await act(async () => button.click());
              expect(button.getAttribute("aria-current")).toBe("page");
              expect(topology.hasAttribute("aria-current")).toBe(false);
              expect(host!.querySelector(selector)).toBe(mountedPanel);
            }
            expect(apiMock.getSessionLog).toHaveBeenCalledTimes(reads);
            expect(apiMock.pollBusTelegrams).toHaveBeenCalledTimes(polls);
            const other = findButton(messages[otherLabel]);
            await act(async () => other.click());
            expect(other.getAttribute("aria-current")).toBe("page");
            expect(button.hasAttribute("aria-current")).toBe(false);
            await act(async () => topology.click());
            expect(topology.getAttribute("aria-current")).toBe("page");
            expect(other.hasAttribute("aria-current")).toBe(false);
            expect(host!.querySelector(".log-panel")).toBeNull();
            const hiddenMonitor = host!.querySelector(".bus-monitor-panel");
            expect(hiddenMonitor).not.toBeNull();
            expect(hiddenMonitor!.closest("[hidden]")).not.toBeNull();
          } finally {
            await act(async () => root.unmount());
          }
        });
      }
    }
  }
});

describe("App — catalog is a persistent centre workspace (ISSUE-07)", () => {
  it("keeps the chosen product and search while switching to Overview and back", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    apiMock.catalogItems.mockResolvedValue([{ id: "cat-1", manufacturerId: "M-1", name: "Actuator",
      number: null, visibleDescription: null, productRefId: "P-1", hardware2programRefId: "HP-1" }]);
    const root = await renderApp();
    await act(async () => findButton("Open project…").click());
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 250)); });

    const workspace = host!.querySelector<HTMLElement>(".workbench-center .catalog-workspace");
    expect(workspace).not.toBeNull();
    expect(workspace!.closest('[role="dialog"]')).toBeNull();
    const search = workspace!.querySelector<HTMLInputElement>('input[type="search"]')!;
    const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!;
    await act(async () => {
      setter.call(search, "Act");
      search.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => workspace!.querySelector<HTMLElement>(".search-result")!.click());
    expect(workspace!.querySelector<HTMLInputElement>(".catalog-create-row input")?.value).toBe("Actuator");

    await act(async () => findButton(enMessages["workbench.overview"]).click());
    expect(workspace!.hidden).toBe(true);
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    expect(workspace!.hidden).toBe(false);
    expect(workspace!.querySelector<HTMLInputElement>('input[type="search"]')?.value).toBe("Act");
    expect(workspace!.querySelector<HTMLInputElement>(".catalog-create-row input")?.value).toBe("Actuator");
    await act(async () => root.unmount());
  });

  it("forgets a previous project's catalog selection when another project loads", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    apiMock.catalogItems.mockResolvedValue([{ id: "cat-1", manufacturerId: "M-1", name: "Actuator",
      number: null, visibleDescription: null, productRefId: "P-1", hardware2programRefId: "HP-1" }]);
    const root = await renderApp();
    await act(async () => findButton("Open project…").click());
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 250)); });
    await act(async () => host!.querySelector<HTMLElement>(".catalog-workspace .search-result")!.click());
    expect(host!.querySelector(".catalog-create-row")).not.toBeNull();

    await act(async () => findButton("Open project…").click());
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    expect(host!.querySelector(".catalog-create-row")).toBeNull();
    expect(host!.querySelector<HTMLInputElement>('.catalog-workspace input[type="search"]')?.value).toBe("");
    await act(async () => root.unmount());
  });

  it("feeds the live installation list to the catalog and drops the choice with the project", async () => {
    const installation = (id: number, name: string) => ({ id, name, topology: [], buildings: [], unassigned: [],
      group_addresses: [], group_ranges: [] });
    const withInstallations = (ids: number[]): ProjectTree => ({ ...baseTree(), can_undo: true,
      installations: ids.map((id) => installation(id, `Site ${id}`)) });
    const selector = () => host!.querySelector<HTMLSelectElement>('.catalog-workspace select[aria-label="Installation"]');
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValueOnce(withInstallations([0, 1]));
    apiMock.catalogItems.mockResolvedValue([{ id: "cat-1", manufacturerId: "M-1", name: "Actuator",
      number: null, visibleDescription: null, productRefId: "P-1", hardware2programRefId: "HP-1" }]);
    const root = await renderApp();
    await act(async () => findButton("Open project…").click());
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 250)); });
    await act(async () => host!.querySelector<HTMLElement>(".catalog-workspace .search-result")!.click());
    expect(Array.from(selector()!.options).map((o) => o.value)).toEqual(["", "0", "1"]);
    await act(async () => {
      selector()!.value = "1";
      selector()!.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(selector()!.value).toBe("1");

    // Same project, live edit: the list grows, the choice stays (runtime proof of the callsite).
    apiMock.undo.mockResolvedValueOnce(withInstallations([0, 1, 2]));
    await act(async () => findButton("Undo").click());
    expect(Array.from(selector()!.options).map((o) => o.value)).toEqual(["", "0", "1", "2"]);
    expect(selector()!.value).toBe("1");

    // The chosen installation disappears: the choice is dropped.
    apiMock.undo.mockResolvedValueOnce(withInstallations([0, 2]));
    await act(async () => findButton("Undo").click());
    expect(selector()!.value).toBe("");

    // Another project: the whole browser, selection included, starts over.
    apiMock.importProject.mockResolvedValueOnce(withInstallations([0, 1]));
    await act(async () => findButton("Open project…").click());
    await act(async () => findButton(enMessages["workbench.catalog"]).click());
    expect(host!.querySelector(".catalog-create-row")).toBeNull();
    expect(selector()).toBeNull();
    await act(async () => root.unmount());
  });

  it("shows the catalogue immediately on narrow screens instead of below a full-height navigation", async () => {
    const originalWidth = window.innerWidth;
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 400 });
    try {
      const root = await renderApp();
      await act(async () => findButton(enMessages["workbench.catalog"]).click());
      expect(findButton(enMessages["workbench.navigation"]).getAttribute("aria-expanded")).toBe("false");
      expect(host!.querySelector<HTMLElement>(".catalog-workspace")?.hidden).toBe(false);
      await act(async () => root.unmount());
    } finally {
      Object.defineProperty(window, "innerWidth", { configurable: true, value: originalWidth });
    }
  });
});

// Stage 5 audit: the workbench shell moved the Log and Bus monitor
// buttons into the left `ResizablePane`, which the Navigation toggle can
// collapse — at which point the panels had no entry point at all, since
// neither had a command. These tests drive the palette with the pane
// collapsed, which is the state the toolbar-button tests above cannot
// reach.
describe("App — diagnostic panels survive a collapsed navigation pane", () => {
  function clickButton(button: HTMLButtonElement) {
    button.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  }

  function paletteOption(label: string): HTMLElement {
    const option = Array.from(host!.querySelectorAll<HTMLElement>("li[role=option]")).find(
      (li) => li.textContent === label,
    );
    if (!option) throw new Error(`palette option "${label}" not found`);
    return option;
  }

  async function collapseNavigationAndOpen(label: string) {
    await act(async () => clickButton(findButton("Navigation")));
    expect(host!.querySelector(".diagnostic-navigation")).toBeNull();
    await act(async () => clickButton(findButton("Commands… (Ctrl+Shift+P)")));
    await act(async () => {
      paletteOption(label).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
  }

  it("reaches the Log from the command palette", async () => {
    apiMock.getSessionLog.mockResolvedValue([entry({ message: "still reachable" })]);
    const root = await renderApp();
    await collapseNavigationAndOpen("Log");
    expect(host!.querySelector(".log-panel")).not.toBeNull();
    expect(host!.textContent).toContain("still reachable");
    root.unmount();
  });

  it("reaches the Bus monitor from the command palette", async () => {
    const root = await renderApp();
    await collapseNavigationAndOpen("Bus monitor");
    expect(host!.querySelector(".bus-monitor-panel")).not.toBeNull();
    root.unmount();
  });

  it("reaches Settings from the command palette", async () => {
    const root = await renderApp();
    await collapseNavigationAndOpen("Settings");
    expect(host!.querySelector(".workbench-center .settings-panel")).not.toBeNull();
    expect(host!.querySelector('[role="dialog"][aria-labelledby="settings-panel-title"]')).toBeNull();
    // ADR-0094 (L3): the real app wires the remembered legacy password in.
    expect(host!.querySelector(".settings-section-legacy-password")).not.toBeNull();
    expect(apiMock.legacyPasswordStatus).toHaveBeenCalled();
    root.unmount();
  });
});

describe("App — settings workspace", () => {
  // WP-47.3: the header gear button is gone; the left-nav Settings entry opens settings.
  function gear() { return host!.querySelector<HTMLButtonElement>(".settings-navigation button")!; }
  function settings() { return host!.querySelector<HTMLElement>(".workbench-center .settings-panel"); }

  for (const collapsed of [false, true]) it(`hides Properties temporarily and restores its ${collapsed ? "collapsed" : "open"} state`, async () => {
    apiMock.currentProject.mockResolvedValue(baseTree());
    const root = await renderApp();
    try {
      if (collapsed) await act(async () => findButton("Properties").click());
      await act(async () => gear().click());
      expect(settings()).not.toBeNull();
      expect(host!.querySelector(".workbench-pane-right")).toBeNull();
      expect(findButton("Properties").getAttribute("aria-expanded")).toBe(String(!collapsed));
      expect(findButton("Properties").disabled).toBe(true);
      expect(host!.querySelector('.workbench-navigation [aria-current="page"]')?.textContent).toBe("Settings");
      await act(async () => gear().click());
      expect(host!.querySelectorAll(".settings-panel")).toHaveLength(1);
      await act(async () => findButton("Back to previous view").click());
      expect(settings()).toBeNull();
      expect(host!.querySelector(".workbench-pane-right") !== null).toBe(!collapsed);
      expect(host!.querySelector(".dashboard")).not.toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("leaves settings when selecting a project device in the explorer", async () => {
    apiMock.currentProject.mockResolvedValue(treeWithDevice());
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    const root = await renderApp();
    try {
      await expandExplorer();
      await act(async () => gear().click());
      await act(async () => treeLabel("Device D").click());
      expect(settings()).toBeNull();
      expect(host!.querySelector(".device-workspace")).not.toBeNull();
      expect(host!.querySelector(".project-explorer .selected")?.textContent).toContain("Device D");
    } finally { await act(async () => root.unmount()); }
  });

  it("leaves settings through workspace, diagnostics and brand navigation without Escape dismissal", async () => {
    const root = await renderApp();
    try {
      for (const target of ["Overview", "Product catalog", "Log", "Bus monitor"]) {
        await act(async () => gear().click());
        expect(settings()).not.toBeNull();
        await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
        expect(settings()).not.toBeNull();
        await act(async () => findButton(target).click());
        expect(settings()).toBeNull();
      }
      await act(async () => gear().click());
      await act(async () => host!.querySelector<HTMLAnchorElement>(".workbench-brand")!.click());
      expect(settings()).toBeNull();
      expect(host!.querySelector(".welcome-workspace")?.closest("[hidden]")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — search reveal request", () => {
  // A tree click must remain a local navigation decision: only the external
  // search pick is allowed to reopen a branch the user has just collapsed.
  it("reveals a search selection but leaves an ordinary explorer selection without a new reveal", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/search.knxproj");
    apiMock.importProject.mockResolvedValue(treeWithDevice());
    apiMock.deviceDetail.mockResolvedValueOnce(deviceDetailFixture());
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    await expandExplorer();
    const unassignedToggle = () => host!.querySelector<HTMLButtonElement>(
      '.tree-toggle[aria-label="Unassigned"]',
    )!;
    await act(async () => unassignedToggle().click());
    expect(() => treeLabel("Device D")).toThrow('tree label "Device D" not found');

    // Selecting Project is an ordinary explorer selection and must not
    // countermand the manual collapse.
    await act(async () => treeLabel("Project").click());
    expect(() => treeLabel("Device D")).toThrow('tree label "Device D" not found');

    await act(async () => {
      window.dispatchEvent(new KeyboardEvent("keydown", {
        key: "k", ctrlKey: true, bubbles: true, cancelable: true,
      }));
    });
    const input = host!.querySelector<HTMLInputElement>(".search-panel input")!;
    const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!;
    await act(async () => {
      setter.call(input, "Device D");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    const result = Array.from(host!.querySelectorAll<HTMLElement>('[role="option"]'))
      .find((option) => option.textContent === "Device D")!;
    await act(async () => result.click());
    expect(treeLabel("Device D")).toBeTruthy();

    await act(async () => unassignedToggle().click());
    expect(() => treeLabel("Device D")).toThrow('tree label "Device D" not found');
    await act(async () => treeLabel("Project").click());
    expect(() => treeLabel("Device D")).toThrow('tree label "Device D" not found');

    // The request has completed at the selected row, so remounting the
    // navigator starts closed and cannot replay
    // the old scroll. (The row being present alone is not evidence here.)
    const previous = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "scrollIntoView");
    const scrollIntoView = vi.fn();
    Object.defineProperty(HTMLElement.prototype, "scrollIntoView", {
      configurable: true,
      value: scrollIntoView,
    });
    await act(async () => findButton("Navigation").click());
    expect(host!.querySelector(".project-explorer")).toBeNull();
    await act(async () => findButton("Navigation").click());
    expect(() => treeLabel("Device D")).toThrow('tree label "Device D" not found');
    expect(scrollIntoView).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    if (previous) Object.defineProperty(HTMLElement.prototype, "scrollIntoView", previous);
    else delete (HTMLElement.prototype as { scrollIntoView?: unknown }).scrollIntoView;
  });
});

// T33 Task 3: the Inspector's device-detail fetch forwards the active
// product language, exactly the way `ParameterPanel.test.tsx`'s "sends the
// active product language" tests already prove for the parameter panel's
// own fetch — and, since `selectEntity`/`handleTreeUpdate` are ordinary
// event handlers rather than an effect, a dedicated effect in `App.tsx`
// covers the "language changes while a device stays selected" case
// (`CatalogBrowser.test.tsx`'s "refetches ... when open" test drives that
// same scenario for its own fetch the same way).
describe("App — U13 device selection identity", () => {
  it("never exposes editors for a detail response whose ID differs from the selection", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(treeWithDevice());
    apiMock.deviceDetail.mockReset();
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), id: 99 });
    const root = await renderApp();
    try {
      await act(async () => findButton("Open project…").click());
      await expandExplorer();
      await act(async () => treeLabel("Device D").click());
      expect(host!.querySelector(".workbench-pane-right .inspector input")).toBeNull();
      expect(host!.querySelector(".device-workspace")).toBeNull();
    } finally {
      await act(async () => root.unmount());
    }
  });

  it.each(["pending", "failed"])("removes the previous device's editors while the next detail is %s", async (outcome) => {
    const tree = treeWithDevice();
    tree.installations[0].unassigned.push({ ...deviceNode(), id: 43, name: "Device B" });
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(tree);
    let resolve!: (detail: DeviceDetail) => void;
    let reject!: (error: Error) => void;
    apiMock.deviceDetail.mockReset();
    apiMock.deviceDetail.mockResolvedValueOnce(deviceDetailFixture())
      .mockImplementationOnce(() => new Promise<DeviceDetail>((yes, no) => { resolve = yes; reject = no; }));
    const root = await renderApp();
    try {
      await act(async () => findButton("Open project…").click());
      await expandExplorer();
      await act(async () => treeLabel("Device D").click());
      expect(host!.querySelector(".workbench-pane-right .inspector input")).not.toBeNull();
      expect(host!.querySelector(".device-workspace")).not.toBeNull();

      await act(async () => treeLabel("Device B").click());
      expect(apiMock.deviceDetail).toHaveBeenLastCalledWith(43, null);
      expect(host!.querySelector(".workbench-pane-right .inspector input")).toBeNull();
      expect(host!.querySelector(".device-workspace")).toBeNull();
      expect(apiMock.setDeviceDescription).not.toHaveBeenCalled();

      await act(async () => {
        if (outcome === "failed") reject(new Error("detail unavailable"));
        else resolve({ ...deviceDetailFixture(), id: 43, name: "Device B" });
      });
      const title = host!.querySelector(".workbench-pane-right .inspector h2");
      if (outcome === "failed") {
        expect(title).toBeNull();
        expect(host!.textContent).toContain("detail unavailable");
      } else {
        expect(title?.textContent).toBe("Device B");
      }
    } finally {
      await act(async () => root.unmount());
    }
  });
});

describe("App — U13 parameter snapshot invalidation", () => {
  it("refreshes parameters after Undo and Redo without changing the selected device", async () => {
    const snapshot = (revision: number, canRedo: boolean) => treeAt({ ...treeWithDevice(), can_undo: true, can_redo: canRedo }, revision);
    const parameters = (value: string) => ({
      programId: "PROG-1", tree: null, stale: [], diagnostics: [],
      sections: [{ scope: null, fields: [{ etsId: "P1", name: "Field A", text: null, kind: "Number",
        value, valueSource: "Stored", editable: true, min: "0", max: "10", enumOptions: [],
        displayOrder: null, access: null, writeEtsId: "P1" }] }],
    });
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(snapshot(1, false));
    apiMock.deviceDetail.mockReset();
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    apiMock.deviceParameters.mockReset();
    apiMock.deviceParameters.mockResolvedValueOnce(parameters("6"))
      .mockResolvedValueOnce(parameters("5")).mockResolvedValueOnce(parameters("6"));
    apiMock.undo.mockResolvedValue(snapshot(2, true));
    apiMock.redo.mockResolvedValue(snapshot(3, false));
    const root = await renderApp();
    try {
      await act(async () => findButton("Open project…").click());
      await expandExplorer();
      await act(async () => treeLabel("Device D").click());
      const value = () => host!.querySelector<HTMLInputElement>(".parameter-field input")?.value;
      expect(value()).toBe("6");
      await act(async () => findButton("Undo").click());
      expect(value()).toBe("5");
      await act(async () => findButton("Redo").click());
      expect(value()).toBe("6");
      expect(apiMock.deviceParameters).toHaveBeenCalledTimes(3);
      expect(apiMock.deviceParameters.mock.calls.every(([id]) => id === 42)).toBe(true);
    } finally {
      await act(async () => root.unmount());
    }
  });
});

describe("App — device-detail fetch carries the product language (T33)", () => {
  async function openProjectWithDevice() {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(treeWithDevice());
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    const root = await renderAppOnFreshServer();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    return root;
  }

  function deviceLabel(): HTMLElement {
    const label = Array.from(host!.querySelectorAll<HTMLElement>(".tree-label")).find(
      (el) => el.textContent === "Device D",
    );
    if (!label) throw new Error('tree-label "Device D" not found');
    return label;
  }

  it("passes no product language to deviceDetail when none is set", async () => {
    const root = await openProjectWithDevice();

    await expandExplorer();
    await act(async () => {
      deviceLabel().dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });
    // `productLanguage` is `null` (nothing in `localStorage`) — this pins
    // the value `App` hands to `api.deviceDetail` for that case; whether
    // `languageQuery(null)` then turns it into a bare URL with no
    // `?language=` is `api.ts`'s own concern, not this component's.
    expect(apiMock.deviceDetail).toHaveBeenLastCalledWith(42, null);

    root.unmount();
  });

  it("carries the stored language once a device is selected", async () => {
    setSetting(PRODUCT_LANGUAGE_STORAGE_KEY, "de-DE");
    const root = await openProjectWithDevice();

    await expandExplorer();
    await act(async () => {
      deviceLabel().dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });
    expect(apiMock.deviceDetail).toHaveBeenLastCalledWith(42, "de-DE");

    root.unmount();
  });

  it("refetches the selected device's detail when the language changes underneath it", async () => {
    // `App` has no UI of its own that changes `productLanguage` in this
    // test's reach (the real control lives in `SettingsPanel`, several
    // props away) — a sibling `Writer` reading/writing the same
    // `useProductLanguage()` store is the same trick
    // `CatalogBrowser.test.tsx`'s equivalent test uses to flip the setting
    // out from under an already-mounted consumer.
    function Writer() {
      const [, setLanguage] = useProductLanguage();
      return (
        <button type="button" onClick={() => setLanguage("fr-FR")}>
          set fr-FR
        </button>
      );
    }

    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(treeWithDevice());
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    await act(async () => {
      root.render(
        <>
          <App />
          <Writer />
        </>,
      );
    });

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    await expandExplorer();
    await act(async () => {
      deviceLabel().dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });
    expect(apiMock.deviceDetail).toHaveBeenLastCalledWith(42, null);

    const writerButton = Array.from(host!.querySelectorAll("button")).find(
      (b) => b.textContent === "set fr-FR",
    )!;
    await act(async () => {
      writerButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });

    // Same device id, new language — the selection never changed, only
    // the setting did, which is exactly the case `selectEntity` and
    // `handleTreeUpdate` don't cover on their own.
    expect(apiMock.deviceDetail).toHaveBeenLastCalledWith(42, "fr-FR");

    root.unmount();
  });

  // Fix round 1 regression test: two language changes in quick succession
  // race each other, not just the selection. The selection-identity guard
  // `selectEntity`/`handleTreeUpdate` already carry is always satisfied
  // here — the selection never moves across a language change — so on its
  // own it cannot tell the de-DE reply and the fr-FR reply apart. Only a
  // per-request generation counter (`deviceDetailRequestIdRef` in `App.tsx`)
  // can, and only by discarding whichever reply is no longer current
  // rather than whichever happens to have started first.
  it("keeps the newer language's detail even when the older language's response resolves later", async () => {
    function Writer() {
      const [, setLanguage] = useProductLanguage();
      return (
        <>
          <button type="button" onClick={() => setLanguage("de-DE")}>
            set de-DE
          </button>
          <button type="button" onClick={() => setLanguage("fr-FR")}>
            set fr-FR
          </button>
        </>
      );
    }

    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(treeWithDevice());
    // The initial selection's own fetch (language `null`) resolves right
    // away. The two language-change fetches that follow are held open by
    // the test — deliberately released out of request order below — so
    // one call queues to each of the two `mockImplementationOnce`s in the
    // order `App` is expected to issue them: de-DE first, fr-FR second.
    let resolveDe: ((detail: DeviceDetail) => void) | undefined;
    let resolveFr: ((detail: DeviceDetail) => void) | undefined;
    apiMock.deviceDetail
      .mockResolvedValueOnce(deviceDetailFixture())
      .mockImplementationOnce(
        () =>
          new Promise<DeviceDetail>((resolve) => {
            resolveDe = resolve;
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise<DeviceDetail>((resolve) => {
            resolveFr = resolve;
          }),
      );

    host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    await act(async () => {
      root.render(
        <>
          <App />
          <Writer />
        </>,
      );
    });

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    await expandExplorer();
    await act(async () => {
      deviceLabel().dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });

    const deButton = Array.from(host!.querySelectorAll("button")).find(
      (b) => b.textContent === "set de-DE",
    )!;
    const frButton = Array.from(host!.querySelectorAll("button")).find(
      (b) => b.textContent === "set fr-FR",
    )!;

    // Two rapid language changes: de-DE requested first, fr-FR second —
    // both requests are now in flight, with de-DE's `deviceDetailRequestIdRef`
    // generation the older of the two.
    await act(async () => {
      deButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      frButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.deviceDetail).toHaveBeenCalledTimes(3);
    expect(resolveDe).toBeDefined();
    expect(resolveFr).toBeDefined();

    // Resolve out of order: the OLDER request (de-DE) answers LAST.
    await act(async () => {
      resolveFr!({ ...deviceDetailFixture(), name: "Device D (fr-FR)" });
      await Promise.resolve();
    });
    await act(async () => {
      resolveDe!({ ...deviceDetailFixture(), name: "Device D (de-DE)" });
      await Promise.resolve();
    });

    // Without `deviceDetailRequestIdRef`, the de-DE reply — delivered last —
    // would silently overwrite the fr-FR detail already on screen, even
    // though `productLanguage` has been "fr-FR" the whole time.
    expect(host!.textContent).toContain("Device D (fr-FR)");
    expect(host!.textContent).not.toContain("Device D (de-DE)");

    root.unmount();
  });

  // Task 3 regression test: the counter above only closed the
  // language-vs-language gap — it was bumped by the language effect alone,
  // so a stale language reply could still land after, and overwrite, a
  // *later* edit-triggered refetch from `handleTreeUpdate` (Undo/Redo/any
  // command), since that site's selection-identity check is satisfied too
  // (the selection never moves for either kind of request). Sharing one
  // `deviceDetailRequestIdRef` across all three `api.deviceDetail` call
  // sites closes that gap as well.
  it("keeps an edit-triggered refetch issued after a language change, even when the older language reply resolves later", async () => {
    function Writer() {
      const [, setLanguage] = useProductLanguage();
      return (
        <button type="button" onClick={() => setLanguage("de-DE")}>
          set de-DE
        </button>
      );
    }

    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    // `can_undo: true` from the start keeps the toolbar's Undo button
    // enabled without needing a real command to flip it first.
    apiMock.importProject.mockResolvedValue({ ...treeWithDevice(), can_undo: true });
    apiMock.undo.mockResolvedValue({ ...treeWithDevice(), can_undo: true });

    // Call order: (1) the initial selection's own fetch, resolved right
    // away; (2) the language-change effect's fetch, held open; (3) Undo's
    // `handleTreeUpdate` refetch, issued after (2) while it is still
    // in flight, also held open.
    let resolveLang: ((detail: DeviceDetail) => void) | undefined;
    let resolveEdit: ((detail: DeviceDetail) => void) | undefined;
    apiMock.deviceDetail
      .mockResolvedValueOnce(deviceDetailFixture())
      .mockImplementationOnce(
        () =>
          new Promise<DeviceDetail>((resolve) => {
            resolveLang = resolve;
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise<DeviceDetail>((resolve) => {
            resolveEdit = resolve;
          }),
      );

    host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    await act(async () => {
      root.render(
        <>
          <App />
          <Writer />
        </>,
      );
    });

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    await expandExplorer();
    await act(async () => {
      deviceLabel().dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });

    const langButton = Array.from(host!.querySelectorAll("button")).find(
      (b) => b.textContent === "set de-DE",
    )!;
    await act(async () => {
      langButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.deviceDetail).toHaveBeenCalledTimes(2);
    expect(resolveLang).toBeDefined();

    // The edit-triggered refetch, issued after the still-in-flight
    // language request.
    await act(async () => {
      findButton("Undo").dispatchEvent(new MouseEvent("click", { bubbles: true }));
      await Promise.resolve();
    });
    expect(apiMock.deviceDetail).toHaveBeenCalledTimes(3);
    expect(resolveEdit).toBeDefined();

    // Resolve out of order: the NEWER request (the edit refetch) answers
    // first, the OLDER request (the language change) answers last.
    await act(async () => {
      resolveEdit!({ ...deviceDetailFixture(), name: "Device D (edit)" });
      await Promise.resolve();
    });
    await act(async () => {
      resolveLang!({ ...deviceDetailFixture(), name: "Device D (de-DE)" });
      await Promise.resolve();
    });

    // Without a request id shared across all three call sites, the stale
    // de-DE reply would silently overwrite the newer edit result, since
    // `handleTreeUpdate`'s selection-identity check alone is satisfied
    // here too.
    expect(host!.textContent).toContain("Device D (edit)");
    expect(host!.textContent).not.toContain("Device D (de-DE)");

    root.unmount();
  });
});

// T25 task 3: before this change, `useUiLanguage()`'s `document
// .documentElement.lang`-setting effect only ran once `SettingsPanel`
// mounted, since it was the sole caller of the hook — leaving
// `index.html`'s static `lang="en"` in place for a whole session that
// never opens Settings. `App` now calls `useTranslate()` (which calls
// `useUiLanguage()` internally) for its own toolbar labels, unconditional
// on every render, closing that gap.
describe("App — <html lang> reflects the UI language without opening Settings", () => {
  it("sets lang=\"en\" on a fresh mount, before Settings is ever opened", async () => {
    const root = await renderApp();

    expect(document.documentElement.getAttribute("lang")).toBe("en");
    expect(host!.querySelector(".settings-panel")).toBeNull();

    root.unmount();
  });
});

it("leaves native text undo to the focused input", async () => {
  host = document.createElement("div"); document.body.append(host); const root = createRoot(host);
  await act(async () => root.render(<App />));
  const input = document.createElement("input"); host.append(input); input.focus();
  const event = new KeyboardEvent("keydown", { key: "z", ctrlKey: true, bubbles: true, cancelable: true });
  await act(async () => input.dispatchEvent(event));
  expect(event.defaultPrevented).toBe(false);
  expect(apiMock.undo).not.toHaveBeenCalled();
  await act(async () => root.unmount());
});

// Stage 4, items 4 and 5: the File menu and everything inside it — export,
// CSV, documentation, compare — reachable and operable by keyboard alone.
// `<summary>` is keyboard-activated by Enter/Space, which the platform
// delivers as a click on the focused summary, so that is what these tests
// dispatch.
describe("App — the File menu by keyboard alone", () => {
  it("groups file actions and folds navigation blocks independently", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    const root = await renderApp();
    await act(async () => findButton("Open project…").click());
    // UI-03: frequent project actions stay on the first level, the other three groups are submenus.
    expect([...host!.querySelectorAll(".file-menu-content > button:not(.file-submenu-trigger)")].map(node => node.textContent))
      .toEqual(["New project…", "Open project…", "Open (.knxdb)…", "Save As…"]);
    expect([...host!.querySelectorAll(".file-submenu-trigger > span:first-child")].map(node => node.textContent))
      .toEqual(["Import & export", "History & comparison", "Help & diagnostics"]);
    const sections = [...host!.querySelectorAll<HTMLElement>(".navigation-section")];
    // Workspaces, project explorer, pending programming (issue #42), diagnostics.
    expect(sections).toHaveLength(4);
    expect(sections.map(section => section.querySelector("button")!.getAttribute("aria-expanded"))).toEqual(["false", "false", "false", "false"]);
    await act(async () => sections.forEach(section => section.querySelector<HTMLButtonElement>(".navigation-section-toggle")!.click()));
    const explorer = host!.querySelector(".project-explorer")!;
    expect(explorer).not.toBeNull();
    await act(async () => sections[1].querySelector<HTMLButtonElement>(".navigation-section-toggle")!.click());
    expect(explorer.closest("[hidden]")).not.toBeNull();
    expect(sections[0].querySelector("[hidden]")).toBeNull();
    expect(sections[2].querySelector("[hidden]")).toBeNull();
    expect(sections[3].querySelector("[hidden]")).toBeNull();
    await act(async () => sections[1].querySelector<HTMLButtonElement>(".navigation-section-toggle")!.click());
    expect(host!.querySelector(".project-explorer")).toBe(explorer);
    await act(async () => root.unmount());
  });
  async function openFileMenu() {
    const summary = host!.querySelector<HTMLElement>(".file-menu summary")!;
    summary.focus();
    expect(document.activeElement).toBe(summary);
    await act(async () => summary.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    return summary;
  }

  it("opens from the keyboard, declares every file entry as a menuitem with one tab stop per level, and Escape returns focus", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    const summary = await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    expect(menu.hasAttribute("open")).toBe(true);

    // UI-03: the menu is a first level plus three submenus, each a `role="menu"` whose declared
    // entries are `menuitem`s. The File control is a menu button; each level has one tab stop.
    expect(summary.getAttribute("aria-haspopup")).toBe("menu");
    expect(summary.getAttribute("aria-expanded")).toBe("true");
    const declared = (level: Element) => [...level.querySelectorAll<HTMLButtonElement>("[data-file-menu-item]")]
      .filter((b) => b.closest('[role="menu"]') === level);
    const levels = () => [...menu.querySelectorAll<HTMLElement>('[role="menu"]')].map((level) =>
      declared(level).map((b) => b.textContent));
    expect(levels()).toEqual([
      ["New project…", "Open project…", "Open (.knxdb)…", "Save As…", "Import & export›", "History & comparison›", "Help & diagnostics›"],
      [
        "Export project…",
        "Import selected lines/devices…",
        "Export group addresses (CSV)…",
        "Import group addresses (CSV)…",
        "Monitoring export…",
        "Export documentation…",
      ],
      ["Project history", "Fill missing names…", "Compare with…"],
      [
        // DIAG-03: the one report entry; the device support report became a shortcut into it.
        "Report problem…",
        "Analyze support gaps…",
        "Read device identity…",
        "Export diagnostic data",
        // ADR-0084: the first-run guide, reopened on request.
        "Show introduction…",
        // ADR-0089: present while achievements are switched on (the default).
        "Achievements…",
        // T28/F5. No "Quit" after it: `isTauri()` is mocked `false` here,
        // and a browser tab cannot close itself.
        "About KNXBench…",
      ],
    ]);
    for (const trigger of menu.querySelectorAll<HTMLButtonElement>(".file-submenu-trigger")) {
      await act(async () => trigger.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 0 })));
      expect(trigger.getAttribute("aria-expanded")).toBe("true");
    }
    for (const level of menu.querySelectorAll<HTMLElement>('[role="menu"]')) {
      expect(declared(level).filter((b) => b.tabIndex === 0), "one tab stop per level").toHaveLength(1);
      expect(declared(level).every((b) => b.getAttribute("role") === "menuitem")).toBe(true);
    }
    // Removing descriptions through CSV is offered only in the group-address view.
    expect(menu.querySelector(".csv-import-option")).toBeNull();
    const entries = [...menu.querySelectorAll<HTMLButtonElement>("[data-file-menu-item]")];
    // This minimal offline tree has neither an installation nor live snapshot identity:
    // monitoring export must refuse it. Other entries retain their existing availability.
    expect(entries.filter((b) => b.disabled).map((b) => b.textContent)).toEqual(["Monitoring export…"]);

    await act(async () => {
      entries[0].dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(menu.hasAttribute("open")).toBe(false);
    expect(document.activeElement).toBe(summary);

    await act(async () => root.unmount());
  });

  // Decided rule (owner, 23 November 2026, WP-49 question 8): a first-level Escape closes the File
  // menu, is prevented and stopped, and focus returns to the File control: one Escape closes exactly
  // one level, so no window-level Escape handler (the multi-selection clear) sees it.
  it("stops a first-level File menu Escape before it reaches window listeners (owner decision, question 8)", async () => {
    const root = await renderApp();
    const summary = await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    const seen: KeyboardEvent[] = [];
    const listener = (e: KeyboardEvent) => seen.push(e);
    window.addEventListener("keydown", listener);
    const escape = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    try {
      await act(async () => {
        menu.querySelector<HTMLElement>("[data-file-menu-item]")!.dispatchEvent(escape);
      });
    } finally {
      window.removeEventListener("keydown", listener);
    }
    expect(seen).toEqual([]);
    expect(escape.defaultPrevented).toBe(true);
    expect(menu.hasAttribute("open")).toBe(false);
    expect(document.activeElement).toBe(summary);
    await act(async () => root.unmount());
  });

  // The Escape guard is narrow: every other key from an open File menu still reaches window listeners.
  it("lets non-Escape keys from an open File menu reach window listeners", async () => {
    const root = await renderApp();
    await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    const item = menu.querySelector<HTMLElement>("[data-file-menu-item]")!;
    const seen: string[] = [];
    const listener = (e: KeyboardEvent) => seen.push(e.key);
    window.addEventListener("keydown", listener);
    try {
      await act(async () => {
        item.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true, cancelable: true }));
        item.dispatchEvent(new KeyboardEvent("keydown", { key: "a", bubbles: true, cancelable: true }));
      });
    } finally {
      window.removeEventListener("keydown", listener);
    }
    expect(seen).toEqual(["k", "a"]);
    await act(async () => root.unmount());
  });

  // Positive control for the test below: the same Escape, sent where no menu stops it, does clear
  // the multi-selection through the real `multiSelection.ts` window handler.
  it.each([
    { name: "survives a File menu Escape", target: "menu", survives: true },
    { name: "is cleared by an Escape that no menu stops (positive control)", target: "window", survives: false },
  ] as const)("a device multi-selection $name", async ({ target, survives }) => {
    const original = treeWithDragTargets();
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue(original);
    const root = await renderApp();
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
    await act(async () => findButton("Devices").click());
    await act(async () => host!.querySelector<HTMLInputElement>(".devices-table tbody input")!.click());
    expect(host!.querySelector(".bulk-action-toolbar"), "the selection exists before Escape").not.toBeNull();
    await openFileMenu();
    const entry = host!.querySelector<HTMLElement>(".file-menu [data-file-menu-item]")!;
    const source: EventTarget = target === "menu" ? entry : window;
    await act(async () => { source.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); });
    expect(host!.querySelector(".bulk-action-toolbar") !== null).toBe(survives);
    await act(async () => root.unmount());
  });

  // Decided rule (owner, 23 November 2026, WP-49 question 7): the first-level menu is named by the
  // File control and the control announces the menu it controls, as the submenus already do.
  it("names the first-level File menu by the File control and links the control to it (owner decision, question 7)", async () => {
    const root = await renderApp();
    const summary = await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu-content")!;
    expect(menu.id).not.toBe("");
    expect(summary.getAttribute("aria-controls")).toBe(menu.id);
    expect(menu.getAttribute("aria-labelledby")).toBe(summary.id);
    expect(summary.id).not.toBe("");
    expect(document.getElementById(summary.id)).toBe(summary);
    expect(summary.textContent?.trim()).toMatch(/^File/);
    await act(async () => root.unmount());
  });

  it("renders every File menu entry as a type=button button", async () => {
    const root = await renderApp();
    await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    const entries = [...menu.querySelectorAll<HTMLElement>("[data-file-menu-item]")];
    expect(entries.length).toBeGreaterThan(10);
    expect(entries.filter((b) => b.getAttribute("type") !== "button").map((b) => b.textContent)).toEqual([]);
    await act(async () => root.unmount());
  });

  // ADR-0089: "off means off" — no menu entry while achievements are switched off.
  it("leaves the achievements entry out of the File menu while achievements are switched off", async () => {
    settingsStorage.setItem("achievementsEnabled", "false");
    const root = await renderApp();
    await openFileMenu();
    const entries = [...host!.querySelectorAll<HTMLButtonElement>(".file-menu-content button")].map((b) => b.textContent);
    expect(entries).toContain("Show introduction…");
    expect(entries).not.toContain("Achievements…");
    await act(async () => root.unmount());
  });

  // UI03-FOCUS-02: the activated entry hides with the menu; focus must already rest on the visible
  // File control when the action's dialog mounts, so every dialog restores focus to it.
  it("hands focus back to the File control when a dialog opened from the menu closes", async () => {
    const root = await renderApp();
    const summary = await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    const help = menu.querySelector<HTMLButtonElement>('[data-file-submenu-trigger="help"]')!;
    await act(async () => help.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 0 })));
    const about = findButton("About KNXBench…");
    about.focus();
    await act(async () => about.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(menu.hasAttribute("open")).toBe(false);
    const dialog = host!.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog).not.toBeNull();
    await act(async () => dialog.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
    expect(host!.querySelector('[role="dialog"]')).toBeNull();
    expect(document.activeElement).toBe(summary);
    await act(async () => root.unmount());
  });

  it("opens the comparison from History in a dialog; Escape closes it and focus returns to File", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    apiMock.diffProject.mockResolvedValue({ infoChanges: [], installations: [] });
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    const summary = await openFileMenu();
    const menu = host!.querySelector<HTMLElement>(".file-menu")!;
    const history = menu.querySelector<HTMLButtonElement>('[data-file-submenu-trigger="history"]')!;
    await act(async () => history.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 0 })));
    await act(async () => findButton("Compare with…").dispatchEvent(new MouseEvent("click", { bubbles: true })));

    // The menu closed like on every other entry; the result is a dialog outside it.
    expect(menu.hasAttribute("open")).toBe(false);
    const dialog = document.body.querySelector<HTMLElement>('[role="dialog"].project-diff-panel')!;
    expect(dialog.textContent).toContain("No differences found.");
    expect(menu.contains(dialog)).toBe(false);
    expect(menu.querySelector("input, [role=group], .project-diff-panel")).toBeNull();

    await act(async () => {
      dialog.querySelector("button")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(document.body.querySelector(".project-diff-panel")).toBeNull();
    expect(menu.hasAttribute("open")).toBe(false);
    expect(document.activeElement).toBe(summary);

    await act(async () => root.unmount());
  });
});

describe("App — browser project export", () => {
  it("labels the local export differently from Save As in both languages", () => {
    expect(enMessages["toolbar.exportProject"]).toBe("Export project…");
    expect(deMessages["toolbar.exportProject"]).toBe("Projekt exportieren…");
    expect(enMessages["toolbar.exportProject"]).not.toBe(enMessages["toolbar.saveAs"]);
    expect(deMessages["toolbar.exportProject"]).not.toBe(deMessages["toolbar.saveAs"]);
  });

  it("requires privacy review before the current-bound native navigation", async () => {
    let anchor: HTMLAnchorElement | undefined;
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
      anchor = this;
    });
    const root = await renderApp();
    const exportButton = findButton("Export project…");

    expect(exportButton.disabled).toBe(true);

    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue({...baseTree(),server_incarnation:"fictional-export-server",project_incarnation:1,snapshot_revision:2});
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(exportButton.disabled).toBe(false);

    await act(async () => {
      exportButton.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(click).not.toHaveBeenCalled();
    expect(host!.querySelector('[role="dialog"]')).not.toBeNull();
    expect(host!.textContent).toContain("not anonymized");
    await act(async () => findButton("Download native project").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(anchor?.pathname).toBe("/api/project/download");
    expect(new URL(anchor!.href).searchParams.get("serverIncarnation")).toBe("fictional-export-server");
    expect(new URL(anchor!.href).searchParams.get("snapshotRevision")).toBe("2");
    expect(anchor?.download).toBe("project.knxdb");

    click.mockRestore();
    await act(async () => root.unmount());
  });

  it("omits the browser export command inside the Tauri shell", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await renderApp();

    expect(host!.textContent).not.toContain("Export project…");

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });
});

// The gap this closes: `POST /api/project/new` has worked since
// 2026-09-08, and until now the UI had no caller for it at all — both
// welcome-screen buttons required the user to already own a file. These
// tests pin the third one, which is the only route to a project for
// someone whose first act is installing a device from the product
// catalogue.
describe("App — starting a project from scratch", () => {
  it("explains the three distinct empty-workspace routes as accessible cards", async () => {
    const root = await renderApp();

    const actions = [...host!.querySelectorAll<HTMLButtonElement>(".welcome-actions button")];
    expect(actions.map((button) => document.getElementById(button.getAttribute("aria-labelledby")!)?.textContent)).toEqual([
      "New project…",
      "Open KNXBench project",
      "Import ETS project",
    ]);
    expect(actions.map((button) => document.getElementById(button.getAttribute("aria-describedby")!)?.textContent)).toEqual([
      "Start an empty project and build its structure here.",
      "Continue a saved KNXBench .knxdb project.",
      "Read an ETS .knxproj archive. Save your work as .knxdb later.",
    ]);
    expect(actions.every((button) => button.getAttribute("type") === "button")).toBe(true);
    expect(actions[0].classList.contains("primary-action")).toBe(true);
    expect(host!.querySelector(".welcome-workspace h1")?.id).toBe("welcome-title");
    // At narrow widths the center stacks before the explorer. DOM order
    // must match that visual order so Tab reaches the cards before the
    // navigation buttons that are below them, not the other way around.
    expect(host!.querySelector(".workbench")?.classList.contains("workbench--welcome")).toBe(true);
    expect(host!.querySelector(".workbench-body")?.firstElementChild?.classList.contains("workbench-center")).toBe(true);

    // The card itself, not the File menu, must keep the native and ETS
    // file routes separate. Cancel the picker so the welcome stays open.
    filePickerMock.pickOpenPath.mockResolvedValue(null);
    await act(async () => actions[1].click());
    await act(async () => actions[2].click());
    expect(filePickerMock.pickOpenPath.mock.calls.map(([filters]) => filters[0].extensions)).toEqual([
      ["knxdb"],
      ["knxproj"],
    ]);

    await act(async () => root.unmount());
  });

  it("translates the welcome route names and their format explanations", async () => {
    saveUiLanguage(settingsStorage, "de");
    resetUiLanguageForTests();
    const root = await renderApp();
    const actions = [...host!.querySelectorAll<HTMLButtonElement>(".welcome-actions button")];

    expect(actions.map((button) => document.getElementById(button.getAttribute("aria-labelledby")!)?.textContent)).toEqual([
      "Neues Projekt…",
      "KNXBench-Projekt öffnen",
      "ETS-Projekt importieren",
    ]);
    expect(actions.map((button) => document.getElementById(button.getAttribute("aria-describedby")!)?.textContent)).toEqual([
      "Ein leeres Projekt anlegen und seine Struktur hier aufbauen.",
      "Ein gespeichertes KNXBench-Projekt (.knxdb) weiterbearbeiten.",
      "Ein ETS-Archiv (.knxproj) einlesen. Änderungen später als .knxdb speichern.",
    ]);

    await act(async () => root.unmount());
  });

  it("opens the creation dialog from the welcome screen and swaps in the workbench once it returns a tree", async () => {
    apiMock.newProject.mockResolvedValue(baseTree());
    const root = await renderApp();

    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector('[role="dialog"]')).not.toBeNull();
    // Opening the dialog alone asks the server for nothing.
    expect(apiMock.newProject).not.toHaveBeenCalled();

    await act(async () => {
      host!.querySelector("form")!.dispatchEvent(
        new Event("submit", { bubbles: true, cancelable: true }),
      );
    });

    expect(apiMock.newProject).toHaveBeenCalledTimes(1);
    expect(apiMock.newProject.mock.calls[0][0].discardChanges).toBe(false);
    // The welcome screen is gone behind the wizard's "created" page
    // (ADR-0093), which closes on Done.
    expect(host!.querySelector(".welcome-workspace")).toBeNull();
    expect(host!.querySelector(".workbench")?.classList.contains("workbench--welcome")).toBe(false);
    expect(host!.querySelector('[role="dialog"]')?.textContent).toContain("Project created");
    await act(async () => {
      findButton("Done").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector('[role="dialog"]')).toBeNull();

    await act(async () => root.unmount());
  });

  it("opens the add-device wizard from the project wizard's Add devices now", async () => {
    apiMock.newProject.mockResolvedValue(baseTree());
    const root = await renderApp();
    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      host!.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    });
    await act(async () => {
      findButton("Add devices now").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    const dialogs = Array.from(host!.querySelectorAll('[role="dialog"]'));
    expect(dialogs).toHaveLength(1);
    expect(dialogs[0].querySelector("#device-wizard-title")?.textContent).toBe("Add device");

    await act(async () => root.unmount());
  });

  it("leaves a fresh project with no file behind it, so Save has to ask where", async () => {
    apiMock.importProject.mockResolvedValue(baseTree());
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    filePickerMock.pickSavePath.mockResolvedValue(null);
    apiMock.newProject.mockResolvedValue(baseTree());
    const root = await renderApp();

    // Open something first, so a `store_path` could plausibly be lingering
    // — an ETS import does not set one, which is why the new project has
    // to clear the flag rather than merely not set it.
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      host!.querySelector("form")!.dispatchEvent(
        new Event("submit", { bubbles: true, cancelable: true }),
      );
    });

    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // Save As, not a silent overwrite of whatever was open before. The
    // mock has no `saveProject` at all, so the plain-save path would have
    // thrown before ever reaching the picker.
    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
  });

  it("reaches the same dialog from the command palette with no project open", async () => {
    const root = await renderApp();

    await act(async () => {
      findButton("Commands… (Ctrl+Shift+P)").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(host!.querySelector('[role="dialog"]')).not.toBeNull();
    expect(host!.querySelector("input[aria-label=\"Project name\"]")).not.toBeNull();

    await act(async () => root.unmount());
  });
});

// T37 / ADR-0023. The banner itself is covered in
// `LoadProgressBanner.test.tsx`; what belongs here is the wiring: one load
// at a time, feedback for its whole duration, and a failure that leaves
// both the banner and whatever was already open in place.
describe("App — project load progress", () => {
  it("shows the banner for the whole load and refuses a second one while it runs", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    let finish: (tree: ProjectTree) => void = () => {};
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((resolve) => { finish = resolve; }));
    apiMock.loadProgress.mockResolvedValue({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "parseTopology",
      completed: null, total: null, status: "running", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    const root = await renderApp();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(host!.querySelector(".load-progress")).not.toBeNull();
    expect(host!.textContent).toContain("villa.knxproj");
    expect(host!.textContent).toContain("Parsing the topology");
    expect(findButton("Open project…").disabled).toBe(true);
    expect(findButton("Open (.knxdb)…").disabled).toBe(true);

    // A second click while the first load is still running must not reach
    // the server at all — the `409` is the backstop, not the mechanism.
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.importProject).toHaveBeenCalledTimes(1);

    await act(async () => {
      finish(baseTree());
    });
    expect(host!.querySelector(".load-progress")).toBeNull();
    const toasts = host!.querySelectorAll<HTMLElement>(".toast--fun[role=\"status\"]");
    expect(toasts).toHaveLength(1);
    expect(toasts[0].querySelector(".toast-body")?.textContent).toBe("Loaded villa.knxproj.");

    await act(async () => root.unmount());
  });

  // F14: the native `.knxdb` button binds to `openNativeProject`, which
  // must call `api.openProject` — a mutation swapping it for
  // `api.importProject` (the ETS-import path `pickProject` uses) passed
  // every other gate, because nothing here ever clicked this button.
  it("opens a .knxdb file through api.openProject and announces it in the active locale", async () => {
    setSetting("uiLanguage", "de");
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxdb");
    apiMock.openProject.mockResolvedValue(baseTree());
    const root = await renderApp();

    await act(async () => {
      findButton("Öffnen (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(apiMock.openProject).toHaveBeenCalledTimes(1);
    expect(apiMock.importProject).not.toHaveBeenCalled();
    const toasts = host!.querySelectorAll<HTMLElement>(".toast--fun[role=\"status\"]");
    expect(toasts).toHaveLength(1);
    expect(toasts[0].querySelector(".toast-body")?.textContent).toBe("villa.knxdb wurde geladen.");

    await act(async () => root.unmount());
  });

  it("keeps the banner after a failure, naming the phase the load died in", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    apiMock.importProject.mockRejectedValue(new Error("invalid Zip archive"));
    apiMock.loadProgress.mockResolvedValue({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "openContainer",
      completed: null, total: null, status: "failed", error: "invalid Zip archive",
      clientToken: OWN_CLIENT_TOKEN,
    });
    const root = await renderApp();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    const banner = host!.querySelector(".load-progress")!;
    expect(banner.getAttribute("data-failed")).toBe("true");
    expect(banner.textContent).toContain("Could not load villa.knxproj");
    expect(banner.textContent).toContain("Opening the archive");
    // And the load is over: the buttons are usable again.
    expect(findButton("Open project…").disabled).toBe(false);

    await act(async () => root.unmount());
  });
});

// T37 fix round 1, finding F1. Every one of these four failures used to
// leave a banner claiming a load was still running — three of them showing
// a *different* operation's phase under our file name. The rule they all
// pin: when a load is over, the banner says so, whatever the server's
// snapshot happens to be. A moving bar for nothing is the exact defect
// this feature exists to avoid.
describe("App — a failed load never renders a running banner", () => {
  // The banner is a failure, not a fiction: no progressbar at all, so no
  // indeterminate shuttle, and no phase borrowed from another operation.
  function expectFailedBanner(foreignPhrases: string[]) {
    const banner = host!.querySelector(".load-progress")!;
    expect(banner, "the banner must stay up to report the failure").not.toBeNull();
    expect(banner.getAttribute("data-failed")).toBe("true");
    expect(banner.querySelector('[role="progressbar"]')).toBeNull();
    expect(banner.querySelector('[data-indeterminate="true"]')).toBeNull();
    expect(host!.querySelector('.toast--fun[role="status"]')).toBeNull();
    expect(banner.textContent).toContain("Could not load villa.knxproj");
    for (const phrase of foreignPhrases) {
      expect(banner.textContent, `banner must not borrow "${phrase}"`).not.toContain(phrase);
    }
  }

  async function clickOpen() {
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
  }

  it("probe A: a pre-flight rejection does not inherit the previous operation's phase", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    // The server refused before it began an operation, so the newest
    // snapshot is still the *previous*, finished load — a native open of
    // a different file, sitting on its final phase.
    apiMock.loadProgress.mockResolvedValue({
      operationId: 3, kind: "open", source: "older.knxdb", phase: "buildProjectTree",
      completed: null, total: null, status: "succeeded", error: null,
      clientToken: "99999999-9999-9999-9999-999999999999",
    });
    apiMock.importProject.mockRejectedValue(new Error("path is outside the data directory"));
    const root = await renderAppOnFreshServer();

    await clickOpen();

    expectFailedBanner(["Building the project tree", "older.knxdb"]);
    expect(host!.querySelector(".load-progress")!.textContent).toContain("path is outside the data directory");
    expect(apiMock.currentProject).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("probe B: an unreachable server leaves a failure, not a permanent 'Starting…'", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    // Nothing answers: not the poll, not the snapshot fetched after the
    // POST died.
    apiMock.loadProgress.mockRejectedValue(new Error("Failed to fetch"));
    apiMock.importProject.mockRejectedValue(new Error("Failed to fetch"));
    const root = await renderApp();

    await clickOpen();

    expectFailedBanner([]);
    expect(host!.querySelector(".load-progress")!.textContent).toContain("Failed to fetch");
    await act(async () => root.unmount());
  });

  it("probe C: a 409 shows our failure, never the holder's operation", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    // Another client holds the slot: its operation is genuinely running,
    // and it is genuinely not ours — it carries a token this load never
    // generated.
    apiMock.loadProgress.mockResolvedValue({
      operationId: 7, kind: "open", source: "someone-elses.knxdb", phase: "loadStoredProject",
      completed: null, total: null, status: "running", error: null,
      clientToken: "77777777-7777-7777-7777-777777777777",
    });
    apiMock.importProject.mockRejectedValue(new Error("a project load is already running (operation 7)"));
    const root = await renderApp();

    await clickOpen();

    expectFailedBanner(["Reading the stored project", "someone-elses.knxdb"]);
    expect(host!.querySelector(".load-progress")!.textContent).toContain("already running");
    await act(async () => root.unmount());
  });

  it("recovers an owned successful load whose response was lost (§96)", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    apiMock.loadProgress.mockResolvedValueOnce({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "parseTopology",
      completed: null, total: null, status: "running", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    // The operation finished on the server; only its answer was lost.
    apiMock.loadProgress.mockResolvedValue({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "buildProjectTree",
      completed: null, total: null, status: "succeeded", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), has_store_path: false });
    let fail: (error: Error) => void = () => {};
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
    const root = await renderAppOnFreshServer();

    await clickOpen();
    // The poll has adopted operation 1 by now and the banner is running.
    expect(host!.querySelector(".load-progress")!.getAttribute("data-failed")).toBeNull();
    await act(async () => {
      fail(new Error("connection closed"));
    });

    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    expect(host!.querySelector(".load-progress")).toBeNull();
    expect(host!.querySelector('[role="alert"]')).toBeNull();
    const toasts = host!.querySelectorAll<HTMLElement>(".toast--fun[role=\"status\"]");
    expect(toasts).toHaveLength(1);
    expect(toasts[0].querySelector(".toast-body")?.textContent).toBe("Recovered the current project.");
    await act(async () => root.unmount());
  });

  it("recovers an owned successful native open with its stored path intact (§96)", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxdb");
    apiMock.loadProgress.mockResolvedValue({
      operationId: 2, kind: "open", source: "villa.knxdb", phase: "buildProjectTree",
      completed: null, total: null, status: "succeeded", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    apiMock.currentProject.mockResolvedValue({ ...treeWithDevice(), has_store_path: true });
    apiMock.openProject.mockRejectedValueOnce(new Error("connection closed"));
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    // Once to recover the lost open response, then once more to consume the
    // authoritative clean tree established by Save.
    expect(apiMock.currentProject).toHaveBeenCalledTimes(2);
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(filePickerMock.pickSavePath).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it.each([true, false])("recovery uses current save metadata when another project replaces the owned load (saved=%s)", async (saved) => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/old.knxproj");
    apiMock.loadProgress.mockResolvedValue({
      operationId: 3, kind: saved ? "import" : "open", source: "old.knxproj",
      phase: "buildProjectTree", completed: null, total: null,
      status: "succeeded", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    let recover!: (value: unknown) => void;
    apiMock.currentProject.mockReturnValue(new Promise((resolve) => { recover = resolve; }));
    apiMock.importProject.mockRejectedValue(new Error("connection closed"));
    filePickerMock.pickSavePath.mockResolvedValue(null);
    const root = await renderApp();
    await clickOpen();
    // The GET completes after another client has replaced the project. Its
    // save state is deliberately opposite to the completed operation's kind.
    await act(async () => { recover({ ...treeWithDevice(), has_store_path: saved }); });
    expect(host!.querySelector(".load-progress")).toBeNull();
    const status = host!.querySelector('.toast--fun[role="status"]');
    expect(status?.textContent).toContain("Recovered the current project.");
    expect(status?.textContent).not.toContain("old.knxproj");
    await act(async () => { findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true })); });
    expect(apiMock.saveProject).toHaveBeenCalledTimes(saved ? 1 : 0);
    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(saved ? 0 : 1);
    await act(async () => root.unmount());
  });

  it("does not recover a succeeded snapshot with an empty ownership token", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    apiMock.loadProgress.mockResolvedValue({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "buildProjectTree",
      completed: null, total: null, status: "succeeded", error: null, clientToken: null,
    });
    apiMock.importProject.mockRejectedValue(new Error("connection closed"));
    const root = await renderAppOnFreshServer();

    await clickOpen();

    expectFailedBanner([]);
    expect(apiMock.currentProject).not.toHaveBeenCalled();
    expect(host!.querySelector('[role="alert"]')?.textContent).toContain("connection closed");
    await act(async () => root.unmount());
  });

  it("keeps the recovery GET failure when an owned successful load cannot be retrieved", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    apiMock.loadProgress.mockResolvedValue({
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "buildProjectTree",
      completed: null, total: null, status: "succeeded", error: null, clientToken: OWN_CLIENT_TOKEN,
    });
    apiMock.currentProject.mockRejectedValue(new Error("current project unavailable"));
    apiMock.importProject.mockRejectedValue(new Error("connection closed"));
    const root = await renderAppOnFreshServer();

    await clickOpen();

    expectFailedBanner([]);
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    expect(host!.querySelector('[role="alert"]')?.textContent).toContain("current project unavailable");
    expect(host!.querySelector(".load-progress")?.textContent).toContain("current project unavailable");
    await act(async () => root.unmount());
  });

  // Fix round 2, F8 (re-review "probe D"; carried forward under the fix
  // round 3 token model). A foreign operation starts before our own POST
  // is refused. Rounds 1 and 2 needed a baseline read and a `source`
  // match to rule this out and still missed the same-basename case (F9);
  // under the token, `ownsOperation` needs nothing but the id this load
  // never sent to the stranger's operation — no pre-flight read at all.
  it("a foreign operation starting before our POST is refused is not ours (F8)", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    let fail: (error: Error) => void = () => {};
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
    apiMock.loadProgress.mockResolvedValue({
      operationId: 2, kind: "open", source: "someone-elses.knxdb", phase: "loadStoredProject",
      completed: null, total: null, status: "running", error: null,
      clientToken: "22222222-2222-2222-2222-222222222222",
    });
    const root = await renderApp();

    await clickOpen();

    // Give the immediate poll a chance to run and try to adopt the
    // foreign operation before our own POST is rejected.
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
      await Promise.resolve();
    });

    await act(async () => {
      fail(new Error("a project load is already running (operation 2)"));
    });

    expectFailedBanner(["Reading the stored project", "someone-elses.knxdb"]);
    await act(async () => root.unmount());
  });

  // F9: three straight rounds of a server-side heuristic (no filter, an
  // id-only filter, an id-and-source filter) all had the same blind spot
  // — two clients loading files with the same base name from different
  // directories. This is that exact scenario: the stranger's operation
  // fails first, under the same file name we are loading, and the banner
  // must still show *our* error, never theirs.
  it("F9: a same-basename stranger's failure is never rendered as ours", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    let fail: (error: Error) => void = () => {};
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
    apiMock.loadProgress.mockResolvedValue({
      operationId: 9,
      kind: "import",
      source: "villa.knxproj",
      phase: "openContainer",
      completed: null,
      total: null,
      status: "failed",
      error: "disk on the other machine is full",
      clientToken: "33333333-3333-3333-3333-333333333333",
    });
    const root = await renderApp();

    await clickOpen();

    // The stranger's operation is already sitting there, failed, under
    // the same source name, by the time our own POST is refused.
    await act(async () => {
      fail(new Error("a project load is already running (operation 9)"));
    });

    expectFailedBanner(["disk on the other machine is full"]);
    expect(host!.querySelector(".load-progress")!.textContent).toContain("already running");
    await act(async () => root.unmount());
  });

  // Fix round 6, F-C. The poll interval is still armed while `runLoad`'s
  // catch awaits its final snapshot, and the `cancelled` latch is closed
  // later still, by React's effect cleanup. A poll whose fetch lands in
  // between passed every filter — not cancelled, `running`, ours — and
  // painted a running phase straight over the failure that had just been
  // written. Polling then stopped for good, so the banner froze on a
  // phase with a moving shuttle for the rest of the session: the exact
  // lie this feature exists to prevent, reachable whenever the POST dies
  // at transport level while the server's operation carries on.
  it("F-C: a poll landing after the failure is written never repaints it as running", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    let fail: (error: Error) => void = () => {};
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
    // The first poll's fetch is held open on purpose: it answers only
    // once the failure is on screen, which is the window the defect
    // lived in.
    let answerFirstPoll: (snapshot: unknown) => void = () => {};
    apiMock.loadProgress.mockReturnValueOnce(new Promise((resolve) => { answerFirstPoll = resolve; }));
    // The snapshot the catch fetches after the POST dies: the connection
    // is gone, so this one does not answer either.
    apiMock.loadProgress.mockRejectedValue(new Error("connection closed"));
    const root = await renderApp();

    await clickOpen();

    await act(async () => {
      fail(new Error("connection closed"));
      // Let the catch run to its end — final snapshot fetch, failure
      // write, `setLoading(false)` — without letting React commit any of
      // it. The effect cleanup has not run, so `cancelled` is still
      // false, which is precisely the state the stale poll needs.
      for (let i = 0; i < 6; i += 1) await Promise.resolve();
      answerFirstPoll({
        operationId: 1, kind: "import", source: "villa.knxproj", phase: "parseTopology",
        completed: null, total: null, status: "running", error: null, clientToken: OWN_CLIENT_TOKEN,
      });
      for (let i = 0; i < 6; i += 1) await Promise.resolve();
    });

    expectFailedBanner(["Parsing the topology"]);
    expect(host!.querySelector(".load-progress")!.textContent).toContain("connection closed");
    await act(async () => root.unmount());
  });
});

// Fix round 6, F-A and F-B: two rules the banner has always followed and
// nothing ever checked. A reviewer neutralised `clearInterval` and deleted
// `runLoad`'s `setLoadSnapshot(null)`, one at a time, and the whole suite
// stayed green through both.
describe("App — a load's banner and its polling both end with the load", () => {
  // `LOAD_POLL_INTERVAL_MS` from App.tsx, which does not export it. A
  // test that advanced by less than the real interval would see no polls
  // at all and pass for the wrong reason, so this has to match.
  const POLL_INTERVAL_MS = 250;

  function runningSnapshot() {
    return {
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "parseTopology",
      completed: null, total: null, status: "running", error: null, clientToken: OWN_CLIENT_TOKEN,
    };
  }

  function failedSnapshot() {
    return {
      operationId: 1, kind: "import", source: "villa.knxproj", phase: "openContainer",
      completed: null, total: null, status: "failed", error: "invalid Zip archive",
      clientToken: OWN_CLIENT_TOKEN,
    };
  }

  async function clickOpen() {
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
  }

  async function letTheIntervalTick(times: number) {
    await act(async () => {
      await vi.advanceTimersByTimeAsync(POLL_INTERVAL_MS * times);
    });
  }

  // The count only means something if it was rising in the first place:
  // every test below waits for the interval to fire at least once while
  // the load is genuinely in flight before asking whether it stopped.
  async function pollsWhileRunning(): Promise<number> {
    await letTheIntervalTick(3);
    const calls = apiMock.loadProgress.mock.calls.length;
    expect(calls, "the interval must be polling while the load runs").toBeGreaterThan(1);
    return calls;
  }

  it("F-A: stops polling once the load succeeds", async () => {
    vi.useFakeTimers();
    try {
      filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
      let finish: (tree: ProjectTree) => void = () => {};
      apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((resolve) => { finish = resolve; }));
      apiMock.loadProgress.mockResolvedValue(runningSnapshot());
      const root = await renderApp();

      await clickOpen();
      await pollsWhileRunning();

      await act(async () => { finish(baseTree()); });
      const atTheEnd = apiMock.loadProgress.mock.calls.length;
      await letTheIntervalTick(10);

      expect(apiMock.loadProgress.mock.calls.length).toBe(atTheEnd);
      await act(async () => root.unmount());
    } finally {
      vi.useRealTimers();
    }
  });

  it("F-A: stops polling once the load fails", async () => {
    vi.useFakeTimers();
    try {
      filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
      let fail: (error: Error) => void = () => {};
      apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
      apiMock.loadProgress.mockResolvedValue(runningSnapshot());
      const root = await renderApp();

      await clickOpen();
      await pollsWhileRunning();

      // The catch fetches one last snapshot of its own, so the count is
      // read after the failure has fully settled rather than before.
      apiMock.loadProgress.mockResolvedValue(failedSnapshot());
      await act(async () => { fail(new Error("invalid Zip archive")); });
      const atTheEnd = apiMock.loadProgress.mock.calls.length;
      await letTheIntervalTick(10);

      expect(host!.querySelector(".load-progress")!.getAttribute("data-failed")).toBe("true");
      expect(apiMock.loadProgress.mock.calls.length).toBe(atTheEnd);
      await act(async () => root.unmount());
    } finally {
      vi.useRealTimers();
    }
  });

  it("F-A: stops polling when the app unmounts mid-load", async () => {
    vi.useFakeTimers();
    try {
      filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
      apiMock.importProject.mockReturnValue(new Promise<ProjectTree>(() => {}));
      apiMock.loadProgress.mockResolvedValue(runningSnapshot());
      const root = await renderApp();

      await clickOpen();
      await pollsWhileRunning();

      await act(async () => root.unmount());
      const atTheEnd = apiMock.loadProgress.mock.calls.length;
      await letTheIntervalTick(10);

      expect(apiMock.loadProgress.mock.calls.length).toBe(atTheEnd);
    } finally {
      vi.useRealTimers();
    }
  });

  // F-B: `runLoad` clears the snapshot before its POST. Without that one
  // line the second load opens reading "Could not load B — Failed during:
  // <A's phase>", with A's error underneath it, and keeps that text until
  // B's first poll answers — which for a B that fails early is never.
  it("F-B: a second load carries none of the first load's phase or error", async () => {
    filePickerMock.pickOpenPath.mockResolvedValueOnce("/home/alice/projects/villa.knxproj");
    apiMock.importProject.mockRejectedValueOnce(new Error("invalid Zip archive"));
    apiMock.loadProgress.mockResolvedValue(failedSnapshot());
    const root = await renderApp();

    await clickOpen();
    const failure = host!.querySelector(".load-progress")!;
    expect(failure.getAttribute("data-failed")).toBe("true");
    expect(failure.textContent).toContain("Opening the archive");

    // The user picks a second file. Neither its POST nor its first poll
    // ever answers, so everything the banner says about it now, it says
    // with no snapshot of its own.
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/cottage.knxproj");
    apiMock.importProject.mockReturnValue(new Promise<ProjectTree>(() => {}));
    apiMock.loadProgress.mockReturnValue(new Promise(() => {}));

    await clickOpen();

    const banner = host!.querySelector(".load-progress")!;
    expect(banner.textContent).toContain("cottage.knxproj");
    expect(banner.getAttribute("data-failed")).toBeNull();
    expect(banner.textContent, "the second load inherits no phase").not.toContain("Opening the archive");
    expect(banner.textContent, "nor an error").not.toContain("invalid Zip archive");
    expect(banner.textContent, "nor the first file's name").not.toContain("villa.knxproj");

    await act(async () => root.unmount());
  });

  // F-D: `loadSource` is written in exactly two places, and neither of
  // them is the from-scratch path — so a failed import's banner used to
  // sit under the toolbar above a brand-new, entirely unrelated project
  // for the rest of the session.
  it("F-D: starting a project from scratch takes the failed load's banner with it", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
    apiMock.importProject.mockRejectedValue(new Error("invalid Zip archive"));
    apiMock.loadProgress.mockResolvedValue(failedSnapshot());
    apiMock.newProject.mockResolvedValue(baseTree());
    const root = await renderApp();

    await clickOpen();
    expect(host!.querySelector(".load-progress")).not.toBeNull();

    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      host!.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    });

    expect(host!.querySelector(".load-progress")).toBeNull();
    await act(async () => root.unmount());
  });

  // F-T26-1: `loadSource` never goes null between a failed load and the
  // next one, so without `key={loadKey}` React keeps the same
  // `LoadProgressBanner` instance alive across both — and the flavour
  // line's shuffle, which runs once in a `useState` initialiser, is
  // therefore the *first* load's shuffle, still sitting at the index the
  // first load left it on. The second load then opens on a line
  // byte-identical to the first's. Removing the `key` kept `tsc` at 0 and
  // all 589 tests green, which is the defect class this session keeps
  // finding: two behaviours, one code path, nothing telling them apart.
  //
  // `Math.random` is pinned per load rather than per call, so the
  // assertion does not depend on how many other things (a startup toast,
  // an error wrapper) happen to draw from it in between. A constant 0
  // makes Fisher-Yates a left rotation by one, opening on entry 02; a
  // constant just under 1 makes it the identity, opening on entry 01.
  it("F-T26-1: a second load reshuffles instead of inheriting the first load's flavour line", async () => {
    const dice = vi.spyOn(Math, "random");
    try {
      dice.mockReturnValue(0);
      filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/villa.knxproj");
      let fail: (error: Error) => void = () => {};
      apiMock.importProject.mockReturnValue(new Promise<ProjectTree>((_, reject) => { fail = reject; }));
      apiMock.loadProgress.mockResolvedValue(runningSnapshot());
      const root = await renderApp();

      await clickOpen();
      const first = host!.querySelector(".load-progress-flavour")!.textContent;
      expect(first, "a constant zero opens on entry 02").toBe(enMessages["loadProgress.flavour.02"]);

      // The first load dies. Its banner stays on screen — deliberately,
      // that is what tells the user what happened — so nothing unmounts.
      apiMock.loadProgress.mockResolvedValue(failedSnapshot());
      await act(async () => { fail(new Error("invalid Zip archive")); });
      expect(host!.querySelector(".load-progress")!.getAttribute("data-failed")).toBe("true");
      expect(host!.querySelector(".load-progress-flavour"), "and stops joking").toBeNull();

      // A second file, and different dice. Neither its POST nor its poll
      // ever answers, so the only thing that can have changed the flavour
      // line is the remount.
      dice.mockReturnValue(0.9999999);
      filePickerMock.pickOpenPath.mockResolvedValue("/home/alice/projects/cottage.knxproj");
      apiMock.importProject.mockReturnValue(new Promise<ProjectTree>(() => {}));
      apiMock.loadProgress.mockReturnValue(new Promise(() => {}));

      await clickOpen();

      const second = host!.querySelector(".load-progress-flavour")!.textContent;
      expect(second, "the second load draws its own order").toBe(enMessages["loadProgress.flavour.01"]);
      expect(second, "two loads in a row do not open on the same line").not.toBe(first);

      await act(async () => root.unmount());
    } finally {
      dice.mockRestore();
    }
  });
});

// T23 / ADR-0024. Help is the one feature whose whole point is being
// findable by someone who does not know the application, so all three
// ways in are pinned: the key, the toolbar button, and the palette row.
describe("App — in-application help (T23)", () => {
  const helpPanel = () => host!.querySelector(".help-panel");

  async function pressKey(init: KeyboardEventInit) {
    await act(async () => {
      window.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, ...init }));
    });
  }

  it("opens the help panel on F1 with no project open", async () => {
    const root = await renderApp();
    expect(helpPanel()).toBeNull();

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelector("#help-panel-title")?.textContent).toBe(enMessages["help.title"]);
    expect(host!.querySelector("#help-panel-topic-title")?.textContent).toBe(enMessages["help.topic.workbench.title"]);

    await act(async () => root.unmount());
  });

  it("routes F1 from a focused flag tip to communication-object flags", async () => {
    const root = await renderApp();
    const tip = document.createElement("button");
    tip.dataset.helpTopic = "comObjectFlags";
    host!.appendChild(tip);
    tip.focus();
    await pressKey({ key: "F1" });
    expect(host!.querySelector("#help-panel-topic-title")?.textContent).toBe(enMessages["help.topic.comObjectFlags.title"]);
    await act(async () => root.unmount());
  });

  it("opens the group-range topic requested by a range tip", async () => {
    const root = await renderApp();
    await act(async () => window.dispatchEvent(new CustomEvent("knxbench:open-help", { detail: { topicId: "groupRanges" } })));
    expect(host!.querySelector("#help-panel-topic-title")?.textContent).toBe(enMessages["help.topic.groupRanges.title"]);
    await act(async () => root.unmount());
  });

  // The other half of `opensHelp`: a modified F1 belongs to the browser
  // and to the desktop, and taking it would be this application helping
  // itself to a key it was never given.
  it.each(["ctrlKey", "metaKey", "altKey", "shiftKey"] as const)(
    "leaves F1 held with %s alone",
    async (modifier) => {
      const root = await renderApp();

      await pressKey({ key: "F1", [modifier]: true });

      expect(helpPanel()).toBeNull();

      await act(async () => root.unmount());
    },
  );

  it("opens the help panel from the toolbar button", async () => {
    const root = await renderApp();
    const button = Array.from(host!.querySelectorAll("button")).find(
      (b) => b.getAttribute("aria-label") === enMessages["toolbar.help"],
    );
    expect(button).toBeDefined();

    await act(async () => {
      button!.click();
    });

    expect(helpPanel()).not.toBeNull();

    await act(async () => root.unmount());
  });

  // The palette row exists for people who never learn F1. Without this the
  // registry entry could be wired to nothing and every other gate would
  // still be green.
  it("opens the help panel from the command palette", async () => {
    const root = await renderApp();

    await pressKey({ key: "P", ctrlKey: true, shiftKey: true });
    const row = Array.from(host!.querySelectorAll<HTMLElement>('li[role="option"]')).find(
      (li) => li.querySelector("span")?.textContent === enMessages["toolbar.help"],
    );
    expect(row).toBeDefined();

    await act(async () => {
      row!.click();
    });

    expect(helpPanel()).not.toBeNull();

    await act(async () => root.unmount());
  });

  it("closes the command palette when F1 opens help over it", async () => {
    const root = await renderApp();

    await pressKey({ key: "P", ctrlKey: true, shiftKey: true });
    expect(host!.querySelector(".command-palette-panel, .search-panel")).not.toBeNull();

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await act(async () => root.unmount());
  });

  // The invariant above, for every overlay this component owns rather than
  // for the one that happened to be tested first. Two `aria-modal` dialogs
  // at once is undefined for assistive technology, and since every
  // `.search-overlay` is `position: fixed; z-index: 10`, the loser is not
  // merely stacked — it is buried under an opaque full-viewport backdrop
  // with the keyboard focus inside it.
  it("opens help from settings without stacking settings modals", async () => {
    const root = await renderApp();

    // WP-47.3: the header gear button is gone; the left-nav Settings entry remains.
    const headerGear = Array.from(host!.querySelectorAll("header button")).find(
      (b) => b.getAttribute("aria-label") === enMessages["toolbar.settings"],
    );
    expect(headerGear).toBeUndefined();
    const navEntry = host!.querySelector<HTMLButtonElement>(".settings-navigation button")!;
    expect(navEntry.getAttribute("aria-label") ?? navEntry.textContent).toContain(enMessages["toolbar.settings"]);
    const glyph = navEntry.querySelector("svg");
    expect(glyph?.getAttribute("aria-hidden")).toBe("true");
    expect(glyph?.querySelector("path")).not.toBeNull();
    expect(glyph?.querySelectorAll("line")).toHaveLength(0); // not the old sun's rays
    await act(async () => {
      navEntry.click();
    });
    expect(host!.querySelector(".settings-panel")).not.toBeNull();

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelector(".settings-panel")).toBeNull();
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await act(async () => root.unmount());
  });

  // Pins the other setter in the same branch: the search overlay is the
  // one F1 was originally written to close, and deleting that line alone
  // left the whole suite green.
  it("replaces the search overlay as well", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(baseTree());
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});

    await pressKey({ key: "k", ctrlKey: true });
    expect(host!.querySelector(".search-panel")).not.toBeNull();
    expect(helpPanel()).toBeNull();

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await act(async () => root.unmount());
  });

  it("replaces the new-project dialog too", async () => {
    const root = await renderApp();

    await act(async () => {
      findButton("New project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await act(async () => root.unmount());
  });

  // F1 belongs to the browser as well: Firefox and Chrome open their own
  // help on it. Without `preventDefault` the user gets two help systems,
  // one of which is about the wrong product.
  it("takes F1 away from the browser", async () => {
    const root = await renderApp();

    const event = new KeyboardEvent("keydown", { key: "F1", bubbles: true, cancelable: true });
    await act(async () => {
      window.dispatchEvent(event);
    });

    expect(event.defaultPrevented).toBe(true);
    expect(helpPanel()).not.toBeNull();

    await act(async () => root.unmount());
  });

  // A modified F1 is not ours, so it must reach the browser untouched.
  it("leaves a modified F1 to whoever wants it", async () => {
    const root = await renderApp();

    const event = new KeyboardEvent("keydown", {
      key: "F1",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    await act(async () => {
      window.dispatchEvent(event);
    });

    expect(event.defaultPrevented).toBe(false);

    await act(async () => root.unmount());
  });

  // The third dialog the branch closes. Unlike Settings and New project
  // this one is a real fetcher, which is why the api mock above grew two
  // catalogue entries.
  it("replaces the catalog browser too", async () => {
    const root = await renderApp();

    await act(async () => {
      findButton(enMessages["workbench.catalog"]).click();
    });
    await act(async () => {});
    expect(host!.querySelector(".catalog-install")).not.toBeNull();

    await pressKey({ key: "F1" });

    expect(helpPanel()).not.toBeNull();
    expect(host!.querySelector(".catalog-install")).toBeNull();
    expect(host!.querySelectorAll('[role="dialog"]')).toHaveLength(1);

    await act(async () => root.unmount());
  });

  // The one overlay `App` must *not* replace, because it is the one it
  // cannot close: `filePicker.ts` mounts `FsPicker` on a React root of
  // its own, so clearing App's state would leave a live modal buried
  // under help with no way back. The guard reads the document, not React
  // state, so the contract can be stated the same way — a `.fs-picker`
  // node exists, therefore F1 does nothing.
  //
  // This suite mocks `./filePicker` wholesale (see the top of the file),
  // so the real picker never mounts here and the node has to be put up
  // by hand. That makes this half of the pin blind to a rename of the
  // class, which is what the source assertion below is for.
  it("keeps out of the way while the file picker is up", async () => {
    const root = await renderApp();
    const picker = document.createElement("div");
    picker.className = "fs-picker";
    document.body.appendChild(picker);

    try {
      await pressKey({ key: "F1" });

      expect(helpPanel()).toBeNull();
    } finally {
      picker.remove();
    }

    // …and once it is gone, F1 works again — otherwise a guard that
    // simply always returned would pass the assertion above.
    await pressKey({ key: "F1" });
    expect(helpPanel()).not.toBeNull();

    await act(async () => root.unmount());
  });

  // Returns everything from `start` up to the `>` that ends the JSX
  // opening tag, ignoring any `>` inside a `{...}` prop expression.
  function openingTag(source: string, start: string): string {
    const from = source.indexOf(start);
    expect(from, `${start} not found`).toBeGreaterThanOrEqual(0);
    let depth = 0;
    for (let i = from; i < source.length; i += 1) {
      const c = source[i];
      if (c === "{") depth += 1;
      else if (c === "}") depth -= 1;
      else if (c === ">" && depth === 0) return source.slice(from, i);
    }
    throw new Error(`unterminated ${start}`);
  }

  // The other half: the selector in `App.tsx` and the class in
  // `FsPicker.tsx` are one contract written in two files, and nothing in
  // a mocked suite connects them. Renaming the class would leave the DOM
  // test above green and the guard dead.
  it("still names the class the file picker actually renders", () => {
    const source = readFileSync(
      join(dirname(fileURLToPath(import.meta.url)), "FsPicker.tsx"),
      "utf8",
    );
    // Matched anywhere inside the opening tag rather than as two tokens
    // that must touch: `FsPicker.tsx` is the one `Overlay` call site in
    // the codebase that writes `className` before the label, so a pass
    // that makes it match its siblings would move the prop, change
    // nothing at runtime, and has no business failing this test. A
    // rename still fails it. The scan ends at the `>` that closes the
    // tag, counting the braces of the prop expressions so the arrow in
    // `onClose={() => …}` is not mistaken for it.
    const tag = openingTag(source, "<Overlay");
    expect(tag).toContain('className="fs-picker"');

    const app = readFileSync(
      join(dirname(fileURLToPath(import.meta.url)), "App.tsx"),
      "utf8",
    );
    expect(app).toContain('document.querySelector(".fs-picker")');
  });
});

// T28. Five findings from a hand-run of the application, four of them in
// the workbench chrome and one in the File menu's manners. Each test here
// covers one of them; the picker's size lives in `FsPicker.test.tsx` and
// About's wording in `AboutDialog.test.tsx`, next to the code they pin.
describe("App — the File menu's manners, the stacked splitters, Quit and About (T28)", () => {
  async function openMenu() {
    const summary = host!.querySelector<HTMLElement>(".file-menu summary")!;
    await act(async () => summary.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    return host!.querySelector<HTMLDetailsElement>(".file-menu")!;
  }

  async function openProject(tree: ProjectTree = baseTree()) {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(tree);
    const root = await renderAppOnFreshServer();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    return root;
  }

  // F1, first half. The menu is a native `<details>`: clicking an entry
  // runs the entry and leaves the menu hanging open over the workspace.
  it("closes on an item activation, including one whose button belongs to a child component", async () => {
    // `DocumentationExportButton` owns this button; `App` never sees its
    // `onClick`, which is why the close lives on the container and not on
    // each entry. Its dialog is portalled out of the menu, so closing the
    // menu does not hide it.
    const root = await openProject();

    const menu = await openMenu();
    expect(menu.open).toBe(true);
    await act(async () => {
      findButton("Export documentation…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(menu.open).toBe(false);
    expect(document.body.querySelector(".documentation-dialog")).not.toBeNull();

    await act(async () => root.unmount());
  });

  // The dialog's own focus restoration aims at the button that opened it,
  // but that button sits in the File menu, which closed on activation, so
  // focus would drop to `<body>`. Closing it must land on the menu's
  // summary, the nearest visible control to the entry the user chose.
  it("returns focus to the File menu when the documentation dialog closes", async () => {
    const root = await openProject();

    await openMenu();
    await act(async () => {
      findButton("Export documentation…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    const close = Array.from(document.body.querySelectorAll<HTMLButtonElement>(".documentation-dialog button"))
      .find((button) => button.textContent === "Close")!;
    await act(async () => {
      close.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(document.body.querySelector(".documentation-dialog")).toBeNull();
    expect(document.activeElement).toBe(host!.querySelector(".file-menu summary"));

    await act(async () => root.unmount());
  });

  it("opens contribution analysis outside the closed File menu and restores visible focus", async () => {
    const root = await renderApp();
    const menu = await openMenu();
    const summary = menu.querySelector("summary")!;
    await act(async () => findButton("Analyze support gaps…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(menu.open).toBe(false);
    const panel = document.body.querySelector<HTMLElement>(".contribution-panel")!;
    expect(panel).not.toBeNull();
    expect(panel.closest(".file-menu")).toBeNull();
    expect(document.activeElement).toBe(panel.querySelector("input[type=file]"));
    const close = [...panel.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "Close")!;
    await act(async () => close.click());
    expect(document.body.querySelector(".contribution-panel")).toBeNull();
    expect(document.activeElement).toBe(summary);
    await act(async () => root.unmount());
  });

  it("keeps the Report problem wizard readable after its File menu closes and returns focus to File", async () => {
    const root = await renderApp();
    const menu = await openMenu();
    const summary = menu.querySelector("summary")!;
    await act(async () => {
      findButton("Report problem…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(menu.open).toBe(false);
    const panel = document.body.querySelector<HTMLElement>(".report-problem")!;
    expect(panel).not.toBeNull();
    expect(panel.closest(".file-menu")).toBeNull();
    expect(document.activeElement).toBe(panel.querySelector(".project-wizard-step-title"));

    const close = [...panel.querySelectorAll<HTMLButtonElement>("button")]
      .find((button) => button.textContent === "Close")!;
    await act(async () => close.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(document.body.querySelector(".report-problem")).toBeNull();
    expect(document.activeElement).toBe(summary);
    await act(async () => root.unmount());
  });

  // The same half, reached by keyboard. happy-dom implements no
  // activation behaviour — Enter on a focused button produces no click at
  // all — so this dispatches what a real browser dispatches on Enter: a
  // click whose `detail` is 0 because no pointer was involved. The
  // handler must not be reading coordinates or button numbers.
  it("closes on a keyboard activation, which arrives as a click with no pointer behind it", async () => {
    const root = await openProject();

    const menu = await openMenu();
    const about = findButton("About KNXBench…");
    about.focus();
    await act(async () => {
      about.dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 0 }));
    });
    expect(menu.open).toBe(false);
    expect(host!.querySelector(".about-dialog")).not.toBeNull();

    await act(async () => root.unmount());
  });

  // F1, second half: clicking anywhere else on the page dismisses it, the
  // way every other menu on the platform behaves.
  it("closes on a pointer-down outside itself and survives one inside", async () => {
    const root = await openProject();
    const menu = await openMenu();

    await act(async () => {
      menu.querySelector("summary")!.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    });
    expect(menu.open).toBe(true);

    await act(async () => {
      document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    });
    expect(menu.open).toBe(false);

    await act(async () => root.unmount());
  });

  // `Compare with…` is an entry like any other: the click closes the menu, and the result opens
  // as a dialog of its own (UI-03), so no entry needs to keep the menu open.
  it("closes the menu on Compare with… and shows the result in a dialog", async () => {
    apiMock.diffProject.mockResolvedValue({ infoChanges: [], installations: [] });
    const root = await openProject();
    const menu = await openMenu();

    await act(async () => {
      findButton("Compare with…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(menu.open).toBe(false);
    const dialog = document.body.querySelector<HTMLElement>(".project-diff-panel")!;
    expect(dialog.getAttribute("role")).toBe("dialog");

    await act(async () => {
      [...dialog.querySelectorAll("button")].find((b) => b.textContent === "Close")!
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(document.body.querySelector(".project-diff-panel")).toBeNull();
    expect(menu.open).toBe(false);

    await act(async () => root.unmount());
  });

  // F3. Two separators between the three stacked blocks of the left
  // column, each one operable by keyboard as well as by pointer —
  // `PaneSplitter.test.tsx` drives the interaction; this pins that `App`
  // mounts them, labels them from the catalogue, and does not put them on
  // the welcome screen, where there is nothing to resize.
  it("puts a labelled separator between each pair of stacked blocks, once a project is open", async () => {
    const root = await renderApp();
    expect(host!.querySelectorAll(".pane-splitter").length).toBe(0);

    await act(async () => {
      filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
      apiMock.importProject.mockResolvedValue(baseTree());
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    const splitters = [...host!.querySelectorAll<HTMLElement>(".workbench-pane-left .pane-splitter")];
    expect(splitters.length).toBe(2);
    expect(splitters.map((s) => s.getAttribute("aria-label"))).toEqual([
      enMessages["workbench.resizeNavigation"],
      enMessages["workbench.resizeDiagnostics"],
    ]);
    for (const splitter of splitters) {
      expect(splitter.getAttribute("role")).toBe("separator");
      expect(splitter.getAttribute("aria-orientation")).toBe("horizontal");
      expect(splitter.tabIndex).toBe(0);
    }

    await act(async () => root.unmount());
  });

  // F4. A browser tab cannot close itself, so the entry only exists where
  // it means something. `canQuit()` is `filePicker.ts`'s `isTauri()`,
  // which this suite already mocks.
  it("offers Quit only inside the desktop shell", async () => {
    const withoutShell = await openProject();
    await openMenu();
    expect(host!.querySelector(".file-menu-quit")).toBeNull();
    await act(async () => withoutShell.unmount());
    host!.remove();

    filePickerMock.isTauri.mockReturnValue(true);
    const withShell = await openProject();
    await openMenu();
    expect(host!.querySelector<HTMLElement>(".file-menu-quit")?.textContent)
      .toBe(enMessages["toolbar.quit"]);

    await act(async () => withShell.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("asks before quitting with unsaved work, and closes the window once it is told to", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await openProject({
      ...baseTree(),
      can_undo: false,
      is_modified: true,
    });
    await openMenu();

    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => {
      host!.querySelector(".quit-confirm-discard")!
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  // §132: the window manager's close button takes the same decision as
  // File › Quit instead of ending the process unasked.
  it("keeps the window open and asks when the window manager closes a modified project", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    tauriWindowMock.destroy.mockClear();
    const root = await openProject({ ...baseTree(), is_modified: true });
    expect(tauriWindowMock.closeHandler).not.toBeNull();

    tauriWindowMock.close.mockClear();
    let mayClose = true;
    await act(async () => {
      mayClose = tauriCloseRequested();
    });
    expect(mayClose).toBe(false);
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();

    await act(async () => {
      host!.querySelector(".quit-confirm-discard")!
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    expect(tauriWindowMock.closeHandler).toBeNull();
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("lets the window manager close a clean project without a prompt", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await openProject({ ...baseTree(), is_modified: false });
    expect(tauriWindowMock.closeHandler).not.toBeNull();

    let mayClose = false;
    await act(async () => {
      mayClose = tauriCloseRequested();
    });
    expect(mayClose).toBe(true);
    expect(host!.querySelector(".quit-confirm")).toBeNull();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("does not listen for window close outside the desktop shell", async () => {
    tauriWindowMock.onCloseRequested.mockClear();
    const root = await openProject({ ...baseTree(), is_modified: true });
    expect(tauriWindowMock.onCloseRequested).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("quits straight away when there is nothing to lose", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await openProject({
      ...baseTree(),
      can_undo: true,
      is_modified: false,
    });
    await openMenu();

    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).toBeNull();
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("saves and quits from the quit prompt only once the save left the project clean (ISSUE-04)", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1);
    apiMock.openProject.mockResolvedValue(dirty);
    apiMock.currentProject.mockResolvedValue({ ...dirty, is_modified: false, has_store_path: true });
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => {
      findButton(enMessages["quit.save"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("keeps the quit prompt and the project open when Save and quit fails or leaves edits behind", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1);
    apiMock.openProject.mockResolvedValue(dirty);
    const root = await renderApp();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    const clickSave = async () => {
      await act(async () => {
        findButton(enMessages["quit.save"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
      });
    };

    // 1. The server refuses the save.
    apiMock.saveProject.mockRejectedValueOnce(new Error("disk full"));
    await clickSave();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();

    // 2. The save worked, but a newer edit means the project is still dirty.
    apiMock.currentProject.mockResolvedValueOnce(treeAt({ ...dirty, is_modified: true }, 2));
    await clickSave();
    expect(apiMock.saveProject).toHaveBeenCalledTimes(2);
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();

    expect(tauriWindowMock.close).not.toHaveBeenCalled();
    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("does not quit when the user cancels while Save and quit is still saving", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1);
    apiMock.openProject.mockResolvedValue(dirty);
    apiMock.currentProject.mockResolvedValue({ ...dirty, is_modified: false, has_store_path: true });
    let finishSave!: () => void;
    apiMock.saveProject.mockImplementationOnce(
      () => new Promise<void>((resolve) => { finishSave = resolve; }),
    );
    const root = await renderApp();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(enMessages["quit.save"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // The user changes their mind while the save is still on the wire.
    await act(async () => {
      findButton(enMessages["quit.cancel"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).toBeNull();

    await act(async () => {
      finishSave();
    });
    // The save itself still lands; the withdrawn quit does not.
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("keeps the quit prompt open when the Save-As picker behind Save and quit is cancelled", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    // An ETS import has no .knxdb location yet, so Save means Save As.
    const root = await openProject({ ...baseTree(), can_undo: true, is_modified: true });
    filePickerMock.pickSavePath.mockResolvedValue(null);

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(enMessages["quit.save"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(1);
    expect(apiMock.saveProjectAs).not.toHaveBeenCalled();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("uses the authoritative clean tree after Save before deciding whether Quit needs a prompt", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1);
    apiMock.openProject.mockResolvedValue(dirty);
    apiMock.currentProject.mockResolvedValue({
      ...dirty,
      is_modified: false,
      has_store_path: true,
    });
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).toBeNull();
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("uses the authoritative clean tree after Save As before deciding whether Quit needs a prompt", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickSavePath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = { ...baseTree(), can_undo: true, is_modified: true };
    apiMock.currentProject.mockResolvedValue({
      ...dirty,
      is_modified: false,
      has_store_path: true,
    });
    const root = await openProject(dirty);

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.saveAs"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // The native dialog asked before an existing file; nothing asks twice.
    expect(apiMock.saveProjectAs).toHaveBeenCalledExactlyOnceWith("/tmp/project.knxdb", true);
    expect(host!.querySelector(".overwrite-confirm")).toBeNull();
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).toBeNull();
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  describe("Save As asks before replacing an existing file (owner request 2026-10-14)", () => {
    function fileExists(): Error {
      return Object.assign(new Error("a file with this name already exists; nothing was written"),
        { status: 409, body: { kind: "fileExists" } });
    }

    async function saveAsOverAnExistingFile() {
      filePickerMock.pickSavePath.mockResolvedValue("projects/villa.knxdb");
      apiMock.saveProjectAs.mockRejectedValueOnce(fileExists());
      const dirty = { ...baseTree(), can_undo: true, is_modified: true };
      apiMock.currentProject.mockResolvedValue({ ...dirty, is_modified: false, has_store_path: true });
      const root = await openProject(dirty);
      await openMenu();
      await act(async () => {
        findButton(enMessages["toolbar.saveAs"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
      });
      return root;
    }

    it("asks after the server refused, and replaces only on Replace", async () => {
      const root = await saveAsOverAnExistingFile();
      expect(apiMock.saveProjectAs).toHaveBeenCalledExactlyOnceWith("projects/villa.knxdb", false);
      const dialog = document.querySelector(".overwrite-confirm")!;
      expect(dialog.textContent).toContain("projects/villa.knxdb already exists.");
      expect(dialog.textContent).toContain("project history");
      expect(apiMock.currentProject).not.toHaveBeenCalled();
      expect(document.querySelector(".overwrite-confirm-replace")!.classList.contains("danger-action")).toBe(true);
      await act(async () => document.querySelector<HTMLButtonElement>(".overwrite-confirm-replace")!.click());
      expect(apiMock.saveProjectAs).toHaveBeenLastCalledWith("projects/villa.knxdb", true);
      expect(apiMock.saveProjectAs).toHaveBeenCalledTimes(2);
      expect(apiMock.currentProject).toHaveBeenCalledTimes(1);
      expect(document.querySelector(".overwrite-confirm")).toBeNull();
      expect(host!.querySelector('[role="alert"]')).toBeNull();
      await act(async () => root.unmount());
    });

    it("writes nothing more and stays unsaved when the answer is Cancel", async () => {
      const root = await saveAsOverAnExistingFile();
      const cancel = Array.from(document.querySelectorAll<HTMLButtonElement>(".overwrite-confirm button"))
        .find((button) => button.textContent === enMessages["overwrite.cancel"])!;
      await act(async () => cancel.click());
      expect(apiMock.saveProjectAs).toHaveBeenCalledTimes(1);
      expect(apiMock.currentProject).not.toHaveBeenCalled();
      expect(document.querySelector(".overwrite-confirm")).toBeNull();
      expect(host!.querySelector('[role="alert"]')).toBeNull();
      await act(async () => root.unmount());
    });

    it("reports any other refusal instead of asking", async () => {
      filePickerMock.pickSavePath.mockResolvedValue("projects/villa.knxdb");
      apiMock.saveProjectAs.mockRejectedValueOnce(Object.assign(new Error("disk full"), { status: 500 }));
      const root = await openProject({ ...baseTree(), can_undo: true, is_modified: true });
      await openMenu();
      await act(async () => {
        findButton(enMessages["toolbar.saveAs"]).dispatchEvent(new MouseEvent("click", { bubbles: true }));
      });
      expect(document.querySelector(".overwrite-confirm")).toBeNull();
      expect(host!.textContent).toContain("disk full");
      expect(apiMock.saveProjectAs).toHaveBeenCalledTimes(1);
      await act(async () => root.unmount());
    });
  });

  it.each([
    { action: "Save", nativeOpen: true },
    { action: enMessages["toolbar.saveAs"], nativeOpen: false },
  ])("does not let a delayed clean refresh after $action erase a newer accepted edit", async ({ action, nativeOpen }) => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue(nativeOpen ? "/tmp/project.knxdb" : "/tmp/project.knxproj");
    filePickerMock.pickSavePath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = { ...baseTree(), can_undo: true, is_modified: true };
    if (nativeOpen) apiMock.openProject.mockResolvedValue(dirty);
    else apiMock.importProject.mockResolvedValue(dirty);
    let finishRefresh!: (tree: ProjectTree & { has_store_path: boolean }) => void;
    apiMock.currentProject.mockReturnValue(new Promise((resolve) => { finishRefresh = resolve; }));
    apiMock.undo.mockResolvedValue(treeAt({ ...dirty, can_undo: false, can_redo: true }, 3));
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton(nativeOpen ? "Open (.knxdb)…" : "Open project…")
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(action).dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);

    await act(async () => {
      findButton(enMessages["toolbar.undo"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.undo).toHaveBeenCalledTimes(1);

    await act(async () => {
      finishRefresh({ ...dirty, snapshot_revision: 2, can_undo: true, is_modified: false, has_store_path: true });
    });
    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("does not let a delayed older edit response overwrite a newer clean Save snapshot", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1);
    apiMock.openProject.mockResolvedValue(dirty);
    let finishEdit!: (tree: ProjectTree) => void;
    apiMock.undo.mockReturnValue(new Promise((resolve) => { finishEdit = resolve; }));
    apiMock.currentProject.mockResolvedValue({
      ...treeAt(baseTree(), 3),
      has_store_path: true,
    });
    const root = await renderApp();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    act(() => {
      findButton(enMessages["toolbar.undo"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      finishEdit(treeAt({ ...dirty, can_undo: false, can_redo: true }, 2));
    });

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).toBeNull();
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("does not let a delayed older load response erase a newer accepted edit", async () => {
    filePickerMock.pickOpenPath
      .mockResolvedValueOnce("/tmp/old.knxproj")
      .mockResolvedValueOnce("/tmp/replacement.knxproj");
    apiMock.importProject.mockResolvedValueOnce(
      treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1),
    );
    let finishLoad!: (tree: ProjectTree) => void;
    apiMock.importProject.mockReturnValueOnce(new Promise((resolve) => { finishLoad = resolve; }));
    apiMock.undo.mockResolvedValue(
      treeAt({ ...treeWithDevice(), can_redo: true, is_modified: true }, 3),
    );
    const root = await renderApp();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    act(() => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(enMessages["toolbar.undo"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    await expandExplorer();
    await act(async () => {
      treeLabel("Device D").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".tree-label.selected")?.textContent)
      .toContain("Device D");

    await act(async () => {
      finishLoad(treeAt(baseTree(), 2));
    });
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    expect(host!.querySelector(".tree-label.selected")?.textContent)
      .toContain("Device D");

    await act(async () => root.unmount());
  });

  it("does not let a delayed Save As refresh replace a subsequently loaded project or its save-path state", async () => {
    // Queue only this test's loads: a leftover one-shot reply from an earlier
    // test would hand back a clean tree and skip F1's dialog.
    apiMock.importProject.mockReset();
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/old.knxproj");
    filePickerMock.pickSavePath
      .mockResolvedValueOnce("/tmp/old.knxdb")
      .mockResolvedValueOnce(null);
    apiMock.importProject.mockResolvedValueOnce(
      treeAt({ ...baseTree(), can_undo: true, is_modified: true }, 1),
    );
    let finishRefresh!: (tree: ProjectTree & { has_store_path: boolean }) => void;
    apiMock.currentProject.mockReturnValue(new Promise((resolve) => { finishRefresh = resolve; }));
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(enMessages["toolbar.saveAs"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.currentProject).toHaveBeenCalledTimes(1);

    apiMock.importProject.mockResolvedValueOnce(treeAt(treeWithDevice(), 3));
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // The first project is still modified, so F1's dialog asks first.
    await confirmReplaceDiscard();
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");

    await act(async () => {
      finishRefresh({ ...treeAt(baseTree(), 2), has_store_path: true });
    });
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");

    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(2);
    expect(apiMock.saveProject).not.toHaveBeenCalled();

    await act(async () => root.unmount());
  });

  it("accepts revision one from a restarted server and rejects a delayed reply from its retired process", async () => {
    // Queue only this test's loads: a leftover one-shot reply from an earlier
    // test would hand back a clean tree and skip F1's dialog.
    apiMock.importProject.mockReset();
    window.localStorage.clear();
    filePickerMock.pickOpenPath
      .mockResolvedValueOnce("/tmp/old.knxproj")
      .mockResolvedValueOnce("/tmp/replacement.knxproj");
    filePickerMock.pickSavePath
      .mockResolvedValueOnce("/tmp/old.knxdb")
      .mockResolvedValueOnce(null);
    apiMock.importProject.mockResolvedValueOnce(
      treeFromProcess({ ...baseTree(), can_undo: true, is_modified: true }, "process-a", 100),
    );
    let finishRetiredRefresh!: (tree: ProjectTree & { has_store_path: boolean }) => void;
    apiMock.currentProject.mockReturnValue(
      new Promise((resolve) => { finishRetiredRefresh = resolve; }),
    );
    const root = await renderApp();

    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton(enMessages["toolbar.saveAs"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    apiMock.importProject.mockResolvedValueOnce(
      treeFromProcess(treeWithDevice(), "process-b", 1),
    );
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    // The first project is still modified, so F1's dialog asks first.
    await confirmReplaceDiscard();
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    await expandExplorer();
    await act(async () => {
      treeLabel("Device D").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    await act(async () => {
      finishRetiredRefresh({
        ...treeFromProcess(baseTree(), "process-a", 101),
        has_store_path: true,
      });
    });
    await expandExplorer();
    expect(host!.textContent).toContain("Device D");
    expect(host!.querySelector(".tree-label.selected")?.textContent).toContain("Device D");

    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(2);
    expect(apiMock.saveProject).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    window.localStorage.clear();
  });

  it("keeps the dirty tree and reports an authoritative refresh failure after Save", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = { ...baseTree(), can_undo: true, is_modified: true };
    apiMock.openProject.mockResolvedValue(dirty);
    apiMock.currentProject.mockRejectedValue(new Error("current project unavailable"));
    const root = await renderApp();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector('[role="alert"]')?.textContent)
      .toContain("current project unavailable");

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("does not refresh or clear dirty state when Save itself fails", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxdb");
    const dirty = { ...baseTree(), can_undo: true, is_modified: true };
    apiMock.openProject.mockResolvedValue(dirty);
    apiMock.saveProject.mockRejectedValueOnce(new Error("disk full"));
    const root = await renderAppOnFreshServer();

    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {
      findButton("Save").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.currentProject).not.toHaveBeenCalled();
    expect(host!.querySelector('[role="alert"]')?.textContent).toContain("disk full");

    await openMenu();
    await act(async () => {
      findButton(enMessages["toolbar.quit"])
        .dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(host!.querySelector(".quit-confirm")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();

    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });
});

// UI-03. History, Help and Import / Export are submenus of File; the original
// buttons keep their handlers, so these tests drive the real App.
describe("App — File submenus (UI-03)", () => {
  async function openMenu() {
    const summary = host!.querySelector<HTMLElement>(".file-menu summary")!;
    await act(async () => summary.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    return host!.querySelector<HTMLDetailsElement>(".file-menu")!;
  }
  const trigger = (id: string) => host!.querySelector<HTMLButtonElement>(`[data-file-submenu-trigger="${id}"]`)!;
  const panel = (id: string) => host!.querySelector<HTMLElement>(`[data-file-submenu-panel="${id}"]`)!;

  it("keeps the File menu open while a submenu opens and closes it after an item runs, once", async () => {
    const root = await renderApp();
    const menu = await openMenu();
    await act(async () => trigger("help").dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 1 })));
    expect(menu.open).toBe(true);
    expect(panel("help").hidden).toBe(false);
    expect(document.body.querySelector(".about-dialog, [role=dialog]")).toBeNull();

    await act(async () => findButton("About KNXBench…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(menu.open).toBe(false);
    expect(document.body.querySelectorAll("[role=dialog]").length).toBe(1);

    // Reopening shows the menu folded, not with the submenu that was open.
    await act(async () => { menu.open = true; await Promise.resolve(); });
    await act(async () => { menu.open = false; await Promise.resolve(); });
    await act(async () => { menu.open = true; await Promise.resolve(); });
    expect(trigger("help").getAttribute("aria-expanded")).toBe("false");
    await act(async () => root.unmount());
  });

  it("shows the same disabled states as before in every submenu when no project is open", async () => {
    const root = await renderApp();
    await openMenu();
    const state = (text: string) => findButton(text).disabled;
    expect(state("Save As…")).toBe(true);
    expect(state("Project history")).toBe(true);
    expect(state("Compare with…")).toBe(true);
    expect(state("Export project…")).toBe(true);
    expect(state("Import selected lines/devices…")).toBe(true);
    expect(state("Export documentation…")).toBe(true);
    expect(state("Open project…")).toBe(false);
    expect(state("About KNXBench…")).toBe(false);
    // The triggers themselves are always available: a submenu is a place, not an action.
    for (const id of ["exchange", "history", "help"]) expect(trigger(id).disabled).toBe(false);
    await act(async () => root.unmount());
  });

  it("offers the browser export only outside the desktop shell, inside Import & export", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const desktop = await renderApp();
    await openMenu();
    expect(panel("exchange").textContent).not.toContain("Export project…");
    await act(async () => desktop.unmount());
    host!.remove();
    filePickerMock.isTauri.mockReturnValue(false);
    const web = await renderApp();
    await openMenu();
    expect(panel("exchange").textContent).toContain("Export project…");
    expect(panel("history").textContent).not.toContain("Export project…");
    await act(async () => web.unmount());
  });

  it("shows no separator before Logout and Quit when neither is offered", async () => {
    const root = await renderApp();
    await openMenu();
    expect(host!.querySelectorAll(".file-menu-content > .file-menu-separator").length).toBe(1);
    await act(async () => root.unmount());
  });

  it("separates Logout and Quit from the submenus when a session exists", async () => {
    const root = await renderApp(undefined, { required: true, logout: vi.fn() });
    await openMenu();
    expect(host!.querySelectorAll(".file-menu-content > .file-menu-separator").length).toBe(2);
    await act(async () => root.unmount());
  });

  it("labels every submenu in German", async () => {
    saveUiLanguage(settingsStorage, "de");
    const root = await renderApp();
    await openMenu();
    expect([...host!.querySelectorAll(".file-submenu-trigger > span:first-child")].map((n) => n.textContent))
      .toEqual([deMessages["fileMenu.exchange"], deMessages["fileMenu.history"], deMessages["fileMenu.help"]]);
    await act(async () => root.unmount());
  });
});

// T01b / ADR-0026. The logout control is the only thing `App` learns from
// the auth gate, and the only interesting thing about it is when it is
// absent: a server started without a password, and the desktop shell,
// both report `required: false` and must show no way to end a session that
// does not exist.
describe("App — the logout control (T01b)", () => {
  async function openMenu() {
    const summary = host!.querySelector<HTMLElement>(".file-menu summary")!;
    await act(async () => summary.dispatchEvent(new MouseEvent("click", { bubbles: true })));
  }

  it("offers no logout when the gate reports no session at all", async () => {
    const root = await renderApp(undefined, { required: false, logout: vi.fn() });
    await openMenu();

    expect(host!.querySelector(".file-menu-logout")).toBeNull();
    expect(host!.textContent).not.toContain(enMessages["toolbar.logout"]);

    await act(async () => root.unmount());
  });

  it("offers no logout when nothing told it about a session", async () => {
    // How the desktop shell and every existing test render `App`: no
    // `session` prop at all.
    const root = await renderApp();
    await openMenu();

    expect(host!.querySelector(".file-menu-logout")).toBeNull();

    await act(async () => root.unmount());
  });

  it("offers logout, and calls it, when a session exists", async () => {
    const logout = vi.fn();
    const root = await renderApp(undefined, { required: true, logout });
    await openMenu();

    const entry = host!.querySelector<HTMLButtonElement>(".file-menu-logout")!;
    expect(entry.textContent).toBe(enMessages["toolbar.logout"]);

    await act(async () => entry.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(logout).toHaveBeenCalledTimes(1);
    // F1's menu manners apply to this entry like any other: it closes the
    // menu behind it.
    expect(host!.querySelector<HTMLDetailsElement>(".file-menu")!.open).toBe(false);

    await act(async () => root.unmount());
  });
});

// AR08: a protected ETS project asks for its password instead of failing,
// retries the same import with it, and never keeps the password anywhere.
describe("App — project password", () => {
  const passwordRefusal = (kind: string) =>
    Object.assign(new Error("project password needed"), { status: 422, body: { error: "project password needed", kind } });

  async function openProtected() {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/villa.knxproj");
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    return root;
  }

  async function enter(password: string) {
    const input = document.querySelector<HTMLInputElement>('input[type="password"]')!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, password);
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => {
      Array.from(document.querySelectorAll("button")).find((b) => b.textContent === "Import")!.click();
    });
    await act(async () => {});
  }

  it("asks, retries with the password, and loads the project without an error", async () => {
    apiMock.importProject.mockReset();
    apiMock.importProject
      .mockRejectedValueOnce(passwordRefusal("projectPasswordRequired"))
      .mockResolvedValueOnce(baseTree());
    const root = await openProtected();
    expect(document.querySelector('[role="dialog"]')?.textContent).toContain("villa.knxproj");
    // A password refusal is a question, not an error: no toast, no failure banner.
    expect(document.body.textContent).not.toContain("project password needed");
    expect(document.body.textContent).not.toContain("Could not load");
    await enter("s3cret");
    expect(apiMock.importProject).toHaveBeenCalledTimes(2);
    expect(apiMock.importProject.mock.calls[0]).toHaveLength(2);
    expect(apiMock.importProject.mock.calls[1][0]).toBe("/tmp/villa.knxproj");
    expect(apiMock.importProject.mock.calls[1][2]).toBe("s3cret");
    expect(document.querySelector('input[type="password"]')).toBeNull();
    expect(host!.querySelector(".project-explorer")).not.toBeNull();
    expect(JSON.stringify(window.localStorage)).not.toContain("s3cret");
    root.unmount();
  });

  it("never asks for a password when opening a native project", async () => {
    apiMock.openProject.mockReset();
    apiMock.openProject.mockRejectedValueOnce(passwordRefusal("projectPasswordRequired"));
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/villa.knxdb");
    const root = await renderApp();
    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    expect(document.querySelector('input[type="password"]')).toBeNull();
    expect(apiMock.openProject).toHaveBeenCalledTimes(1);
    expect(apiMock.importProject).not.toHaveBeenCalled();
    root.unmount();
  });

  it("asks again after a wrong password and stops quietly on cancel", async () => {
    apiMock.importProject.mockReset();
    apiMock.importProject
      .mockRejectedValueOnce(passwordRefusal("projectPasswordRequired"))
      .mockRejectedValueOnce(passwordRefusal("projectPasswordWrong"));
    const root = await openProtected();
    await enter("guess");
    expect(document.body.textContent).toContain("was not accepted");
    await act(async () => {
      Array.from(document.querySelectorAll("button")).find((b) => b.textContent === "Cancel")!.click();
    });
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    expect(document.body.textContent).not.toContain("project password needed");
    expect(document.body.textContent).not.toContain("Could not load");
    expect(apiMock.importProject).toHaveBeenCalledTimes(2);
    expect(host!.querySelector(".project-explorer")).toBeNull();
    root.unmount();
  });
});

// AR18 independent review F1: File › Open / Import used to replace a project
// with unsaved edits without a word. They now ask first, like Quit does.
describe("App — unsaved edits before opening another project", () => {
  const unsavedRefusal = () =>
    Object.assign(new Error("the open project has unsaved changes"), {
      status: 409,
      body: { error: "the open project has unsaved changes", kind: "projectUnsavedChanges" },
    });

  async function openDirtyProject() {
    apiMock.openProject.mockReset();
    apiMock.importProject.mockReset();
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/current.knxdb");
    apiMock.openProject.mockResolvedValueOnce(treeAt({ ...baseTree(), is_modified: true }, 1));
    const root = await renderApp();
    await act(async () => {
      findButton("Open (.knxdb)…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    expect(apiMock.openProject).toHaveBeenCalledTimes(1);
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/other.knxproj");
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    return root;
  }

  const dialog = () => document.querySelector<HTMLElement>(".replace-confirm");
  const click = async (text: string) => {
    await act(async () => {
      Array.from(dialog()!.querySelectorAll("button")).find((b) => b.textContent === text)!.click();
    });
    await act(async () => {});
  };

  it("asks before importing over unsaved edits and sends nothing on cancel", async () => {
    const root = await openDirtyProject();
    expect(dialog()?.textContent).toContain(enMessages["replace.message"]);
    expect(dialog()?.textContent).toContain("other.knxproj");
    expect(apiMock.importProject).not.toHaveBeenCalled();
    await click(enMessages["replace.cancel"]);
    expect(dialog()).toBeNull();
    expect(apiMock.importProject).not.toHaveBeenCalled();
    root.unmount();
  });

  it("discards only on the explicit button, and says so on the wire", async () => {
    const root = await openDirtyProject();
    apiMock.importProject.mockResolvedValueOnce(baseTree());
    await click(enMessages["replace.discard"]);
    expect(dialog()).toBeNull();
    expect(apiMock.importProject).toHaveBeenCalledTimes(1);
    const [path, , password, discard] = apiMock.importProject.mock.calls[0];
    expect([path, password, discard]).toEqual(["/tmp/other.knxproj", undefined, true]);
    root.unmount();
  });

  it("saves first and then imports without discarding anything", async () => {
    const root = await openDirtyProject();
    apiMock.saveProject.mockResolvedValueOnce(undefined);
    apiMock.currentProject.mockResolvedValueOnce(treeAt({ ...baseTree(), is_modified: false }, 2));
    apiMock.importProject.mockResolvedValueOnce(baseTree());
    await click(enMessages["replace.save"]);
    expect(apiMock.saveProject).toHaveBeenCalled();
    expect(apiMock.importProject).toHaveBeenCalledTimes(1);
    expect(apiMock.importProject.mock.calls[0]).toHaveLength(2);
    root.unmount();
  });

  it("turns the server's late refusal into the same question, not an error", async () => {
    apiMock.importProject.mockReset();
    apiMock.importProject.mockRejectedValueOnce(unsavedRefusal());
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/other.knxproj");
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    expect(dialog()?.textContent).toContain("other.knxproj");
    expect(document.body.textContent).not.toContain("Could not load");
    root.unmount();
  });

  it("keeps the discard decision for the password retry of the same import", async () => {
    const root = await openDirtyProject();
    apiMock.importProject
      .mockRejectedValueOnce(
        Object.assign(new Error("project password needed"), {
          status: 422,
          body: { error: "project password needed", kind: "projectPasswordRequired" },
        }),
      )
      .mockResolvedValueOnce(baseTree());
    await click(enMessages["replace.discard"]);
    const input = document.querySelector<HTMLInputElement>('input[type="password"]')!;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, "s3cret");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => {
      Array.from(document.querySelectorAll("button")).find((b) => b.textContent === "Import")!.click();
    });
    await act(async () => {});
    expect(apiMock.importProject).toHaveBeenCalledTimes(2);
    expect(apiMock.importProject.mock.calls[1].slice(2)).toEqual(["s3cret", true]);
    root.unmount();
  });

  // The shared dialog's labels are the catalogue's, in this order, so the
  // middle answer can never again render without words.
  it("labels all three answers with what they actually do", async () => {
    const root = await openDirtyProject();
    const labels = Array.from(dialog()!.querySelectorAll("footer button")).map((b) => b.textContent);
    expect(labels).toEqual([enMessages["replace.cancel"], enMessages["replace.discard"], enMessages["replace.save"]]);
    expect(dialog()!.textContent).toContain(enMessages["replace.hint"]);
    root.unmount();
  });

  it("keeps the project and opens nothing when the save-first fails", async () => {
    const root = await openDirtyProject();
    apiMock.saveProject.mockRejectedValueOnce(new Error("disk full"));
    await click(enMessages["replace.save"]);
    expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
    expect(apiMock.importProject).not.toHaveBeenCalled();
    expect(dialog()).not.toBeNull();
    root.unmount();
  });

  it("keeps the project and opens nothing when the save raced a newer edit", async () => {
    const root = await openDirtyProject();
    apiMock.saveProject.mockResolvedValueOnce(undefined);
    apiMock.currentProject.mockResolvedValueOnce(treeAt({ ...baseTree(), is_modified: true }, 2));
    await click(enMessages["replace.save"]);
    expect(apiMock.importProject).not.toHaveBeenCalled();
    expect(dialog()).not.toBeNull();
    root.unmount();
  });

  it("keeps the project and opens nothing when the Save-As picker is cancelled", async () => {
    apiMock.importProject.mockReset();
    apiMock.saveProjectAs.mockClear();
    filePickerMock.pickSavePath.mockClear();
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/first.knxproj");
    // An imported project has no .knxdb yet, so "save first" asks where.
    apiMock.importProject.mockResolvedValueOnce(treeAt({ ...baseTree(), is_modified: true }, 1));
    const root = await renderApp();
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/other.knxproj");
    await act(async () => {
      findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
    await act(async () => {});
    expect(dialog()).not.toBeNull();
    filePickerMock.pickSavePath.mockResolvedValueOnce(null);
    await click(enMessages["replace.save"]);
    expect(filePickerMock.pickSavePath).toHaveBeenCalled();
    expect(apiMock.saveProjectAs).not.toHaveBeenCalled();
    expect(apiMock.importProject).toHaveBeenCalledTimes(1);
    expect(dialog()).not.toBeNull();
    root.unmount();
  });

  // A decision withdrawn while its save is still on the wire stays
  // withdrawn: the save may land, the other project must not open.
  for (const withdraw of ["keep-editing button", "Escape"] as const) {
    it(`does not open the other project after a save-first withdrawn by ${withdraw}`, async () => {
      const root = await openDirtyProject();
      let finishSave!: () => void;
      apiMock.saveProject.mockImplementationOnce(() => new Promise<void>((resolve) => { finishSave = resolve; }));
      apiMock.currentProject.mockResolvedValueOnce(treeAt({ ...baseTree(), is_modified: false }, 2));
      await click(enMessages["replace.save"]);
      expect(dialog()!.querySelector<HTMLButtonElement>(".quit-confirm-save")!.textContent).toBe(enMessages["quit.saving"]);
      if (withdraw === "Escape") {
        await act(async () => {
          dialog()!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
        });
      } else {
        await click(enMessages["replace.cancel"]);
      }
      expect(dialog()).toBeNull();
      await act(async () => finishSave());
      await act(async () => {});
      expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
      expect(apiMock.importProject).not.toHaveBeenCalled();
      root.unmount();
    });
  }
});

describe("App — the first-run guide on request (ADR-0084)", () => {
  // The start-up decision needs an acknowledged settings record, which this
  // file never serves, so the guide only appears when asked for; its timing
  // rules are `useOnboardingGuide.test.tsx`'s. What is pinned here is the
  // wiring: the File menu opens it, and a task button reaches the real
  // workspace through the palette's command context.
  it("opens from the File menu and its product-data task lands in the catalog workspace", async () => {
    const root = await renderApp();
    expect(host!.querySelector(".onboarding-guide")).toBeNull();
    await act(async () => findButton(enMessages["command.showIntroduction"]).click());
    await act(async () => { await Promise.resolve(); await Promise.resolve(); });
    const guide = document.querySelector<HTMLElement>(".onboarding-guide");
    expect(guide).not.toBeNull();
    // `serverVersion` answers "0.0.0-test" in this file: a pre-release whose
    // label names no stage — which is also why it never opens by itself.
    expect(guide!.querySelector(".onboarding-stage")?.textContent).toBe(enMessages["programmingConsent.stage.preRelease"]);

    const next = () => Array.from(guide!.querySelectorAll("button")).find((b) => b.textContent === enMessages["onboarding.next"])!;
    await act(async () => next().click());
    await act(async () => next().click());
    const task = Array.from(guide!.querySelectorAll<HTMLButtonElement>(".onboarding-task"))
      .find((b) => b.textContent?.includes(enMessages["onboarding.task.productData.title"]))!;
    await act(async () => task.click());
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 50)); });

    expect(document.querySelector(".onboarding-guide")).toBeNull();
    expect(host!.querySelector(".workbench-center .catalog-workspace")).not.toBeNull();
    await act(async () => root.unmount());
  });
});

// ADR-0089: an ETS import reports the import report's own counts.
describe("App — achievement events from loading a project", () => {
  async function load(path: string, button = "Open project…"): Promise<{ seen: AchievementEvent[]; root: { unmount(): void } }> {
    filePickerMock.pickOpenPath.mockResolvedValue(path);
    const seen: AchievementEvent[] = [];
    const stop = subscribeAchievementEvents((event) => seen.push(event));
    const root = await renderApp();
    try {
      await act(async () => {
        findButton(button).dispatchEvent(new MouseEvent("click", { bubbles: true }));
      });
      await act(async () => {});
    } finally {
      stop();
    }
    return { seen, root };
  }

  it("reports an ETS import with its losses, notices and devices", async () => {
    apiMock.importProject.mockReset().mockResolvedValue({ ...treeWithDevice(), errors: 2, warnings: 5 });
    const { seen, root } = await load("/tmp/villa.knxproj");
    expect(seen.filter((event) => event.type === "etsImported")).toEqual([
      { type: "etsImported", lostItems: 2, notices: 5, deviceCount: 1, passwordProtected: false },
    ]);
    // The opened project is measured too (counting itself: achievementObservation.test.ts).
    expect(seen.filter((event) => event.type === "projectObserved").at(-1)).toMatchObject({ groupAddressCount: 0 });
    await act(async () => root.unmount());
  });

  it("says when the imported project needed its password", async () => {
    const refusal = Object.assign(new Error("project password needed"), {
      status: 422,
      body: { error: "project password needed", kind: "projectPasswordRequired" },
    });
    apiMock.importProject.mockReset().mockRejectedValueOnce(refusal).mockResolvedValueOnce(baseTree());
    const seen: AchievementEvent[] = [];
    const stop = subscribeAchievementEvents((event) => seen.push(event));
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/villa.knxproj");
    const root = await renderApp();
    try {
      await act(async () => {
        findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true }));
      });
      await act(async () => {});
      const input = document.querySelector<HTMLInputElement>('input[type="password"]')!;
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, "s3cret");
        input.dispatchEvent(new Event("input", { bubbles: true }));
      });
      await act(async () => {
        Array.from(document.querySelectorAll("button")).find((b) => b.textContent === "Import")!.click();
      });
      await act(async () => {});
    } finally {
      stop();
    }
    expect(seen.filter((event) => event.type === "etsImported")).toEqual([
      { type: "etsImported", lostItems: 0, notices: 0, deviceCount: 0, passwordProtected: true },
    ]);
    // The password itself never travels on the achievement channel.
    expect(JSON.stringify(seen)).not.toContain("s3cret");
    await act(async () => root.unmount());
  });

  it("does not call opening a KNXBench project an ETS import", async () => {
    apiMock.openProject.mockReset().mockResolvedValue(baseTree());
    const { seen, root } = await load("/tmp/house.knxdb", "Open (.knxdb)…");
    expect(seen.some((event) => event.type === "projectOpened")).toBe(true);
    expect(seen.some((event) => event.type === "etsImported")).toBe(false);
    await act(async () => root.unmount());
  });
});


describe("App — WP-27 editor comparison", () => {
  function project(): ProjectTree {
    const base = treeWithDevice();
    return { ...base, server_incarnation: "editor-compare", project_incarnation: 7,
      snapshot_revision: 1, comparison_revisions: { 42: 3, 43: 1 }, installations: base.installations.map((installation) => ({
        ...installation, unassigned: [...installation.unassigned.map((device) => ({ ...device, address: "1.1.42" })),
          { id: 43, name: "Other device", address: "1.1.43", description: null, com_object_count: 0 }],
      })) };
  }
  function result(): BoundDeviceComparison {
    return { serverIncarnation: "editor-compare", projectIncarnation: 7, deviceId: 42, comparisonRevision: 3,
      address: "1.1.42", deviceName: "Device D", programId: "A", written: false, partial: false, mask: 0x0701,
      manufacturer: 0x83, same: true, octets: 1, differingOctets: 0, changes: [],
      loadStates: [{ machine: "Application", state: "Loaded" }], outdated: false,
      decoded: [{ kind: "raw", label: "", address: 0x4000, project: "21", device: "21", reason: null }] };
  }
  async function openEditor() {
    apiMock.currentProject.mockResolvedValue(project());
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), address: "1.1.42" });
    apiMock.deviceCatalog.mockResolvedValue({ schemaVersion: 1, serverIncarnation: "editor-compare", snapshotRevision: 1, devices: [] });
    const root = await renderApp();
    await act(async () => findButton("Devices").click());
    await act(async () => host!.querySelectorAll<HTMLInputElement>(".devices-table tbody input[type=checkbox]")[1].click());
    const filter = host!.querySelector<HTMLInputElement>(".devices-toolbar input[type=search]")!;
    await act(async () => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(filter, "Device D");
      filter.dispatchEvent(new Event("input", { bubbles: true })); });
    await act(async () => host!.querySelector<HTMLButtonElement>(".devices-table tbody .table-select")!.click());
    return root;
  }
  function compare() { return [...host!.querySelectorAll<HTMLButtonElement>(".device-workspace .workspace-heading-actions button")]
    .find((button) => button.textContent === "Compare")!; }
  function dialogButton(text: string) { return [...document.querySelectorAll<HTMLButtonElement>(".device-comparison-dialog button")]
    .find((button) => button.textContent === text)!; }
  async function gateway(value: string) {
    const input = document.querySelector<HTMLInputElement>(".comparison-gateway")!;
    await act(async () => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, value);
      input.dispatchEvent(new Event("input", { bubbles: true })); });
    return input;
  }
  beforeEach(() => apiMock.compareDevice.mockReset());
  afterEach(() => apiMock.deviceCatalog.mockResolvedValue({ schemaVersion: 1, serverIncarnation: null, snapshotRevision: null, devices: [] }));

  it("retains gateway draft and modal identity while Settings, Log, Monitor and unrelated views own foreground", async () => {
    const root = await openEditor();
    try {
      await act(async () => compare().click());
      const dialog = document.querySelector(".device-comparison-dialog")!;
      const input = await gateway("192.0.2.42:3671");
      await act(async () => input.focus());
      await act(async () => host!.querySelector<HTMLButtonElement>('.settings-navigation button')!.click());
      expect(dialog.closest("[hidden]")).not.toBeNull();
      const back = findButton("Back to previous view");
      expect(back.closest("[inert]")).toBeNull();
      await act(async () => back.focus()); expect(document.activeElement).toBe(back);
      await act(async () => back.click());
      expect(document.querySelector(".device-comparison-dialog")).toBe(dialog);
      expect(input.value).toBe("192.0.2.42:3671"); expect(document.activeElement).toBe(input);
      for (const view of ["Log", "Bus monitor", "Overview"]) {
        await act(async () => findButton(view).click());
        expect(dialog.closest("[hidden]")).not.toBeNull();
        expect(findButton("Devices").closest("[inert]")).toBeNull();
        await act(async () => findButton("Devices").click());
        expect(document.querySelector(".device-comparison-dialog")).toBe(dialog);
        expect(dialog.closest("[hidden]")).toBeNull(); expect(input.value).toBe("192.0.2.42:3671");
        expect(document.activeElement).toBe(input);
      }
      expect(document.querySelectorAll("#comparison-title")).toHaveLength(1);
      expect(apiMock.compareDevice).not.toHaveBeenCalled();
    } finally { await act(async () => root.unmount()); }
  });

  it("validates gateway and shares a retained running read, Stop and result between editor and table", async () => {
    let settle!: (value: ReturnType<typeof result>) => void;
    apiMock.compareDevice.mockReturnValue(new Promise<ReturnType<typeof result>>((resolve) => { settle = resolve; }));
    const root = await openEditor();
    try {
      await act(async () => compare().click());
      for (const invalid of ["", "192.0.2.10:65536"]) {
        await gateway(invalid);
        await act(async () => dialogButton("Confirm read-only comparison").click());
        expect(document.querySelector(".device-comparison-dialog [role=alert]")).not.toBeNull();
        expect(apiMock.compareDevice).not.toHaveBeenCalled();
      }
      await gateway("192.0.2.10:3671");
      await act(async () => dialogButton("Confirm read-only comparison").click());
      expect(apiMock.compareDevice).toHaveBeenCalledExactlyOnceWith("1.1.42", "192.0.2.10:3671",
        { serverIncarnation: "editor-compare", projectIncarnation: 7, deviceId: 42, comparisonRevision: 3 });
      expect(compare().disabled).toBe(true);
      const dialog = document.querySelector(".device-comparison-dialog");
      await act(async () => findButton("Devices").click());
      expect(document.querySelector(".device-comparison-dialog")).toBe(dialog);
      expect([...host!.querySelectorAll<HTMLButtonElement>(".device-comparison-actions button")].every((button) => button.disabled)).toBe(true);
      await act(async () => dialogButton("Cancel").click());
      expect(dialog?.textContent).toContain(enMessages["compare.stopping"]);
      await act(async () => host!.querySelector<HTMLButtonElement>(".devices-table .table-select")!.click());
      expect(compare().disabled).toBe(true); expect(apiMock.compareDevice).toHaveBeenCalledTimes(1);
      await act(async () => settle(result()));
      expect(compare().disabled).toBe(false);
      expect(dialog?.querySelector(".comparison-tag")?.textContent).toBe("Synced");
      await act(async () => dialogButton("Close").click());
      await act(async () => findButton("Devices").click());
      expect(host!.querySelector(".devices-table .comparison-tag")?.textContent).toBe("Synced");
      await act(async () => host!.querySelector<HTMLButtonElement>(".devices-table .comparison-tag")!.click());
      expect(document.querySelectorAll(".device-comparison-dialog")).toHaveLength(1);
      expect(document.querySelector(".comparison-decoded")).not.toBeNull();
      expect(apiMock.compareDevice).toHaveBeenCalledTimes(1);
    } finally { await act(async () => { settle(result()); }); await act(async () => root.unmount()); }
  });

  it("requires separate adoption confirmation and publishes the acknowledged tree to editor and table", async () => {
    const observed: BoundDeviceComparison = { ...result(), observationToken: "o".repeat(64), same: false, differingOctets: 1,
      changes: [{ address: 0x4000, segment: null, project: [0x21], device: [0x22] }],
      decoded: [{ index: 0, adoptable: true, kind: "parameter", label: "Delay", address: 0x4000,
        project: "21", device: "22", reason: null }, { ...result().decoded[0], device: "22" }] };
    apiMock.compareDevice.mockResolvedValue(observed);
    comparisonAdoption.previewComparisonAdoption.mockResolvedValue({ previewToken: "p".repeat(64),
      selected: [0], changed: true, rows: observed.decoded, linkChanges: [], expiresInSeconds: 120 });
    const adopted = { ...project(), snapshot_revision: 2, can_undo: true, is_modified: true, comparison_revisions: { 42: 4 } };
    comparisonAdoption.applyComparisonAdoption.mockResolvedValue({ changed: true, tree: adopted });
    apiMock.undo.mockResolvedValue({ ...adopted, snapshot_revision: 3, can_redo: true, comparison_revisions: { 42: 5 } });
    const root = await openEditor();
    try {
      await act(async () => compare().click()); await gateway("192.0.2.10:3671");
      await act(async () => dialogButton("Confirm read-only comparison").click());
      const panel = document.querySelector(".comparison-adoption")!;
      await act(async () => panel.querySelector<HTMLInputElement>(".comparison-decoded input")!.click());
      await act(async () => dialogButton(enMessages["compare.adoption.preview"]).click());
      expect(comparisonAdoption.previewComparisonAdoption).toHaveBeenCalledExactlyOnceWith("o".repeat(64), [0]);
      const apply = dialogButton(enMessages["compare.adoption.apply"]);
      expect(apply.disabled).toBe(true); expect(comparisonAdoption.applyComparisonAdoption).not.toHaveBeenCalled();
      await act(async () => panel.querySelector<HTMLInputElement>(".comparison-adoption-review input")!.click());
      await act(async () => apply.click());
      expect(comparisonAdoption.applyComparisonAdoption).toHaveBeenCalledExactlyOnceWith("p".repeat(64));
      expect(document.querySelector(".comparison-results .comparison-tag")?.textContent).toBe("Outdated");
      expect(apiMock.deviceDetail).toHaveBeenCalledTimes(2);
      expect(host!.querySelector(".device-workspace h2")?.textContent).toBe("Device D");
      await act(async () => dialogButton("Close").click());
      await act(async () => findButton("Devices").click());
      expect(host!.querySelector(".devices-table .comparison-tag")?.textContent).toBe("Outdated");
      await act(async () => host!.querySelector<HTMLButtonElement>('[aria-label="Undo"]')!.click());
      expect(apiMock.undo).toHaveBeenCalledTimes(1);
      expect(host!.querySelector(".devices-table .comparison-tag")?.textContent).toBe("Outdated");
      expect(apiMock.compareDevice).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); }
  });

  it.each(["en", "de"] as const)("%s opens a frozen one-device review beside Download without reading the bus", async (language) => {
    const m = language === "en" ? enMessages : deMessages;
    await act(async () => setSetting("uiLanguage", language));
    const project = { ...treeWithDevice(), server_incarnation: "editor-compare", project_incarnation: 7,
      snapshot_revision: 1, comparison_revisions: { 42: 3 } };
    apiMock.currentProject.mockResolvedValue(project);
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), address: "1.1.42" });
    const root = await renderApp();
    try {
      await act(async () => findButton(m["workbench.devices"]).click());
      await act(async () => host!.querySelector<HTMLButtonElement>(".devices-table tbody .table-select")!.click());
      const actions = host!.querySelector(".device-workspace .workspace-heading-actions")!;
      const compare = [...actions.querySelectorAll("button")].find((button) => button.textContent === m["compare.one"]);
      expect(compare, "the real editor must offer Compare next to Download").toBeTruthy();
      expect(apiMock.compareDevice).not.toHaveBeenCalled();
      await act(async () => compare!.click());
      expect(document.querySelectorAll(".device-comparison-dialog")).toHaveLength(1);
      expect([...document.querySelectorAll(".comparison-targets li")].map((item) => item.textContent)).toEqual(["1.1.42 — Device D"]);
      expect(apiMock.compareDevice).not.toHaveBeenCalled();
      await act(async () => [...document.querySelectorAll<HTMLButtonElement>(".device-comparison-dialog button")]
        .find((button) => button.textContent === m["deviceChecks.cancel"])!.click());
      expect(document.querySelector(".device-comparison-dialog")).toBeNull();
      expect(apiMock.compareDevice).not.toHaveBeenCalled();
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — Devices navigation", () => {
  it("removes stale editable details when a snapshot refresh cannot find the selected device", async () => {
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), id: 1, name: "Device A" });
    const original = treeWithDragTargets(); original.can_undo = true;
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb"); apiMock.openProject.mockResolvedValue(original);
    const root = await renderApp();
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
    await act(async () => findButton("Topology").click());
    await act(async () => host!.querySelector<HTMLButtonElement>(".diagram-device")!.click());
    const removed = treeWithDragTargets(); removed.installations[0].topology[0].lines[0].devices = [];
    apiMock.undo.mockResolvedValueOnce(removed); apiMock.deviceDetail.mockRejectedValueOnce(new Error("device not found"));
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-label="Undo"]')!.click());
    expect(host!.querySelector(".device-workspace"), "a missing selected device cannot retain editable fields").toBeNull();
    await act(async () => root.unmount());
  });

  it("does not offer a device list with no project open", async () => {
    const root = await renderApp();
    expect(findButton("Devices").disabled).toBe(true);
    await act(async () => root.unmount());
  });

  it("drops deleted ids from a preserved device multi-selection on a new snapshot", async () => {
    const original = treeWithDragTargets(); original.can_undo = true;
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue(original);
    const root = await renderApp();
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
    await act(async () => findButton("Devices").click());
    await act(async () => host!.querySelector<HTMLInputElement>(".devices-table tbody input")!.click());
    expect(host!.querySelector(".bulk-action-toolbar")).not.toBeNull();
    const removed = treeWithDragTargets(); removed.installations[0].topology[0].lines[0].devices = [];
    apiMock.undo.mockResolvedValueOnce(removed);
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-label="Undo"]')!.click());
    expect(host!.querySelector(".bulk-action-toolbar"), "deleted ids cannot remain bulk-action targets").toBeNull();
    await act(async () => root.unmount());
  });

  it("opens a device from a group-address link and returns to that address", async () => {
    const project = treeWithDragTargets();
    project.installations[0].group_addresses = [{ id: 500, name: "Kitchen light", address: "1/1/1",
      range: null, dpts: [], links: [{ device_id: 1, device_name: "Device A", device_address: null,
        com_object_id: 20, com_object_number: 1, com_object_name: "Switch", direction: "Receive" }] }];
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue(project);
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), id: 1, name: "Device A" });
    const root = await renderApp();
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
    await act(async () => findButton("Group addresses").click());
    // Issue #11: address lists start closed.
    await act(async () => findButton("Expand all").click());
    await act(async () => host!.querySelector<HTMLButtonElement>(".address-table .table-select")!.click());
    const link = host!.querySelector<HTMLButtonElement>(".address-links-panel .device-link");
    expect(link, "the linked project device must be a navigation button").not.toBeNull();
    await act(async () => link!.click());
    expect(host!.querySelector(".device-workspace h2")?.textContent).toBe("Device A");
    await act(async () => findButton("← Back").click());
    expect(host!.querySelector(".address-links-panel")?.textContent).toContain("1/1/1");
    await act(async () => root.unmount());
  });

  it("opens the device list from the dashboard device count", async () => {
    const root = await openDragProject();
    const count = host!.querySelector<HTMLButtonElement>(".dashboard .devices-count-link");
    expect(count, "dashboard count must link to all project devices").not.toBeNull();
    await act(async () => count!.click());
    expect(host!.querySelector(".devices-workspace")?.closest("[hidden]")).toBeNull();
    await act(async () => root.unmount());
  });

  it("opens the project-wide device list from the left navigation", async () => {
    const root = await openDragProject();
    await act(async () => findButton("Devices").click());
    expect(host!.querySelector(".devices-workspace h1")?.textContent).toBe("Devices");
    expect(host!.querySelectorAll(".devices-table tbody tr")).toHaveLength(1);
    expect(host!.querySelector(".devices-table")?.textContent).toContain("Device A");
    expect(host!.querySelector('.workbench-navigation button[aria-current="page"]')?.textContent).toBe("Devices");
    await act(async () => root.unmount());
  });

  it("replaces topology with the device editor and returns to the original view", async () => {
    apiMock.deviceDetail.mockResolvedValue({ ...deviceDetailFixture(), id: 1, name: "Device A" });
    const root = await openDragProject();
    await act(async () => findButton("Topology").click());
    await act(async () => host!.querySelector<HTMLButtonElement>(".diagram-device")!.click());
    expect(host!.querySelector(".workbench-center .device-workspace h2")?.textContent).toBe("Device A");
    expect(host!.querySelector(".workbench-center .structure-workspace")).toBeNull();
    expect(host!.querySelector('.workbench-navigation button[aria-current="page"]')?.textContent).toBe("Devices");
    await act(async () => findButton("← Back").click());
    expect(host!.querySelector(".workbench-center .structure-workspace h1")?.textContent).toBe("Topology");
    expect(host!.querySelector(".workbench-center .device-workspace")).toBeNull();
    await act(async () => root.unmount());
  });
});


describe("App project-history restore publication", () => {
  it("resets scoped device navigation after restore even when an in-flight Save acknowledges a newer revision first", async () => {
    const initial = treeFromProcess(treeWithDevice(), "history-parent", 5);
    initial.can_undo = true; initial.is_modified = true;
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue(initial);
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    const history = {
      formatVersion: 1, persistence: "native", serverIncarnation: "history-parent", snapshotRevision: 5,
      generation: 3, undoSteps: 1, redoSteps: 0, totalBytes: 300000,
      limits: { maxImageBytes: 67108864, maxHistoryBytes: 536870912, maxStackStates: 256, maxVersions: 256 },
      versions: [{ id: 2, createdAt: "2026-10-09T07:00:00.000Z", reason: "named", label: "Before changes", bytes: 100000, imageHash: "a".repeat(64) }],
      project: initial,
    };
    apiMock.projectHistory.mockResolvedValue(history);
    let saveDone!: (tree: ProjectTree) => void;
    let restoreDone!: (response: typeof history) => void;
    apiMock.saveProject.mockReturnValueOnce(new Promise<ProjectTree>((done) => { saveDone = done; }));
    apiMock.restoreProjectVersion.mockReturnValueOnce(new Promise<typeof history>((done) => { restoreDone = done; }));
    const root = await renderApp();
    try {
      await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
      await expandExplorer();
      await act(async () => findButton("Device D").click());
      expect(host!.querySelector(".device-workspace")).not.toBeNull();
      await act(async () => findButton("Save").click());
      await act(async () => findButton(enMessages["projectHistory.title"]).click());
      const historyButton = (name: string) => [...document.querySelectorAll<HTMLButtonElement>(".project-history-panel button")].find((button) => button.textContent === name)!;
      await act(async () => historyButton(enMessages["projectHistory.restore"]).click());
      await act(async () => historyButton(enMessages["projectHistory.confirmRestore"]).click());
      expect(document.querySelector("[data-project-history-busy]")).not.toBeNull();
      const latest = treeFromProcess(baseTree(), "history-parent", 7);
      latest.warnings = 9;
      apiMock.currentProject.mockResolvedValueOnce(latest);
      await act(async () => saveDone(latest));
      const restored = treeFromProcess(treeWithDevice(), "history-parent", 6);
      await act(async () => restoreDone({ ...history, snapshotRevision: 6, generation: 4, undoSteps: 0, project: restored }));
      expect(document.querySelector(".project-history-panel")).toBeNull();
      expect(host!.querySelector(".device-workspace")).toBeNull();
      expect(host!.querySelector(".dashboard")).not.toBeNull();
      expect(host!.querySelector(".devices-count-link")?.textContent).toBe("0");
      expect(apiMock.restoreProjectVersion).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — Fill missing names entry", () => {
  it("opens the missing-name wizard from the File menu once a project is open", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue(treeFromProcess(baseTree(), "names-parent", 3));
    const root = await renderApp();
    try {
      expect(findButton(enMessages["missingNames.palette"]).disabled).toBe(true);
      await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
      expect(document.querySelector(".missing-names-panel")).toBeNull();
      await act(async () => findButton(enMessages["missingNames.palette"]).click());
      expect(document.querySelector(".missing-names-panel")).not.toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalled();
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — automatic missing-name wizard (WP-51.3b)", () => {
  const candidates = { items: [{ target: { kind: "device", id: 1 } }] } as unknown as MissingNameScan;
  const none = { items: [] } as unknown as MissingNameScan;
  const panel = () => document.querySelector(".missing-names-panel");
  const later = () => document.querySelector<HTMLButtonElement>("[data-missing-later]");
  // Drop queued answers a closed wizard never asked for, so they cannot leak into the next test.
  afterEach(() => {
    missingNamesScanMock.mockReset();
    missingNamesScanMock.mockImplementation(() => new Promise(() => {}));
  });
  async function openProject(scan: () => Promise<MissingNameScan>) {
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxdb");
    apiMock.openProject.mockResolvedValue({ ...treeFromProcess(baseTree(), "auto-parent", 3), project_incarnation: 1 });
    // First the automatic check, then the wizard's own scan; a failed one leaves the wizard idle.
    missingNamesScanMock.mockImplementationOnce(scan)
      .mockImplementationOnce(() => Promise.reject(new Error("wizard scan")));
    const root = await renderApp();
    await act(async () => host!.querySelector<HTMLButtonElement>('[aria-labelledby="welcome-native-title"]')!.click());
    return root;
  }

  it("opens with Later after a project with candidates loads, once per project session", async () => {
    const root = await openProject(async () => candidates);
    try {
      expect(missingNamesScanMock).toHaveBeenCalledWith({ offset: 0, limit: 1 });
      expect(panel()).not.toBeNull();
      await act(async () => later()!.click());
      expect(panel()).toBeNull();
      // A manual reopen shows no Later and does not re-arm the automatic open.
      await act(async () => findButton(enMessages["missingNames.palette"]).click());
      expect(panel()).not.toBeNull();
      expect(later()).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("returns focus to the command entry when Later closes the automatic wizard (51.5c)", async () => {
    const root = await openProject(async () => candidates);
    try {
      expect(panel()).not.toBeNull();
      await act(async () => later()!.click());
      expect(panel()).toBeNull();
      expect(document.activeElement).toBe(host!.querySelector(".command-entry"));
    } finally { await act(async () => root.unmount()); }
  });

  it("returns focus to the command entry when Close ends the automatic wizard (51.5c)", async () => {
    const root = await openProject(async () => candidates);
    try {
      await act(async () => findButton(enMessages["missingNames.close"]).click());
      expect(panel()).toBeNull();
      expect(document.activeElement).toBe(host!.querySelector(".command-entry"));
    } finally { await act(async () => root.unmount()); }
  });

  it("scans afresh on a manual reopen, so closed drafts are not carried over (51.5c)", async () => {
    const root = await openProject(async () => candidates);
    try {
      await act(async () => later()!.click());
      missingNamesScanMock.mockClear();
      await act(async () => findButton(enMessages["missingNames.palette"]).click());
      expect(panel()).not.toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); }
  });

  it("stays closed when the project has no candidate", async () => {
    const root = await openProject(async () => none);
    try {
      expect(missingNamesScanMock).toHaveBeenCalledTimes(1);
      expect(panel()).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("stays closed and silent when the scan fails", async () => {
    const root = await openProject(async () => { throw new Error("scan offline"); });
    try {
      expect(panel()).toBeNull();
      expect(document.body.textContent).not.toContain("scan offline");
    } finally { await act(async () => root.unmount()); }
  });

  it("stays closed when another overlay opened before the scan answered", async () => {
    let answer!: (scan: MissingNameScan) => void;
    const root = await openProject(() => new Promise((resolve) => { answer = resolve; }));
    try {
      await act(async () => {
        window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", ctrlKey: true, bubbles: true }));
      });
      expect(host!.querySelector(".search-panel")).not.toBeNull();
      await act(async () => answer(candidates));
      expect(panel()).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  // Deferred scans answering while a modal surface App does not flag itself is up.
  async function pendingScan() {
    let answer!: (scan: MissingNameScan) => void;
    const root = await openProject(() => new Promise((resolve) => { answer = resolve; }));
    return { root, answer: (scan: MissingNameScan) => answer(scan) };
  }

  it("stays closed when the report dialog opened before the scan answered", async () => {
    const { root, answer } = await pendingScan();
    try {
      await act(async () => host!.querySelector<HTMLButtonElement>("[data-report-problem-open=menu]")!.click());
      expect(document.querySelector(".report-problem")).not.toBeNull();
      await act(async () => answer(candidates));
      expect(panel()).toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); }
  });

  it("stays closed when the catalogue job dialog opened before the scan answered", async () => {
    const spies = [vi.spyOn(catalogueJobsApi, "admission").mockResolvedValue(activityAdmission),
      vi.spyOn(catalogueJobsApi, "create").mockResolvedValue(activityCatalogueStatus()),
      vi.spyOn(catalogueJobsApi, "upload").mockReturnValue(new Promise(() => {})),
      vi.spyOn(catalogueJobsApi, "status").mockResolvedValue(activityCatalogueStatus())];
    const { root, answer } = await pendingScan();
    try {
      await act(async () => findButton(enMessages["workbench.catalog"]).click());
      const input = host!.querySelector<HTMLInputElement>('.catalog-workspace input[type="file"]')!;
      await act(async () => {
        Object.defineProperty(input, "files", { value: [new File(["x"], "x.knxprod")], configurable: true });
        input.dispatchEvent(new Event("change", { bubbles: true }));
      });
      await act(async () => findButton(enMessages["catalogJob.start"]).click());
      await act(async () => host!.querySelector<HTMLButtonElement>(".catalogue-job-root button")!.click());
      expect(document.querySelector(".catalogue-job-dialog")).not.toBeNull();
      await act(async () => answer(candidates));
      expect(panel()).toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); spies.forEach((spy) => spy.mockRestore()); }
  });

  it("stays closed while the Save As picker is open, which leaves no trace in the DOM", async () => {
    let pick!: (path: string | null) => void;
    filePickerMock.pickSavePath.mockImplementationOnce(() => new Promise((resolve) => { pick = resolve; }));
    const { root, answer } = await pendingScan();
    try {
      await act(async () => findButton(enMessages["toolbar.saveAs"]).click());
      expect(filePickerMock.pickSavePath).toHaveBeenCalledTimes(1);
      expect(document.querySelector('[aria-modal="true"]')).toBeNull();
      await act(async () => answer(candidates));
      expect(panel()).toBeNull();
      await act(async () => pick(null));
      expect(panel()).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("opens automatically after a manual open was closed before the scan answered", async () => {
    const { root, answer } = await pendingScan();
    try {
      await act(async () => findButton(enMessages["missingNames.palette"]).click());
      expect(panel()).not.toBeNull();
      expect(later()).toBeNull();
      await act(async () => findButton(enMessages["missingNames.close"]).click());
      expect(panel()).toBeNull();
      // The manual round trip did not use up the session's automatic open.
      await act(async () => answer(candidates));
      expect(panel()).not.toBeNull();
      expect(later()).not.toBeNull();
    } finally { await act(async () => root.unmount()); }
  });

  it("opens automatically after a completed .knxproj import, once per project session (51.4i)", async () => {
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue({ ...baseTree(), project_incarnation: 1 });
    missingNamesScanMock.mockImplementationOnce(async () => candidates)
      .mockImplementationOnce(() => Promise.reject(new Error("wizard scan")));
    const root = await renderApp();
    try {
      await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
      await act(async () => {});
      expect(apiMock.importProject).toHaveBeenCalled();
      expect(panel()).not.toBeNull();
      expect(later()).not.toBeNull();
      await act(async () => later()!.click());
      expect(panel()).toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalledTimes(2);
    } finally { await act(async () => root.unmount()); }
  });

  it("never opens automatically for a read-only project even with candidates (51.4i)", async () => {
    const readOnlyScan = { items: [{ target: { kind: "device", id: 1 } }], readOnly: true } as unknown as MissingNameScan;
    const root = await openProject(async () => readOnlyScan);
    try {
      expect(missingNamesScanMock).toHaveBeenCalledWith({ offset: 0, limit: 1 });
      expect(panel()).toBeNull();
      expect(missingNamesScanMock).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — project notes workspace", () => {
  function notesTree(): ProjectTree {
    return { ...baseTree(), server_incarnation: "srv-notes", project_incarnation: 2, snapshot_revision: 5 };
  }
  function notesView() {
    return { serverIncarnation: "srv-notes", projectIncarnation: 2, snapshotRevision: 5, persistence: "session-only" as const,
      notes: [{ id: 1, position: 0, target: { kind: "project" as const }, title: "Commissioning", body: "Check line 1", includeInDocumentation: false }] };
  }
  async function openNotesProject() {
    notesClientMock.read.mockResolvedValue(notesView());
    noteTargetsMock.mockResolvedValue({ serverIncarnation: "srv-notes", projectIncarnation: 2, snapshotRevision: 5, targets: [] });
    filePickerMock.pickOpenPath.mockResolvedValue("/tmp/project.knxproj");
    apiMock.importProject.mockResolvedValue(notesTree());
    const root = await renderApp();
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    return root;
  }
  async function typeTitle(value: string) {
    const caption = Array.from(host!.querySelectorAll(".notes-workspace label")).find((label) => label.textContent === "Title") as HTMLLabelElement;
    const field = document.getElementById(caption.htmlFor) as HTMLTextAreaElement;
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(field, value);
      field.dispatchEvent(new Event("input", { bubbles: true }));
    });
  }
  function titleValues(): string[] {
    return Array.from(host!.querySelectorAll<HTMLTextAreaElement>(".notes-workspace textarea")).map((field) => field.value);
  }

  it("disables the Notes view until a project is open, and reads no notes before it is visited", async () => {
    const root = await renderApp();
    expect(findButton(enMessages["workbench.notes"]).disabled).toBe(true);
    await act(async () => root.unmount());
    const opened = await openNotesProject();
    expect(findButton(enMessages["workbench.notes"]).disabled).toBe(false);
    expect(notesClientMock.read).not.toHaveBeenCalled();
    expect(noteTargetsMock).not.toHaveBeenCalled();
    expect(host!.querySelector(".notes-workspace")).toBeNull();
    await act(async () => opened.unmount());
  });

  it("opens the notebook with the project's identity and keeps a draft across workbench views", async () => {
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    expect(notesClientMock.read).toHaveBeenCalledOnce();
    expect(findButton(enMessages["workbench.notes"]).getAttribute("aria-current")).toBe("page");
    expect(titleValues()).toContain("Commissioning");
    await typeTitle("Commissioning, round two");
    const editor = host!.querySelector(".notes-workspace textarea");
    await act(async () => host!.querySelector<HTMLButtonElement>('.settings-navigation button')!.click());
    expect(host!.querySelector<HTMLElement>(".notes-workspace")!.hidden).toBe(true);
    await act(async () => findButton("Back to previous view").click());
    expect(host!.querySelector(".notes-workspace textarea")).toBe(editor);
    expect(titleValues()).toContain("Commissioning, round two");
    await act(async () => findButton(enMessages["workbench.overview"]).click());
    expect(host!.querySelector<HTMLElement>(".notes-workspace")!.hidden).toBe(true);
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    expect(host!.querySelector<HTMLElement>(".notes-workspace")!.hidden).toBe(false);
    expect(titleValues()).toContain("Commissioning, round two");
    expect(notesClientMock.read).toHaveBeenCalledOnce();
    await act(async () => root.unmount());
  });

  it("asks before opening another project over an unapplied note draft, and keeping it changes nothing", async () => {
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    await typeTitle("Unapplied thought");
    apiMock.importProject.mockClear();
    await act(async () => findButton(enMessages["workbench.overview"]).click());
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    expect(document.querySelector(".note-draft-guard")).not.toBeNull();
    expect(findButton(enMessages["draftGuard.discard"]).classList.contains("danger-action")).toBe(true);
    expect(findButton(enMessages["draftGuard.keep"]).classList.contains("primary-action")).toBe(false);
    expect(apiMock.importProject).not.toHaveBeenCalled();
    await act(async () => findButton(enMessages["draftGuard.keep"]).click());
    expect(document.querySelector(".note-draft-guard")).toBeNull();
    expect(apiMock.importProject).not.toHaveBeenCalled();
    expect(host!.querySelector<HTMLElement>(".notes-workspace")!.hidden).toBe(false);
    expect(titleValues()).toContain("Unapplied thought");

    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    await act(async () => findButton(enMessages["draftGuard.discard"]).click());
    await act(async () => {});
    expect(apiMock.importProject).toHaveBeenCalledOnce();
    await act(async () => root.unmount());
  });

  it("asks before starting a new project over an unapplied note draft", async () => {
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    await typeTitle("Unapplied thought");
    await act(async () => findButton(enMessages["toolbar.newProject"]).click());
    expect(document.querySelector(".note-draft-guard")).not.toBeNull();
    expect(document.querySelector(".new-project-dialog, .project-wizard")).toBeNull();
    await act(async () => root.unmount());
  });

  function browserUnload(): boolean {
    const event = new Event("beforeunload", { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  }

  it("asks the browser before a reload or tab close drops an unapplied note draft", async () => {
    const root = await openNotesProject();
    expect(browserUnload()).toBe(false);
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    expect(browserUnload()).toBe(false);
    await typeTitle("Unapplied thought");
    expect(browserUnload()).toBe(true);
    await act(async () => root.unmount());
    expect(browserUnload()).toBe(false);
  });

  // Goal B2: the desktop webview reloads too (WebKitGTK's context menu offers
  // Reload). It asks through WebKitGTK's own Stay/Leave dialog; the window's
  // close still goes through the workbench guard and destroy(), which never
  // runs beforeunload, so Quit asks once.
  it("asks the desktop webview before a reload drops an unapplied note draft", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    expect(browserUnload()).toBe(false);
    await typeTitle("Unapplied thought");
    expect(browserUnload()).toBe(true);
    await act(async () => root.unmount());
    expect(browserUnload()).toBe(false);
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("keeps the desktop window open over an unapplied note draft", async () => {
    filePickerMock.isTauri.mockReturnValue(true);
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    await typeTitle("Unapplied thought");
    let mayClose = true;
    await act(async () => { mayClose = tauriCloseRequested(); });
    expect(mayClose).toBe(false);
    expect(document.querySelector(".note-draft-guard")).not.toBeNull();
    expect(tauriWindowMock.destroy).not.toHaveBeenCalled();
    await act(async () => findButton(enMessages["draftGuard.discard"]).click());
    await act(async () => {});
    expect(tauriWindowMock.close).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
    filePickerMock.isTauri.mockReturnValue(false);
  });

  it("shows the notes immediately on narrow screens instead of below a full-height navigation", async () => {
    const originalWidth = window.innerWidth;
    Object.defineProperty(window, "innerWidth", { configurable: true, value: 400 });
    try {
      const root = await openNotesProject();
      await act(async () => findButton(enMessages["workbench.notes"]).click());
      expect(findButton(enMessages["workbench.navigation"]).getAttribute("aria-expanded")).toBe("false");
      expect(host!.querySelector<HTMLElement>(".notes-workspace")?.hidden).toBe(false);
      await act(async () => root.unmount());
    } finally {
      Object.defineProperty(window, "innerWidth", { configurable: true, value: originalWidth });
    }
  });

  it("forgets the draft state once the project identity changes, even from another view", async () => {
    const root = await openNotesProject();
    await act(async () => findButton(enMessages["workbench.notes"]).click());
    await typeTitle("Unapplied thought");
    // From Overview the next project's notebook is not mounted, so only the
    // old workspace's unmount can clear the draft flag.
    await act(async () => findButton(enMessages["workbench.overview"]).click());
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    apiMock.importProject.mockResolvedValue({ ...notesTree(), server_incarnation: "srv-other" });
    notesClientMock.read.mockResolvedValue({ ...notesView(), serverIncarnation: "srv-other", notes: [] });
    await act(async () => findButton(enMessages["draftGuard.discard"]).click());
    await act(async () => {});
    expect(titleValues()).not.toContain("Unapplied thought");
    await act(async () => findButton("Open project…").dispatchEvent(new MouseEvent("click", { bubbles: true })));
    await act(async () => {});
    expect(document.querySelector(".note-draft-guard")).toBeNull();
    await act(async () => root.unmount());
  });
});

describe("App — unapplied installation-instructions draft", () => {
  it("asks before opening another project, and keeping the draft changes nothing", async () => {
    const tree = { ...treeWithDevice(), server_incarnation: "srv-ins", project_incarnation: 1, snapshot_revision: 3 };
    filePickerMock.pickOpenPath.mockResolvedValue("/project.knxproj");
    apiMock.importProject.mockResolvedValue(tree);
    apiMock.deviceDetail.mockReset();
    apiMock.deviceDetail.mockResolvedValue(deviceDetailFixture());
    instructionClientMock.read.mockImplementation(() => Promise.resolve({ serverIncarnation: "srv-ins", projectIncarnation: 1, snapshotRevision: 3,
      device: 42, origin: "imported", originalXmlSha256: "c".repeat(64), originalPresent: true, originalBytes: 4, originalFormat: "plain", unsupported: [],
      previewError: null, effectiveDocument: { runs: [{ text: "Hint", style: { bold: false, italic: false, underline: false } }] },
      overrideDocument: null, persistence: "session-only" }));
    const root = await renderApp();
    try {
      await act(async () => findButton("Open project…").click());
      await expandExplorer();
      await act(async () => treeLabel("Device D").click());
      await act(async () => {
        const tabs = [...host!.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
        tabs.find((b) => b.textContent === enMessages["deviceInstructions.tab"])!.click();
      });
      const field = host!.querySelector<HTMLTextAreaElement>(".device-instructions textarea")!;
      expect(field.value).toBe("Hint");
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, "value")!.set!.call(field, "Hint, revised");
        field.dispatchEvent(new Event("input", { bubbles: true }));
      });
      await act(async () => host!.querySelector<HTMLButtonElement>('.settings-navigation button')!.click());
      expect(host!.querySelector(".device-instructions textarea")).toBe(field);
      expect(field.closest<HTMLElement>(".workbench-content")!.hidden).toBe(true);
      await act(async () => host!.querySelector<HTMLButtonElement>('.settings-navigation button')!.click());
      await act(async () => findButton("Back to previous view").click());
      expect(host!.querySelector(".device-instructions textarea")).toBe(field);
      expect(field.value).toBe("Hint, revised");
      expect(instructionClientMock.read).toHaveBeenCalledOnce();
      expect(instructionClientMock.apply).not.toHaveBeenCalled();
      expect(host!.querySelector(".project-explorer .selected")?.textContent).toContain("Device D");
      apiMock.importProject.mockClear();
      await act(async () => findButton("Open project…").click());
      await act(async () => {});
      expect(document.querySelector(".note-draft-guard")).not.toBeNull();
      expect(apiMock.importProject).not.toHaveBeenCalled();
      await act(async () => findButton(enMessages["draftGuard.keep"]).click());
      expect(document.querySelector(".note-draft-guard")).toBeNull();
      expect(host!.querySelector<HTMLTextAreaElement>(".device-instructions textarea")!.value).toBe("Hint, revised");
      expect(apiMock.importProject).not.toHaveBeenCalled();
    } finally {
      await act(async () => root.unmount());
      instructionClientMock.read.mockImplementation(() => new Promise(() => {}));
    }
  });
});


describe("pending comparison focus", () => {
  it("restores usable dialog focus when the pending cancel control is disabled", async () => {
    const tree = { ...treeWithDevice(), server_incarnation: "fictional-focus", project_incarnation: 1, snapshot_revision: 1, comparison_revisions: { 42: 1 } };
    tree.installations[0].unassigned[0].address = "1.1.42";
    apiMock.currentProject.mockResolvedValue(tree);
    let rejectComparison!: (reason: Error) => void;
    apiMock.compareDevice.mockImplementation(() => new Promise((_, reject) => { rejectComparison = reject; }));
    settingsStorage.setItem("preferredGateway", "192.0.2.17:3671");
    const root = await renderApp();
    try {
      await act(async () => findButton("Devices").click());
      await act(async () => findButton("Compare all shown").click());
      await act(async () => findButton("Confirm read-only comparison").click());
      expect(apiMock.compareDevice).toHaveBeenCalledTimes(1);
      const dialog = host!.querySelector<HTMLElement>('[aria-labelledby="comparison-title"]')!;
      const cancel = [...dialog.querySelectorAll("button")].find(button => button.textContent === "Cancel")!;
      expect(cancel).not.toBeUndefined();
      await act(async () => { cancel.focus(); cancel.click(); });
      expect(cancel.disabled).toBe(true);
      await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "p", ctrlKey: true, shiftKey: true, bubbles: true })));
      const settingsCommand = [...host!.querySelectorAll<HTMLElement>('li[role="option"]')].find(node => node.textContent === "Settings")!;
      await act(async () => settingsCommand.click());
      expect(document.activeElement).toBe(host!.querySelector("#settings-panel-title"));
      await act(async () => findButton("Back to previous view").click());
      expect(host!.querySelector('[aria-labelledby="comparison-title"]')).toBe(dialog);
      expect(dialog.contains(document.activeElement), "resuming a still-stopping comparison must put focus inside its modal").toBe(true);
      expect(host!.querySelector(".workbench-pane-left")!.closest("[inert]")).not.toBeNull();
    } finally {
      if (rejectComparison) await act(async () => rejectComparison(new Error("fictional completion")));
      await act(async () => root.unmount());
      apiMock.compareDevice.mockReset();
    }
  });
});

describe("independent review retained-modal witness", () => {
  it("keeps Settings interactive after entering through the palette above a comparison dialog", async () => {
    apiMock.currentProject.mockResolvedValue(treeWithDevice());
    const root = await renderApp();
    try {
      await act(async () => findButton("Devices").click());
      const opener = findButton("Compare all shown");
      await act(async () => { opener.focus(); opener.click(); });
      const retained = host!.querySelector<HTMLElement>('[role="dialog"][aria-labelledby="comparison-title"]')!;
      expect(retained).not.toBeNull();
      const gateway = retained.querySelector<HTMLInputElement>("input")!;
      await act(async () => gateway.focus());
      await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "p", ctrlKey: true, shiftKey: true, bubbles: true })));
      const settingsCommand = [...host!.querySelectorAll<HTMLElement>('li[role="option"]')].find(node => node.textContent === "Settings");
      expect(settingsCommand).not.toBeUndefined();
      await act(async () => settingsCommand!.click());
      await act(async () => {});
      const panel = host!.querySelector('.settings-panel');
      expect(panel).not.toBeNull();
      expect(panel!.closest('[inert], [aria-hidden="true"]'), "Settings must not be isolated by a retained hidden modal").toBeNull();
      expect(document.activeElement).toBe(host!.querySelector("#settings-panel-title"));
      expect(host!.querySelector(".workbench-pane-left")!.closest("[inert]")).toBeNull();
      await act(async () => findButton("Back to previous view").click());
      expect(host!.querySelector('[aria-labelledby="comparison-title"]')).toBe(retained);
      expect(document.activeElement).toBe(gateway);
      expect(host!.querySelector(".workbench-pane-left")!.closest("[inert]")).not.toBeNull();
      await act(async () => gateway.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
      expect(host!.querySelector('[aria-labelledby="comparison-title"]')).toBeNull();
      expect(document.activeElement).toBe(opener);
      expect(host!.querySelector(".workbench-pane-left")!.closest("[inert]")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — production background-activity ownership", () => {
  const summary = () => host!.querySelector(".activity-footer-summary")!;
  const advance = async (ms: number) => { await act(async () => vi.advanceTimersByTimeAsync(ms)); };
  function deferred<T>() {
    let resolve!: (value: T) => void;
    let reject!: (error: Error) => void;
    const promise = new Promise<T>((yes, no) => { resolve = yes; reject = no; });
    return { promise, resolve, reject };
  }
  type CurrentProject = Awaited<ReturnType<typeof import("./api").currentProject>>;
  function ownedProject(): CurrentProject {
    const base = treeWithDevice();
    return { ...base, server_incarnation: "activity-owner", project_incarnation: 1, snapshot_revision: 10,
      can_undo: true, has_store_path: true, is_modified: true, comparison_revisions: { 42: 1 },
      installations: base.installations.map(installation => ({ ...installation, name: "Original activity project",
        unassigned: installation.unassigned.map(device => ({ ...device, name: "Pump controller", address: "1.1.42" })),
      })) };
  }
  function replacementOf(first: CurrentProject): CurrentProject {
    return { ...first, project_incarnation: 2, snapshot_revision: 20,
      installations: first.installations.map(installation => ({ ...installation, name: "Replacement activity project",
        unassigned: installation.unassigned.map(device => ({ ...device, name: "Replacement device", address: "2.1.42" })),
      })) };
  }
  const inventory = async () => {
    if (host!.querySelector(".activity-footer-toggle")!.getAttribute("aria-expanded") !== "true") {
      await act(async () => host!.querySelector<HTMLButtonElement>(".activity-footer-toggle")!.click());
    }
  };
  function activityRow(kind: "resume" | "save" | "autosave" | "deviceDetail" | "compare", projectName?: string) {
    const row = [...host!.querySelectorAll<HTMLElement>(".activity-footer-panel li")]
      .find(item => item.querySelector("strong")?.textContent?.startsWith(enMessages[`backgroundActivity.kind.${kind}`])
        && (!projectName || item.textContent?.includes(projectName)));
    expect(row, `real App must register ${kind}`).toBeDefined(); return row!;
  }
  type SaveCaller = "save" | "saveAs" | "autosave";
  async function triggerSave(caller: SaveCaller, quit = false) {
    if (caller === "autosave") { await advance(60_000); return; }
    if (quit) {
      await act(async () => { expect(tauriCloseRequested()).toBe(false); });
      await act(async () => findButton(enMessages["quit.save"]).click());
    } else if (caller === "saveAs") {
      await act(async () => host!.querySelector<HTMLElement>(".file-menu summary")!.click());
      await act(async () => findButton(enMessages["toolbar.saveAs"]).click());
    } else await act(async () => findButton(enMessages["toolbar.save"]).click());
  }
  it.each(["accepted", "newer-published-context"] as const)("deferred resume %s reports admission, not merely a successful response", async outcome => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", "false");
    const current = deferred<CurrentProject>(); const project = ownedProject();
    apiMock.currentProject.mockReturnValueOnce(current.promise);
    const root = await renderApp();
    try {
      await advance(2_000);
      expect(summary().textContent).toContain(enMessages["backgroundActivity.kind.resume"]);
      if (outcome === "newer-published-context") {
        // Another window publishes a newer context without installing any local tree.
        expect(publishProjectContext({ ...project, snapshot_revision: 30 })).toBe(true);
      }
      await act(async () => current.resolve(project));
      await inventory();
      const row = activityRow("resume");
      expect(row.dataset.state).toBe(outcome === "accepted" ? "succeeded" : "discarded");
      expect(row.querySelector(".task-status-text")).toBeNull();
      expect(readProjectContext(window.localStorage)?.snapshotRevision).toBe(outcome === "accepted" ? 10 : 30);
      const projectCaption = host!.querySelector(".workbench-status > span:first-child")!.textContent;
      if (outcome === "accepted") {
        expect(projectCaption).toContain("Original activity project");
        expect(row.textContent).toContain("Original activity project");
      } else {
        expect(projectCaption).toBe("KNXBench");
        expect(row.textContent).not.toContain(enMessages["backgroundActivity.state.succeeded"]);
      }
    } finally { await act(async () => root.unmount()); }
  });
  const rejectedSaves = (["save", "saveAs", "autosave"] as const).flatMap(caller =>
    (["project-replaced", "older-local-revision", "newer-published-context", "readback-other-project"] as const).map(fence => ({ caller, fence })));
  it.each(rejectedSaves)("$caller discards $fence readback without success, achievements or a fabricated failure", async ({ caller, fence }) => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", String(caller === "autosave")); setSetting("autosaveIntervalMinutes", "1");
    filePickerMock.isTauri.mockReturnValue(true);
    const first = ownedProject(); const refresh = deferred<CurrentProject>();
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.saveProject.mockReset().mockResolvedValue(undefined);
    apiMock.saveProjectAs.mockReset().mockResolvedValue(undefined);
    filePickerMock.pickSavePath.mockResolvedValue("/fixture/private/activity-copy.knxdb");
    const seen: AchievementEvent[] = []; const stop = subscribeAchievementEvents(event => seen.push(event));
    const root = await renderApp();
    try {
      apiMock.currentProject.mockReturnValueOnce(refresh.promise);
      await triggerSave(caller); await advance(2_000);
      expect(summary().textContent).toContain(enMessages[`backgroundActivity.kind.${caller === "autosave" ? "autosave" : "save"}`]);
      if (caller === "saveAs") expect(apiMock.saveProjectAs).toHaveBeenCalledTimes(1);
      else expect(apiMock.saveProject).toHaveBeenCalledTimes(1);
      let expectedCaption = "Original activity project";
      if (fence === "newer-published-context") {
        expect(publishProjectContext({ ...first, snapshot_revision: 30 })).toBe(true);
      } else if (fence !== "readback-other-project") {
        const newer = fence === "project-replaced" ? replacementOf(first) : { ...first, snapshot_revision: 20 };
        apiMock.undo.mockResolvedValueOnce(newer);
        await act(async () => findButton(enMessages["toolbar.undo"]).click());
        if (fence === "project-replaced") expectedCaption = "Replacement activity project";
      }
      await act(async () => refresh.resolve({ ...first, snapshot_revision: 11, is_modified: false,
        project_incarnation: fence === "readback-other-project" ? 2 : first.project_incarnation }));
      await inventory(); const row = activityRow(caller === "autosave" ? "autosave" : "save");
      expect(row.dataset.state).toBe("discarded");
      expect(row.textContent).toContain("Original activity project");
      expect(row.textContent).not.toContain("Replacement activity project");
      expect(row.textContent).not.toContain("/fixture/private/");
      if (caller === "saveAs") expect(row.textContent).toContain("activity-copy.knxdb");
      expect(host!.querySelector(".workbench-status > span:first-child")!.textContent).toContain(expectedCaption);
      expect(host!.querySelector(".activity-footer .task-status-text")).toBeNull();
      expect(seen.filter(event => event.type === "projectSaved" || event.type === "autosaveSucceeded")).toEqual([]);
      expect(host!.querySelector(".toast--error")).toBeNull();
      expect(host!.querySelector('.activity-footer li[data-state="failed"]')).toBeNull();
      // Refused readback must leave the current dirty project protected by the real close guard.
      await act(async () => { expect(tauriCloseRequested()).toBe(false); });
      expect(host!.querySelector(".quit-confirm")).not.toBeNull();
      expect(tauriWindowMock.close).not.toHaveBeenCalled();
    } finally { stop(); await act(async () => root.unmount()); filePickerMock.isTauri.mockReturnValue(false); }
  });
  const acceptedSaves = (["save", "saveAs", "autosave"] as const).flatMap(caller =>
    ([false, true] as const).map(dirty => ({ caller, dirty })));
  it.each(acceptedSaves)("$caller confirms an accepted readback (still dirty: $dirty) without authorizing a dirty exit", async ({ caller, dirty }) => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", String(caller === "autosave")); setSetting("autosaveIntervalMinutes", "1");
    filePickerMock.isTauri.mockReturnValue(true);
    const first = { ...ownedProject(), has_store_path: caller !== "saveAs" };
    const refresh = deferred<CurrentProject>();
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.saveProject.mockReset().mockResolvedValue(undefined);
    apiMock.saveProjectAs.mockReset().mockResolvedValue(undefined);
    filePickerMock.pickSavePath.mockResolvedValue("/fixture/private/activity-copy.knxdb");
    const seen: AchievementEvent[] = []; const stop = subscribeAchievementEvents(event => seen.push(event));
    const root = await renderApp();
    try {
      apiMock.currentProject.mockReturnValueOnce(refresh.promise);
      // Manual callers go through Save-and-quit: only accepted-clean may return true.
      await triggerSave(caller, true); await advance(2_000);
      await act(async () => refresh.resolve({ ...first, has_store_path: true, snapshot_revision: 11, is_modified: dirty }));
      if (caller !== "autosave") {
        expect(tauriWindowMock.close).toHaveBeenCalledTimes(dirty ? 0 : 1);
        // The native close is mocked; a successful close does not unmount this test App.
        if (dirty) expect(host!.querySelector(".quit-confirm")).not.toBeNull();
        if (dirty) await act(async () => findButton(enMessages["quit.cancel"]).click());
      }
      await inventory(); const row = activityRow(caller === "autosave" ? "autosave" : "save");
      expect(row.dataset.state).toBe("succeeded");
      expect(row.textContent).toContain("Original activity project");
      expect(row.textContent?.includes(enMessages["backgroundActivity.savedWithEdits"])).toBe(dirty);
      expect(row.querySelector(".task-status-text")).toBeNull();
      expect(seen.filter(event => event.type === "projectSaved")).toEqual([{ type: "projectSaved" }]);
      expect(seen.filter(event => event.type === "autosaveSucceeded")).toEqual(caller === "autosave" ? [{ type: "autosaveSucceeded" }] : []);
      if (caller === "autosave") {
        let mayClose = false;
        await act(async () => { mayClose = tauriCloseRequested(); });
        expect(mayClose).toBe(!dirty);
        // The native close is mocked; a successful close does not unmount this test App.
        if (dirty) expect(host!.querySelector(".quit-confirm")).not.toBeNull();
      }
    } finally { stop(); await act(async () => root.unmount()); filePickerMock.isTauri.mockReturnValue(false); }
  });
  it("autosave reschedules after a discarded readback and real failure, without losing dirty state or inventing achievements", async () => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", "true"); setSetting("autosaveIntervalMinutes", "1");
    const first = ownedProject(); const refresh = deferred<CurrentProject>();
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.saveProject.mockReset().mockResolvedValue(undefined);
    const seen: AchievementEvent[] = []; const stop = subscribeAchievementEvents(event => seen.push(event));
    const root = await renderApp();
    try {
      apiMock.currentProject.mockReturnValueOnce(refresh.promise);
      await advance(60_000);
      expect(publishProjectContext({ ...first, snapshot_revision: 30 })).toBe(true);
      await act(async () => refresh.resolve({ ...first, snapshot_revision: 11, is_modified: false }));
      await inventory(); expect(activityRow("autosave").dataset.state).toBe("discarded");
      expect(seen.filter(event => event.type === "autosaveSucceeded")).toEqual([]);
      expect(host!.textContent).not.toContain(enMessages["autosave.failed"]);
      apiMock.saveProject.mockRejectedValueOnce(new Error("fictional disk full"));
      await advance(60_000);
      expect(apiMock.saveProject).toHaveBeenCalledTimes(2);
      expect(host!.textContent).toContain(enMessages["autosave.failed"]);
      expect(host!.querySelector('li[data-state="failed"]')?.textContent).toContain("fictional disk full");
      apiMock.currentProject.mockResolvedValueOnce({ ...first, snapshot_revision: 31, is_modified: true });
      await advance(60_000);
      expect(apiMock.saveProject).toHaveBeenCalledTimes(3);
      expect(host!.querySelectorAll('li[data-state="succeeded"]')).toHaveLength(2); // resume + accepted autosave
      expect(seen.filter(event => event.type === "projectSaved")).toEqual([{ type: "projectSaved" }]);
      expect(seen.filter(event => event.type === "autosaveSucceeded")).toEqual([{ type: "autosaveSucceeded" }]);
    } finally { stop(); await act(async () => root.unmount()); }
  });
  it("keeps a real device read's original project, name and address after project replacement", async () => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", "false");
    const first = ownedProject(); const detail = deferred<DeviceDetail>();
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.deviceDetail.mockReset().mockReturnValueOnce(detail.promise)
      .mockResolvedValue({ ...deviceDetailFixture(), name: "Replacement device", address: "2.1.42" });
    const root = await renderApp();
    try {
      await expandExplorer(); await act(async () => treeLabel("1.1.42 Pump controller").click());
      await advance(2_000);
      expect(summary().textContent).toContain("Original activity project");
      expect(summary().textContent).toContain("Pump controller · 1.1.42");
      apiMock.undo.mockResolvedValueOnce(replacementOf(first));
      await act(async () => findButton(enMessages["toolbar.undo"]).click());
      await act(async () => detail.resolve({ ...deviceDetailFixture(), name: "Pump controller", address: "1.1.42" }));
      await inventory(); const row = activityRow("deviceDetail", "Original activity project");
      expect(row.dataset.state).toBe("discarded");
      const successor = activityRow("deviceDetail", "Replacement activity project");
      expect(successor.dataset.state).toBe("succeeded");
      expect(successor.textContent).toContain("Replacement device · 2.1.42");
      expect(row.textContent).toContain("Original activity project");
      expect(row.textContent).toContain("Pump controller · 1.1.42");
      expect(row.textContent).not.toContain("Replacement activity project");
      expect(row.textContent).not.toContain("Replacement device");
    } finally { await act(async () => root.unmount()); }
  });
  it("preserves the original comparison project and reviewed device labels in history after replacement", async () => {
    vi.useFakeTimers(); setSetting("autosaveEnabled", "false");
    const first = ownedProject(); const compared = deferred<BoundDeviceComparison>();
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.compareDevice.mockReset().mockReturnValueOnce(compared.promise);
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages["workbench.devices"]).click());
      await act(async () => findButton(enMessages["compare.all"]).click());
      const gateway = host!.querySelector<HTMLInputElement>(".comparison-gateway")!;
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(gateway, "192.0.2.10:3671");
        gateway.dispatchEvent(new Event("input", { bubbles: true }));
      });
      await act(async () => findButton(enMessages["compare.confirm"]).click());
      await advance(2_000);
      expect(summary().textContent).toContain("Original activity project");
      expect(summary().textContent).toContain("Pump controller · 1.1.42");
      await act(async () => compared.resolve({ serverIncarnation: "activity-owner", projectIncarnation: 1, deviceId: 42,
        comparisonRevision: 1, address: "1.1.42", deviceName: "Pump controller", programId: "A", written: false,
        partial: false, mask: 0x0701, manufacturer: 0x83, same: true, octets: 1, differingOctets: 0, changes: [],
        loadStates: [{ machine: "Application", state: "Loaded" }], outdated: false,
        decoded: [{ kind: "raw", label: "", address: 0x4000, project: "21", device: "21", reason: null }] }));
      await act(async () => findButton(enMessages["compare.close"]).click());
      apiMock.undo.mockResolvedValueOnce(replacementOf(first));
      await act(async () => findButton(enMessages["toolbar.undo"]).click());
      await inventory(); const row = activityRow("compare");
      expect(row.dataset.state).toBe("succeeded");
      expect(row.textContent).toContain("Original activity project");
      expect(row.textContent).toContain("Pump controller · 1.1.42");
      expect(row.textContent).not.toContain("Replacement activity project");
      expect(row.textContent).not.toContain("Replacement device");
      expect(apiMock.compareDevice).toHaveBeenCalledExactlyOnceWith("1.1.42", "192.0.2.10:3671", {
        serverIncarnation: "activity-owner", projectIncarnation: 1, deviceId: 42, comparisonRevision: 1,
      });
    } finally { await act(async () => root.unmount()); apiMock.compareDevice.mockReset(); }
  });
  it.each(["open", "import"] as const)("%s acknowledges immediately, delays footer and waits for the complete producer", async kind => {
    vi.useFakeTimers();
    const body = deferred<ProjectTree>();
    apiMock.loadProgress.mockResolvedValue({ operationId: 1, clientToken: OWN_CLIENT_TOKEN, source: "fictional.knxdb", kind,
      phase: "buildProjectTree", completed: null, total: null, status: "running", error: null });
    filePickerMock.pickOpenPath.mockResolvedValue(`fictional.${kind === "open" ? "knxdb" : "knxproj"}`);
    (kind === "open" ? apiMock.openProject : apiMock.importProject).mockReturnValueOnce(body.promise);
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages[kind === "open" ? "toolbar.openNativeProject" : "toolbar.openProject"]).click());
      expect(host!.querySelector(".load-progress")).not.toBeNull();
      expect(summary().textContent).toBe("");
      await advance(1_999); expect(summary().querySelector(".task-status-text")).toBeNull();
      // A poll at the reveal deadline can re-arm its zero-delay timer for the next tick.
      await advance(2); expect(summary().textContent).toContain(enMessages[`backgroundActivity.kind.${kind}`]);
      expect(summary().textContent).toContain(enMessages["loadProgress.phase.buildProjectTree"]);
      // A server terminal poll is not the response body and cannot prematurely finish the UI owner.
      apiMock.loadProgress.mockResolvedValue({ operationId: 1, clientToken: OWN_CLIENT_TOKEN, source: "fictional.knxdb", kind, phase: "buildProjectTree", completed: null, total: null, status: "succeeded", error: null });
      await advance(500); expect(summary().querySelector(".task-status-text")).not.toBeNull();
      await act(async () => body.resolve(baseTree()));
      expect(summary().textContent).toContain(enMessages["backgroundActivity.state.succeeded"]);
      expect(summary().textContent).not.toContain(enMessages["loadProgress.phase.buildProjectTree"]);
      expect(summary().querySelector(".task-status-text")).toBeNull();
      await advance(3_000); expect(summary().textContent).toBe("");
      await act(async () => host!.querySelector<HTMLButtonElement>(".activity-footer-toggle")!.click());
      expect(host!.querySelector("li[data-state=succeeded]")).not.toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
  it.each([
    { status: 422, kind: "projectPasswordRequired" },
    { status: 409, kind: "projectUnsavedChanges" },
  ])("load refusal $kind is a static decision rather than a failure", async refusal => {
    vi.useFakeTimers();
    const body = deferred<ProjectTree>(); apiMock.importProject.mockReturnValueOnce(body.promise);
    filePickerMock.pickOpenPath.mockResolvedValue("decision.knxproj");
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages["toolbar.openProject"]).click());
      await advance(2_000);
      await act(async () => body.reject(Object.assign(new Error("decision required"), { status: refusal.status, body: { kind: refusal.kind } })));
      expect(summary().textContent).toContain(enMessages["backgroundActivity.state.decision"]);
      expect(summary().querySelector(".task-status-text")).toBeNull();
      expect(summary().textContent).not.toContain(enMessages["backgroundActivity.state.failed"]);
      expect(host!.querySelector(".load-progress")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
  it("keeps a retained catalogue observer when Help removes its initiating panel", async () => {
    vi.useFakeTimers();
    const upload = deferred<CatalogueActivityStatus>();
    const spies = [vi.spyOn(catalogueJobsApi, "admission").mockResolvedValue(activityAdmission),
      vi.spyOn(catalogueJobsApi, "create").mockResolvedValue(activityCatalogueStatus()),
      vi.spyOn(catalogueJobsApi, "upload").mockReturnValue(upload.promise),
      vi.spyOn(catalogueJobsApi, "status").mockResolvedValue(activityCatalogueStatus())];
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages["workbench.catalog"]).click());
      const input = host!.querySelector<HTMLInputElement>('.catalog-workspace input[type="file"]')!;
      expect(input).not.toBeNull();
      await act(async () => { Object.defineProperty(input, "files", { value: [new File(["x"], "x.knxprod")], configurable: true }); input.dispatchEvent(new Event("change", { bubbles: true })); });
      const selection = host!.querySelector("[data-catalogue-job-selection]")!;
      const profile = selection.querySelector<HTMLSelectElement>("select")!;
      await act(async () => { Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!.call(profile, "large"); profile.dispatchEvent(new Event("change", { bubbles: true })); });
      await act(async () => selection.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click());
      await act(async () => findButton(enMessages["catalogJob.start"]).click());
      await act(async () => window.dispatchEvent(new KeyboardEvent("keydown", { key: "F1", bubbles: true })));
      expect(host!.querySelector(".catalog-workspace")).toBeNull();
      await advance(2_000); expect(summary().textContent).toContain(enMessages["backgroundActivity.kind.catalogue"]);
      await act(async () => upload.resolve(activityCatalogueStatus("ready", "2")));
      expect(summary().textContent).toContain(enMessages["backgroundActivity.state.waiting"]);
      expect(summary().querySelector(".task-status-text")).toBeNull();
      expect(catalogueJobsApi.create).toHaveBeenCalledTimes(1); expect(catalogueJobsApi.upload).toHaveBeenCalledTimes(1);
    } finally { await act(async () => root.unmount()); spies.forEach(spy => spy.mockRestore()); }
  });
  it("does not adopt a late load after an accepted project replacement", async () => {
    vi.useFakeTimers();
    const first = { ...treeWithDevice(), server_incarnation: "activity-fixture", project_incarnation: 1, snapshot_revision: 1, can_undo: true };
    apiMock.currentProject.mockResolvedValueOnce(first);
    const body = deferred<ProjectTree>(); apiMock.openProject.mockReturnValueOnce(body.promise);
    filePickerMock.pickOpenPath.mockResolvedValue("late.knxdb");
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages["toolbar.openNativeProject"]).click());
      const replacement = { ...first, project_incarnation: 2, snapshot_revision: 2, installations: [{ ...first.installations[0], name: "Replacement project" }] };
      apiMock.undo.mockResolvedValueOnce(replacement);
      await act(async () => findButton(enMessages["toolbar.undo"]).click());
      await act(async () => body.resolve({ ...first, snapshot_revision: 3 }));
      expect(host!.querySelector(".workbench-status")!.textContent).toContain("Replacement project");
      expect(host!.querySelector(".load-progress")).toBeNull();
      await act(async () => host!.querySelector<HTMLButtonElement>(".activity-footer-toggle")!.click());
      expect(host!.querySelector('li[data-state="discarded"]')?.textContent).toContain("late.knxdb");
      expect(host!.querySelector(".activity-footer .task-status-text")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
  it("save activity includes its refreshed response and rejects an old project's late snapshot", async () => {
    vi.useFakeTimers();
    const first = { ...treeWithDevice(), server_incarnation: "activity-save", project_incarnation: 1, snapshot_revision: 1, has_store_path: true, can_undo: true };
    apiMock.currentProject.mockResolvedValueOnce(first);
    apiMock.saveProject.mockResolvedValueOnce(undefined);
    const refresh = deferred<ProjectTree>();
    const root = await renderApp();
    try {
      apiMock.currentProject.mockReturnValueOnce(refresh.promise);
      await act(async () => findButton(enMessages["toolbar.save"]).click());
      await advance(2_000); expect(summary().textContent).toContain(enMessages["backgroundActivity.kind.save"]);
      const replacement = { ...first, project_incarnation: 2, snapshot_revision: 2, installations: [{ ...first.installations[0], name: "Current replacement" }] };
      apiMock.undo.mockResolvedValueOnce(replacement);
      await act(async () => findButton(enMessages["toolbar.undo"]).click());
      await act(async () => refresh.resolve({ ...first, snapshot_revision: 3, is_modified: false }));
      expect(host!.querySelector(".workbench-status")!.textContent).toContain("Current replacement");
      expect(summary().querySelector(".task-status-text")).toBeNull();
      await inventory();
      expect(activityRow("save").dataset.state).toBe("discarded");
    } finally { await act(async () => root.unmount()); }
  });
  it("a failed load remains in footer history until explicitly acknowledged", async () => {
    vi.useFakeTimers();
    filePickerMock.pickOpenPath.mockResolvedValue("bad.knxdb");
    apiMock.openProject.mockRejectedValueOnce(new Error("fictional load failure"));
    const root = await renderApp();
    try {
      await act(async () => findButton(enMessages["toolbar.openNativeProject"]).click());
      await advance(30_000); expect(summary().textContent).toContain(enMessages["backgroundActivity.state.failed"]);
      await act(async () => host!.querySelector<HTMLButtonElement>(".activity-footer-toggle")!.click());
      expect(host!.querySelector(".activity-footer-panel")!.textContent).toContain("fictional load failure");
      await act(async () => findButton(enMessages["backgroundActivity.acknowledge"]).click());
      expect(summary().textContent).toBe("");
      expect(host!.querySelector(".activity-footer .task-status-text")).toBeNull();
    } finally { await act(async () => root.unmount()); }
  });
});

describe("App — WP-26 status-bar bus connection", () => {
  it("sits before the version, starts nothing on mount or focus, and keeps the version last", async () => {
    const root = await renderApp("98.76.54-test");
    await act(async () => { window.dispatchEvent(new Event("focus")); });
    const footer = host!.querySelector(".workbench-status")!;
    expect(footer.querySelector(".bus-connection")).not.toBeNull();
    expect(footer.querySelector(":scope > span:last-child")?.textContent).toBe("v98.76.54-test");
    expect(footer.lastElementChild?.previousElementSibling?.classList.contains("bus-connection")).toBe(true);
    expect(apiMock.busActivity).toHaveBeenCalled();
    expect(apiMock.startBusMonitor).not.toHaveBeenCalled();
    expect(apiMock.stopBusMonitor).not.toHaveBeenCalled();
    expect(apiMock.stopBoundBusMonitor).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("opens Settings at the bus section after the title focus, and again on a repeat", async () => {
    const root = await renderApp();
    const openBusSettings = async () => {
      await act(async () => host!.querySelector<HTMLButtonElement>(".bus-connection-trigger")!.click());
      const link = [...host!.querySelectorAll<HTMLButtonElement>(".bus-connection-tools button")]
        .find((button) => button.textContent === enMessages["busConnection.settings"])!;
      await act(async () => link.click());
    };
    await openBusSettings();
    expect(document.activeElement?.id).toBe("settings-bus");
    (document.activeElement as HTMLElement).blur();
    await openBusSettings();
    expect(document.activeElement?.id).toBe("settings-bus");
    await act(async () => root.unmount());
  });

  it("keeps the page-title focus behavior when Settings opens from the left nav (WP-47.3: header gear removed)", async () => {
    const root = await renderApp();
    // No header settings button anymore; the nav entry is the only opener.
    expect(host!.querySelector(`header button[aria-label="${enMessages["toolbar.settings"]}"]`)).toBeNull();
    await act(async () => host!.querySelector<HTMLButtonElement>(`.settings-navigation button`)!.click());
    expect(document.activeElement?.id).not.toBe("settings-bus");
    expect(document.activeElement?.tagName).toBe("H1");
    await act(async () => root.unmount());
  });
});
