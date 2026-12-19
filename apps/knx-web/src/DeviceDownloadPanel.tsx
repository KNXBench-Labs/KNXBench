/** Download to a device (KNXBench → device over the bus): plan, confirm, and watch every step. */
// "Download" here is only ever KNXBench → device (docs/GLOSSARY.md). The
// panel never decides what is written: the server prepares the plan from
// the open project, the user reads it, `useProgrammingConsent` asks, and
// the server demands the plan's own confirmation phrase and refuses a plan
// the project no longer gives (ADR-0045). Every data block is shown once
// the device has read it back unchanged, with its address and octets.

import ResizableTable from "./ResizableTable";
import System2DownloadPanel from "./System2DownloadPanel";
import DeviceDownloadBatch from "./DeviceDownloadBatch";
import { downloadEndChangesProject } from "./programmingState";
import { useEffect, useMemo, useRef, useState } from "react";
import * as api from "./api";
import DeviceLink from "./DeviceLink";
import { emitAchievementEvent } from "./achievementEvents";
import { loadPreferredGateway } from "./gatewayPreference";
import { searchBusInterfaces, useBusDiscovery } from "./busDiscovery";
import DownloadGatewayHolder from "./DownloadGatewayHolder";
import { readinessMarks, type DownloadReadinessMark } from "./downloadReadiness";
import {
  gatewayNote, gatewayOptionLabel, initialGatewayChoice, isFound, pickedGateway, typedGateway, withDiscoveryDefault,
  type GatewayChoice,
} from "./downloadGateway";
import { resolveHandoff, type DownloadActivity, type DownloadHandoff, type HandoffOutcome } from "./downloadHandoff";
import DownloadVerification from "./DownloadVerification";
import DownloadFailureView from "./DownloadFailureView";
import { admitDownloadFailure } from "./downloadFailure";
import PostDownloadCheckView from "./PostDownloadCheckView";
import DownloadSupportNotice from "./DownloadSupportNotice";
import DownloadScopeAdvice from "./DownloadScopeAdvice";
import { changesPlanProblem, isScopeAdvice, nothingPendingAdvice } from "./downloadScopeAdvice";
import { guidanceForError, guidanceForMark, type SupportGuidance } from "./downloadSupportGuidance";
import { planWarnings } from "./downloadVerification";
import { currentGuideStep, downloadGuide, type GuideMissing, type GuideStepId } from "./downloadGuide";
import HelpTip from "./HelpTip";
import { useTranslate, type MessageKey } from "./i18n";
import { deviceLabel, serverDeviceLabel } from "./devicePresentation";
import { collectDevices, projectContextKey } from "./treeUtils";
import DiagnosticExportButton from "./DiagnosticExportButton";
import { ReportProblemButton } from "./ReportProblemEntry";
import type { ReportProblemRequest } from "./reportProblem";
import { useProgrammingConsent } from "./useProgrammingConsent";
import type { ProjectTree } from "./bindings/ProjectTree";
import {
  DeviceDownloadTcpRefusal, startDeviceDownloadTcp, tcpStatusConnection,
  type DeviceDownloadBinding,
} from "./deviceDownloadTcpApi";
import type { TcpConnectionFacts } from "./tcpConnectionFacts";

/** A failed run's status line from its diagnostic (DIAG-02), else from the last started step. */
function failedLine(t: ReturnType<typeof useTranslate>, status: Extract<api.DeviceDownloadStatus, { state: "failed" }>): string {
  const failure = admitDownloadFailure(status.failure);
  const step = failure?.step?.number;
  if (failure?.phase === "beforeSteps") return t("deviceDownload.failedBeforeSteps");
  if (failure?.phase === "stoppedBeforeStep" && step !== undefined) return t("deviceDownload.stoppedOnRequest", { step });
  if (failure?.phase === "backupBeforeStep" && step !== undefined) return t("deviceDownload.failedBackupBefore", { step });
  if (failure?.phase === "inStep" && step !== undefined) return t("deviceDownload.failed", { step });
  return t("deviceDownload.failed", { step: status.stoppedInStep ?? "—" });
}

const DOWNLOAD_UNWRITTEN_COLUMNS = [
  { id: "address", width: 160, min: 100 },
  { id: "octets", width: 200, min: 100 }
];
const DOWNLOAD_SEGMENTS_COLUMNS = [
  { id: "segment", width: 240, min: 120 },
  { id: "address", width: 160, min: 100 },
  { id: "octets", width: 180, min: 100 }
];
const DOWNLOAD_BLOCKS_COLUMNS = [
  { id: "step", width: 100, min: 64 },
  { id: "address", width: 160, min: 100 },
  { id: "data", width: 320, min: 120 },
  { id: "total", width: 180, min: 100 }
];

const POLL_INTERVAL_MS = 500;

/** What the plan writes (KL-142): the complete download, or a CP §3.9.2.4
 * partial download of the chosen parts. The server derives the partial plan
 * and refuses a scope it cannot; this panel only asks. `changes` lets the
 * server resolve the scope from the project's programming flags; the plan it
 * returns is bound to that concrete scope. #52: when `changes` finds nothing
 * pending, the panel offers the explicit complete plan from the same button
 * area — the server prepares it like any other explicit scope. */
type DownloadScope = "complete" | "parameters" | "groupAddresses" | "both" | "changes";
const SCOPES: readonly DownloadScope[] = ["complete", "parameters", "groupAddresses", "both", "changes"];
const SCOPE_PARTS: Record<Exclude<DownloadScope, "complete" | "changes">, api.DeviceDownloadParts> = {
  parameters: { parameters: true, groupAddresses: false },
  groupAddresses: { parameters: false, groupAddresses: true },
  both: { parameters: true, groupAddresses: true },
};

/** The partial-scope text key: the radio asked, or for `changes` what the server resolved. */
function partialScopeOf(asked: DownloadScope, resolved: api.DeviceDownloadScopeCode | undefined): "parameters" | "groupAddresses" | "both" {
  const scope = asked === "changes" ? resolved : asked;
  return scope === "parameters" || scope === "groupAddresses" ? scope : "both";
}

