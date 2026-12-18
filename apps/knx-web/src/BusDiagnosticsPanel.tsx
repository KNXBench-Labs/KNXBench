/** Switches the bus workspace between monitor, scan, checks, download, address and Debug tools. */

import { useCallback, useEffect, useRef, useState } from "react";
import type { FlowModel } from "./flowModel";
import type { FlowTarget } from "./flowNavigation";
import AddressProgrammingPanel from "./AddressProgrammingPanel";
import BusActivityHistory from "./BusActivityHistory";
import BusActivityLive from "./BusActivityLive";
import BusMonitorPanel from "./BusMonitorPanel";
import DeviceDownloadPanel from "./DeviceDownloadPanel";
import DeviceInspectionPanel from "./DeviceInspectionPanel";
import LineScanPanel from "./LineScanPanel";
import ServiceControlPanel from "./ServiceControlPanel";
import { useTranslate } from "./i18n";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { DownloadHandoff } from "./downloadHandoff";

export default function BusDiagnosticsPanel({
  project,
  onTreeUpdate,
  projectScope,
  onFlowNavigate,
  active = true,
  downloadHandoff = null,
  downloadTabRequest = 0,
  downloadAllRequest = 0,
  composeHandoff = null,
}: {
  project: ProjectTree | null;
  active?: boolean;
  onTreeUpdate: (tree: ProjectTree) => void | Promise<void>;
  projectScope?: string;
  onFlowNavigate?: (model: FlowModel, target: FlowTarget) => Promise<boolean>;
  /** "Download to device…" from the device views: opens the download tab for it. */
  downloadHandoff?: DownloadHandoff | null;
  /** Bumped by the status-bar progress: shows the download tab without selecting a device. */
  downloadTabRequest?: number;
  /** Bumped by "Download all…": shows the download tab and opens its batch review. */
  downloadAllRequest?: number;
  /** Issue #51: a group address picked in the workspace; prefills the compose form. */
  composeHandoff?: { nonce: number; address: string } | null;
}) {
  const t = useTranslate();
  const [tab, setTab] = useState<"monitor" | "scan" | "checks" | "download" | "address" | "service" | "live" | "history">("monitor");
  // Each click is one request: it opens the download tab and is handed to the
  // panel until answered, so a later tab switch cannot replay it.
  const [pendingHandoff, setPendingHandoff] = useState<DownloadHandoff | null>(null);
  const seenNonce = useRef<number | null>(null);
  useEffect(() => {
    if (downloadHandoff === null || seenNonce.current === downloadHandoff.nonce) return;
    seenNonce.current = downloadHandoff.nonce;
    setTab("download");
    setPendingHandoff(downloadHandoff);
  }, [downloadHandoff]);
  useEffect(() => { if (downloadTabRequest > 0) setTab("download"); }, [downloadTabRequest]);
  // Kept until the panel answers it, so a later tab switch cannot replay it.
  const [pendingAll, setPendingAll] = useState<number | null>(null);
  useEffect(() => { if (downloadAllRequest > 0) { setTab("download"); setPendingAll(downloadAllRequest); }
  }, [downloadAllRequest]);
  // Issue #51: a "send value" from the group-address workspace switches to
  // the monitor tab and hands the address to its compose form.
  const seenComposeNonce = useRef<number | null>(null);
  const [pendingCompose, setPendingCompose] = useState<{ nonce: number; address: string } | null>(null);
  useEffect(() => {
    if (composeHandoff === null || seenComposeNonce.current === composeHandoff.nonce) return;
    seenComposeNonce.current = composeHandoff.nonce;
    setTab("monitor");
    setPendingCompose(composeHandoff);
  }, [composeHandoff]);
  const allHandled = useCallback((nonce: number) => {
    setPendingAll((current) => current === nonce ? null : current);
  }, []);
  const handoffHandled = useCallback((nonce: number) => {
    setPendingHandoff((current) => current?.nonce === nonce ? null : current);
  }, []);
  // The project snapshot both the service-control and the download TCP route are
  // bound to; undefined when the open project carries no incarnation facts.
  const binding = project?.snapshot_revision === undefined || typeof project.project_incarnation !== "number" || typeof project.server_incarnation !== "string" ? undefined : { serverIncarnation: project.server_incarnation,
    projectIncarnation: project.project_incarnation, revision: project.snapshot_revision };
  return (
    <section className="bus-diagnostics-panel">
      <nav className="bus-diagnostics-tabs" aria-label={t("lineScan.diagnosticsTabs")}>
        <button aria-current={tab === "monitor" ? "page" : undefined} onClick={() => setTab("monitor")}>{t("toolbar.busMonitor")}</button>
        <button aria-current={tab === "scan" ? "page" : undefined} onClick={() => setTab("scan")}>{t("lineScan.title")}</button>
        <button aria-current={tab === "checks" ? "page" : undefined} onClick={() => setTab("checks")}>{t("deviceChecks.tab")}</button>
        <button aria-current={tab === "download" ? "page" : undefined} onClick={() => setTab("download")}>{t("deviceDownload.title")}</button>
        <button aria-current={tab === "address" ? "page" : undefined} onClick={() => setTab("address")}>{t("addressProgramming.tab")}</button>
        <button aria-current={tab === "service" ? "page" : undefined} onClick={() => setTab("service")}>{t("serviceControl.tab")}</button>
        <button aria-current={tab === "live" ? "page" : undefined} onClick={() => setTab("live")}>{t("activityLive.tab")}</button>
        <button aria-current={tab === "history" ? "page" : undefined} onClick={() => setTab("history")}>{t("activityHistory.title")}</button>
      </nav>
      <div hidden={tab !== "monitor"}><BusMonitorPanel active={active && tab === "monitor"} projectOpen={project !== null} project={project} projectScope={projectScope} onFlowNavigate={onFlowNavigate} composeHandoff={pendingCompose} onComposeHandled={() => setPendingCompose(null)} /></div>
      {tab === "scan" && <LineScanPanel projectOpen={project !== null} projectRevision={project} onTreeUpdate={onTreeUpdate} />}
      {tab === "checks" && <DeviceInspectionPanel project={project} />}
      {tab === "download" && <DeviceDownloadPanel project={project} handoff={pendingHandoff} onHandoffHandled={handoffHandled} onProjectChanged={onTreeUpdate}
        batchRequest={pendingAll} onBatchRequestHandled={allHandled} binding={binding} />}
      {tab === "address" && <AddressProgrammingPanel project={project} onProjectChanged={onTreeUpdate} />}
      {tab === "service" && <ServiceControlPanel projectOpen={project !== null} projectRevision={project} binding={binding} />}
      {tab === "live" && <BusActivityLive />}
      {tab === "history" && <BusActivityHistory />}
    </section>
  );
}
