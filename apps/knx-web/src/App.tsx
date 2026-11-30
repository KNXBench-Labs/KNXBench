/** Root component wiring project state, panels, and toolbars into the KNX Web UI shell. */
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type MouseEvent as ReactMouseEvent } from "react";
import { version as packageVersion } from "../package.json";
import brandMark from "./assets/knxbench-mark.png";
import { isTauri, pickOpenPath, pickSavePath } from "./filePicker";
import * as api from "./api";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { DeviceDetail } from "./bindings/DeviceDetail";
import type { Selection } from "./selection";
import { FileMenuContent, FileMenuItem, FileMenuSummary, FileSubmenu } from "./FileMenu";
import NavigationSection from "./NavigationSection";
import ProjectExplorer from "./ProjectExplorer";
import ProjectHistoryDialog from "./ProjectHistoryDialog";
import MissingNamesWizard from "./features/missingNames/MissingNamesWizard";
import { useMissingNamesAutoOpen } from "./features/missingNames/useMissingNamesAutoOpen";
import { autoOpenKey } from "./features/missingNames/autoOpen";
import NativeExportDialog from "./NativeExportDialog";
import RenameWorkbench from "./RenameWorkbench";
import { useCrtInteractions } from "./useCrtInteractions";
import { requestCrtActivation } from "./crtInteractions";
import BulkActionToolbar from "./BulkActionToolbar";
import { useMultiSelection } from "./multiSelection";
import ResizablePane from "./ResizablePane";
import PaneSplitter from "./PaneSplitter";
import WorkbenchIcon from "./WorkbenchIcon";
import StructureWorkspace, { type StructureView } from "./StructureWorkspace";
import CatalogBrowser from "./CatalogBrowser";
import { ActivityProvider, useActivityController } from "./ActivityContext";
import ActivityFooter from "./ActivityFooter";
import { activityTerminal, projectActivityContext, type ActivityHandle } from "./activityController";
import { collectDevices, projectContextKey } from "./treeUtils";
import { observeCatalogueActivity } from "./catalogueActivity";
import { CatalogueJobsProvider, CatalogueJobsRootNotice, useCatalogueJobs } from "./CatalogueJobsContext";
import NewProjectDialog from "./NewProjectDialog";
import DeviceWizard from "./DeviceWizard";
import { wizardTargetFor, type DeviceWizardTarget } from "./deviceWizardPlacement";
import type { CatalogItem } from "./api";
import ProjectPasswordDialog from "./ProjectPasswordDialog";
import { projectPasswordRefusal, type ProjectPasswordRefusal } from "./projectPassword";
import Inspector, { DeviceWorkspace } from "./Inspector";
import Search from "./Search";
import CommandPalette from "./CommandPalette";
import { StoredBusAccessDialog } from "./StoredBusAccess";
import type { CommandContext } from "./commandRegistry";
import { appUiScale } from "./appUiScale";
import BusConnectionStatus from "./BusConnectionStatus";
import DownloadFooterProgress from "./DownloadFooterProgress";
import JournalStatusIndicator from "./JournalStatusIndicator";
import SettingsPanel from "./SettingsPanel";
import { ModalForeground } from "./ModalForeground";
import { serverLegacyPassword } from "./LegacyPasswordSettings";
import Dashboard from "./Dashboard";
import ImportDiagnosticsNotice from "./ImportDiagnosticsNotice";
import DevicesWorkspace from "./DevicesWorkspace";
import { useDeviceComparisons } from "./useDeviceComparisons";
import DeviceComparisonDialog from "./DeviceComparisonDialog";
import type { DeviceCatalog } from "./deviceList";
import { DeviceNavigationProvider } from "./DeviceLink";
import LogPanel, { type LogImportFocus } from "./LogPanel";
import type { ImportFindingSeverity } from "./importFindings";
import BusDiagnosticsPanel from "./BusDiagnosticsPanel";
import System2Lifecycle from "./System2Lifecycle";
import { publishProjectContext, rebasePublishedSessionContext } from "./busContext";
import { ensureBusDiscovery } from "./busDiscovery";
import { downloadHandoff as buildDownloadHandoff, type DownloadHandoff } from "./downloadHandoff";
import { DownloadNavigationProvider } from "./OpenDownloadButton";
import PendingProgrammingPanel from "./PendingProgrammingPanel";
import { pendingDevicesSummary } from "./pendingDevices";
import { openCompanionWindow } from "./diagnosticsWindow";
import { resolveFlowNavigation, type FlowTarget } from "./flowNavigation";
import type { FlowModel } from "./flowModel";
import { createFlowScope } from "./flowIdentity";
import { useAppearance } from "./appearance";
import { getThemeDefinitions, useThemeId } from "./theme";
import { MOTION_LEVELS, MOTION_STYLES, useMotion } from "./motion";
import { useProductLanguage } from "./productLanguage";
import type { ProductLanguage } from "./api";
import { useTranslate } from "./i18n";
import { deviceLabel } from "./devicePresentation";
import ToastStack from "./Toast";
import { useReleaseUpdates } from "./useReleaseUpdates";
import { pickStartupToast, useToasts } from "./toast";
import { useAchievements } from "./useAchievements";
import { useAchievementsEnabled } from "./achievementPreference";
import { emitAchievementEvent } from "./achievementEvents";
import { countDevices, observeProject } from "./achievementObservation";
import AchievementsDialog from "./AchievementsDialog";
import GroupAddressCsvButtons from "./GroupAddressCsvButtons";
import SelectiveImportButton from "./SelectiveImportButton";
import PluginDataDialog from "./PluginDataDialog";
import DocumentationExportButton from "./DocumentationExportButton";
import MonitoringExportButton from "./MonitoringExportButton";
import { ReportProblemButton, ReportProblemProvider } from "./ReportProblemEntry";
import type { ReportProblemRequest } from "./reportProblem";
import ContributionButton from "./ContributionButton";
import DiagnosticExportButton from "./DiagnosticExportButton";
import IdentityReadButton from "./IdentityReadButton";
import ProjectDiffPanel from "./ProjectDiffPanel";
import LoadProgressBanner from "./LoadProgressBanner";
import { loadFraction, localFailure, ownsOperation, phaseMessageKey } from "./loadProgress";
import HelpPanel from "./HelpPanel";
import AboutDialog from "./AboutDialog";
import OnboardingGuide from "./OnboardingGuide";
import { useOnboardingGuide } from "./useOnboardingGuide";
import UnsavedChangesDialog from "./UnsavedChangesDialog";
import OverwriteConfirmDialog from "./OverwriteConfirmDialog";
import NotesWorkspace from "./NotesWorkspace";
import NoteDraftGuardDialog from "./NoteDraftGuardDialog";
import { installDraftUnloadGuard } from "./draftUnloadGuard";
import { canQuit, onWindowCloseRequested, quitApp } from "./quit";
import type { SessionControls } from "./session";
import { DEFAULT_HELP_TOPIC_ID, HELP_TOPICS, focusedHelpTopic, opensHelp, requestHelpTopic } from "./help";
import type { HelpTopicId } from "./help";
import { useAutosaveSettings } from "./autosaveSettings";
import { getSetting, setSetting, useSettingsRevision } from "./settingsStore";
import { useAutosave } from "./useAutosave";
import { useUiLanguage } from "./uiLanguage";

// How often the browser asks the server what a running load is doing
// (ADR-0023). Fast enough that a phase lasting a second is still seen,
// slow enough that a poll costs nothing next to the import it is watching.
const LOAD_POLL_INTERVAL_MS = 250;

// F3. The left column's two fixed blocks may be dragged between roughly
// two rows and most of a tall column; the project explorer between them
// takes whatever is left, which is the point of the exercise. `MIN` is
// "one row plus its padding, still recognisably a list"; `MAX` exists so
// a slip of the hand cannot hide the explorer entirely.
const STACK_BLOCK_MIN_PX = 72;
const STACK_BLOCK_MAX_PX = 480;

const NAVIGATION_PANE = { defaultWidth: 250, min: 200, max: 480 } as const;
const INSPECTOR_PANE = { defaultWidth: 360, min: 280, max: 700 } as const;
const UI_SCALE = { defaultValue: 1, min: 0.8, max: 1.5, step: 0.1 } as const;
// Match styles.css's inspector stack breakpoint and center minimum: the
// browser's media queries do not account for root CSS zoom.
const INSPECTOR_STACK_BREAKPOINT_PX = 1100;
const WORKBENCH_CENTER_MIN_PX = 200;

function boundedPreference(value: unknown, fallback: number, min: number, max: number): number {
  return typeof value === "number" && Number.isFinite(value)
    ? Math.max(min, Math.min(max, value))
    : fallback;
}

// The banner names the file, never the path the user picked it from —
// same rule the server's snapshot follows, for the same reason.
function fileNameOf(path: string): string {
  const name = path.split(/[\\/]/).pop();
  return name && name.length > 0 ? name : path;
}

// ISSUE-04: the user's selected UI language, not an unrelated browser locale.
function formatLastSaved(iso: string, language: string): string {
  const parsed = new Date(iso);
  if (Number.isNaN(parsed.getTime())) return iso;
  return new Intl.DateTimeFormat(language, {
    dateStyle: "short",
    timeStyle: "medium",
  }).format(parsed);
}

type AppProps = {
  manifestVersion?: string;
  /**
   * The companion's explicit return marker was consumed. The editor
   * resumes the server's open project on every mount either way; only an
   * automatic resume (a reload, a reopened tab) announces itself.
   */
  editorReturn?: boolean;
  /**
   * What `AuthGate` knows about the session this shell is running inside
   * (ADR-0026). Absent in the tests that render `App` directly, and
   * `required: false` on the desktop shell — both mean the same thing here:
   * no session exists, so no way to end one is offered.
   */
  session?: SessionControls;
};

interface SnapshotLifetime {
  initialized: boolean;
  serverIncarnation: string | null;
  revision: number;
  retiredServerIncarnations: Set<string>;
}

function acceptedSnapshotLifetime(
  current: SnapshotLifetime,
  tree: ProjectTree,
): SnapshotLifetime | null {
  const revision = tree.snapshot_revision ?? 0;
  const serverIncarnation = tree.server_incarnation ?? null;
  if (!current.initialized) {
    return {
      initialized: true,
      serverIncarnation,
      revision,
      retiredServerIncarnations: new Set(),
    };
  }
  if (serverIncarnation === null) {
    if (current.serverIncarnation !== null || revision < current.revision) return null;
    return { ...current, revision };
  }
  if (serverIncarnation === current.serverIncarnation) {
    return revision < current.revision ? null : { ...current, revision };
  }
  if (current.retiredServerIncarnations.has(serverIncarnation)) return null;
  const retiredServerIncarnations = new Set(current.retiredServerIncarnations);
  if (current.serverIncarnation !== null) {
    retiredServerIncarnations.add(current.serverIncarnation);
  }
  return { initialized: true, serverIncarnation, revision, retiredServerIncarnations };
}

function App(props: AppProps) {
  return <ActivityProvider><CatalogueJobsProvider><AppBody {...props} /></CatalogueJobsProvider></ActivityProvider>;
}