function hex(value: number, digits: number): string {
  return value.toString(16).toUpperCase().padStart(digits, "0");
}

function octetsText(octets: number[]): string {
  return octets.map((octet) => hex(octet, 2)).join(" ");
}

const GUIDE_STEPS: Record<GuideStepId, MessageKey> = {
  device: "deviceDownload.guide.step.device",
  gateway: "deviceDownload.guide.step.gateway",
  scope: "deviceDownload.guide.step.scope",
  plan: "deviceDownload.guide.step.plan",
  confirm: "deviceDownload.guide.step.confirm",
};
const GUIDE_MISSING: Record<GuideMissing, MessageKey> = {
  device: "deviceDownload.guide.missing.device",
  gateway: "deviceDownload.guide.missing.gateway",
  plan: "deviceDownload.guide.missing.plan",
  acknowledgement: "deviceDownload.guide.missing.acknowledgement",
};

interface DeviceDownloadPanelProps {
  project: ProjectTree | null;
  /** A "Download to device…" request from the device views, by stable id. */
  handoff?: DownloadHandoff | null;
  /** Called once per request after it was resolved, whatever the outcome. */
  onHandoffHandled?: (nonce: number) => void;
  /** The project as reloaded after a run that wrote ended (ADR-0129). */
  onProjectChanged?: (tree: ProjectTree) => void;
  /** A "Download all…" request (ADR-0172), answered once per nonce. */
  batchRequest?: number | null;
  onBatchRequestHandled?: (nonce: number) => void;
  /** The project snapshot a TCP start is bound to; without it only UDP is offered. */
  binding?: DeviceDownloadBinding;
}