function AppBody({ manifestVersion = packageVersion, session, editorReturn = false }: AppProps) {
  const activity = useActivityController();
  const {controller: catalogueController, state: catalogueJobs} = useCatalogueJobs();
  const [catalogueActivityOpen, setCatalogueActivityOpen] = useState(0);
  useEffect(() => observeCatalogueActivity(catalogueController, activity), [catalogueController, activity]);
  const projectActivityScope = useRef<object>({});
  const activitySerial = useRef(0);
  const loadActivity = useRef<ActivityHandle | null>(null);
  // Called unconditionally on every render (not just from `SettingsPanel`,
  // which only mounts once Settings is opened) so `useUiLanguage()`'s own
  // effect — setting `document.documentElement.lang` — runs for the whole
  // session, not only for whoever happens to open Settings first. See
  // `App.test.tsx`'s "lang attribute is correct on a fresh mount" test.
  const t = useTranslate();
  // For answers that arrive after the render that asked, e.g. the resume
  // notice: they speak the language of the moment they appear.
  const latestT = useRef(t);
  latestT.current = t;
  const [uiLanguage] = useUiLanguage();
  useEffect(() => {
    document.title = `KNXBench ${manifestVersion}`;
  }, [manifestVersion]);
  // Rebuilt every render instead of hoisted to module scope: a module-level
  // `const` would call `t()` exactly once at import time and freeze the
  // filter name in whatever language happened to be active then — the same
  // trap `commandRegistry.ts`'s `COMMANDS` had before task 3's fix.
  // Open only: KNXBench reads `.knxproj` and never writes one (ADR-0028).
  const etsProjectFilter = [{ name: t("app.filterName.etsProject"), extensions: ["knxproj"] }];
  const knxdbFilter = [{ name: t("app.filterName.knxDesktopProject"), extensions: ["knxdb"] }];
  const [tree, setTree] = useState<ProjectTree | null>(null);
  const comparisons = useDeviceComparisons(tree, activity);
  const treeRef = useRef(tree); treeRef.current = tree;
  const [flowProjectScope, setFlowProjectScope] = useState(() => createFlowScope());
  const flowScopeRef = useRef(flowProjectScope); flowScopeRef.current = flowProjectScope;
  // AR08: which import is waiting for its project password, and why.
  const [passwordPrompt, setPasswordPrompt] = useState<
    { path: string; reason: ProjectPasswordRefusal; discardChanges: boolean } | null
  >(null);
  // AR18 review F1: an open or import that would replace unsaved edits
  // asks first, like Quit; `discardChanges` reaches the server only from
  // this dialog's explicit button.
  const [replaceConfirm, setReplaceConfirm] = useState<{ path: string; kind: "import" | "open" } | null>(null);
  const [replaceSaving, setReplaceSaving] = useState(false);
  // Save As named an existing file and the server refused it: the open
  // question and how to answer the Save As waiting for it.
  const [overwritePrompt, setOverwritePrompt] = useState<
    { path: string; answer: (replace: boolean) => void } | null
  >(null);
  // Bumped whenever the pending replacement is decided or withdrawn, so a
  // late save-first result can tell it no longer speaks for the user.
  const replaceAttemptRef = useRef(0);
  const loadDiscardRef = useRef(false);
  // Modern responses are ordered within an opaque server lifetime. The set
  // of retired lifetimes prevents a delayed reply from switching the UI back
  // after a restarted server has been accepted. Legacy responses remain in
  // one revision-only lifetime and cannot replace a modern one.
  const snapshotLifetimeRef = useRef<SnapshotLifetime>({
    initialized: false,
    serverIncarnation: null,
    revision: 0,
    retiredServerIncarnations: new Set(),
  });
  const { toasts, pendingCount, queueDropped, notifications, notificationDroppedCount, pushUpdate, pushError, clearErrors, pushFun, pushAchievements, dismiss, finishExit, pause, resume } = useToasts();
  const updates = useReleaseUpdates(update => pushUpdate(t("updates.available", { version: update.version }), update.url));
  const [logTarget, setLogTarget] = useState<{ id: number } | null>(null);
  // DIAG-03: the one Report problem wizard; every entry and shortcut opens it here.
  const [reportRequest, setReportRequest] = useState<ReportProblemRequest | null>(null);
  // ADR-0089. Unlocks are announced in the language of the moment they
  // happen; the tracker itself never translates anything.
  const achievements = useAchievements((definitions) =>
    pushAchievements(
      definitions.map((d) => ({ title: t(d.titleKey), description: t(d.descriptionKey), tier: d.tier, glyph: d.glyph })),
      (count) => t("achievements.moreUnlocked", { count }),
    ),
  );
  const [achievementsEnabled] = useAchievementsEnabled();
  const [achievementsOpen, setAchievementsOpen] = useState(false);
  useEffect(() => {
    if (!tree) return;
    emitAchievementEvent({ type: "projectObserved", ...observeProject(tree) });
  }, [tree]);
  // Bumped on every error path below, threaded into `LogPanel` as a second
  // effect dependency alongside `tree`. `tree` only changes on a
  // *successful* operation, so without this a failed save/export/edit/
  // undo/redo/import pushes an error entry on the server that the open Log
  // tab would not show until some unrelated successful operation happened
  // to change the tree — exactly the case this feature exists for.
  const [logVersion, setLogVersion] = useState(0);

  function reportError(e: unknown) {
    setLogVersion((v) => v + 1);
    pushError(api.errorMessage(e));
  }
  // Whether the backend's atomically published `AppState.store_path` is set,
  // mirrored only so "Save" knows whether it can skip the dialog. Accepted
  // server snapshots update this flag with their owning project; stale or
  // retired responses cannot change either one.
  const [hasStorePath, setHasStorePath] = useState(false);
  // The one project load that can be in flight, ADR-0023's whole client
  // side. `loadSource` doubles as the banner's visibility: it is set the
  // moment a file is picked and cleared only by a load that succeeded, so
  // a failure leaves the banner up saying which phase it died in.
  const [loadSource, setLoadSource] = useState<string | null>(null);
  const [loadSnapshot, setLoadSnapshot] = useState<api.LoadProgressSnapshot | null>(null);
  const [loading, setLoading] = useState(false);
  // The duplicate guard is a ref rather than `loading`: two clicks in the
  // same tick would both read the same stale state value, and the second
  // one would reach the server for a `409` it never needed to earn.
  const loadingRef = useRef(false);
  // ADR-0023's client half of ownership (fix round 3, F9): the opaque
  // token this load generates for itself before its POST, so `ownsOperation`
  // has an exact fact to compare against instead of an id-and-source
  // heuristic. A ref, not state: the poll must read the current value, not
  // the one captured when its effect was created.
  const loadClientTokenRef = useRef<string>("");
  // Which load is current, bumped the instant one ends (fix round 6,
  // F-C). Ownership answers "whose operation is this?"; this answers the
  // other half, "is that load still the one on screen?". The poll
  // interval is still armed while `runLoad`'s catch awaits its final
  // snapshot, and the effect's `cancelled` latch closes later still —
  // it is set by React's cleanup, not synchronously by `finally` — so a
  // poll resolving in between used to write a `running` snapshot over a
  // failure that was already on screen, and polling then stopped with
  // the banner frozen on a phase that was over. Captured before the
  // await, compared after: a generation that moved means the answer is
  // about a load nobody is watching any more.
  const loadGenerationRef = useRef(0);
  // Purely decorative, and kept well away from `loadGenerationRef` above:
  // this one only makes the banner a new element per load, so its flavour
  // line reshuffles instead of carrying the previous load's order and
  // position into the next one. Nothing reads it but React's `key`.
  const [loadKey, setLoadKey] = useState(0);
  const [selection, setSelection] = useState<Selection | null>(null);
  // Issue #42: one pass per tree snapshot and language, also when the panel is folded (its count is in the title).
  const pendingSummary = useMemo(() => tree ? pendingDevicesSummary(tree, uiLanguage) : null, [tree, uiLanguage]);
  const [revealRequest, setRevealRequest] = useState<{
    selection: Selection;
    generation: number;
  } | null>(null);
  const revealGenerationRef = useRef(0);
  const [deviceDetail, setDeviceDetail] = useState<DeviceDetail | null>(null);
  const [deviceDetailLoading, setDeviceDetailLoading] = useState(false);
  const [navigationCatalogue, setNavigationCatalogue] = useState<DeviceCatalog | null>(null);
  const [searchOpen, setSearchOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [logOpen, setLogOpen] = useState(false);
  // Set by the Overview's import counters; `LogPanel` consumes it once.
  const [logImportFocus, setLogImportFocus] = useState<LogImportFocus | null>(null);
  const [monitorOpen, setMonitorOpen] = useState(false);
  const [monitorMounted, setMonitorMounted] = useState(false);
  // "Download to device…" requests; each click gets a new nonce so a repeat
  // on the same device acts again. Navigation only: nothing plans or sends.
  const [downloadHandoff, setDownloadHandoff] = useState<DownloadHandoff | null>(null);
  const composeNonceRef = useRef(0);
  const [composeHandoff, setComposeHandoff] = useState<{ nonce: number; address: string } | null>(null);

  /** Issue #51: "Send value…" on a selected group address → monitor compose form. */
  function openComposeFor(address: string) {
    setSettingsOpen(false); setLogOpen(false); setMonitorOpen(true);
    setComposeHandoff({ nonce: ++composeNonceRef.current, address });
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }
  const [downloadTabRequest, setDownloadTabRequest] = useState(0);
  const [downloadAllRequest, setDownloadAllRequest] = useState(0);
  const downloadNonceRef = useRef(0);
  useEffect(() => { if (monitorOpen) setMonitorMounted(true); }, [monitorOpen]);
  // A visibility override, not a project view: keep the real editor owners
  // mounted beneath Settings so unapplied notes and instructions survive.
  const [settingsOpen, setSettingsOpen] = useState(false);
  // WP-26: a section jump only from the status bar's own callback; the bare
  // `onClick={openSettings}` buttons pass a MouseEvent and stay on the title.
  const [settingsJump, setSettingsJump] = useState<{ section: "bus"; nonce: number } | null>(null);
  function openSettings() {
    setSettingsOpen(true);
    setSettingsJump(null);
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }
  const settingsJumpCount = useRef(0);
  function openBusSettings() {
    openSettings();
    settingsJumpCount.current += 1;
    setSettingsJump({ section: "bus", nonce: settingsJumpCount.current });
  }
  const [historyOpen, setHistoryOpen] = useState(false);
  const [pluginDataOpen, setPluginDataOpen] = useState(false);
  const [missingNamesOpen, setMissingNamesOpen] = useState(false);
  // Q4: the automatic open carries a Later button; a manual open does not.
  const [missingNamesAutoOpened, setMissingNamesAutoOpened] = useState(false);
  const [storedBusAccessOpen, setStoredBusAccessOpen] = useState(false);
  const [nativeExportReviewed, setNativeExportReviewed] = useState<ProjectTree | null>(null);
  const [helpOpen, setHelpOpen] = useState(false);
  const [helpTopicId, setHelpTopicId] = useState<HelpTopicId>(DEFAULT_HELP_TOPIC_ID);
  const [aboutOpen, setAboutOpen] = useState(false);
  // ADR-0084: opens by itself once per release stage over an empty
  // workbench; the File menu and the palette open it any time.
  const guide = useOnboardingGuide({ projectOpen: tree !== null, busy: loading });
  // F4. Only ever true inside the Tauri shell, and only with edits the
  // command stack can still undo — see `quitRequested` below for why that
  // is the dirty signal.
  const [quitConfirmOpen, setQuitConfirmOpen] = useState(false);
  const [quitSaving, setQuitSaving] = useState(false);
  // Which Save-and-quit attempt, if any, the user still wants. Every way
  // out of the quit dialog (Cancel, Escape, backdrop) bumps it, so a save
  // that resolves after the user changed their mind saves and nothing
  // more — it never quits on an answer the user has already withdrawn.
  const quitAttemptRef = useRef(0);
  // F1. The native `<details>` the File menu is. React does not own its
  // `open` attribute (nothing here re-renders when the user clicks the
  // summary), so closing it means writing that attribute, exactly as the
  // `Escape` handler on the element already does.
  const fileMenuRef = useRef<HTMLDetailsElement | null>(null);
  // The first-level File menu is named by and controlled from the File control through this id.
  const fileMenuId = useId();
  // F3. `null` means "whatever the content needs", which is the height
  // these two blocks have always had; a number means the user has moved
  // the separator. `PaneSplitter` measures the element to report an honest
  // `aria-valuenow` while the value is still `null`.
  const [navHeight, setNavHeight] = useState<number | null>(null);
  const [diagnosticsHeight, setDiagnosticsHeight] = useState<number | null>(null);
  const navBlockRef = useRef<HTMLElement | null>(null);
  const diagnosticsBlockRef = useRef<HTMLElement | null>(null);
  type WorkspaceView = "overview" | "catalog" | "devices" | "device" | "notes" | StructureView;
  const [view, setView] = useState<WorkspaceView>("overview");
  // Project notes (docs/contracts/project-note-editor-host.md). The view
  // mounts on its first visit and then stays mounted for that project
  // identity, so workbench navigation never drops a draft and projects that
  // never open it never read notes. The draft flags (notes, and the device
  // editor's installation instructions) guard the ways out of the project:
  // open/import, new project and quit.
  const notesIdentity = tree ? `${tree.server_incarnation ?? ""}\u0000${tree.project_incarnation ?? ""}` : null;
  const [notesMountedFor, setNotesMountedFor] = useState<string | null>(null);
  const draftsRef = useRef({ notes: false, instructions: false });
  const [noteDraftGuard, setNoteDraftGuard] = useState<{ resume: () => void } | null>(null);
  const projectExitsRef = useRef<{ load: (path: string, kind: "import" | "open") => Promise<void>; newProject: () => void; quit: () => void } | null>(null);
  useEffect(() => {
    if (view === "notes" && notesIdentity !== null) setNotesMountedFor(notesIdentity);
  }, [view, notesIdentity]);
  const deviceOriginRef = useRef<{ view: WorkspaceView; log: boolean; monitor: boolean; selection: Selection | null } | null>(null);
  const [buildingScope, setBuildingScope] = useState<number | null>(null);
  // The group-address view's counterpart of `buildingScope`: which range
  // the address table is scoped to. Owned here, not inside the table, for
  // the same reason `buildingScope` is: selecting a range in the tree has
  // to move the workspace, and two copies of "the current scope" would be
  // two things that agree only by luck.
  const [addressScope, setAddressScope] = useState<number | null>(null);
  const [navigationOpen, setNavigationOpen] = useState(true);
  const workbenchRef = useRef<HTMLElement>(null);
  const saveButtonRef = useRef<HTMLButtonElement>(null);
  const commandEntryRef = useRef<HTMLButtonElement>(null);
  useCrtInteractions(workbenchRef);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const [viewportWidth, setViewportWidth] = useState(() => window.innerWidth);
  useEffect(() => {
    const onResize = () => setViewportWidth(window.innerWidth);
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);
  const [catalogTarget, setCatalogTarget] = useState<{ lineId: number | null } | null>(null);
  // ADR-0093: the add-device wizard and where it was opened from.
  const [deviceWizard, setDeviceWizard] = useState<{ target: DeviceWizardTarget; product?: CatalogItem } | null>(null);
  // The from-scratch project launcher. Owned here rather than inside the
  // welcome screen because the File menu and the command palette open the
  // same dialog, and a project can be started with one already open.
  const [newProjectOpen, setNewProjectOpen] = useState(false);
  // Exactly one multi-selection for the whole shell, shared by the project
  // tree and the group-address table, feeding exactly one
  // `BulkActionToolbar` (stage 4 brief, item 2 — reuse the validated
  // commands, do not duplicate the state machine).
  const { multiSelection, onItemClick, clear: clearMultiSelection } = useMultiSelection(
    tree,
    (sel) => void selectEntity(sel),
  );
  const [themeId, setThemeId] = useThemeId();
  const appearance = useAppearance();  const { level: motionLevel, setLevel: setMotionLevel, style: motionStyle, setStyle: setMotionStyle } = useMotion();
  const [productLanguage, setProductLanguage] = useProductLanguage();
  useSettingsRevision();
  const uiScale = boundedPreference(getSetting("uiScale"), UI_SCALE.defaultValue, UI_SCALE.min, UI_SCALE.max);
  const navigationWidth = boundedPreference(getSetting("navigationPaneWidth"), NAVIGATION_PANE.defaultWidth, NAVIGATION_PANE.min, NAVIGATION_PANE.max);
  const inspectorWidth = boundedPreference(getSetting("inspectorPaneWidth"), INSPECTOR_PANE.defaultWidth, INSPECTOR_PANE.min, INSPECTOR_PANE.max);
  const inspectorVisible = inspectorOpen && !settingsOpen && !logOpen && !monitorOpen;
  const stackInspector = inspectorVisible && viewportWidth > INSPECTOR_STACK_BREAKPOINT_PX
    && (navigationOpen ? navigationWidth : 0) + inspectorWidth + WORKBENCH_CENTER_MIN_PX > viewportWidth / uiScale;
  useEffect(() => {
    document.documentElement.style.setProperty("--app-ui-scale", String(uiScale));
    return () => { document.documentElement.style.removeProperty("--app-ui-scale"); };
  }, [uiScale]);
  // WP-26: the status bar wraps (narrow window, language, zoom, bus state or
  // error text), so toasts and the autosave countdown are anchored above its
  // measured top instead of the viewport bottom. DOMRects are visual pixels
  // under the root zoom; CSS lengths are layout pixels, hence the division.
  const footerRef = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const footer = footerRef.current;
    const workbench = workbenchRef.current;
    if (!footer || !workbench) return;
    function measure() {
      const clearance = (workbench!.getBoundingClientRect().bottom - footer!.getBoundingClientRect().top) / appUiScale();
      workbench!.style.setProperty("--workbench-footer-clearance", `${Math.max(0, Math.ceil(clearance))}px`);
    }
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(footer);
    window.addEventListener("resize", measure);
    return () => {
      observer?.disconnect();
      window.removeEventListener("resize", measure);
    };
  }, [uiScale, uiLanguage]);
  // `[]` both before the fetch resolves and if it fails — SettingsPanel
  // already renders that state honestly (a disabled select explaining "no
  // product database installed"), so a failed fetch needs no separate
  // error toast here.
  const [productLanguages, setProductLanguages] = useState<ProductLanguage[]>([]);
  const [catalogueRefreshFailed, setCatalogueRefreshFailed] = useState(false);
  const [catalogueReadAttempt, setCatalogueReadAttempt] = useState(0);

  useEffect(() => {
    let current = true;
    api
      .productLanguages()
      .then(rows => { if (current) { setProductLanguages(rows); setCatalogueRefreshFailed(false); } })
      .catch(() => { if (current && catalogueJobs.catalogueRevision > 0n) setCatalogueRefreshFailed(true); });
    return () => { current = false; };
  }, [catalogueJobs.catalogueRevision, catalogueReadAttempt]);
  // Mirrors `selection` synchronously so in-flight device_detail responses
  // can tell, once they land, whether the selection has since moved on —
  // state updates alone are too late to check inside the same async
  // callback that reads them.
  const selectionRef = useRef<Selection | null>(null);
  // Guards every `api.deviceDetail` call site (`selectEntity`,
  // `handleTreeUpdate`, and the language-change effect below) against its
  // own stale replies: the selection check alone (`selectionRef.current`
  // still naming the same device) is always true across a language
  // change, since the selection never moves — only the language does. Two
  // rapid language switches, or a language switch racing a later
  // edit-triggered refetch, would otherwise let whichever response
  // happens to land last win, regardless of which request it answers.
  // Same `requestId` idiom `CatalogBrowser.tsx`'s `requestIdRef` and
  // `ParameterPanel.tsx`'s own use for the identical hazard.
  const deviceDetailRequestIdRef = useRef(0);

  useEffect(() => {
    function openTopic(event: Event) {
      const requested = (event as CustomEvent<{ topicId?: string }>).detail?.topicId;
      const topicId = HELP_TOPICS.find((topic) => topic.id === requested)?.id ?? DEFAULT_HELP_TOPIC_ID;
      if (document.querySelector(".fs-picker, [data-project-history-busy]")) return;
      setHistoryOpen(false);
      setSearchOpen(false);
      setPaletteOpen(false);
      setSettingsOpen(false);
      setNewProjectOpen(false);
      setCatalogTarget(null);
      setView((current) => current === "catalog" ? "overview" : current);
      setHelpTopicId(topicId);
      setHelpOpen(true);
    }
    window.addEventListener("knxbench:open-help", openTopic);
    return () => window.removeEventListener("knxbench:open-help", openTopic);
  }, []);

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      // A durable restore must finish publishing its returned project before
      // global shortcuts can replace/unmount its dialog.
      if (document.querySelector("[data-project-history-busy]")) {
        if (e.ctrlKey || e.metaKey || e.key === "F1") e.preventDefault();
        return;
      }
      const zoomDirection = ["+", "=", "Add"].includes(e.key) ? 1
        : ["-", "_", "Subtract"].includes(e.key) ? -1 : e.key === "0" ? 0 : null;
      if ((e.ctrlKey || e.metaKey) && !e.altKey && zoomDirection !== null) {
        const active = e.target instanceof HTMLElement ? e.target : document.activeElement;
        if (active instanceof HTMLElement && active.closest('input, textarea, select, [contenteditable="true"], [contenteditable=""]')) return;
        e.preventDefault();
        const current = boundedPreference(getSetting("uiScale"), UI_SCALE.defaultValue, UI_SCALE.min, UI_SCALE.max);
        const next = zoomDirection === 0 ? UI_SCALE.defaultValue
          : Math.round((current + zoomDirection * UI_SCALE.step) * 10) / 10;
        setSetting("uiScale", boundedPreference(next, UI_SCALE.defaultValue, UI_SCALE.min, UI_SCALE.max));
        return;
      }
      if (opensHelp(e)) {
        // F1 is the browser's help key as well as ours, so it has to be
        // taken before anything else looks at it.
        e.preventDefault();
        // Replace other overlays through the shared topic-opening path.
        // The native file picker owns a separate React root and cannot be
        // replaced from here.
        if (document.querySelector(".fs-picker")) return;
        requestHelpTopic(focusedHelpTopic(document.activeElement));
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        if (tree) {
          setPaletteOpen(false);
          setSearchOpen(true);
        }
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "p") {
        e.preventDefault();
        setSearchOpen(false);
        setHistoryOpen(false);
        setPaletteOpen(true);
        return;
      }
      if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== "z") return;
      if (e.target instanceof HTMLElement && e.target.closest('input, textarea, select, [contenteditable="true"], [role="dialog"]')) return;
      e.preventDefault();
      if (e.shiftKey) {
        if (tree?.can_redo) void redo();
      } else {
        if (tree?.can_undo) void undo();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  });

  // F1, second half. A native `<details>` closes on `Escape` and on a
  // second click of its summary, and on nothing else — clicking the
  // workbench behind an open File menu leaves it hanging over the
  // workspace. This is deliberately `pointerdown` rather than `click`: the
  // menu should be gone by the time whatever was clicked reacts, and a
  // drag that starts outside the menu counts as leaving it.
  //
  // Unlike the F1 handler above, this one needs no `.fs-picker` carve-out.
  // The picker mounts outside the menu, so a pointer landing in it closes
  // the menu — which is exactly right, and closes nothing the picker owns.
  useEffect(() => {
    function handlePointerDown(e: PointerEvent) {
      const menu = fileMenuRef.current;
      if (!menu?.open) return;
      if (e.target instanceof Node && menu.contains(e.target)) return;
      menu.open = false;
    }
    document.addEventListener("pointerdown", handlePointerDown);
    return () => document.removeEventListener("pointerdown", handlePointerDown);
  }, []);

  const startupToastShown = useRef(false);
  useEffect(() => {
    if (startupToastShown.current) return; // StrictMode double-invoke guard
    startupToastShown.current = true;
    const message = pickStartupToast(new Date());
    if (message) pushFun(message);
  }, []);

  // T25 — look for KNX-compatible IP interfaces once, at application
  // start. Deliberately not awaited and deliberately without any UI of its
  // own here: it must not hold up first paint, must not delay a project
  // from loading, and must not put anything in front of a user whose
  // network has no KNX installation on it, which is the common case on a
  // laptop. Whatever it finds is an offer the bus monitor's gateway field
  // makes later; nothing connects on its own. `ensureBusDiscovery` is
  // idempotent, so StrictMode's double invoke needs no guard of its own
  // here — unlike the toast above, which would otherwise fire twice.
  useEffect(() => {
    ensureBusDiscovery();
  }, []);

  // ADR-0127: every editor mount resumes the project the server still
  // holds (a reload, a reopened tab, the companion's return), so closing a
  // browser tab by accident loses nothing. This is a read, never an
  // open/import/replacement operation; a server with no project answers
  // 400 and the welcome screen stays. Anything the user started meanwhile
  // wins over the late answer.
  useEffect(() => {
    let cancelled = false;
    const scope = projectActivityScope.current;
    const task = activity.begin({ kind: "resume", operationId: String(++activitySerial.current), projectScope: scope, access: "read" });
    void api.currentProject().then(current => {
      if (cancelled || scope !== projectActivityScope.current || treeRef.current !== null || loadingRef.current) { task.finish("discarded"); return; }
      if (!resetTree(current, () => { task.update(projectActivityContext(current)); task.finish(); })) {
        task.finish("discarded"); return;
      }
      setHasStorePath(current.has_store_path);
      if (!editorReturn) pushFun(latestT.current(current.is_modified ? "resume.noticeUnsaved" : "resume.notice"));
    }).catch(error => {
      if (!cancelled && scope === projectActivityScope.current && treeRef.current === null && !loadingRef.current && api.errorStatus(error) !== 400) { task.finish("failed", api.errorMessage(error)); reportError(error); }
      else task.finish("discarded");
    });
    return () => { cancelled = true; task.finish("discarded"); };
    // Once per mount: the marker cannot change after `main.tsx` read it.
  }, []);

  // Opens (or focuses) the read-only diagnostic companion. Every outcome is
  // reported: a blocked popup and a refused webview are ordinary results on
  // the platforms this ships to, and codex-goal.md is explicit that the
  // monitor must stay fully usable in this window when no second one is
  // available — which it does, because this button adds a window and moves
  // nothing out of here.
  async function openCompanion() {
    const result = await openCompanionWindow(window.location.href);
    if (result === "blocked") pushError(t("companion.blocked"), { serverText: false });
    else if (result === "failed") pushError(t("companion.failed"), { serverText: false });
  }

  function withdrawProjectReads() {
    activity.invalidateScope(projectActivityScope.current);
    projectActivityScope.current = {};
  }

  function publishTree(newTree: ProjectTree): boolean {
    const nextLifetime = acceptedSnapshotLifetime(snapshotLifetimeRef.current, newTree);
    if (nextLifetime === null) return false;
    // Publish before adopting the tree so another window's already accepted
    // lifetime can veto a delayed local reply. The same record must exist
    // before a confirmed style response can rebase its exact bus session.
    if (!publishProjectContext(newTree)) return false;
    const previous = treeRef.current;
    if (previous && (previous.server_incarnation !== newTree.server_incarnation || previous.project_incarnation !== newTree.project_incarnation)) withdrawProjectReads();
    snapshotLifetimeRef.current = nextLifetime;
    rebasePublishedSessionContext(newTree);
    treeRef.current = newTree;
    setTree(newTree);
    return true;
  }

  function resetTree(newTree: ProjectTree, onAdmitted?: () => void): boolean {
    const previousScope = projectActivityScope.current;
    if (!publishTree(newTree)) return false;
    // Resume settles only after admission, before resetting its initial read scope.
    onAdmitted?.();
    if (previousScope === projectActivityScope.current) withdrawProjectReads();
    setHistoryOpen(false);
    const scope = createFlowScope(); flowScopeRef.current = scope; setFlowProjectScope(scope);
    setBuildingScope(null);
    setAddressScope(null);
    deviceOriginRef.current = null;
    setNavigationCatalogue(null);
    ++deviceDetailRequestIdRef.current;
    setDeviceDetailLoading(false);
    setLoadKey((value) => value + 1);
    setView((current) => current === "device" ? "devices" : current);
    // Ids from the previous project mean nothing in this one, and a stale
    // bulk selection would offer to delete whatever happens to share those
    // ids now.
    clearMultiSelection();
    selectionRef.current = null;
    setSelection(null);
    setDeviceDetail(null);
    return true;
  }

  async function selectEntity(sel: Selection) {
    setSettingsOpen(false);
    if (sel.kind === "device") {
      if (view !== "device" || logOpen || monitorOpen) {
        deviceOriginRef.current = { view, log: logOpen, monitor: monitorOpen, selection: selectionRef.current };
      }
      setView("device");
      if (window.innerWidth <= 650) setNavigationOpen(false);
    }
    if (sel.kind === "installation") {
      setInspectorOpen(true);
      if (window.innerWidth <= 650) setNavigationOpen(false);
    }
    setDeviceDetailLoading(sel.kind === "device");
    selectionRef.current = sel;
    setSelection(sel);
    // Never leave the previous device's editable fields under a new selection
    // while its asynchronous detail request is pending or fails.
    setDeviceDetail(null);
    if (sel.kind === "building_part") {
      setBuildingScope(sel.id);
      setView("buildings");
    } else if (sel.kind === "area" || sel.kind === "line") {
      setView("topology");
    } else if (sel.kind === "group_address" || sel.kind === "group_range") {
      if (sel.kind === "group_range") setAddressScope(sel.id);
      setView("addresses");
    }
    setLogOpen(false);
    setMonitorOpen(false);
    // Selecting something does not answer an unread error card.
    if (sel.kind !== "device") {
      // Group-address/building-part detail resolves synchronously from
      // `tree` inside Inspector — nothing to fetch, and no stale
      // `deviceDetail` should linger from a previous device selection.
      setDeviceDetail(null);
      return;
    }
    await readSelectedDevice(sel.id, productLanguage);
  }

  async function readSelectedDevice(id: number, language: string | null) {
    const requestId = ++deviceDetailRequestIdRef.current;
    const scope = projectActivityScope.current;
    const owner = treeRef.current;
    const device = owner ? collectDevices(owner).get(id) : undefined;
    const task = activity.begin({ kind: "deviceDetail", operationId: String(++activitySerial.current),
      projectScope: scope, entityId: String(id), access: "read" }, {
      ...projectActivityContext(owner), entities: device ? [{ label: deviceLabel(t, device), address: device.address }] : undefined,
    });
    const live = () => scope === projectActivityScope.current && requestId === deviceDetailRequestIdRef.current
      && selectionRef.current?.kind === "device" && selectionRef.current.id === id;
    try {
      const detail = await api.deviceDetail(id, language);
      if (!live()) { task.finish("discarded"); return; }
      setDeviceDetail(detail);
      setDeviceDetailLoading(false);
      task.finish();
    } catch (error) {
      if (!live()) { task.finish("discarded"); return; }
      task.finish("failed", api.errorMessage(error));
      setDeviceDetailLoading(false);
      reportError(error);
      setDeviceDetail(null);
    }
  }

  function openDownload(deviceId: number) {
    setSettingsOpen(false);
    const current = treeRef.current;
    if (!current) return;
    setDownloadHandoff(buildDownloadHandoff(current, deviceId, ++downloadNonceRef.current));
    setLogOpen(false); setMonitorOpen(true);
    // The pending-programming panel sits in the navigation; on a phone it covers the download tab.
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }

  /** "Download all…" (ADR-0172) → the download tab's batch review; plans only, sends nothing. */
  function openDownloadAll() {
    setSettingsOpen(false);
    setDownloadAllRequest(n => n + 1);
    setLogOpen(false); setMonitorOpen(true);
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }

  /** Status-bar progress → the running download's own panel; selects and starts nothing. */
  function openDownloadTab() {
    setSettingsOpen(false);
    setDownloadTabRequest(n => n + 1);
    setLogOpen(false); setMonitorOpen(true);
  }

  function openDevices() {
    setSettingsOpen(false);
    setView("devices"); setLogOpen(false); setMonitorOpen(false);
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }

  function backFromDevice() {
    setSettingsOpen(false);
    const origin = deviceOriginRef.current;
    if (!origin) { openDevices(); return; }
    deviceOriginRef.current = null;
    ++deviceDetailRequestIdRef.current;
    setDeviceDetailLoading(false);
    selectionRef.current = origin.selection;
    setSelection(origin.selection);
    if (origin.selection?.kind !== "device" || origin.selection.id !== deviceDetail?.id) setDeviceDetail(null);
    setView(origin.view === "device" ? "devices" : origin.view);
    setLogOpen(origin.log); setMonitorOpen(origin.monitor);
  }

  function openCatalog(lineId: number | null) {
    setSettingsOpen(false);
    setCatalogTarget({ lineId });
    setView("catalog");
    setLogOpen(false);
    setMonitorOpen(false);
    // On a stacked viewport the navigation occupies the first screenful.
    // Collapse it after its own catalog action so the workspace is visible;
    // the toolbar's Navigation control still reopens it on demand.
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }

  function selectSearchResult(sel: Selection): void {
    setRevealRequest({ selection: sel, generation: ++revealGenerationRef.current });
    void selectEntity(sel);
  }

  async function navigateFlow(model: FlowModel, target: FlowTarget): Promise<boolean> {
    const scope = flowScopeRef.current;
    const currentTree = treeRef.current;
    if (!resolveFlowNavigation(model, target, currentTree, scope) || !currentTree?.server_incarnation || currentTree.snapshot_revision === undefined) return false;
    try {
      // GET verifies the currently open server project, including replacements
      // outside this editor. The revision changes on mutations, not reads.
      const current = await api.currentProject();
      if (flowScopeRef.current !== scope || treeRef.current !== currentTree || current.server_incarnation !== currentTree.server_incarnation || current.snapshot_revision !== currentTree.snapshot_revision) return false;
      const selection = resolveFlowNavigation(model, target, current, scope);
      if (!selection) return false;
      clearMultiSelection();
      setNavigationOpen(true); setInspectorOpen(true); setAddressScope(null);
      selectSearchResult(selection);
      return true;
    } catch { return false; }
  }

  function completeSearchReveal(generation: number): void {
    setRevealRequest((request) => request?.generation === generation ? null : request);
  }

  function toggleNavigation(): void {
    if (navigationOpen) setRevealRequest(null);
    setNavigationOpen((open) => !open);
  }

  // After any command/undo/redo: the tree refreshes unconditionally (an
  // address edit changes its label), and — if a device is currently
  // selected — its detail refreshes alongside it (its own fields, or
  // nothing if the edit targeted a different device — device_detail is
  // cheap enough to always refetch rather than track which device a given
  // command touched). A group-address or building-part selection needs no
  // refetch: Inspector reads it straight out of the refreshed `tree` prop.
  // If the selection has moved on by the time this response lands (the
  // user clicked another device while this edit's request was in flight),
  // the stale result is discarded instead of overwriting the newly
  // selected device's detail.
  async function handleTreeUpdate(newTree: ProjectTree) {
    if (!publishTree(newTree)) return;
    const sel = selectionRef.current;
    if (sel?.kind !== "device") return;
    await readSelectedDevice(sel.id, productLanguage);
  }

  // A language change while a device is already selected must refetch its
  // detail — otherwise the com-object names/descriptions on screen keep
  // showing the previous language until some unrelated edit happens to
  // trigger `handleTreeUpdate`. Neither `selectEntity` nor
  // `handleTreeUpdate` fires here on its own, since neither the selection
  // nor the tree changed — only the language setting did. Reads
  // `selectionRef.current` rather than the `selection` state so this
  // effect's only dependency is `productLanguage`: listing `selection`
  // too would make an ordinary device pick run this effect a second time,
  // duplicating the fetch `selectEntity` already issued for that pick.
  //
  // The selection-identity check below still matters (a device switch
  // mid-flight must still discard the reply), but on its own it guards
  // nothing against two language changes racing each other: the selection
  // never moves across a language change, so that check alone is always
  // true. `deviceDetailRequestIdRef` closes that gap — a reply is applied
  // only if it belongs to the most recently issued request across *all*
  // three call sites, so if the request for an earlier language happens
  // to resolve after a later one's, or after a later edit-triggered
  // refetch's, it loses.
  useEffect(() => {
    const sel = selectionRef.current;
    if (sel?.kind !== "device") return;
    void readSelectedDevice(sel.id, productLanguage);
  }, [productLanguage]);

  // Opening the dialog itself does nothing to the open project — the
  // request only leaves `NewProjectDialog` when the user submits, and the
  // server refuses it outright if that would discard unsaved edits.
  function startNewProject() {
    if (guardNoteDraft(() => projectExitsRef.current?.newProject())) return;
    openNewProjectDialog();
  }

  function openNewProjectDialog() {
    clearErrors();
    setNewProjectOpen(true);
  }

  // Unapplied drafts live only in their editors; leaving the project would
  // drop them, so these exits ask first. "Discard" resumes through the latest
  // render's handlers (`projectExitsRef`), never a stale closure.
  function hasUnappliedDraft(): boolean {
    return draftsRef.current.notes || draftsRef.current.instructions;
  }

  function guardNoteDraft(resume: () => void): boolean {
    if (!hasUnappliedDraft()) return false;
    setNoteDraftGuard({ resume });
    return true;
  }

  // An instructions draft only exists while its device editor is on screen,
  // so keeping it means staying put; a notes-only draft returns to Notes.
  function keepNoteDraft() {
    setNoteDraftGuard(null);
    if (draftsRef.current.notes && !draftsRef.current.instructions) openNotes();
  }

  function discardNoteDraft() {
    const pending = noteDraftGuard;
    setNoteDraftGuard(null);
    pending?.resume();
  }

  function openNotes() {
    setSettingsOpen(false);
    if (!tree) return;
    setView("notes");
    setLogOpen(false);
    setMonitorOpen(false);
    // Same stacked-viewport rule as Devices and the catalog.
    if (window.innerWidth <= 650) setNavigationOpen(false);
  }

  // A brand-new project has no `.knxdb` behind it, so `hasStorePath` must
  // go false: otherwise the next plain Save would write this empty project
  // over whatever file the previous one came from. The backend clears its
  // own `store_path` for exactly the same reason (`new_project_impl`).
  function newProjectCreated(newTree: ProjectTree) {
    setSettingsOpen(false);
    if (!resetTree(newTree)) return;
    emitAchievementEvent({ type: "projectCreated" });
    setCatalogTarget(null); // Never carry a former project's target line into this one.
    setHasStorePath(false);
    // The banner outlives a failed load on purpose, but only until that
    // load stops being the last thing that happened (fix round 6, F-D):
    // "Could not load villa.knxproj" pinned above a project started from
    // scratch describes nothing on screen.
    setLoadSource(null);
    setLoadSnapshot(null);
    // The wizard stays open on its "created, not yet saved" page and closes
    // itself (ADR-0093); the workbench behind it already shows the project.
    setView("overview");
    setLogOpen(false);
    setMonitorOpen(false);
  }

  // Both ways a project enters the application, in one place: the same
  // duplicate guard, the same banner, the same polling. `storePath` is the
  // only thing that differs — an ETS import has no `.knxdb` location yet.
  // `imported` is set when an ETS archive was the source; the tree then
  // carries that import report's counts (`apply_report_counts`, server).
  function finishLoadedProject(
    loadedTree: ProjectTree,
    path: string | null,
    storePath: boolean,
    imported?: { passwordProtected: boolean },
  ) {
    if (!resetTree(loadedTree)) { setLoadSource(null); setLoadSnapshot(null); return false; }
    setCatalogTarget(null); // Product search/selection is scoped to this project lifetime.
    setHasStorePath(storePath);
    setLoadSource(null);
    setLoadSnapshot(null);
    pushFun(path === null ? t("loadProgress.recovered") : t("loadProgress.succeeded", { source: fileNameOf(path) }));
    emitAchievementEvent({ type: "projectOpened" });
    checkMissingNames(loadedTree);
    if (imported) {
      emitAchievementEvent({
        type: "etsImported",
        lostItems: loadedTree.errors,
        notices: loadedTree.warnings,
        deviceCount: countDevices(loadedTree),
        passwordProtected: imported.passwordProtected,
      });
    }
    return true;
  }

  async function runLoad(
    path: string,
    load: (p: string, clientToken: string) => Promise<ProjectTree>,
    storePath: boolean,
    kind: "import" | "open" = storePath ? "open" : "import",
    passwordProtected = false,
  ) {
    const imported = kind === "import" ? { passwordProtected } : undefined;
    if (loadingRef.current) return;
    const loadScope = projectActivityScope.current;
    const clientToken = crypto.randomUUID();
    const task = activity.begin({ kind, operationId: `${clientToken}:${++activitySerial.current}`, projectScope: loadScope, access: "write" }, { source: fileNameOf(path) });
    loadActivity.current = task;
    const currentLoad = () => projectActivityScope.current === loadScope;
    loadingRef.current = true;
    // A new import must not remove the unread failure of the attempt before.
    setLoadSource(fileNameOf(path));
    setLoadSnapshot(null);
    setLoadKey((k) => k + 1);
    // The one fact `ownsOperation` needs: an id nobody else could send,
    // generated before the POST so every snapshot from here on — the
    // poll's and the post-failure fetch's alike — can be judged against
    // it (ADR-0023 fix round 3, F9).
    loadClientTokenRef.current = clientToken;
    setLoading(true);
    try {
      const loadedTree = await load(path, clientToken);
      if (!currentLoad()) { task.finish("discarded"); return; }
      task.finish(finishLoadedProject(loadedTree, path, storePath, imported) ? "succeeded" : "discarded");
    } catch (e) {
      // The transport rejection is not necessarily a load failure: the
      // server may have committed our operation before its response was
      // lost. Only an exact-token succeeded snapshot earns a read of the
      // current server tree. Foreign, missing and failed snapshots retain
      // the ordinary local-failure path, and a failed recovery reports the
      // recovery error instead of the superseded transport error.
      let failure = e;
      const final = await api.loadProgress().catch(() => null);
      if (!currentLoad()) { task.finish("discarded"); return; }
      if (final?.status === "succeeded"
        && ownsOperation({ clientToken: loadClientTokenRef.current }, final)) {
        try {
          const current = await api.currentProject();
          if (!currentLoad()) { task.finish("discarded"); return; }
          task.finish(finishLoadedProject(current, null, current.has_store_path, imported) ? "succeeded" : "discarded");
          return;
        } catch (recoveryError) {
          failure = recoveryError;
        }
      }
      if (!currentLoad()) { task.finish("discarded"); return; }
      // AR08: a protected ETS project is not a failure to report but a
      // question to ask; the server wrote nothing, so nothing is pinned.
      const passwordRefusal = kind === "import" ? projectPasswordRefusal(failure) : null;
      if (passwordRefusal) {
        task.finish("decision");
        setLoadSource(null);
        setLoadSnapshot(null);
        setPasswordPrompt({ path, reason: passwordRefusal, discardChanges: loadDiscardRef.current });
        return;
      }
      // F1: the server found unsaved edits (one made after this click, or a
      // client that did not know): the same question as before the click.
      if (api.isUnsavedProjectConflict(failure)) {
        task.finish("decision");
        setLoadSource(null);
        setLoadSnapshot(null);
        setReplaceConfirm({ path, kind });
        return;
      }
      reportError(failure);
      const message = api.errorMessage(failure);
      task.finish("failed", message);
      const ours = final?.status === "failed" && ownsOperation({ clientToken: loadClientTokenRef.current }, final);
      setLoadSnapshot((previous) => (ours && final ? final : localFailure(previous, message)));
    } finally {
      // Synchronously, before anything React does: from here on every
      // poll still in flight belongs to a load that is over (F-C).
      loadGenerationRef.current += 1;
      loadActivity.current = null;
      if (!currentLoad()) { setLoadSource(null); setLoadSnapshot(null); }
      setLoading(false);
      loadingRef.current = false;
    }
  }

  // A poll that fails is not a load that failed — the POST is the only
  // thing that decides that — so a rejected snapshot fetch is swallowed
  // rather than turned into an error the user cannot act on. Two filters
  // must both pass: `running`, because anything else belongs to an
  // operation that is already over, and ownership, because a `running`
  // operation can still be somebody else's — the `409` case, where our
  // POST is refused precisely *because* another operation is in flight.
  useEffect(() => {
    if (!loading) return;
    const scope = projectActivityScope.current;
    let cancelled = false;
    async function poll() {
      // The generation this poll was fired for. `cancelled` alone cannot
      // carry this: it is closed by the cleanup below, which React runs
      // only once it commits `loading: false` — a whole microtask queue
      // after `runLoad` has finished writing its failure (F-C).
      const generation = loadGenerationRef.current;
      try {
        const snapshot = await api.loadProgress();
        if (cancelled || generation !== loadGenerationRef.current || scope !== projectActivityScope.current) return;
        if (snapshot?.status !== "running") return;
        if (!ownsOperation({ clientToken: loadClientTokenRef.current }, snapshot)) return;
        setLoadSnapshot(snapshot);
        const key = phaseMessageKey(snapshot.phase);
        const fraction = loadFraction(snapshot);
        loadActivity.current?.update({ phaseKey: key ?? undefined, phase: key ? undefined : snapshot.phase,
          progress: fraction ? { completed: String(fraction.completed), total: String(fraction.total) } : undefined });
      } catch {
        /* see above */
      }
    }
    void poll(); // first poll immediately, not after the first interval tick
    const id = setInterval(() => void poll(), LOAD_POLL_INTERVAL_MS);
    return () => {
      cancelled = true;
      clearInterval(id);
    };
  }, [loading]);

  // Counts App's file pickers in flight; the missing-name auto-open must not appear behind one.
  const filePickersOpenRef = useRef(0);
  async function withFilePicker<T>(pick: () => Promise<T>): Promise<T> {
    filePickersOpenRef.current += 1;
    try { return await pick(); } finally { filePickersOpenRef.current -= 1; }
  }

  async function pickProject() {
    if (loadingRef.current) return;
    const path = await withFilePicker(() => pickOpenPath(etsProjectFilter));
    if (!path) return;
    await loadOrAsk(path, "import");
  }

  async function openNativeProject() {
    if (loadingRef.current) return;
    const path = await withFilePicker(() => pickOpenPath(knxdbFilter));
    if (!path) return;
    await loadOrAsk(path, "open");
  }

  // F1: unsaved edits are never replaced on the way past; the dialog below
  // decides. The server refuses too, so this check is the courtesy, not
  // the guard.
  async function loadOrAsk(path: string, kind: "import" | "open") {
    if (guardNoteDraft(() => void projectExitsRef.current?.load(path, kind))) return;
    await loadOrAskModified(path, kind);
  }

  async function loadOrAskModified(path: string, kind: "import" | "open") {
    if (tree?.is_modified) {
      setReplaceConfirm({ path, kind });
      return;
    }
    await startLoad(path, kind, false);
  }

  // `discardChanges` travels only when true, so an ordinary request keeps
  // its exact shape.
  async function startLoad(path: string, kind: "import" | "open", discardChanges: boolean) {
    loadDiscardRef.current = discardChanges;
    if (kind === "import") {
      await runLoad(path, (p, clientToken) => (discardChanges
        ? api.importProject(p, clientToken, undefined, true)
        : api.importProject(p, clientToken)), false, "import");
    } else {
      await runLoad(path, (p, clientToken) => (discardChanges
        ? api.openProject(p, clientToken, true)
        : api.openProject(p, clientToken)), true, "open");
    }
  }

  async function replaceDiscard() {
    if (!replaceConfirm) return;
    const { path, kind } = replaceConfirm;
    replaceAttemptRef.current += 1;
    setReplaceConfirm(null);
    await startLoad(path, kind, true);
  }

  // Withdraws the pending replacement, including one whose save-first is
  // still on the wire: that save may finish, but the other project is
  // then not opened behind the user's back (same rule as the quit dialog).
  function dismissReplaceConfirm() {
    replaceAttemptRef.current += 1;
    setReplaceConfirm(null);
  }

  // Opens only after a save that left the project clean *and* was not
  // withdrawn meanwhile; anything else keeps the project, so nothing is
  // replaced on a guess.
  async function replaceSaveFirst() {
    if (!replaceConfirm || replaceSaving) return;
    const { path, kind } = replaceConfirm;
    const attempt = ++replaceAttemptRef.current;
    setReplaceSaving(true);
    try {
      if (!(await saveProject())) return;
    } finally {
      setReplaceSaving(false);
    }
    if (replaceAttemptRef.current !== attempt) return;
    setReplaceConfirm(null);
    await startLoad(path, kind, false);
  }

  // Accepted-but-dirty confirms persistence, not permission for Save-and-*.
  // A refused/stale readback confirms neither; do not manufacture a save failure.
  async function refreshSavedProject(scope: object, owner: ProjectTree | null): Promise<"accepted-clean" | "accepted-dirty" | "discarded"> {
    const current = await api.currentProject();
    if (scope !== projectActivityScope.current || !owner || current.server_incarnation !== owner.server_incarnation
      || current.project_incarnation !== owner.project_incarnation) return "discarded";
    if (!publishTree(current)) return "discarded";
    setHasStorePath(current.has_store_path);
    // Every save path (Save, Save as, autosave, save-before-replace) lands
    // here after the server wrote the file, so this is where it counts.
    emitAchievementEvent({ type: "projectSaved" });
    return current.is_modified ? "accepted-dirty" : "accepted-clean";
  }

  // Both manual saves still swallow failures into the error toast, but
  // they now also *answer*: `true` means the project is on disk and clean,
  // anything else (picker cancelled, snapshot moved on, server refused)
  // is `false`. The Save-and-* buttons below depend on that answer.
  async function saveProjectAs(): Promise<boolean> {
    autosave.cancelCountdown();
    const pickerScope = projectActivityScope.current;
    const projectSnapshot = {
      serverIncarnation: snapshotLifetimeRef.current.serverIncarnation,
      revision: snapshotLifetimeRef.current.revision,
    };
    const path = await withFilePicker(() => pickSavePath(knxdbFilter, "project.knxdb"));
    const unchanged = () => {
      const latestSnapshot = snapshotLifetimeRef.current;
      return pickerScope === projectActivityScope.current && projectSnapshot.serverIncarnation === latestSnapshot.serverIncarnation &&
        projectSnapshot.revision === latestSnapshot.revision;
    };
    if (!path || !unchanged()) return false;
    const scope = projectActivityScope.current;
    const owner = treeRef.current;
    const task = activity.begin({ kind: "save", operationId: String(++activitySerial.current), projectScope: scope, access: "write" }, { source: fileNameOf(path), ...projectActivityContext(owner) });
    clearErrors();
    try {
      requestCrtActivation(saveButtonRef.current);
      try {
        // The native dialog already asked before an existing file; the
        // server-mount picker did not, so the server's refusal asks here.
        await api.saveProjectAs(path, isTauri());
      } catch (e) {
        if (!api.isSaveAsFileExists(e)) throw e;
        task.update({ state: "waiting" });
        const replace = await new Promise<boolean>((answer) => setOverwritePrompt({ path, answer }));
        if (!replace || !unchanged()) { task.finish("cancelled"); return false; }
        task.update({ state: "running" });
        await api.saveProjectAs(path, true);
      }
      const saved = await refreshSavedProject(scope, owner);
      if (saved === "accepted-dirty") task.update({ resultKey: "backgroundActivity.savedWithEdits" });
      task.finish(saved === "discarded" ? "discarded" : "succeeded");
      return saved === "accepted-clean";
    } catch (e) {
      task.finish("failed", api.errorMessage(e));
      reportError(e);
      return false;
    }
  }

  async function saveProject(): Promise<boolean> {
    if (!hasStorePath) return saveProjectAs();
    const scope = projectActivityScope.current;
    const owner = treeRef.current;
    const task = activity.begin({ kind: "save", operationId: String(++activitySerial.current), projectScope: scope, access: "write" }, projectActivityContext(owner));
    autosave.cancelCountdown();
    clearErrors();
    try {
      requestCrtActivation(saveButtonRef.current);
      await api.saveProject();
      const saved = await refreshSavedProject(scope, owner);
      if (saved === "accepted-dirty") task.update({ resultKey: "backgroundActivity.savedWithEdits" });
      task.finish(saved === "discarded" ? "discarded" : "succeeded");
      return saved === "accepted-clean";
    } catch (e) {
      task.finish("failed", api.errorMessage(e));
      reportError(e);
      return false;
    }
  }

  // ISSUE-04's autosave engine calls this, never `saveProject()` above —
  // same underlying `api.saveProject()` call, but this one rethrows so
  // `useAutosave`'s own failure handling (skip clearing dirty state,
  // reschedule without wedging) can tell a failed autosave from a
  // successful one, and it never opens a Save-As picker nobody asked
  // for. This is not a second persistence path, only a second caller of
  // the one save the button already uses.
  async function autosaveProject() {
    if (!hasStorePath) return;
    const scope = projectActivityScope.current;
    const owner = treeRef.current;
    const task = activity.begin({ kind: "autosave", operationId: String(++activitySerial.current), projectScope: scope, access: "write" }, projectActivityContext(owner));
    clearErrors();
    try {
      await api.saveProject();
      const saved = await refreshSavedProject(scope, owner);
      if (saved === "accepted-dirty") task.update({ resultKey: "backgroundActivity.savedWithEdits" });
      task.finish(saved === "discarded" ? "discarded" : "succeeded");
      if (saved !== "discarded") emitAchievementEvent({ type: "autosaveSucceeded" });
    } catch (error) {
      task.finish("failed", api.errorMessage(error));
      throw error;
    }
  }

  function exportProject() {
    const current = treeRef.current;
    if (!current || loading) return;
    setNativeExportReviewed(current);
  }

  async function undo() {
    clearErrors();
    try {
      await handleTreeUpdate(await api.undo());
      emitAchievementEvent({ type: "undo" });
    } catch (e) {
      reportError(e);
    }
  }

  async function redo() {
    clearErrors();
    try {
      await handleTreeUpdate(await api.redo());
    } catch (e) {
      reportError(e);
    }
  }

  // F1, first half. One handler on the menu's container rather than an
  // `onClick` per item: several of the items are child components whose
  // buttons this file does not own (`GroupAddressCsvButtons`,
  // `DocumentationExportButton`, `ProjectDiffPanel`), so a per-button
  // approach would be incomplete the day one of them grows a fourth
  // button. Keyboard activation needs no separate path — `Enter` and
  // `Space` on a `<button>` dispatch a real `click` that bubbles here just
  // like a mouse one.
  //
  // The one opt-out is `data-menu-stays-open`, worn by the submenu
  // triggers: opening a submenu is not an action. Every entry closes the
  // menu, including `Compare with…`, whose result opens as a dialog.
  function handleFileMenuActivation(e: ReactMouseEvent<HTMLDivElement>) {
    if (!(e.target instanceof Element)) return;
    const activated = e.target.closest("button");
    if (!activated || !e.currentTarget.contains(activated)) return;
    if (activated.closest("[data-menu-stays-open]")) return;
    const menu = fileMenuRef.current;
    if (!menu) return;
    menu.open = false;
    // Focus would otherwise fall to <body> when the activated entry hides with the menu. Resting on
    // the File control before the action's dialog mounts gives every dialog (App- or child-owned)
    // a visible element to hand focus back to when it closes.
    menu.querySelector<HTMLElement>("summary")?.focus();
  }

  // F4. The server owns the clean project snapshot. Undo availability stays
  // a toolbar concern; only the server's normalized content comparison may
  // decide whether closing would discard user-visible changes.
  async function saveAndQuit() {
    if (quitSaving) return;
    const attempt = ++quitAttemptRef.current;
    setQuitSaving(true);
    try {
      const saved = await saveProject();
      if (saved && quitAttemptRef.current === attempt) await quitApp();
    } finally {
      setQuitSaving(false);
    }
  }

  function dismissQuitConfirm() {
    quitAttemptRef.current += 1;
    setQuitConfirmOpen(false);
  }

  // The Overview's import counters open the existing session log, narrowed
  // to the matching import-report entries of the project on screen.
  function openImportFindings(severity: ImportFindingSeverity) {
    setSettingsOpen(false);
    if (!tree) return;
    setMonitorOpen(false);
    setLogImportFocus({ severity });
    setLogOpen(true);
  }

  function quitRequested() {
    if (guardNoteDraft(() => projectExitsRef.current?.quit())) return;
    quitUnlessModified();
  }

  function quitUnlessModified() {
    if (tree?.is_modified) {
      setQuitConfirmOpen(true);
      return;
    }
    void quitApp();
  }

  // A reload or tab close would drop an unapplied draft without any workbench
  // dialog, so the engine is asked to confirm. That includes the desktop
  // webview (Goal B2): WebKitGTK offers Reload in its context menu and shows
  // its own Stay/Leave dialog for beforeunload when the shell does not handle
  // script dialogs (wry does not). The window's close stays with the workbench
  // guard (below) and quits with destroy(), which runs no beforeunload, so
  // Quit still asks only once.
  useEffect(() => installDraftUnloadGuard(window,
    () => draftsRef.current.notes || draftsRef.current.instructions), []);

  // §132. The window manager's close (×, Alt+F4) takes the same decision as
  // File › Quit. The listener is registered once, so it reads
  // `is_modified` through a ref rather than a stale closure; a modified
  // project keeps the window open and shows the same quit-confirm dialog.
  const isModifiedRef = useRef(false);
  isModifiedRef.current = tree?.is_modified ?? false;
  projectExitsRef.current = { load: loadOrAskModified, newProject: openNewProjectDialog, quit: quitUnlessModified };
  useEffect(() => {
    if (!canQuit()) return;
    let unlisten: (() => void) | null = null;
    let disposed = false;
    void onWindowCloseRequested(() => {
      if (draftsRef.current.notes || draftsRef.current.instructions) {
        setNoteDraftGuard({ resume: () => projectExitsRef.current?.quit() });
        return false;
      }
      if (!isModifiedRef.current) return true;
      setQuitConfirmOpen(true);
      return false;
    }).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  // ISSUE-04's autosave settings and engine. `hasStorePath`/`is_modified`
  // come straight from server-authoritative state (T13's owner, extended
  // above for `last_saved_at`) — this hook never invents a second dirty
  // signal, only reads the one that already exists.
  const autosaveSettings = useAutosaveSettings();
  const autosave = useAutosave({
    enabled: autosaveSettings.enabled && !historyOpen,
    intervalMinutes: autosaveSettings.intervalMinutes,
    hasStorePath,
    isModified: tree?.is_modified ?? false,
    onSave: autosaveProject,
    onSaveFailed: () => pushError(t("autosave.failed"), { serverText: false }),
  });

  // Q4: one place decides what blocks the automatic missing-name wizard.
  // Besides App's own flags it counts any rendered modal (Overlay, the catalogue
  // job and report dialogs, the server-mount picker, a maximized flow) and a
  // file picker in flight, since a native dialog leaves no trace in the DOM.
  function missingNamesAutoOpenGate() {
    const overlayOpen = settingsOpen || historyOpen || pluginDataOpen || missingNamesOpen || storedBusAccessOpen
      || helpOpen || aboutOpen || quitConfirmOpen || paletteOpen || searchOpen || achievementsOpen || newProjectOpen
      || guide.open !== null || nativeExportReviewed !== null || passwordPrompt !== null || replaceConfirm !== null
      || overwritePrompt !== null || noteDraftGuard !== null || deviceWizard !== null || autosave.secondsRemaining !== null
      || reportRequest !== null || filePickersOpenRef.current > 0
      || document.querySelector('[aria-modal="true"]') !== null;
    const saving = quitSaving || loadingRef.current || activity.getSnapshot().some((entry) =>
      (entry.identity.kind === "save" || entry.identity.kind === "autosave") && !activityTerminal(entry.state));
    return { overlayOpen, saving };
  }
  const checkMissingNames = useMissingNamesAutoOpen({
    currentKey: () => treeRef.current ? autoOpenKey(treeRef.current) : null,
    gate: missingNamesAutoOpenGate,
    open: () => { setMissingNamesAutoOpened(true); setMissingNamesOpen(true); },
  });
  function openProjectHistory() {
    if (!tree || loading) return;
    setPaletteOpen(false); setSearchOpen(false); setHistoryOpen(true);
  }
  function openMissingNames() {
    if (!tree || loading) return;
    setPaletteOpen(false); setSearchOpen(false); setMissingNamesAutoOpened(false); setMissingNamesOpen(true);
  }
  // The wizard reports an outdated snapshot; re-read the open project so it can rescan.
  function missingNamesStale() {
    void api.currentProject().then(handleTreeUpdate, reportError);
  }
  function historyChanged(newTree: ProjectTree, restored: boolean) {
    if (restored) {
      const latest = treeRef.current;
      // A Save already in flight can acknowledge a newer revision of the just
      // restored project first. Reset scoped navigation against that newer tree,
      // never overwrite it with an older restore response or another lifetime.
      if (latest?.server_incarnation && latest.server_incarnation !== newTree.server_incarnation) return;
      const restoredTree = latest && (latest.snapshot_revision ?? 0) > (newTree.snapshot_revision ?? 0) ? latest : newTree;
      if (!resetTree(restoredTree)) return;
      setCatalogTarget(null);
      setView("overview");
    } else { void handleTreeUpdate(newTree); }
  }

  const ctx: CommandContext = {
    tree,
    newProject: startNewProject,
    pickProject,
    openNativeProject,
    saveProject,
    saveProjectAs,
    undo,
    redo,
    openSearch: () => setSearchOpen(true),
    openLog: () => { setSettingsOpen(false); setMonitorOpen(false); setLogOpen(true); },
    openBusMonitor: () => { setSettingsOpen(false); setLogOpen(false); setMonitorOpen(true); },
    openSettings,
    openCompanion: () => void openCompanion(),
    openHelp: () => requestHelpTopic(DEFAULT_HELP_TOPIC_ID),
    openCatalog: () => openCatalog(null),
    openProjectHistory,
    openMissingNames,
    openPluginData: () => { if (tree) { setPaletteOpen(false); setPluginDataOpen(true); } },
    openDevices,
    openNotes,
    openStoredBusAccess: () => { if (tree) setStoredBusAccessOpen(true); },
    addDevice: () => setDeviceWizard({ target: wizardTargetFor(selection) }),
    openIntroduction: guide.show,
    openAchievements: () => setAchievementsOpen(true),
    reportProblem: () => setReportRequest({}),
  };

  // With no project, the welcome routes should precede the navigation in
  // DOM/Tab order. At wide widths the explorer still sits visually left;
  // at narrow widths the welcome stays above its tall diagnostics block.
  const welcomeVisible = !tree && !logOpen && !monitorOpen && view !== "catalog";
  const comparisonForeground = !settingsOpen && !logOpen && !monitorOpen && (view === "devices" || view === "device");
  const centerWorkspace = (
    <div className="workbench-center">
      {tree && <System2Lifecycle onTreeUpdate={handleTreeUpdate} />}
      {settingsOpen && (
        <SettingsPanel
          jumpTo={settingsJump ?? undefined}
          appearance={appearance}
          themes={getThemeDefinitions()}
          activeThemeId={themeId}
          onSelectTheme={setThemeId}
          manageThemes
          motionStyles={MOTION_STYLES}
          activeMotionStyle={motionStyle}
          onSelectMotionStyle={setMotionStyle}
          motionLevels={MOTION_LEVELS}
          activeMotionLevel={motionLevel}
          onSelectMotionLevel={setMotionLevel}
          productLanguages={productLanguages}
          activeProductLanguage={productLanguage}
          onSelectProductLanguage={setProductLanguage}
          autosaveEnabled={autosaveSettings.enabled}
          onSelectAutosaveEnabled={autosaveSettings.setEnabled}
          autosaveIntervalMinutes={autosaveSettings.intervalMinutes}
          onSelectAutosaveIntervalMinutes={autosaveSettings.setIntervalMinutes}
          achievementTracker={achievements.tracker}
          legacyPassword={serverLegacyPassword}
          onClose={() => setSettingsOpen(false)}
        />
      )}
      <ModalForeground active={!settingsOpen}>
      <div className="workbench-content" hidden={settingsOpen}>
      {(monitorMounted || monitorOpen) && <ModalForeground active={monitorOpen}><div hidden={!monitorOpen}><BusDiagnosticsPanel active={!settingsOpen && monitorOpen} project={tree} onTreeUpdate={handleTreeUpdate} projectScope={flowProjectScope} onFlowNavigate={navigateFlow} downloadHandoff={downloadHandoff} downloadTabRequest={downloadTabRequest} downloadAllRequest={downloadAllRequest} composeHandoff={composeHandoff} /></div></ModalForeground>}
      {logOpen ? <LogPanel tree={tree} refreshKey={logVersion} notifications={notifications} notificationDroppedCount={notificationDroppedCount} notificationTarget={logTarget} onNotificationTargetHandled={() => setLogTarget(null)} importFocus={logImportFocus} onImportFocusHandled={() => setLogImportFocus(null)} /> : monitorOpen ? null : view === "catalog" ? null : tree ? (
        view === "device" ? <section className="device-editor-view" aria-label={t("workbench.device")}>
          <nav className="device-editor-navigation" aria-label={t("workbench.devices")}>
            <button type="button" onClick={backFromDevice}>← {t("devices.back")}</button>
            <button type="button" onClick={openDevices}>{t("devices.all")}</button>
          </nav>
          {selection?.kind === "device" && deviceDetail?.id === selection.id
            ? <DeviceWorkspace key={`${loadKey}:${deviceDetail.id}`} detail={deviceDetail} tree={tree} onApplied={handleTreeUpdate} comparisons={comparisons}
              onOpenHistory={openProjectHistory}
              onInstructionDraftChange={(dirty) => { draftsRef.current.instructions = dirty; }} />
            : <div><p role="status"><span className={deviceDetailLoading ? "task-status-text" : undefined}>{t(deviceDetailLoading ? "devices.loadingEditor" : "devices.editorUnavailable")}</span></p>
              {!deviceDetailLoading && selection?.kind === "device" && <button type="button" onClick={() => void selectEntity(selection)}>{t("devices.retry")}</button>}</div>}
        </section> : view === "devices" || view === "notes" ? null : view === "overview" ? <Dashboard tree={tree} onOpenImportFindings={openImportFindings} /> : <StructureWorkspace tree={tree} view={view} selection={selection} buildingScope={buildingScope} onBuildingScope={setBuildingScope}
          rangeScope={addressScope} onRangeScope={setAddressScope}
          onSendToMonitor={openComposeFor}
          multiSelection={multiSelection} onItemClick={onItemClick} onTreeUpdate={handleTreeUpdate} onDeleted={resetTree}
          addressActions={<GroupAddressCsvButtons tree={tree} onTreeUpdate={handleTreeUpdate} onSummary={pushFun} onError={reportError} onClearErrors={clearErrors} />}
          onSelect={selectEntity} onCatalog={openCatalog} />
      ) : (
        <section className="welcome-workspace" aria-labelledby="welcome-title">
          <h1 id="welcome-title">{t("workbench.welcome")}</h1>
          <p>{t("workbench.openHint")}</p>
          <div className="welcome-actions">
            <button type="button" className="welcome-card primary-action" onClick={startNewProject} aria-labelledby="welcome-new-title" aria-describedby="welcome-new-description">
              <span id="welcome-new-title" className="welcome-card-title">{t("toolbar.newProject")}</span>
              <span id="welcome-new-description" className="welcome-card-description">{t("workbench.newDescription")}</span>
            </button>
            <button type="button" className="welcome-card" onClick={openNativeProject} disabled={loading} aria-labelledby="welcome-native-title" aria-describedby="welcome-native-description">
              <span id="welcome-native-title" className="welcome-card-title">{t("workbench.openNativeTitle")}</span>
              <span id="welcome-native-description" className="welcome-card-description">{t("workbench.openNativeDescription")}</span>
            </button>
            <button type="button" className="welcome-card" onClick={pickProject} disabled={loading} aria-labelledby="welcome-ets-title" aria-describedby="welcome-ets-description">
              <span id="welcome-ets-title" className="welcome-card-title">{t("workbench.importEtsTitle")}</span>
              <span id="welcome-ets-description" className="welcome-card-description">{t("workbench.importEtsDescription")}</span>
            </button>
          </div>
        </section>
      )}
      {catalogTarget && <ModalForeground active={!logOpen && !monitorOpen && view === "catalog"}><CatalogBrowser lineId={catalogTarget.lineId} active={!settingsOpen && !logOpen && !monitorOpen && view === "catalog"}
        serverIncarnation={tree?.server_incarnation} installations={tree?.installations ?? []} onCreated={handleTreeUpdate} onClose={() => { setCatalogTarget(null); setView("overview"); }}
        onWizard={tree ? (item) => setDeviceWizard({ target: { lineId: catalogTarget.lineId }, product: item }) : undefined} /></ModalForeground>}
      {tree && <ModalForeground active={!logOpen && !monitorOpen && view === "devices"}><div hidden={logOpen || monitorOpen || view !== "devices"}>
        <DevicesWorkspace key={loadKey} tree={tree} active={!settingsOpen && !logOpen && !monitorOpen && view === "devices"}
          selection={selection} multiSelection={multiSelection} onItemClick={onItemClick} onCatalogue={setNavigationCatalogue} comparisons={comparisons} />
      </div></ModalForeground>}
      <ModalForeground active={comparisonForeground}><div hidden={!comparisonForeground}>
        <DeviceComparisonDialog controller={comparisons} onTreeUpdate={handleTreeUpdate} snapshotRevision={tree?.snapshot_revision} />
      </div></ModalForeground>
      {tree && notesIdentity !== null && (view === "notes" || notesMountedFor === notesIdentity) && (
        <ModalForeground active={!logOpen && !monitorOpen && view === "notes"}><NotesWorkspace key={notesIdentity} tree={tree} active={!settingsOpen && !logOpen && !monitorOpen && view === "notes"}
          onTreeUpdate={handleTreeUpdate} onDirtyChange={(dirty) => { draftsRef.current.notes = dirty; }} /></ModalForeground>
      )}
      </div>
      </ModalForeground>
    </div>
  );

  return (
    <RenameWorkbench tree={tree} scope={loadKey} onApplied={handleTreeUpdate}>
    <DeviceNavigationProvider tree={tree} catalogue={navigationCatalogue} onOpen={(id) => void selectEntity({ kind: "device", id })} onList={openDevices}>
    <DownloadNavigationProvider onOpen={openDownload} onOpenAll={openDownloadAll}>
    <ReportProblemProvider request={reportRequest} onOpen={setReportRequest} onClose={() => setReportRequest(null)} tree={tree} notifications={notifications}>
    <main ref={workbenchRef} className={`workbench${stackInspector ? " workbench--stacked-inspector" : ""}${welcomeVisible ? " workbench--welcome" : ""}`}>
      <header className="workbench-toolbar">
        <CatalogueJobsRootNotice openRequest={catalogueActivityOpen} />
        {catalogueRefreshFailed && <span role="alert">{t("catalogJob.refreshDirty")} <button type="button" onClick={() => setCatalogueReadAttempt(n => n + 1)}>{t("catalogJob.retryRefresh")}</button></span>}
        <a className="workbench-brand" href="#" onClick={(e) => { e.preventDefault(); setSettingsOpen(false); setView("overview"); setLogOpen(false); setMonitorOpen(false); }}><img className="workbench-logo" src={brandMark} width="44" height="34" alt="" draggable={false} /><strong>KNXBench</strong></a>
        <details ref={fileMenuRef} className="file-menu" onKeyDown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); e.currentTarget.open = false; e.currentTarget.querySelector("summary")?.focus(); } }}>
          <FileMenuSummary menuId={fileMenuId}>{t("workbench.file")} <span aria-hidden="true">⌄</span></FileMenuSummary>
          <FileMenuContent menuId={fileMenuId} onClick={handleFileMenuActivation}>
      {/* UI-03: frequent project actions stay on the first level; the three groups that used to
          be headed sections fold into submenus. Items are the same buttons with the same handlers. */}
      <FileMenuItem onClick={startNewProject}>{t("toolbar.newProject")}</FileMenuItem>
      <FileMenuItem onClick={pickProject} disabled={loading}>{t("toolbar.openProject")}</FileMenuItem>
      <FileMenuItem onClick={openNativeProject} disabled={loading}>{t("toolbar.openNativeProject")}</FileMenuItem>
      <FileMenuItem onClick={saveProjectAs} disabled={!tree}>
        {t("toolbar.saveAs")}
      </FileMenuItem>
      <div className="file-menu-separator" role="separator" />
      <FileSubmenu id="exchange" label={t("fileMenu.exchange")}>
      {!isTauri() && (
        <FileMenuItem onClick={exportProject} disabled={!tree}>{t("toolbar.exportProject")}</FileMenuItem>
      )}
      <SelectiveImportButton tree={tree} scope={loadKey} onTreeUpdate={handleTreeUpdate} />
      <GroupAddressCsvButtons
        tree={tree}
        onTreeUpdate={handleTreeUpdate}
        onSummary={pushFun}
        onError={reportError}
        onClearErrors={clearErrors}
      />
      <MonitoringExportButton tree={tree} />
      <DocumentationExportButton
        tree={tree}
        onSummary={pushFun}
        onError={reportError}
        onClearErrors={clearErrors}
      />
      </FileSubmenu>
      <FileSubmenu id="history" label={t("fileMenu.history")}>
      <FileMenuItem onClick={openProjectHistory} disabled={!tree || loading}>{t("projectHistory.title")}</FileMenuItem>
      <FileMenuItem onClick={openMissingNames} disabled={!tree || loading}>{t("missingNames.palette")}</FileMenuItem>
      <ProjectDiffPanel tree={tree} onError={reportError} onClearErrors={clearErrors} />
      </FileSubmenu>
      <FileSubmenu id="help" label={t("fileMenu.help")}>
      <ReportProblemButton from="menu" request={{}} />
      <ContributionButton />
      <IdentityReadButton project={tree} />
      <DiagnosticExportButton project={tree} />
      <FileMenuItem onClick={guide.show}>{t("command.showIntroduction")}</FileMenuItem>
      {achievementsEnabled && <FileMenuItem onClick={() => setAchievementsOpen(true)}>{t("achievements.command")}</FileMenuItem>}
      <FileMenuItem onClick={() => setAboutOpen(true)}>{t("toolbar.about")}</FileMenuItem>
      </FileSubmenu>
      {(session?.required === true || canQuit()) && <div className="file-menu-separator" role="separator" />}
      {/* ADR-0026: only where a session exists to end. On the desktop shell
          — and on any server started without a password — `required` is
          false and a logout button would be an offer to leave a room with
          no door. */}
      {session?.required === true && (
        <FileMenuItem className="file-menu-logout" onClick={session.logout}>
          {t("toolbar.logout")}
        </FileMenuItem>
      )}
      {/* F4: present only in the desktop shell. A browser tab cannot close
          itself, so in the web build this item would be a button that
          does nothing — see `quit.ts`. */}
      {canQuit() && <FileMenuItem className="file-menu-quit" onClick={quitRequested}>{t("toolbar.quit")}</FileMenuItem>}

          </FileMenuContent>
        </details>
        <div className="history-actions">
          <button onClick={undo} disabled={!tree?.can_undo} title={t("toolbar.undo")} aria-label={t("toolbar.undo")}><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M8 4L3 9l5 5 M3 9h10a6 6 0 010 12" /></svg><span className="sr-only">{t("toolbar.undo")}</span></button>
          <button onClick={redo} disabled={!tree?.can_redo} title={t("toolbar.redo")} aria-label={t("toolbar.redo")}><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true"><path d="M16 4l5 5-5 5 M21 9h-10a6 6 0 000 12" /></svg><span className="sr-only">{t("toolbar.redo")}</span></button>
        </div>
        <button className="workbench-search" onClick={() => tree && setSearchOpen(true)} disabled={!tree}>{t("toolbar.search")}<kbd>Ctrl K</kbd></button>
        <button ref={commandEntryRef} className="command-entry" onClick={() => setPaletteOpen(true)}>{t("toolbar.commands")}</button>
        <button ref={saveButtonRef} data-crt-surface="save" className="primary-action" onClick={saveProject} disabled={!tree}>{t("toolbar.save")}</button>
        <button onClick={() => requestHelpTopic(DEFAULT_HELP_TOPIC_ID)} title={t("toolbar.help")} aria-label={t("toolbar.help")}><QuestionIcon /></button>
      </header>
      <div className="workbench-panel-controls">
        <button aria-expanded={navigationOpen} onClick={toggleNavigation}><WorkbenchIcon name="panel" />{t("workbench.navigation")}</button>
        {tree && multiSelection && multiSelection.ids.size > 0 && (
          <BulkActionToolbar
            multiSelection={multiSelection}
            tree={tree}
            onTreeUpdate={handleTreeUpdate}
            onDone={clearMultiSelection}
          />
        )}
        {tree && <ImportDiagnosticsNotice available={tree.import_report_available} compact onOpen={() => { setSettingsOpen(false); setView("overview"); setLogOpen(false); setMonitorOpen(false); }} />}
        {tree && (tree.errors > 0 || tree.warnings > 0) && <button className="import-notice" onClick={() => { setSettingsOpen(false); setView("overview"); setLogOpen(false); setMonitorOpen(false); }}>{t("workbench.importNotices", { errors: tree.errors, warnings: tree.warnings })}</button>}
        <button disabled={settingsOpen} aria-expanded={inspectorOpen} onClick={() => setInspectorOpen(!inspectorOpen)}>{t("workbench.properties")}<WorkbenchIcon name="panel" /></button>
      </div>
      {loadSource && <LoadProgressBanner key={loadKey} source={loadSource} snapshot={loadSnapshot} />}
      <div className="workspace workbench-body">
        {welcomeVisible && centerWorkspace}
        {navigationOpen && <ResizablePane label={t("workbench.navigation")} side="left" initialWidth={navigationWidth} min={NAVIGATION_PANE.min} max={NAVIGATION_PANE.max} onWidthCommit={(width) => setSetting("navigationPaneWidth", width)}>
          <NavigationSection title={t("workbench.workspaces")}>
          <nav ref={navBlockRef} className="workbench-navigation" aria-label={t("workbench.navigation")} style={{ height: navHeight ?? undefined }}>
            {(["overview", "buildings", "topology", "devices", "addresses", "notes"] as const).map((item) => <button key={item}
              disabled={(item === "devices" || item === "notes") && !tree}
              aria-current={!settingsOpen && !logOpen && !monitorOpen && (view === item || item === "devices" && view === "device") ? "page" : undefined}
              onClick={() => { setSettingsOpen(false); if (item === "devices") openDevices(); else if (item === "notes") openNotes(); else { setView(item); setLogOpen(false); setMonitorOpen(false); } }}>
              <WorkbenchIcon name={item} />{t(`workbench.${item}`)}</button>)}
            <button aria-current={!settingsOpen && !logOpen && !monitorOpen && view === "catalog" ? "page" : undefined}
              onClick={() => openCatalog(selection?.kind === "line" ? selection.id : null)}><WorkbenchIcon name="catalog" />{t("workbench.catalog")}</button>
          </nav>
          </NavigationSection>
          {/* F3: the two horizontal separators exist only alongside the
              block they hand space to. Without a project there is no
              explorer between these three, so there is nothing to
              redistribute and no separator to offer. */}
          {tree && <PaneSplitter label={t("workbench.resizeNavigation")} target={navBlockRef} resizes="above" value={navHeight} onChange={setNavHeight} min={STACK_BLOCK_MIN_PX} max={STACK_BLOCK_MAX_PX} />}
          {tree && <NavigationSection title={t("workbench.projectExplorer")} grow revealKey={revealRequest?.generation}>
          <ProjectExplorer tree={tree} selection={selection} onSelect={selectEntity} onAddDevice={(target) => setDeviceWizard({ target })} onTreeUpdate={handleTreeUpdate} multiSelection={multiSelection} onItemClick={onItemClick} onSummary={pushFun} onError={reportError} revealRequest={revealRequest} onRevealComplete={completeSearchReveal} onOpenImportFindings={openImportFindings} />
          </NavigationSection>}
          {tree && pendingSummary && <NavigationSection lazy title={t("pendingPanel.title", { count: pendingSummary.devices.length })}>
          <PendingProgrammingPanel key={projectContextKey(tree)} summary={pendingSummary}
            selectedDeviceId={selection?.kind === "device" ? selection.id : null}
            onSelect={(id) => void selectEntity({ kind: "device", id })} />
          </NavigationSection>}
          {tree && <PaneSplitter label={t("workbench.resizeDiagnostics")} target={diagnosticsBlockRef} resizes="below" value={diagnosticsHeight} onChange={setDiagnosticsHeight} min={STACK_BLOCK_MIN_PX} max={STACK_BLOCK_MAX_PX} />}
          <NavigationSection title={t("workbench.diagnostics")}>
          <nav ref={diagnosticsBlockRef} className="workbench-navigation diagnostic-navigation" aria-label={t("toolbar.busMonitor")} style={{ height: diagnosticsHeight ?? undefined }}>
            <button aria-current={!settingsOpen && monitorOpen ? "page" : undefined} onClick={() => { setSettingsOpen(false); setLogOpen(false); setMonitorOpen(true); }}><WorkbenchIcon name="monitor" />{t("toolbar.busMonitor")}</button>
            <button aria-current={!settingsOpen && logOpen ? "page" : undefined} onClick={() => { setSettingsOpen(false); setMonitorOpen(false); setLogOpen(true); }}><WorkbenchIcon name="log" />{t("toolbar.log")}</button>
            <button className="companion-open" onClick={() => void openCompanion()}><WorkbenchIcon name="panel" />{t("companion.open")}</button>
          </nav>
          </NavigationSection>
          <nav className="workbench-navigation settings-navigation" aria-label={t("toolbar.settings")}>
            <button aria-current={settingsOpen ? "page" : undefined} onClick={openSettings}><GearIcon />{t("toolbar.settings")}</button>
          </nav>
        </ResizablePane>}
        {!welcomeVisible && centerWorkspace}
        {inspectorVisible && <ResizablePane label={t("workbench.properties")} side="right" initialWidth={inspectorWidth} min={INSPECTOR_PANE.min} max={INSPECTOR_PANE.max} onWidthCommit={(width) => setSetting("inspectorPaneWidth", width)}>
          <header className="inspector-heading">{t("workbench.properties")}</header>
          {tree && selection ? <Inspector propertiesOnly key={`${selection.kind}-${selection.id}`} selection={selection} tree={tree} deviceDetail={deviceDetail} onApplied={handleTreeUpdate} onDeleted={resetTree} /> : <p className="inspector-empty">{t("workbench.noSelection")}</p>}
        </ResizablePane>}
      </div>
      <footer ref={footerRef} className="workbench-status">
        <span>{tree ? tree.installations.map((i) => i.name).join(" / ") : "KNXBench"}</span>
        {tree && (
          <span className="workbench-status-saved">
            {tree.last_saved_at
              ? t("statusBar.lastSaved", { time: formatLastSaved(tree.last_saved_at, uiLanguage) })
              : t("statusBar.neverSaved")}
          </span>
        )}
        {tree && <JournalStatusIndicator revision={tree.snapshot_revision} saved={Boolean(tree.last_saved_at)} />}
        <ActivityFooter canOpenDetails={entry => entry.destination === "catalogue" && entry.identity.operationId === catalogueJobs.operationId
          || entry.destination === "comparison" && comparisons.ownsActivity(entry.id) && comparisons.review !== null}
          onOpenDetails={entry => {
            if (entry.destination === "comparison") { if (comparisons.ownsActivity(entry.id)) openDevices(); }
            else if (catalogueController.getSnapshot().operationId === entry.identity.operationId) setCatalogueActivityOpen(n => n + 1);
          }} />
        <DownloadFooterProgress onOpen={openDownloadTab} />
        <BusConnectionStatus onOpenBusSettings={openBusSettings} />
        <span>v{manifestVersion}</span>
      </footer>
      <ToastStack toasts={toasts} onDismiss={dismiss} onExited={finishExit} onPause={pause} onResume={resume}
        pendingCount={pendingCount} queueDropped={queueDropped} onOpen={(id) => {
        setSettingsOpen(false); setLogTarget({ id }); setLogOpen(true); setMonitorOpen(false); dismiss(id);
      }} />
      {autosave.secondsRemaining !== null && (
        <div className="autosave-countdown" role="status">
          <span>{t("autosave.countdown", { seconds: autosave.secondsRemaining })}</span>
          <button type="button" onClick={autosave.cancelCountdown}>
            {t("autosave.cancel")}
          </button>
        </div>
      )}

      {overwritePrompt && (
        <OverwriteConfirmDialog path={overwritePrompt.path} onAnswer={(replace) => {
          setOverwritePrompt(null);
          overwritePrompt.answer(replace);
        }} />
      )}

      {newProjectOpen && (
        <NewProjectDialog onCreated={newProjectCreated} onClose={() => setNewProjectOpen(false)} onSaveFirst={saveProject}
          onAddDevices={(lineId) => setDeviceWizard({ target: { lineId } })} />
      )}
      {tree && deviceWizard && (
        <DeviceWizard tree={tree} target={deviceWizard.target} product={deviceWizard.product}
          onCreated={handleTreeUpdate} onClose={() => setDeviceWizard(null)}
          onOpenDevice={(id) => void selectEntity({ kind: "device", id })} />
      )}
      {passwordPrompt && (
        <ProjectPasswordDialog fileName={fileNameOf(passwordPrompt.path)} reason={passwordPrompt.reason}
          onCancel={() => setPasswordPrompt(null)}
          onSubmit={(password) => {
            const { path, discardChanges } = passwordPrompt;
            setPasswordPrompt(null);
            loadDiscardRef.current = discardChanges;
            // The password lives only in this closure for the one retry; a
            // discard already confirmed for this import stays confirmed.
            void runLoad(path, (p, clientToken) => (discardChanges
              ? api.importProject(p, clientToken, password, true)
              : api.importProject(p, clientToken, password)), false, "import", true);
          }} />
      )}
      {replaceConfirm && (
        <UnsavedChangesDialog titleId="replace-confirm-title" variantClassName="replace-confirm"
          title={t("replace.title")} message={t("replace.message")}
          details={[t("replace.target", { file: fileNameOf(replaceConfirm.path) }), t("replace.hint")]}
          keepLabel={t("replace.cancel")} discardLabel={t("replace.discard")}
          saveLabel={t("replace.save")} savingLabel={t("quit.saving")} saving={replaceSaving}
          onKeep={dismissReplaceConfirm} onDiscard={() => void replaceDiscard()} onSave={() => void replaceSaveFirst()} />
      )}
      {tree && searchOpen && (
        <Search tree={tree} onSelect={selectSearchResult} onClose={() => setSearchOpen(false)} />
      )}
      {paletteOpen && <CommandPalette ctx={ctx} onClose={() => setPaletteOpen(false)} />}
      {tree && storedBusAccessOpen && <StoredBusAccessDialog onClose={() => setStoredBusAccessOpen(false)} />}
      {tree && historyOpen && <ProjectHistoryDialog tree={tree} onTreeUpdate={historyChanged} onClose={() => setHistoryOpen(false)} />}
      {tree && missingNamesOpen && <MissingNamesWizard tree={tree} onTreeUpdate={(next) => void handleTreeUpdate(next)}
        onStale={missingNamesStale} later={missingNamesAutoOpened} restoreFocusRef={commandEntryRef} onClose={() => setMissingNamesOpen(false)} />}
      {tree && pluginDataOpen && <PluginDataDialog tree={tree} deviceId={null} onTreeUpdate={handleTreeUpdate}
        onOpenHistory={openProjectHistory} onClose={() => setPluginDataOpen(false)} />}
      {nativeExportReviewed && <NativeExportDialog reviewed={nativeExportReviewed} current={tree} onClose={() => setNativeExportReviewed(null)} />}
      {helpOpen && <HelpPanel key={helpTopicId} initialTopicId={helpTopicId} onClose={() => setHelpOpen(false)} />}
      {aboutOpen && <AboutDialog updates={updates} onClose={() => setAboutOpen(false)} />}
      {guide.open && <OnboardingGuide stage={guide.open.stage} ctx={ctx} onClose={guide.close} />}
      {achievementsOpen && (
        <AchievementsDialog snapshot={achievements.snapshot} enabled={achievementsEnabled} onClose={() => setAchievementsOpen(false)} />
      )}
      {/* "Save and quit" quits only on `saveProject()`'s `true` — saved
          *and* clean. A failed save (toast), a cancelled Save-As picker or
          a save that raced a newer edit keeps both this dialog and the
          project open, which is the whole point of asking. "Keep editing"
          stays live during a save: it withdraws the quit, not the save. */}
      {noteDraftGuard && <NoteDraftGuardDialog onKeep={keepNoteDraft} onDiscard={discardNoteDraft} />}
      {quitConfirmOpen && (
        <UnsavedChangesDialog titleId="quit-confirm-title"
          title={t("quit.title")} message={t("quit.message")} details={[t("quit.hint")]}
          keepLabel={t("quit.cancel")} discardLabel={t("quit.discard")}
          saveLabel={t("quit.save")} savingLabel={t("quit.saving")} saving={quitSaving}
          onKeep={dismissQuitConfirm} onDiscard={() => void quitApp()} onSave={() => void saveAndQuit()} />
      )}
    </main>
    </ReportProblemProvider>
    </DownloadNavigationProvider>
    </DeviceNavigationProvider>
    </RenameWorkbench>
  );
}

// Cycle 13's ThemeToggle drew its sun/moon/monitor icons the same way:
// hand-written inline SVG, no icon library. The question mark and the gear
// below it are that convention's two newest members.
function QuestionIcon() {
  return (
    <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true" focusable="false">
      <circle cx="8" cy="8" r="6.4" fill="none" stroke="currentColor" strokeWidth="1.4" />
      <path
        d="M6.2 6.1a1.9 1.9 0 1 1 2.5 1.8c-.5.2-.8.6-.8 1.1v.5"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
      />
      <circle cx="8" cy="11.6" r="0.85" fill="currentColor" />
    </svg>
  );
}

function GearIcon() {
  return (
    <svg
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M10 2h4l.7 2.3 1.7.7 2.1-1.1 2.8 2.8-1.1 2.1.7 1.7L22 10v4l-2.3.7-.7 1.7 1.1 2.1-2.8 2.8-2.1-1.1-1.7.7L14 22h-4l-.7-2.3-1.7-.7-2.1 1.1-2.8-2.8 1.1-2.1-.7-1.7L2 14v-4l2.3-.7.7-1.7-1.1-2.1 2.8-2.8 2.1 1.1 1.7-.7L10 2Z" />
      <circle cx="12" cy="12" r="3" />
    </svg>
  );
}

export default App;