export default function DeviceDownloadPanel({
  project, handoff = null, onHandoffHandled, onProjectChanged, batchRequest = null, onBatchRequestHandled, binding,
}: DeviceDownloadPanelProps) {
  const t = useTranslate();
  const consent = useProgrammingConsent();
  const [mode, setMode] = useState<"memory" | "system2">("memory");
  const [system2Busy, setSystem2Busy] = useState(false);
  // A batch starting or running: the single download waits (ADR-0172 §4).
  const [batchBusy, setBatchBusy] = useState(false);
  const devices = useMemo(
    () =>
      project === null
        ? []
        : [...collectDevices(project).values()]
            .filter((device) => device.address !== null)
            .sort((a, b) => (a.address ?? "").localeCompare(b.address ?? "", undefined, { numeric: true })),
    [project],
  );
  // The device is chosen by stable id; its address is read from the
  // current project, never kept as a possibly outdated copy.
  const [deviceId, setDeviceId] = useState<number | null>(null);
  const selectedDevice = devices.find((device) => device.id === deviceId) ?? null;
  const address = selectedDevice?.address ?? "";
  const [scope, setScope] = useState<DownloadScope>("complete");
  // The scope the shown plan was asked for: its texts must not follow a
  // later radio change (the plan itself is dropped on change anyway).
  const [planScope, setPlanScope] = useState<DownloadScope>("complete");
  const discovery = useBusDiscovery();
  const [gatewayChoice, setGatewayChoice] = useState<GatewayChoice>(() => initialGatewayChoice(loadPreferredGateway()));
  const gateway = gatewayChoice.value;
  const [plan, setPlan] = useState<api.DeviceDownloadPlan | null>(null);
  const [untestedAcknowledgement, setUntestedAcknowledgement] = useState("");
  const [planning, setPlanning] = useState(false);
  const [starting, setStarting] = useState(false);
  const [status, setStatus] = useState<api.DeviceDownloadStatusResponse | null>(null);
  const [events, setEvents] = useState<api.DeviceDownloadEvent[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [programmingRefreshError, setProgrammingRefreshError] = useState<string | null>(null);
  // What the last status read said. Until one answers, a running download
  // cannot be ruled out and a device hand-off waits; `connecting` is a 409
  // (a start is opening its tunnel), `unknown` any other failed read.
  const [statusCheck, setStatusCheck] = useState<"checking" | "checked" | "connecting" | "unknown">("checking");
  const [handoffOutcome, setHandoffOutcome] = useState<HandoffOutcome | null>(null);
  const sinceRef = useRef(0);
  const pollInFlightRef = useRef(false);
  const downloadIdRef = useRef<number | null>(null);
  const planningRequest = useRef(0);
  const latestContext = useRef({ project, deviceId, scope });
  latestContext.current = { project, deviceId, scope };
  const [refusal, setRefusal] = useState<{ project: ProjectTree | null; deviceId: number | null; scope: DownloadScope; guidance: SupportGuidance } | null>(null);
  // A `changes` request that found nothing pending: no plan exists, only the advice.
  const [nothingPending, setNothingPending] = useState<api.DeviceDownloadScopeAdvice | null>(null);
  // A `changes` answer that is not that request's plan (an older server, or a
  // malformed resolution): never shown.
  const [changesRefused, setChangesRefused] = useState<"unsupported" | "malformed" | null>(null);
  // The start lane: UDP by default, explicit TCP only when a project binding
  // exists. The plan is transport-independent; the select only picks the call.
  const [transport, setTransport] = useState<"udp" | "tcp">("udp");
  const [connection, setConnection] = useState<TcpConnectionFacts | null>(null);

  // A plan belongs to the project it was prepared from; any edit makes it
  // stale, and the server would refuse it anyway (ADR-0045 §3).
  useEffect(() => { dropPlan(); }, [project]);

  // A device that left the project or lost its address cannot stay chosen.
  useEffect(() => {
    if (deviceId !== null && selectedDevice === null) setDeviceId(null);
  }, [deviceId, selectedDevice]);

  // Offline readiness belongs only to the selected device in this project version.
  // Never sweep the project on mount or borrow an address mark for a different id.
  const [readinessAttempt, setReadinessAttempt] = useState(0);
  const [readiness, setReadiness] = useState<{ project: ProjectTree; deviceId: number; marks: Map<string, DownloadReadinessMark>; error: SupportGuidance | null; checking: boolean } | null>(null);
  const currentReadiness = readiness?.project === project && readiness.deviceId === selectedDevice?.id ? readiness : null;
  const marks = currentReadiness?.marks ?? new Map<string, DownloadReadinessMark>();
  const readinessDeviceId = selectedDevice?.id ?? null;
  useEffect(() => {
    if (project === null || readinessDeviceId === null) return;
    const deviceId = readinessDeviceId;
    let current = true;
    setReadiness({ project, deviceId, marks: new Map(), error: null, checking: true });
    void (async () => {
      try {
        const next = readinessMarks((await api.getDeviceReadiness(deviceId)).devices);
        if (current) setReadiness({ project, deviceId, marks: next, error: null, checking: false });
      } catch (reason) {
        // Also a malformed answer: no marks, and the panel says so.
        if (current) setReadiness({ project, deviceId, marks: new Map(), error: guidanceForError(reason), checking: false });
      }
    })();
    return () => { current = false; };
  }, [project, readinessDeviceId, readinessAttempt]);
  const selectedMark = address === "" ? undefined : marks.get(address);
  const selectedRefusal = refusal?.project === project && refusal.deviceId === deviceId && refusal.scope === scope ? refusal.guidance : null;
  // Readiness, its failures and plan refusals are about the ordinary memory
  // route; System-2 keeps only a mark that is meaningful for every route (an
  // exclusion), and the server's own preview check stays authoritative.
  const ordinaryMode = mode === "memory";
  const shownGuidance = ordinaryMode
    ? selectedRefusal ?? currentReadiness?.error ?? (selectedMark ? guidanceForMark(selectedMark) : null)
    : selectedMark?.kind === "excluded" ? guidanceForMark(selectedMark) : null;

  const running = status?.status.state === "running";
  const singleBusy = planning || starting || running;
  const locked = singleBusy || batchBusy;
  const runEnded = status !== null && !running;
  // Preparation/refusal belongs to the current selection, never a previous run.
  const report: ReportProblemRequest = {
    problemType: "deviceProgramming", deviceId, operation: { selection: "none" },
  };
  // Only the exact retained run can establish its target; do not guess from the form.
  const endedReport: ReportProblemRequest = {
    problemType: "deviceProgramming",
    operation: status ? { relatedKey: "downloadId", relatedValue: String(status.downloadId) } : { selection: "none" },
  };

  function dropPlan() {
    setPlan(null);
    setNothingPending(null);
    setChangesRefused(null);
    setUntestedAcknowledgement("");
    setRefusal(null);
    setError(null);
    planningRequest.current += 1;
    setPlanning(false);
  }

  // Device, gateway and scope changes discard a shown plan, like a project edit.
  function chooseGateway(next: GatewayChoice) {
    if (next.value !== gatewayChoice.value) dropPlan();
    setGatewayChoice(next);
  }

  // Exactly one interface answered and no gateway was chosen or typed: use
  // it. Never while a plan is shown or a download is busy, and never over a
  // user's choice (`withDiscoveryDefault` only fills an empty `none`).
  useEffect(() => {
    if (locked || plan !== null) return;
    setGatewayChoice((current) => withDiscoveryDefault(current, discovery));
  }, [discovery, locked, plan]);

  // A hand-off only selects. It waits for the first status read, never
  // switches devices while a plan is prepared or a download runs, and is
  // answered exactly once per click.
  const handledRef = useRef<number | null>(null);
  // The same nonce as state, so the pending context below re-renders when it is answered.
  const [answered, setAnswered] = useState<number | null>(null);
  const recheckedRef = useRef<number | null>(null);
  useEffect(() => {
    if (handoff === null || handledRef.current === handoff.nonce || statusCheck === "checking") return;
    // An uncertain answer gets one fresh status read (a server read, no bus
    // access) before this request is answered.
    if ((statusCheck === "unknown" || statusCheck === "connecting") && recheckedRef.current !== handoff.nonce) {
      recheckedRef.current = handoff.nonce;
      setStatusCheck("checking");
      void poll();
      return;
    }
    handledRef.current = handoff.nonce;
    setAnswered(handoff.nonce);
    const activity: DownloadActivity = locked || statusCheck === "connecting" ? "busy"
      : statusCheck === "unknown" ? "unknown" : "idle";
    const outcome = resolveHandoff(handoff, project, activity);
    if (outcome.kind === "selected" && outcome.deviceId !== deviceId) {
      setDeviceId(outcome.deviceId);
      dropPlan();
    }
    setHandoffOutcome(outcome);
    onHandoffHandled?.(handoff.nonce);
  }, [handoff, statusCheck, locked, project, deviceId, onHandoffHandled]);

  // ADR-0089: verified means every block was read back unchanged
  // (`written: "yes"`) and the restart was not left unconfirmed; reported
  // once per download.
  const reportedRef = useRef<number | null>(null);
  // ADR-0129: the server settled the programming state before it reported
  // the end; reload the project once per run that may have written.
  const reloadedRef = useRef<number | null>(null);
  function apply(next: api.DeviceDownloadStatusResponse) {
    if (downloadIdRef.current !== null && next.downloadId !== downloadIdRef.current) return;
    const done = next.status;
    if (onProjectChanged && downloadEndChangesProject(done) && reloadedRef.current !== next.downloadId) {
      reloadedRef.current = next.downloadId;
      setProgrammingRefreshError(null);
      api.currentProject().then(onProjectChanged, (reason) => setProgrammingRefreshError(api.errorMessage(reason)));
    }
    if (done.state === "finished" && done.written === "yes" && done.restart !== "unconfirmed"
      && reportedRef.current !== next.downloadId) {
      reportedRef.current = next.downloadId;
      emitAchievementEvent({ type: "deviceDownloadVerified", subject: next.address });
    }
    downloadIdRef.current = next.downloadId;
    sinceRef.current = next.nextSince;
    setStatus(next);
    setStatusCheck("checked");
    if (next.events.length > 0) setEvents((current) => [...current, ...next.events]);
    // The status view's `connection` sample is the run's transport facts: absent
    // for a UDP job, valid facts for a TCP job, malformed never silently absent.
    const statusConnection = tcpStatusConnection(next);
    if (statusConnection.kind === "facts") setConnection(statusConnection.facts);
    else if (statusConnection.kind === "invalid") {
      setConnection(null);
      setError(t("deviceDownload.connectionInvalid"));
    } else setConnection(null);
  }

  async function poll() {
    if (pollInFlightRef.current) return;
    pollInFlightRef.current = true;
    try {
      apply(await api.pollDeviceDownload(sinceRef.current, downloadIdRef.current ?? undefined));
    } catch (reason) {
      // 409: a start is connecting right now; the next poll sees it.
      const code = api.errorStatus(reason);
      if (code !== 404 && code !== 409) setError(api.errorMessage(reason));
      setStatusCheck(code === 404 ? "checked" : code === 409 ? "connecting" : "unknown");
    } finally {
      pollInFlightRef.current = false;
    }
  }

  // Shows a download that is already running (or finished) when the panel opens.
  useEffect(() => {
    void poll();
  }, []);

  /** #18: one more status read on request; it never selects or plans anything by itself. */
  function recheckStatus() {
    setError(null);
    setStatusCheck("checking");
    void poll();
  }

  // #18: a request from Devices is shown at once as context, but only selected
  // (admitted) once the status read rules out a running download, as above.
  const pendingRequest = handoff !== null && answered !== handoff.nonce;
  const requested = useMemo(() => {
    if (!pendingRequest || project === null || projectContextKey(project) !== handoff.context) return null;
    const device = collectDevices(project).get(handoff.deviceId);
    return device && device.address !== null ? { name: deviceLabel(t, device), address: device.address } : null;
  }, [pendingRequest, project, handoff, t]);

  useEffect(() => {
    if (!running) return;
    const interval = window.setInterval(() => void poll(), POLL_INTERVAL_MS);
    return () => window.clearInterval(interval);
  }, [running, status?.downloadId]);

  /** Prepares the plan of `asked`, or of the selected scope when omitted. #52:
   * the nothing-pending block asks for the explicit complete plan this way;
   * the server prepares it exactly like the "complete" radio's request. */
  async function preparePlan(askedScope?: DownloadScope) {
    if (project === null || selectedDevice === null) return;
    setError(null);
    setRefusal(null);
    setPlan(null);
    setNothingPending(null);
    setChangesRefused(null);
    setUntestedAcknowledgement("");
    setPlanning(true);
    const context = { project, deviceId, scope };
    const request = ++planningRequest.current;
    const current = () => request === planningRequest.current &&
      latestContext.current.project === context.project && latestContext.current.deviceId === context.deviceId &&
      latestContext.current.scope === context.scope;
    const target = address.trim();
    const asked: DownloadScope = askedScope ?? scope;
    try {
      const next = asked === "complete"
        ? await api.planDeviceDownload(target)
        : asked === "changes"
          ? await api.planDeviceDownload(target, "changes")
          : await api.planDeviceDownload(target, SCOPE_PARTS[asked]);
      if (!current()) return;
      // Only a plan the server says it resolved from `changes`, to a known
      // scope with matching advice, is that request's plan.
      const problem = asked === "changes" ? changesPlanProblem(next) : null;
      if (problem !== null) setChangesRefused(problem);
      else { setPlan(next); setPlanScope(asked); }
    } catch (reason) {
      if (!current()) return;
      // Nothing pending is an answer, not a refusal: no plan, no support guidance.
      const advice = asked === "changes" ? nothingPendingAdvice(reason) : null;
      if (advice !== null) setNothingPending(advice);
      else setRefusal({ ...context, guidance: guidanceForError(reason) });
    } finally {
      if (request === planningRequest.current) setPlanning(false);
    }
  }

  async function start() {
    if (project === null || selectedDevice === null || plan === null) return;
    const shown = plan;
    const context = { project, deviceId, scope };
    if (shown.untestedAcknowledgement !== null && untestedAcknowledgement !== shown.untestedAcknowledgement) return;
    setError(null);
    if (!(await consent.request(`${shown.address} — ${deviceLabel(t, { id: shown.deviceId, name: shown.deviceName })}`))) return;
    if (latestContext.current.project !== context.project || latestContext.current.deviceId !== context.deviceId ||
      latestContext.current.scope !== context.scope) return;
    setStarting(true);
    // Frozen before the async consent: the select may change while it asks.
    const chosen = transport;
    const activeBinding = binding;
    try {
      if (chosen === "tcp") {
        if (!activeBinding) {
          setError(t("deviceDownload.tcpNeedsProject"));
          setTransport("udp");
          return;
        }
        const result = await startDeviceDownloadTcp({
          planId: shown.planId,
          gateway: gateway.trim(),
          confirmation: shown.confirmationPhrase,
          acceptUntested: shown.untestedAcknowledgement ?? undefined,
          binding: activeBinding,
        });
        downloadIdRef.current = result.downloadId;
        setConnection(result.connection);
      } else {
        const startArgs: [number, string, string, string?] = [
          shown.planId,
          gateway.trim(),
          // Built from the plan's own address by the server: the phrase for
          // exactly the device the user just confirmed.
          shown.confirmationPhrase,
        ];
        if (shown.untestedAcknowledgement !== null) startArgs.push(untestedAcknowledgement);
        const { downloadId } = await api.startDeviceDownload(...startArgs);
        downloadIdRef.current = downloadId;
        setConnection(null);
      }
      sinceRef.current = 0;
      setEvents([]);
      setStatus(null);
      setPlan(null);
      setTransport("udp");
      await poll();
    } catch (reason) {
      if (reason instanceof DeviceDownloadTcpRefusal) {
        // A refused TCP start: show its mapped error and any well-formed failure
        // facts, keep the plan, and never run the legacy UDP path or drop it.
        setConnection(reason.connection);
        setError(reason.status === 404 || reason.status === 405
          ? t("deviceDownload.tcpUnsupported")
          : reason.status === 0
            ? t("deviceDownload.tcpMetadata")
            : reason.detail ?? t("deviceDownload.tcpFailed"));
        setTransport("udp");
      } else {
        setTransport("udp");
        if (latestContext.current.project === context.project && latestContext.current.deviceId === context.deviceId) {
          const guidance = guidanceForError(reason);
          setRefusal({ ...context, guidance });
          if (guidance.action === "prepareAgain") {
            setPlan(null);
            setUntestedAcknowledgement("");
          }
        }
      }
    } finally {
      setStarting(false);
    }
  }

  const guide = downloadGuide({ deviceSelected: selectedDevice !== null, gateway, plan, acknowledgement: untestedAcknowledgement });
  const currentStep = currentGuideStep(guide);
  // The run's transport facts, shown wherever the run is shown (and right after
  // a start, before the first status arrives).
  const connectionLine = connection && (
    <p className="device-download-connection" role="status">{connection.actualTransport === null
      ? t("deviceDownload.connectionUnavailable")
      : t("deviceDownload.actualConnection", { transport: connection.actualTransport.toUpperCase(),
        address: connection.assignedAddress ?? "—", skipped: connection.skippedFramesBeforeDisconnect ?? "—" })}</p>
  );
  const note = gatewayNote(gatewayChoice, discovery);

  const stepsStarted = events.filter((event) => event.kind === "stepStarted").length;
  const checking = events.some((event) => event.kind === "postDownloadCheckStarted");
  const blocks = events.filter(
    (event): event is Extract<api.DeviceDownloadEvent, { kind: "dataWritten" }> => event.kind === "dataWritten",
  );
  const octetsWritten = blocks.length === 0 ? 0 : blocks[blocks.length - 1].written;
  const stepNames = new Map(
    events.flatMap((event) => (event.kind === "stepStarted" ? [[event.number, event.step] as const] : [])),
  );
  const observed = events.filter(
    (event): event is Extract<api.DeviceDownloadEvent, { kind: "stepDone" }> =>
      event.kind === "stepDone" && event.observed !== null,
  );
  const shownWarnings = plan === null ? [] : planWarnings(plan.warnings);

  return (
    <section className="device-download-panel">
      <header>
        <p className="eyebrow">{t("deviceDownload.eyebrow")}</p>
        <h2>{t("deviceDownload.title")}</h2>
        <p>{t("deviceDownload.explainer")}</p>
      </header>

      {project !== null && mode === "memory" && (
        <section className="device-download-guide" aria-label={t("deviceDownload.guide.title")}>
          <h3>{t("deviceDownload.guide.title")}
            <HelpTip labelKey="help.tip.deviceDownload.label" textKey="help.tip.deviceDownload.text" topicId="limits" /></h3>
          <ol>
            {guide.map((step) => (
              <li key={step.id} data-guide-step={step.id} data-guide-state={step.state}
                aria-current={step.id === currentStep ? "step" : undefined}>
                <span className="device-download-guide-name">{t(GUIDE_STEPS[step.id])}</span>
                <span className="device-download-guide-state">{t(`deviceDownload.guide.state.${step.state}` as const)}</span>
                {step.id === "scope" && <span className="device-download-guide-hint">{t("deviceDownload.guide.scope", { scope: t(`deviceDownload.scope.${scope}` as const) })}</span>}
                {step.id === "plan" && plan !== null && <span className="device-download-guide-hint">
                  {t(plan.support.level === "verified" ? "deviceDownload.guide.planReady.verified" : "deviceDownload.guide.planReady.untested")}</span>}
                {step.id === "confirm" && plan !== null && <span className="device-download-guide-hint">{t("deviceDownload.guide.onStart")}</span>}
                {/* A blocked step only says so; its reason is the earlier open step's hint. */}
                {step.state === "open" && step.missing.map((missing) => (
                  <span key={missing} className="device-download-guide-hint">{t(GUIDE_MISSING[missing])}</span>
                ))}
              </li>
            ))}
          </ol>
          <p className="device-download-guide-note">{t("deviceDownload.guide.discards")}</p>
        </section>
      )}

      {project === null && <p>{t("deviceDownload.projectRequired")}</p>}
      <form className="device-download-config" onSubmit={(event) => event.preventDefault()}>
          {project !== null && <>
          <label className="device-download-device">
            {t("deviceDownload.device")}
            <select data-download-device value={deviceId ?? ""} disabled={locked}
              onChange={(event) => { setDeviceId(event.target.value === "" ? null : Number(event.target.value)); dropPlan(); setHandoffOutcome(null); }}>
              <option value="">{t("deviceDownload.chooseDevice")}</option>
              {devices.map((device) => {
                const mark = device.id === readinessDeviceId && device.address !== null ? marks.get(device.address) : undefined;
                const suffix = mark === undefined || (!ordinaryMode && mark.kind !== "excluded") ? ""
                  : ` (${t(mark.kind === "excluded" ? "deviceDownload.readiness.optionMarkExcluded" : "deviceDownload.readiness.optionMark")})`;
                return (
                  <option key={device.id} value={device.id}>
                    {`${device.address} — ${deviceLabel(t, device)}${suffix}`}
                  </option>
                );
              })}
            </select>
          </label>
          <label className="device-download-device">
            {t("system2.mode")}
            <select data-download-mode value={mode} disabled={locked}
              onChange={(event) => { setMode(event.target.value as "memory" | "system2"); dropPlan(); }}>
              <option value="memory">{t("system2.mode.memory")}</option>
              <option value="system2">{t("system2.title")}</option>
            </select>
          </label>
          {ordinaryMode && <p data-readiness-scope>{t("deviceDownload.readiness.scope")}</p>}
          {ordinaryMode && selectedMark?.kind === "unsupported" && selectedMark.category === "not-memory-mapped" && (
            <p className="device-download-system2-hint" data-system2-hint>{t("deviceDownload.system2Hint")}</p>
          )}
          {pendingRequest && (
            <p className="device-download-handoff" role="status" data-handoff="pending">
              <span className={statusCheck === "checking" || currentReadiness?.checking ? "task-status-text" : undefined}>{requested ? t("deviceDownload.handoff.pending", requested) : t("deviceDownload.handoff.pendingUnknown")}</span>
            </p>
          )}
          {!pendingRequest && statusCheck !== "checked" && (
            <p className="device-download-status" role="status" data-download-status={statusCheck}>
              <span className={statusCheck === "checking" ? "task-status-text" : undefined}>{t(`deviceDownload.status.${statusCheck}` as const)}</span>
              {statusCheck !== "checking" && <> <button type="button" data-status-retry onClick={recheckStatus}>
                {t("deviceDownload.status.retry")}</button></>}
            </p>
          )}
          {ordinaryMode && currentReadiness?.checking && <p className="device-download-readiness-loading" role="status" data-readiness-loading>
            <span className="task-status-text">{t("deviceDownload.readiness.loading")}</span></p>}
          {shownGuidance && <DownloadSupportNotice key={`${deviceId}-${scope}-${shownGuidance.code}-${shownGuidance.detail}`}
            guidance={shownGuidance} failedRequest={selectedRefusal !== null} report={report} />}
          {/* DIAG-03: one report shortcut per panel state; the notice and the ended run's section carry their own. */}
          {!shownGuidance && !runEnded && <ReportProblemButton from="download" request={report} />}
          <DiagnosticExportButton project={project} deviceId={deviceId} />
          {ordinaryMode && currentReadiness?.error && !currentReadiness.checking && <button type="button" data-readiness-retry
            onClick={() => setReadinessAttempt((n) => n + 1)}>{t("deviceDownload.readiness.retry")}</button>}
          {handoffOutcome && (
            <p className={handoffOutcome.kind === "selected" ? "device-download-handoff" : "device-download-handoff form-warning"}
              role="status" data-handoff={handoffOutcome.kind}>
              {handoffOutcome.kind === "selected"
                ? t("deviceDownload.handoff.selected", { address: handoffOutcome.address, name: deviceLabel(t, { id: handoffOutcome.deviceId, name: handoffOutcome.name }) })
                : handoffOutcome.kind === "noAddress"
                  ? t("deviceDownload.handoff.noAddress", { name: deviceLabel(t, { id: handoffOutcome.deviceId, name: handoffOutcome.name }) })
                  : t(`deviceDownload.handoff.${handoffOutcome.kind}` as const)}
            </p>
          )}
          </>}
          {/* Original-operation recovery needs an explicit gateway even without a project. */}
          <fieldset className="device-download-gateway">
            <legend>{t("deviceDownload.gatewayLegend")}</legend>
            <p className="device-download-gateway-status" role="status" aria-live="polite">
              <span className={discovery.phase === "searching" ? "task-status-text" : undefined}>{discovery.phase === "idle" ? t("deviceDownload.gatewaySearch.idle")
                : discovery.phase === "searching" ? t("deviceDownload.gatewaySearch.searching")
                  : discovery.phase === "failed" ? t("deviceDownload.gatewaySearch.failed")
                    : discovery.interfaces.length === 0
                      ? t(gateway.trim() === "" ? "deviceDownload.gatewaySearch.none" : "deviceDownload.gatewaySearch.noneUseTyped")
                      : t("deviceDownload.gatewaySearch.found", { count: discovery.interfaces.length })}</span>
            </p>
            {discovery.phase === "failed" && discovery.error && <p className="bus-discovery-detail">{discovery.error}</p>}
            <label>
              {t("deviceDownload.gateway")}
              <input data-download-gateway value={gateway} disabled={locked}
                onChange={(event) => chooseGateway(typedGateway(event.target.value))} placeholder="192.0.2.10:3671" />
            </label>
            {discovery.interfaces.length > 0 && (
              <label>
                {t("deviceDownload.gatewayFound")}
                <select data-download-gateway-found value={isFound(gateway, discovery.interfaces) ? gateway.trim() : ""} disabled={locked}
                  onChange={(event) => { if (event.target.value !== "") chooseGateway(pickedGateway(event.target.value)); }}>
                  <option value="">{t("deviceDownload.gatewayChooseFound")}</option>
                  {discovery.interfaces.map((iface, index) => (
                    <option key={`${iface.controlEndpoint}-${index}`} value={iface.controlEndpoint}>{gatewayOptionLabel(iface)}</option>
                  ))}
                </select>
              </label>
            )}
            {note && <p className="device-download-gateway-note" data-gateway-note={note}>{t(`deviceDownload.gatewayNote.${note}` as const)}</p>}
            <DownloadGatewayHolder gateway={gateway} disabled={locked}
              onUseGateway={(endpoint) => chooseGateway(pickedGateway(endpoint))} />
            <button type="button" className="device-download-search" disabled={locked || discovery.phase === "searching"}
              onClick={() => void searchBusInterfaces()}>
              {t("deviceDownload.gatewaySearchAgain")}
            </button>
          </fieldset>
          {project !== null && <>
          {mode === "memory" && <>
          <fieldset className="device-download-scope">
            <legend>{t("deviceDownload.scope.legend")}</legend>
            {SCOPES.map((option) => (
              <label key={option}>
                <input type="radio" name="device-download-scope" value={option} checked={scope === option}
                  disabled={locked} onChange={() => { setScope(option); dropPlan(); }} />
                {t(`deviceDownload.scope.${option}` as const)}
              </label>
            ))}
          </fieldset>
          <div className="device-download-actions">
            <button type="button" disabled={locked || system2Busy || address === ""} onClick={() => void preparePlan()}>
              {t("deviceDownload.preparePlan")}
            </button>
            <span className="device-download-actions-note">{t("deviceDownload.preparePlanNote")}</span>
          </div>
          </>}
          </>}
      </form>

      <System2DownloadPanel project={project} deviceId={deviceId} gateway={gateway}
        enabled={mode === "system2"} ordinaryBusy={locked} onBusyChange={setSystem2Busy} binding={binding} />

      {project !== null && <DeviceDownloadBatch project={project} gateway={gateway} disabled={singleBusy || system2Busy}
        openRequest={batchRequest} onOpenHandled={onBatchRequestHandled} onBusyChange={setBatchBusy}
        onProjectChanged={onProjectChanged} binding={binding} />}

      {selectedDevice && <p><DeviceLink deviceId={selectedDevice.id}>{t("devices.openEditor")}</DeviceLink></p>}
      {error && <p className="form-error" role="alert">{error}</p>}
      {status === null && connectionLine}
      {programmingRefreshError && <p className="form-warning" role="alert" data-programming-refresh>
        {t("programming.refreshFailed", { reason: programmingRefreshError })}</p>}

      {project !== null && mode === "memory" && changesRefused && (
        <p className="form-warning" role="alert" data-scope-unsupported={changesRefused}>
          {t(`deviceDownload.scopeAdvice.${changesRefused}` as const)}</p>
      )}

      {project !== null && mode === "memory" && nothingPending && (
        <section className="device-download-nothing" data-scope-nothing role="status">
          <p>{t("deviceDownload.scopeAdvice.nothing")}</p>
          <DownloadScopeAdvice advice={nothingPending} />
          <button type="button" data-prepare-complete disabled={locked} onClick={() => void preparePlan("complete")}>
            {t("deviceDownload.prepareComplete")}
          </button>
        </section>
      )}

      {project !== null && mode === "memory" && plan && (
        <section className="device-download-plan" aria-label={t("deviceDownload.planTitle")}>
          <h3>{t("deviceDownload.planTitle")}</h3>
          <p>{t("deviceDownload.planNothingSent")}</p>
          <dl>
            <dt>{t("deviceDownload.target")}</dt>
            <dd><code>{plan.address}</code> — {deviceLabel(t, { id: plan.deviceId, name: plan.deviceName })}</dd>
            <dt>{t("deviceDownload.program")}</dt>
            <dd><code>{plan.programId}</code></dd>
            <dt>{t("deviceDownload.support")}</dt>
            <dd>
              {plan.support.level === "verified"
                ? <>{t("deviceDownload.verified")} {plan.support.evidence}</>
                : <strong className="form-warning">{t("deviceDownload.untested")}</strong>}
            </dd>
            <dt>{t("deviceDownload.expectedDevice")}</dt>
            <dd>{t("deviceDownload.expectedDeviceValue", { mask: hex(plan.maskVersion, 4), manufacturer: hex(plan.manufacturer, 4) })}</dd>
            <dt>{t("deviceDownload.fromProject")}</dt>
            <dd>{t("deviceDownload.fromProjectValue", { values: plan.parameterValues, links: plan.groupLinks })}</dd>
            <dt>{t("deviceDownload.octets")}</dt>
            <dd>{t("deviceDownload.octetsValue", { count: plan.dataOctets })}</dd>
          </dl>
          {shownWarnings.length > 0 && (
            <section className="device-download-warnings" aria-label={t("deviceDownload.warnings.title")}>
              <h4>{t("deviceDownload.warnings.title")}</h4>
              <p>{t("deviceDownload.warnings.intro")}</p>
              <ul>
                {shownWarnings.map((warning, index) => (
                  <li key={index} data-plan-warning={warning.rule}>
                    {warning.explanation === null ? <code>{warning.text}</code> : t(warning.explanation)}
                  </li>
                ))}
              </ul>
              {shownWarnings.some((warning) => warning.explanation !== null) && (
                <details>
                  <summary>{t("deviceDownload.warnings.details")}</summary>
                  <ul>{plan.warnings.map((text, index) => <li key={index}><code>{text}</code></li>)}</ul>
                </details>
              )}
            </section>
          )}
          {plan.support.inferences.length > 0 && (
            <section className="device-download-inferences" aria-label={t("deviceDownload.inferences.title")}>
              <h4>{t("deviceDownload.inferences.title")}</h4>
              <p>{t("deviceDownload.inferences.intro")}</p>
              <ul>{plan.support.inferences.map((text, index) => <li key={index}><code>{text}</code></li>)}</ul>
            </section>
          )}
          {isScopeAdvice(plan.scopeAdvice) && (
            <DownloadScopeAdvice advice={plan.scopeAdvice} resolved={plan.scopeFromChanges ? plan.scope : undefined} scope={plan.scope} />
          )}
          {plan.partial && (
            <section className="device-download-not-written">
              <p><strong>{t(`deviceDownload.partialScope.${partialScopeOf(planScope, plan.scope)}` as const)}</strong></p>
              <p>{t("deviceDownload.partialCheck")}</p>
              {plan.notWritten.length === 0 ? (
                <p>{t("deviceDownload.notWrittenNone")}</p>
              ) : (
                <>
                  <p>{t("deviceDownload.notWrittenExplainer")}</p>
                  <ResizableTable tableId="download-unwritten" columns={DOWNLOAD_UNWRITTEN_COLUMNS}>
                    <thead><tr><th>{t("deviceDownload.address")}</th><th>{t("deviceDownload.notWrittenOctets")}</th></tr></thead>
                    <tbody>
                      {plan.notWritten.map(([at, octets]) => (
                        <tr key={at}><td><code>{hex(at, 4)}h</code></td><td>{octets}</td></tr>
                      ))}
                    </tbody>
                  </ResizableTable>
                </>
              )}
            </section>
          )}
          <ResizableTable tableId="download-segments" columns={DOWNLOAD_SEGMENTS_COLUMNS} className="device-download-segments">
            <thead><tr><th>{t("deviceDownload.segment")}</th><th>{t("deviceDownload.address")}</th><th>{t("deviceDownload.segmentOctets")}</th></tr></thead>
            <tbody>
              {plan.segments.map((segment) => (
                <tr key={segment.id}>
                  <td><code>{segment.id}</code></td>
                  <td><code>{hex(segment.address, 4)}h</code></td>
                  <td>{segment.written}/{segment.size}</td>
                </tr>
              ))}
            </tbody>
          </ResizableTable>
          <details>
            <summary>{t("deviceDownload.steps", { count: plan.steps.length })}</summary>
            <ol className="device-download-steps">{plan.steps.map((step, index) => <li key={index}>{step}</li>)}</ol>
          </details>
          <p>{t("deviceDownload.backupBeforeWrite")}</p>
          {plan.support.level === "untested" && (
            <><p className="device-download-plan-hint">{t("deviceDownload.help.untested")}</p>
              <p className="device-download-plan-hint" data-verify-hint>{t("deviceDownload.verify.planHint")}</p></>
          )}
          {plan.untestedAcknowledgement !== null && (
            <label className="device-download-acknowledgement">
              {t("deviceDownload.untestedPrompt", { phrase: plan.untestedAcknowledgement })}
              <input data-untested-acknowledgement value={untestedAcknowledgement}
                autoComplete="off" spellCheck={false}
                onChange={(event) => setUntestedAcknowledgement(event.target.value)} disabled={locked} />
            </label>
          )}
          <label className="device-download-transport">
            {t("deviceDownload.transport")}
            <select name="device-download-transport" value={transport} disabled={locked || starting}
              onChange={(event) => setTransport(event.target.value === "tcp" ? "tcp" : "udp")}>
              <option value="udp">UDP</option>
              <option value="tcp" disabled={!binding}>{t("deviceDownload.transport.tcp")}</option>
            </select>
          </label>
          <p className="device-download-transport-hint">{t("deviceDownload.transportHint")}</p>
          <button className="primary-action" disabled={locked || system2Busy || gateway.trim() === "" ||
            (plan.untestedAcknowledgement !== null && untestedAcknowledgement !== plan.untestedAcknowledgement)} onClick={() => void start()}>
            {t("deviceDownload.start", { address: plan.address })}
          </button>
        </section>
      )}

      {status && (
        <section className="device-download-progress" aria-live="polite">
          {connectionLine}
          <h3>{t("deviceDownload.progressTitle", { address: status.address, device: serverDeviceLabel(t, status.deviceName, project === null ? [] : [...collectDevices(project).values()].filter((d) => d.address === status.address)) })}</h3>
          <p data-download-state={status.status.state}>
            <span className={status.status.state === "running" ? "task-status-text" : undefined}>{status.status.state === "running"
              ? checking ? t("postDownloadCheck.running")
                : t("deviceDownload.running", { step: stepsStarted, of: status.steps, name: stepNames.get(stepsStarted) ?? "" })
              : status.status.state === "finished"
                ? t("deviceDownload.finished")
                : failedLine(t, status.status)}</span>
          </p>
          <label>
            {t("deviceDownload.stepsProgress", { done: stepsStarted, of: status.steps })}
            <progress max={status.steps} value={stepsStarted} />
          </label>
          <label>
            {t("deviceDownload.octetsProgress", { done: octetsWritten, of: status.dataOctets })}
            <progress max={Math.max(status.dataOctets, 1)} value={octetsWritten} />
          </label>
          {status.status.state !== "running" && (
            <p className="device-download-written" data-written={status.status.written}>
              {t(`deviceDownload.written.${status.status.written}` as const, { count: octetsWritten })}
            </p>
          )}
          {status.status.state === "finished" && status.status.restart === "unconfirmed" && (
            <p className="form-warning" role="status">
              {t("deviceDownload.restartUnconfirmed")} {status.status.restartNote}
            </p>
          )}
          {status.status.state === "finished" && status.status.restart === "acknowledged" && (
            <p>{t("deviceDownload.restartAcknowledged")}</p>
          )}
          {status.status.state === "finished" && <PostDownloadCheckView value={status.status.postDownloadCheck} />}
          {status.status.state === "failed" && <DownloadFailureView value={status.status.failure} error={status.status.error} written={status.status.written} />}
          {status.backupFile && (
            <p>{t("deviceDownload.backupKept", { file: status.backupFile })}</p>
          )}
          {events.filter((event) => event.kind === "backupTaken").map((event, index) => (
            <p key={index}>{t("deviceDownload.backupTaken", { octets: event.octets, regions: event.regions })}</p>
          ))}
          {observed.length > 0 && (
            <ul className="device-download-observed">
              {observed.map((event) => <li key={event.number}>[{event.number}] {stepNames.get(event.number)}: {event.observed}</li>)}
            </ul>
          )}
          {blocks.length > 0 && (
            <ResizableTable tableId="download-blocks" columns={DOWNLOAD_BLOCKS_COLUMNS} className="device-download-blocks" scrollClassName="device-download-blocks-scroll">
              <caption>{t("deviceDownload.blocksCaption")}</caption>
              <thead><tr><th>{t("deviceDownload.step")}</th><th>{t("deviceDownload.address")}</th><th>{t("deviceDownload.data")}</th><th>{t("deviceDownload.running_total")}</th></tr></thead>
              <tbody>
                {blocks.map((block, index) => (
                  <tr key={index}>
                    <td>{block.number}</td>
                    <td><code>{hex(block.address, 4)}h</code></td>
                    <td><code>{octetsText(block.octets)}</code></td>
                    <td>{block.written}/{block.of}</td>
                  </tr>
                ))}
              </tbody>
            </ResizableTable>
          )}
        </section>
      )}
      {status && status.status.state !== "running" && (
        <DownloadVerification key={status.downloadId} downloadId={status.downloadId} report={endedReport}
          completed={status.status.state === "finished" && status.status.written === "yes"} />
      )}
      {consent.dialog}
    </section>
  );
}
