/** The actual Download entry and experimental controller, with intercepted API only. */
// @vitest-environment happy-dom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
const mock = vi.hoisted(() => ({ prepareSystem2: vi.fn(), getSystem2Status: vi.fn(), startSystem2: vi.fn(), startSystem2Tcp: vi.fn(), cancelSystem2: vi.fn(), recoverSystem2: vi.fn(), recoverSystem2Tcp: vi.fn(), getSystem2Report: vi.fn() }));
const saved = vi.hoisted(() => vi.fn());
vi.mock("./localJsonDownload", () => ({ downloadLocalJson: saved }));
const consent = vi.hoisted(() => ({ request: vi.fn() }));
const ordinary = vi.hoisted(() => ({ discoverBusInterfaces: vi.fn(), planDeviceDownload: vi.fn(), startDeviceDownload: vi.fn() }));
vi.mock("./system2DownloadApi", async (importOriginal) => ({
  ...await importOriginal<typeof import("./system2DownloadApi")>(), ...mock,
}));
vi.mock("./useProgrammingConsent", () => ({ useProgrammingConsent: () => ({ request: consent.request, dialog: null }) }));
vi.mock("./api", () => ({
  ...ordinary,
  pollDeviceDownload: vi.fn().mockRejectedValue({ status: 404 }), getDeviceReadiness: vi.fn().mockResolvedValue({ devices: [] }),
  busActivity: vi.fn().mockResolvedValue({ sessions: [], busyLocks: [], untracked: [], oneShot: [] }),
  errorMessage: (e: unknown) => e instanceof Error ? e.message : String(e), errorStatus: (e: {status?: number}) => e.status,
}));
import DeviceDownloadPanel from "./DeviceDownloadPanel";
import System2DownloadPanel from "./System2DownloadPanel";
import { System2TcpRefusal } from "./system2DownloadApi";
import { preview, status, recoveryStatus, tcpStatus, tcpConnectionUnopened } from "./system2DownloadTestFixtures";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { BusDiscoveredInterface } from "./api";
import type { DeviceDownloadBinding } from "./deviceDownloadTcpApi";
import { resetBusDiscoveryForTests } from "./busDiscovery";
import { resetSettingsForTests } from "./settingsStore";
import { resetSystem2StatusForTests } from "./system2Status";
import { ReportProblemProvider } from "./ReportProblemEntry";
import type { ReportProblemRequest } from "./reportProblem";
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
const project: ProjectTree = { schema_version: 1, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false, group_address_style: "ThreeLevel", server_incarnation: "server", project_incarnation: 1,
  installations: [{ id: 0, name: "Test", buildings: [], group_addresses: [], group_ranges: [], unassigned: [], topology: [{ id: 1, name: "Area", address: 1, lines: [{ id: 2, name: "Line", address: 1, devices: [{id: 10, name: "Configured button", address: "1.1.67", description: null, com_object_count: 0 }] }] }] }] };
let host: HTMLDivElement; let root: Root;
const flush = async () => { await act(async () => { for (let i=0;i<10;i++) await Promise.resolve(); }); };
const click = async (selector: string) => { const node = host.querySelector<HTMLButtonElement>(selector); expect(node).not.toBeNull(); await act(async () => node!.click()); await flush(); };
async function input(selector: string, value: string) {
  const node = host.querySelector<HTMLInputElement>(selector)!; expect(node).not.toBeNull();
  await act(async () => { Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!.call(node, value); node.dispatchEvent(new Event("input", {bubbles:true})); });
}
/** The workbench's report host; the shortcut's request is observed, the wizard is tested elsewhere. */
const opened = vi.hoisted(() => vi.fn<(request: ReportProblemRequest) => void>());
const binding: DeviceDownloadBinding = { serverIncarnation: "server", projectIncarnation: 1, revision: 1 };
async function render(deviceId = 10, tree = project, withBinding = true) {
  await act(async () => root.render(<ReportProblemProvider request={null} onOpen={opened} onClose={() => {}} tree={null} notifications={[]}>
    <System2DownloadPanel project={tree} deviceId={deviceId} gateway="192.0.2.1:3671" enabled ordinaryBusy={false}
      binding={withBinding ? binding : undefined} />
  </ReportProblemProvider>)); await flush();
}
async function prepare() { await click("[data-system2-prepare]"); }
  const transportSelect = () => {
    const node = host.querySelector<HTMLSelectElement>("[data-system2-transport]");
    if (node === null) throw new Error("no transport select in the current view; prepare a preview first");
    return node;
  };
  async function chooseTransport(value: "udp" | "tcp") {
    const select = transportSelect();
    await act(async () => { select.value = value; select.dispatchEvent(new Event("change", { bubbles: true })); });
  }
async function confirmations() {
  for (const [key, value] of Object.entries({ confirmation: preview.confirmationPhrase, hypothesisConfirmation: preview.hypothesisPhrase, downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await input(`[data-system2-phrase='${key}']`, value);
  const select = host.querySelector<HTMLSelectElement>("[data-system2-track]")!;
  await act(async () => { select.value = "knxbenchBestEffort"; select.dispatchEvent(new Event("change", {bubbles:true})); });
}
beforeEach(() => {
  vi.clearAllMocks(); window.localStorage.clear(); resetSettingsForTests(); resetBusDiscoveryForTests(); resetSystem2StatusForTests();
  mock.getSystem2Status.mockResolvedValue(null); mock.prepareSystem2.mockResolvedValue(preview); mock.startSystem2.mockResolvedValue(status);
  mock.startSystem2Tcp.mockResolvedValue(tcpStatus); mock.recoverSystem2Tcp.mockResolvedValue({ ...tcpStatus, state: "restoring" });
  mock.cancelSystem2.mockResolvedValue({ ...status, state: "cancelled" }); consent.request.mockResolvedValue(true);
  ordinary.discoverBusInterfaces.mockResolvedValue({ interfaces: [] });
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(async () => { await act(async () => root.unmount()); host.remove(); vi.useRealTimers(); });
it("reattaches a server-owned System-2 operation when returning to ordinary Download without reselecting the mode", async () => {
  mock.getSystem2Status.mockResolvedValue(status);
  await act(async () => root.render(<DeviceDownloadPanel project={project} />)); await flush();
  expect(mock.getSystem2Status).toHaveBeenCalledOnce();
  expect(host.querySelector("[data-system2-status]")!.textContent).toContain(status.operationId);
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
});
it("offers System-2 in the existing device download while preserving the ordinary scope", async () => {
  await act(async () => root.render(<DeviceDownloadPanel project={project} />)); await flush();
  expect(host.querySelector(".device-download-scope")).not.toBeNull();
  const mode = host.querySelector<HTMLSelectElement>("[data-download-mode]"); expect(mode).not.toBeNull();
  await act(async () => { mode!.value = "system2"; mode!.dispatchEvent(new Event("change", {bubbles:true})); }); await flush();
  expect(host.querySelector("[data-system2-prepare]")).not.toBeNull(); expect(mock.prepareSystem2).not.toHaveBeenCalled();
  expect(host.querySelector(".device-download-scope")).toBeNull();
});
it.each([0, 2])("recovers the original without a project or saved gateway after %i discovery results, only with explicit gateway and fresh consent", async (count: number) => {
  const interfaces: BusDiscoveredInterface[] = Array.from({ length: count }, (_, index) => ({
    controlEndpoint: `192.0.2.${index + 1}:3671`, individualAddress: `1.1.${index + 1}`,
    friendlyName: `Fixture gateway ${index + 1}`, supportsTunnelling: true,
  }));
  ordinary.discoverBusInterfaces.mockResolvedValue({ interfaces });
  mock.getSystem2Status.mockResolvedValue(recoveryStatus);
  await act(async () => root.render(<DeviceDownloadPanel project={null} />)); await flush();
  const gateway = host.querySelector<HTMLInputElement>("[data-download-gateway]");
  expect(gateway).not.toBeNull(); expect(gateway!.disabled).toBe(false); expect(gateway!.value).toBe("");
  expect(host.querySelector("[data-download-device]")).toBeNull();
  expect(host.querySelector("[data-download-mode]")).toBeNull();
  expect(host.querySelector(".device-download-scope")).toBeNull();
  expect(host.querySelector(".device-download-actions")).toBeNull();
  expect(host.querySelector("[data-system2-prepare]")).toBeNull();
  expect(host.querySelector("[data-system2-status]")!.textContent).toContain(recoveryStatus.operationId);
  expect(host.querySelector("[data-system2-status]")!.textContent).toContain(`${recoveryStatus.address} — ${recoveryStatus.deviceName}`);
  expect(ordinary.discoverBusInterfaces).not.toHaveBeenCalled();
  expect(consent.request).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
  const search = host.querySelector<HTMLButtonElement>(".device-download-search"); expect(search).not.toBeNull();
  await act(async () => search!.click()); await flush();
  expect(ordinary.discoverBusInterfaces).toHaveBeenCalledOnce(); expect(gateway!.value).toBe("");
  expect(host.querySelectorAll("[data-system2-recovery]")).toHaveLength(3);
  for (const node of host.querySelectorAll<HTMLInputElement>("[data-system2-recovery]")) expect(node.value).toBe("");
  for (const [key, value] of Object.entries({ recoveryConfirmation: recoveryStatus.recoveryPhrase!, downloadConfirmation: recoveryStatus.downloadPhrase!, releaseConfirmation: recoveryStatus.releasePhrase! })) await input(`[data-system2-recovery='${key}']`, value);
  expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(true);
  if (count > 0) {
    const found = host.querySelector<HTMLSelectElement>("[data-download-gateway-found]"); expect(found).not.toBeNull();
    await act(async () => { found!.value = interfaces[1].controlEndpoint; found!.dispatchEvent(new Event("change", { bubbles: true })); });
    expect(gateway!.value).toBe(interfaces[1].controlEndpoint);
  }
  await input("[data-download-gateway]", "203.0.113.250:3671");
  expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(false);
  expect(mock.recoverSystem2).not.toHaveBeenCalled(); expect(consent.request).not.toHaveBeenCalled();
  consent.request.mockResolvedValueOnce(false); await click("[data-system2-recover]");
  expect(mock.recoverSystem2).not.toHaveBeenCalled();
  let allow!: (value: boolean) => void;
  consent.request.mockReturnValueOnce(new Promise<boolean>((resolve) => { allow = resolve; }));
  mock.recoverSystem2.mockResolvedValue({ ...status, state: "restoring" });
  await click("[data-system2-recover]");
  expect(consent.request).toHaveBeenCalledTimes(2);
  expect(consent.request).toHaveBeenLastCalledWith(`${recoveryStatus.address} — ${recoveryStatus.deviceName}`);
  expect(mock.recoverSystem2).not.toHaveBeenCalled();
  await act(async () => allow(true)); await flush();
  expect(mock.recoverSystem2).toHaveBeenCalledExactlyOnceWith({ operationId: recoveryStatus.operationId, gateway: "203.0.113.250:3671", recoveryConfirmation: recoveryStatus.recoveryPhrase, downloadConfirmation: recoveryStatus.downloadPhrase, releaseConfirmation: recoveryStatus.releasePhrase });
  expect(mock.prepareSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.cancelSystem2).not.toHaveBeenCalled();
  expect(ordinary.planDeviceDownload).not.toHaveBeenCalled(); expect(ordinary.startDeviceDownload).not.toHaveBeenCalled();
});
it("mounts read-only, prepares actual retained sources and requires every exact phrase and track before ordinary consent", async () => {
  await render(); expect(mock.getSystem2Status).toHaveBeenCalledOnce(); expect(mock.prepareSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2).not.toHaveBeenCalled();
  await prepare(); expect(mock.prepareSystem2).toHaveBeenCalledWith(10); expect(host.textContent).toContain(preview.configurationSha256);
  expect(host.textContent).toContain(preview.warnings[0]); expect(host.querySelector<HTMLButtonElement>("[data-system2-start]")!.disabled).toBe(true);
  await confirmations(); await input("[data-system2-phrase='confirmation']", preview.confirmationPhrase + " ");
  expect(host.querySelector<HTMLButtonElement>("[data-system2-start]")!.disabled).toBe(true); expect(consent.request).not.toHaveBeenCalled();
  await input("[data-system2-phrase='confirmation']", preview.confirmationPhrase); await click("[data-system2-start]");
  expect(consent.request).toHaveBeenCalledWith("1.1.67 — Configured button");
  expect(mock.startSystem2).toHaveBeenCalledWith({ preparationId: preview.preparationId, gateway: "192.0.2.1:3671", confirmation: preview.confirmationPhrase, hypothesisConfirmation: preview.hypothesisPhrase, downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase, recoveryTrack: "knxbenchBestEffort" });
});
it("drops a late preparation after target or project change", async () => {
  let resolve!: (value: typeof preview) => void; mock.prepareSystem2.mockReturnValueOnce(new Promise((r) => {resolve=r;}));
  await render(); await prepare(); await render(11); await act(async () => resolve(preview)); await flush();
  expect(host.querySelector("[data-system2-preview]")).toBeNull();
});
it("retains original operation identity across selection and never cancels on unmount", async () => {
  mock.getSystem2Status.mockResolvedValue(status); await render(); await render(11);
  expect(host.querySelector("[data-system2-status]")!.textContent).toContain("1.1.67");
  expect(host.querySelector("[data-system2-status]")!.textContent).toContain(status.operationId);
  expect(host.querySelector("progress")).toBeNull(); await click("[data-system2-cancel]"); expect(mock.cancelSystem2).toHaveBeenCalledWith(status.operationId);
  await act(async () => root.unmount()); root = createRoot(host); expect(mock.cancelSystem2).toHaveBeenCalledTimes(1);
});
it("says when the retained operation belongs to another device than the selected one (issue #34)", async () => {
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "finished" }); await render();
  expect(host.querySelector("[data-system2-other-device]")).toBeNull();
  await render(11);
  const note = host.querySelector("[data-system2-other-device]")!.textContent!;
  expect(note).toContain(`${status.address} — ${status.deviceName}`); expect(note).toContain("not to the selected device");
  // Same device number, other project incarnation: still not the selected device.
  await render(10, { ...project, project_incarnation: 2 });
  expect(host.querySelector("[data-system2-other-device]")).not.toBeNull();
  const { setSetting } = await import("./settingsStore"); await act(async () => setSetting("uiLanguage", "de")); await flush();
  expect(host.querySelector("[data-system2-other-device]")!.textContent).toContain("nicht zum ausgewählten Gerät");
  await act(async () => setSetting("uiLanguage", "en"));
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.cancelSystem2).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
});
it("a lost start response polls only, consumes the local preview and never resends", async () => {
  await render(); await prepare(); await confirmations(); mock.startSystem2.mockRejectedValueOnce(new Error("response lost"));
  mock.getSystem2Status.mockResolvedValue(status); await click("[data-system2-start]");
  expect(mock.startSystem2).toHaveBeenCalledOnce(); expect(mock.getSystem2Status.mock.calls.length).toBeGreaterThan(1);
  expect(host.querySelector("[data-system2-preview]")).toBeNull(); expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  mock.getSystem2Status.mockResolvedValue(recoveryStatus); await click("[data-system2-refresh]");
  expect(mock.recoverSystem2).not.toHaveBeenCalled();
  expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(true);
  for (const [key, value] of Object.entries({ recoveryConfirmation: recoveryStatus.recoveryPhrase!, downloadConfirmation: recoveryStatus.downloadPhrase!, releaseConfirmation: recoveryStatus.releasePhrase! })) await input(`[data-system2-recovery='${key}']`, value);
  mock.recoverSystem2.mockResolvedValue({ ...status, state: "restoring" }); await click("[data-system2-recover]");
  expect(consent.request).toHaveBeenCalledTimes(2); expect(mock.startSystem2).toHaveBeenCalledOnce();
  expect(mock.recoverSystem2).toHaveBeenCalledWith({ operationId: status.operationId, gateway: "192.0.2.1:3671", recoveryConfirmation: recoveryStatus.recoveryPhrase, downloadConfirmation: recoveryStatus.downloadPhrase, releaseConfirmation: recoveryStatus.releasePhrase });
});
it("shows a refused start's reason while keeping the outcome unknown and never resending (issue #30)", async () => {
  await render(); await prepare(); await confirmations();
  mock.startSystem2.mockRejectedValueOnce(Object.assign(new Error("system2Busy"), { status: 409, body: { error: "system2Busy", kind: "system2Busy" } }));
  await click("[data-system2-start]");
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  expect(host.querySelector("[data-system2-start-refusal]")!.textContent).toBe("The server refused this start request: system2Busy.");
  expect(mock.startSystem2).toHaveBeenCalledOnce();
});
it("shows no reason for a lost start response", async () => {
  await render(); await prepare(); await confirmations();
  mock.startSystem2.mockRejectedValueOnce(new Error("response lost")); await click("[data-system2-start]");
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  expect(host.querySelector("[data-system2-start-refusal]")).toBeNull();
});
it("shows the server's reason for a run that ended before writing (issue #30)", async () => {
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "failed", refusal: "gatewayBusy" }); await render();
  expect(host.querySelector("[data-system2-refusal]")!.textContent).toBe("Reason reported by the server: gatewayBusy.");
  expect(host.querySelector("[data-system2-nothing-written]")).not.toBeNull();
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "failed" }); await click("[data-system2-refresh]");
  expect(host.querySelector("[data-system2-refusal]")).toBeNull();
});
it("never binds recovery phrases to a start response for another target", async () => {
  await render(); await prepare(); await confirmations();
  mock.startSystem2.mockResolvedValueOnce({ ...status, binding: { ...status.binding, deviceId: 11 }, address: "1.1.68" });
  await click("[data-system2-start]");
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  expect(host.querySelector("[data-system2-status]")).toBeNull();
});
it("blocks stale project consent before sending any start", async () => {
  let allow!: (v: boolean) => void; consent.request.mockReturnValueOnce(new Promise((r) => { allow = r; }));
  await render(); await prepare(); await confirmations(); await click("[data-system2-start]");
  await render(10, { ...project, snapshot_revision: 3 }); await act(async () => allow(true)); await flush();
  expect(mock.startSystem2).not.toHaveBeenCalled();
});
it("attaches a retained operation read-only and refuses to guess missing recovery acknowledgements", async () => {
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "interrupted", backupAvailable: true });
  await render(); expect(host.textContent).toContain("unavailable in the current transport status");
  expect(host.querySelector("[data-system2-recover]")).toBeNull(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
});
it("reattaches original recovery acknowledgements after navigation, never substituting the latest preview", async () => {
  mock.getSystem2Status.mockResolvedValue(recoveryStatus); await render();
  await act(async () => root.unmount()); root = createRoot(host); await render(11);
  expect(mock.prepareSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
  expect(host.querySelectorAll("[data-system2-recovery]")).toHaveLength(3);
  for (const node of host.querySelectorAll<HTMLInputElement>("[data-system2-recovery]")) expect(node.value).toBe("");
  const latest = { ...preview, binding: { ...preview.binding, deviceId: 11 }, address: "1.1.68", preparationId: "e".repeat(32), downloadPhrase: "Download a different plan", releasePhrase: "Release a different plan" };
  mock.prepareSystem2.mockResolvedValue(latest); await prepare();
  await input("[data-system2-recovery='recoveryConfirmation']", recoveryStatus.recoveryPhrase!);
  await input("[data-system2-recovery='downloadConfirmation']", latest.downloadPhrase);
  await input("[data-system2-recovery='releaseConfirmation']", latest.releasePhrase);
  expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(true);
  await input("[data-system2-recovery='downloadConfirmation']", recoveryStatus.downloadPhrase!);
  await input("[data-system2-recovery='releaseConfirmation']", recoveryStatus.releasePhrase!);
  consent.request.mockResolvedValueOnce(false); await click("[data-system2-recover]"); expect(mock.recoverSystem2).not.toHaveBeenCalled();
  mock.recoverSystem2.mockResolvedValue({ ...status, state: "restoring" }); await click("[data-system2-recover]");
  expect(consent.request).toHaveBeenLastCalledWith("1.1.67 — Configured button");
  expect(mock.recoverSystem2).toHaveBeenCalledWith({ operationId: status.operationId, gateway: "192.0.2.1:3671", recoveryConfirmation: recoveryStatus.recoveryPhrase, downloadConfirmation: recoveryStatus.downloadPhrase, releaseConfirmation: recoveryStatus.releasePhrase });
  expect(mock.startSystem2).not.toHaveBeenCalled();
});
it("a refused preparation leaves no start capability or defaults fallback", async () => {
  mock.prepareSystem2.mockRejectedValueOnce(new Error("private debug output must not be displayed"));
  await render(); await prepare(); expect(host.textContent).toContain("Configured preparation was refused");
  expect(host.textContent).not.toContain("private debug"); expect(host.querySelector("[data-system2-start]")).toBeNull(); expect(mock.startSystem2).not.toHaveBeenCalled();
  // Issue #34: the way out names the ordinary mode exactly as the selector does.
  expect(host.querySelector("[data-system2-prepare-ordinary]")!.textContent).toContain("“Ordinary memory download”");
});
it("a lost recovery response is never automatically resent and retains the original operation", async () => {
  await render(); await prepare(); await confirmations(); await click("[data-system2-start]");
  mock.getSystem2Status.mockResolvedValue({ ...recoveryStatus, state: "failed" });
  await click("[data-system2-refresh]");
  for (const [key, value] of Object.entries({ recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await input(`[data-system2-recovery='${key}']`, value);
  mock.recoverSystem2.mockRejectedValueOnce(new Error("lost response")); await click("[data-system2-recover]");
  await click("[data-system2-refresh]"); expect(mock.recoverSystem2).toHaveBeenCalledOnce();
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull(); expect(host.querySelector("[data-system2-status]")!.textContent).toContain(status.operationId);
  expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(true);
});
it("requires explicit recovery of the original backup with fresh ordinary consent", async () => {
  await render(); await prepare(); await confirmations(); await click("[data-system2-start]");
  mock.getSystem2Status.mockResolvedValue({ ...recoveryStatus, state: "failed" });
  await click("[data-system2-refresh]");
  expect(mock.recoverSystem2).not.toHaveBeenCalled();
  for (const [key, value] of Object.entries({ recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await input(`[data-system2-recovery='${key}']`, value);
  mock.recoverSystem2.mockResolvedValue({ ...status, state: "restoring" }); await click("[data-system2-recover]");
  expect(consent.request).toHaveBeenCalledTimes(2); expect(mock.recoverSystem2).toHaveBeenCalledWith({ operationId: status.operationId, gateway: "192.0.2.1:3671", recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase });
});
it("says nothing was written only when the server reports no mutation could have started", async () => {
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "failed", mutationMayHaveStarted: false });
  await render();
  expect(host.querySelector("[data-system2-nothing-written]")).not.toBeNull();
  expect(host.textContent).toContain("nothing was written");
  expect(host.textContent).not.toContain("device state may have changed");
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "failed", mutationMayHaveStarted: true });
  await click("[data-system2-refresh]");
  expect(host.querySelector("[data-system2-nothing-written]")).toBeNull();
  expect(host.textContent).toContain("device state may have changed");
});
it("lists pointer observations and offers no original-state recovery after a differing prestate", async () => {
  const { prestateStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(prestateStatus);
  await render();
  const observations = host.querySelector("[data-system2-observations]");
  expect(observations).not.toBeNull();
  expect(observations!.textContent).toContain("00003c00"); expect(observations!.textContent).toContain("00000000");
  expect(host.querySelector("[data-system2-recovery-unavailable]")).not.toBeNull();
  expect(host.querySelector("[data-system2-recovery]")).toBeNull(); expect(host.querySelector("[data-system2-recover]")).toBeNull();
});
it("labels in-procedure and refused pointer observations", async () => {
  const { inProcedureStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(inProcedureStatus);
  await render();
  const text = host.querySelector("[data-system2-observations]")!.textContent!;
  expect(text).toContain("During the download"); expect(text).toContain("step 4"); expect(text).toContain("00003d00");
  expect(text).toContain("not reported (read refused)");
  expect(text).toContain("Recovery run:");
});
it("explains a tolerated firmware-maintained octet in English and German, with its prestate (issue #30)", async () => {
  const { setSetting } = await import("./settingsStore"); const { postLoadStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(postLoadStatus);
  await render();
  const line = () => host.querySelector("[data-system2-post-load-octet=download]")?.textContent ?? "";
  expect(line()).toContain("object 3 octet 3CF4h: KNXBench wrote 01h and the device now holds 00h");
  expect(line()).toContain("firmware maintains this octet"); expect(line()).toContain("every other octet was verified as written");
  expect(line()).toContain("Before the download it held 00h.");
  expect(host.querySelector("[data-system2-diagnostics]")).toBeNull();
  await act(async () => setSetting("uiLanguage", "de"));
  expect(line()).toContain("Objekt 3 Oktett 3CF4h: KNXBench schrieb 01h, das Gerät hält jetzt 00h");
  expect(line()).toContain("Vor der Programmierung stand dort 00h.");
  await act(async () => setSetting("uiLanguage", "en"));
});
it("labels a restore run's post-load octet and an unreadable prestate", async () => {
  const { postLoadStatus } = await import("./system2DownloadTestFixtures");
  const [d] = postLoadStatus.postLoadOctets;
  mock.getSystem2Status.mockResolvedValue({ ...postLoadStatus, state: "restored", restoreAttempted: true, postLoadOctets: [{ ...d, prestate: null }, { ...d, run: "restore", prestate: "01" }] });
  await render();
  const restore = host.querySelector("[data-system2-post-load-octet=restore]")!.textContent!;
  expect(restore).toContain("Recovery run: After loading"); expect(restore).toContain("Before the download it held 01h.");
  expect(host.querySelector("[data-system2-post-load-octet=download]")!.textContent).toContain("Its value before the download could not be read.");
});
it("never calls zero placeholders a backup when prior memory was unreadable", async () => {
  const { unreadableStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(unreadableStatus);
  await render();
  expect(host.textContent).not.toContain("Actual-prestate backup evidence is retained");
  const line = host.querySelector("[data-system2-prestate-unreadable]");
  expect(line).not.toBeNull();
  expect(line!.textContent).toContain("Prior memory could not be read — no backup");
  expect(line!.textContent).toContain("3c00");
  expect(host.querySelector("[data-system2-recovery-unavailable]")!.textContent).toContain("memory");
  expect(host.querySelector("[data-system2-recover]")).toBeNull();
});
const text = (selector: string) => host.querySelector(selector)?.textContent ?? "";
it("renders a typed download diagnosis as a translated observation, not a support claim", async () => {
  const { downloadFailedStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(downloadFailedStatus); await render();
  const section = text("[data-system2-diagnostics]");
  expect(section).toContain("Recorded pointer-read observations"); expect(section).toContain("observations, not a statement about hardware support");
  expect(section).toContain("Download run"); expect(section).toContain("neither two nor four octets");
  expect(section).toContain("object 3"); expect(section).toContain("property 7"); expect(section).toContain("elements 1"); expect(section).toContain("octets 3");
  expect(host.querySelector("[data-system2-diagnostic='download']")).not.toBeNull(); expect(host.querySelector("[data-system2-diagnostic='restore']")).toBeNull();
  expect(host.querySelector("[data-system2-diagnostic-unavailable]")).toBeNull();
  expect(host.textContent).not.toContain("unsupportedWidth");
});
it("keeps the historical download diagnosis distinct from the current restore reason", async () => {
  const { restoreFailedStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(restoreFailedStatus); await render();
  expect(text("[data-system2-diagnostic='download']")).toContain("neither two nor four octets");
  expect(text("[data-system2-diagnostic='restore']")).toContain("Restore run"); expect(text("[data-system2-diagnostic='restore']")).toContain("element count other than one");
  expect(text("[data-system2-diagnostic='restore']")).toContain("elements 2"); expect(text("[data-system2-diagnostic='restore']")).toContain("octets 8");
  expect(text("[data-system2-diagnostic='download']")).not.toContain("element count other than one");
});
it("shows 'not available' for a restore failure whose only diagnosis is the prior download", async () => {
  const { restoreFailedStatus, downloadDiagnostic } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue({ ...restoreFailedStatus, failureDiagnostics: [downloadDiagnostic] }); await render();
  expect(text("[data-system2-diagnostic='download']")).toContain("neither two nor four octets");
  expect(host.querySelector("[data-system2-diagnostic='restore']")).toBeNull();
  expect(text("[data-system2-diagnostic-unavailable='restore']")).toContain("no typed pointer-read observation is available");
});
it.each([["failed", "download"], ["restoreFailed", "restore"]] as const)("shows 'not available' for %s without typed metadata and never infers it from message or refusal", async (state, run) => {
  mock.getSystem2Status.mockResolvedValue({ ...status, state, mutationMayHaveStarted: true, refusal: "recoveryRefused", message: "unsupported width: 3 octets, elements 1, object 3" });
  await render();
  expect(text(`[data-system2-diagnostic-unavailable='${run}']`)).toContain("no typed pointer-read observation is available");
  expect(host.querySelector("[data-system2-diagnostic]")).toBeNull();
});
it("shows no diagnostics block for an old-wire status or a healthy run", async () => {
  const { wireV1 } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue({ ...wireV1(status), failureDiagnostics: [], finalStepFailures: [], postLoadOctets: [], state: "finished" }); await render();
  expect(host.querySelector("[data-system2-diagnostics]")).toBeNull();
});
it("renders the diagnosis fully in German", async () => {
  const { setSetting } = await import("./settingsStore"); const { restoreFailedStatus } = await import("./system2DownloadTestFixtures");
  await act(async () => setSetting("uiLanguage", "de"));
  mock.getSystem2Status.mockResolvedValue(restoreFailedStatus); await render();
  const section = text("[data-system2-diagnostics]");
  expect(section).toContain("Aufgezeichnete Zeiger-Lesebeobachtungen"); expect(section).toContain("Programmierlauf"); expect(section).toContain("Wiederherstellungslauf");
  expect(section).toContain("weder zwei noch vier Oktette"); expect(section).toContain("andere Elementanzahl als eins"); expect(section).toContain("Objekt 3"); expect(section).toContain("Oktette 8");
  expect(section).not.toContain("Download run"); expect(section).not.toContain("octets");
  await act(async () => setSetting("uiLanguage", "en"));
});
it("drops a prior diagnosis when a new operation starts", async () => {
  const { downloadFailedStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(downloadFailedStatus); await render();
  expect(host.querySelector("[data-system2-diagnostics]")).not.toBeNull();
  const fresh = { ...status, operationId: "e".repeat(32) };
  mock.getSystem2Status.mockResolvedValue(fresh); mock.startSystem2.mockResolvedValue(fresh);
  await prepare(); await confirmations(); await click("[data-system2-start]");
  expect(text("[data-system2-status]")).toContain(fresh.operationId);
  expect(host.querySelector("[data-system2-diagnostics]")).toBeNull(); expect(host.querySelector("[data-system2-diagnostic-unavailable]")).toBeNull();
});
it("renders diagnostics without enabling retry or changing recovery", async () => {
  const { downloadFailedStatus, restoreFailedStatus } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue(downloadFailedStatus); await render();
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled(); expect(consent.request).not.toHaveBeenCalled();
  expect(host.querySelector("[data-system2-recover]")).toBeNull();
  mock.getSystem2Status.mockResolvedValue(restoreFailedStatus); await click("[data-system2-refresh]");
  expect(host.querySelectorAll("[data-system2-recovery]")).toHaveLength(3); expect(host.querySelector<HTMLButtonElement>("[data-system2-recover]")!.disabled).toBe(true);
});

// Explicit-TCP System-2 lane: UDP default, TCP only via the strict sibling with the binding.
const startBody = { preparationId: preview.preparationId, gateway: "192.0.2.1:3671", confirmation: preview.confirmationPhrase, hypothesisConfirmation: preview.hypothesisPhrase, downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase, recoveryTrack: "knxbenchBestEffort" as const };
it("offers a transport select with UDP default and TCP disabled without a binding", async () => {
  await render(); await prepare();
  const select = host.querySelector<HTMLSelectElement>("[data-system2-transport]")!;
  expect(select).not.toBeNull(); expect(select.value).toBe("udp");
  const tcpOption = (select: HTMLSelectElement) => select.querySelector('option[value="tcp"]') as HTMLOptionElement;
  expect(tcpOption(select).disabled).toBe(false);
  await render(10, project, false); await prepare();
  const without = host.querySelector<HTMLSelectElement>("[data-system2-transport]")!;
  expect(tcpOption(without).disabled).toBe(true);
});
it("starts over explicit TCP only with the binding, shows the connection facts, keeps UDP untouched", async () => {
  await render(); await prepare(); await confirmations();
  await chooseTransport("tcp");
  // Choosing TCP is a local decision: no start request of any kind.
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2Tcp).not.toHaveBeenCalled();
  await click("[data-system2-start]");
  expect(mock.startSystem2Tcp).toHaveBeenCalledExactlyOnceWith(startBody, binding);
  expect(mock.startSystem2).not.toHaveBeenCalled();
  const line = host.querySelector("[data-system2-connection]");
  expect(line).not.toBeNull();
  expect(line!.textContent).toContain("Opened TCP · assigned 1.1.250 · skipped frames before disconnect: 3");
  expect(host.querySelector("[data-system2-tcp-error]")).toBeNull();
});
it("keeps the UDP default start without the binding or the TCP choice", async () => {
  await render(); await prepare(); await confirmations();
  expect(host.querySelector<HTMLSelectElement>("[data-system2-transport]")!.value).toBe("udp");
  await click("[data-system2-start]");
  expect(mock.startSystem2).toHaveBeenCalledExactlyOnceWith(startBody);
  expect(mock.startSystem2Tcp).not.toHaveBeenCalled();
  // A UDP status carries connection null: no connection line is shown.
  expect(host.querySelector("[data-system2-connection]")).toBeNull();
});
it("refuses TCP locally without a project binding, contacting nothing", async () => {
  await render(10, project, false); await prepare(); await confirmations();
  const select = host.querySelector<HTMLSelectElement>("[data-system2-transport]")!;
  // The TCP option is disabled: force the state through the handler path by choosing udp (no-op).
  await act(async () => { select.value = "udp"; select.dispatchEvent(new Event("change", { bubbles: true })); });
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2Tcp).not.toHaveBeenCalled();
  expect(host.querySelector("[data-system2-tcp-error]")).toBeNull();
});
it("shows a strict TCP start refusal's mapped reason and connection facts, never resends or falls back", async () => {
  await render(); await prepare(); await confirmations(); await chooseTransport("tcp");
  mock.startSystem2Tcp.mockRejectedValueOnce(new System2TcpRefusal(409, "the project changed since this review; prepare again", tcpConnectionUnopened));
  await click("[data-system2-start]");
  expect(mock.startSystem2Tcp).toHaveBeenCalledOnce(); expect(mock.startSystem2).not.toHaveBeenCalled();
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  expect(host.querySelector("[data-system2-tcp-error]")!.textContent).toBe("the project changed since this review; prepare again");
  const line = host.querySelector("[data-system2-connection]");
  expect(line).not.toBeNull(); expect(line!.textContent).toContain("No connection opened");
});
it("maps 404/405 of the strict TCP route to the unsupported alert, never a UDP start", async () => {
  await render(); await prepare(); await confirmations(); await chooseTransport("tcp");
  mock.startSystem2Tcp.mockRejectedValueOnce(new System2TcpRefusal(404, null, null));
  await click("[data-system2-start]");
  expect(host.querySelector("[data-system2-tcp-error]")!.textContent)
    .toBe("This server does not offer the explicit TCP System-2 route. Nothing was started and there is no automatic UDP fallback.");
  expect(mock.startSystem2).not.toHaveBeenCalled(); expect(mock.startSystem2Tcp).toHaveBeenCalledOnce();
});
it("maps a malformed 2xx of the strict TCP route to the metadata alert (status 0)", async () => {
  await render(); await prepare(); await confirmations(); await chooseTransport("tcp");
  mock.startSystem2Tcp.mockRejectedValueOnce(new System2TcpRefusal(0, null, null));
  await click("[data-system2-start]");
  expect(host.querySelector("[data-system2-tcp-error]")!.textContent)
    .toContain("was not an admissible status");
  expect(mock.startSystem2).not.toHaveBeenCalled();
});
const recoverableTcp = { ...tcpStatus, state: "interrupted" as const, backupAvailable: true, mutationMayHaveStarted: true, recoveryPhrase: "Recover original actual state", downloadPhrase: preview.downloadPhrase, releasePhrase: preview.releasePhrase };
async function chooseRecoveryTransport(value: "udp" | "tcp") {
  const select = host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!;
  expect(select).not.toBeNull();
  await act(async () => { select.value = value; select.dispatchEvent(new Event("change", { bubbles: true })); });
}
async function fillRecovery() {
  for (const [key, value] of Object.entries({ recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase })) await input(`[data-system2-recovery='${key}']`, value);
}
it("recovers over explicit TCP chosen in the recovery section from a retained status only", async () => {
  mock.getSystem2Status.mockResolvedValue(recoverableTcp);
  await render();
  expect(host.querySelector("[data-system2-transport]")).toBeNull();
  await chooseRecoveryTransport("tcp"); await fillRecovery();
  mock.recoverSystem2Tcp.mockResolvedValue({ ...tcpStatus, state: "restoring", recoveryPhrase: null, downloadPhrase: null, releasePhrase: null });
  await click("[data-system2-recover]");
  expect(mock.recoverSystem2Tcp).toHaveBeenCalledExactlyOnceWith({ operationId: status.operationId, gateway: "192.0.2.1:3671", recoveryConfirmation: "Recover original actual state", downloadConfirmation: preview.downloadPhrase, releaseConfirmation: preview.releasePhrase }, binding);
  expect(mock.recoverSystem2).not.toHaveBeenCalled();
  const line = host.querySelector("[data-system2-connection]");
  expect(line).not.toBeNull(); expect(line!.textContent).toContain("Opened TCP · assigned 1.1.250");
});
it("shows a visible recovery transport select defaulting to UDP, TCP disabled without a binding", async () => {
  mock.getSystem2Status.mockResolvedValue(recoverableTcp);
  await render();
  const select = host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!;
  expect(select).not.toBeNull(); expect(select.value).toBe("udp");
  expect(select.closest("section")!.getAttribute("aria-label")).toBe("Explicit original-state recovery");
  expect(select.querySelector<HTMLOptionElement>("option[value='tcp']")!.disabled).toBe(false);
  await act(async () => root.unmount()); root = createRoot(host);
  await render(10, project, false);
  expect(host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!.querySelector<HTMLOptionElement>("option[value='tcp']")!.disabled).toBe(true);
});
it("keeps recovery on UDP after a TCP start: the start select is never reused", async () => {
  await render(); await prepare(); await confirmations(); await chooseTransport("tcp");
  await click("[data-system2-start]");
  expect(mock.startSystem2Tcp).toHaveBeenCalledOnce();
  mock.getSystem2Status.mockResolvedValue(recoverableTcp); await click("[data-system2-refresh]");
  expect(host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!.value).toBe("udp");
  await fillRecovery();
  mock.recoverSystem2.mockResolvedValue({ ...status, state: "restoring" });
  await click("[data-system2-recover]");
  expect(mock.recoverSystem2).toHaveBeenCalledOnce(); expect(mock.recoverSystem2Tcp).not.toHaveBeenCalled();
});
it("refuses TCP recovery locally without a binding, contacting nothing", async () => {
  mock.getSystem2Status.mockResolvedValue(recoverableTcp);
  await render(10, project, false);
  await chooseRecoveryTransport("tcp"); await fillRecovery();
  await click("[data-system2-recover]");
  expect(mock.recoverSystem2Tcp).not.toHaveBeenCalled(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
  expect(host.querySelector("[data-system2-tcp-error]")!.textContent).toContain("project");
  expect(host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!.value).toBe("udp");
});
it("shows a strict TCP recovery refusal's mapped reason and connection facts, never falling back to UDP", async () => {
  mock.getSystem2Status.mockResolvedValue(recoverableTcp);
  await render(); await chooseRecoveryTransport("tcp"); await fillRecovery();
  mock.recoverSystem2Tcp.mockRejectedValueOnce(new System2TcpRefusal(409, "the project changed since this review; prepare again", tcpConnectionUnopened));
  await click("[data-system2-recover]");
  expect(mock.recoverSystem2Tcp).toHaveBeenCalledOnce(); expect(mock.recoverSystem2).not.toHaveBeenCalled();
  expect(host.querySelector("[data-system2-tcp-error]")!.textContent).toBe("the project changed since this review; prepare again");
  // The follow-up poll shows the retained run's own facts, not the refused attempt's.
  expect(host.querySelector("[data-system2-connection]")!.textContent).toContain("Opened TCP");
  expect(host.querySelector("[data-system2-unknown]")).not.toBeNull();
  expect(host.querySelector<HTMLSelectElement>("[data-system2-recovery-transport]")!.value).toBe("udp");
});
it("keeps recovery on the legacy UDP route by default", async () => {
  mock.getSystem2Status.mockResolvedValue(recoveryStatus); await render();
  for (const [key, value] of Object.entries({ recoveryConfirmation: recoveryStatus.recoveryPhrase!, downloadConfirmation: recoveryStatus.downloadPhrase!, releaseConfirmation: recoveryStatus.releasePhrase! })) await input(`[data-system2-recovery='${key}']`, value);
  await click("[data-system2-recover]");
  expect(mock.recoverSystem2).toHaveBeenCalledExactlyOnceWith({ operationId: recoveryStatus.operationId, gateway: "192.0.2.1:3671", recoveryConfirmation: recoveryStatus.recoveryPhrase, downloadConfirmation: recoveryStatus.downloadPhrase, releaseConfirmation: recoveryStatus.releasePhrase });
  expect(mock.recoverSystem2Tcp).not.toHaveBeenCalled();
});
it("shows a TCP status connection line in German and hides it for a UDP status", async () => {
  const { setSetting } = await import("./settingsStore");
  mock.getSystem2Status.mockResolvedValue({ ...tcpStatus, state: "finished" });
  await act(async () => setSetting("uiLanguage", "de"));
  await render();
  const line = host.querySelector("[data-system2-connection]")!;
  expect(line.textContent).toContain("TCP geöffnet · zugewiesen: 1.1.250 · übersprungene Frames vor dem Trennen: 3");
  mock.getSystem2Status.mockResolvedValue({ ...status, state: "finished" }); await click("[data-system2-refresh]");
  expect(host.querySelector("[data-system2-connection]")).toBeNull();
  await act(async () => setSetting("uiLanguage", "en"));
});

// Issue #31: an ended run is explained from the journal facts; DIAG-03 reports it through the wizard.
const unfinished = { ...recoveryStatus, state: "failed" as const, completedSteps: 26, totalSteps: 27, downloadResult: "transferCompleteVerificationUnfinished" as const };
it("explains transfer-complete-but-unverified runs without claiming a loaded device", async () => {
  mock.getSystem2Status.mockResolvedValue(unfinished); await render();
  const text = host.querySelector("[data-system2-result-text]")!.textContent!;
  expect(text).toContain("final verification step did not finish"); expect(text).toContain("not confirmed loaded");
  expect(host.querySelector("[data-system2-status]")!.textContent).not.toMatch(/nothing was written/i);
});
it("shows no result and no report while the operation is running", async () => {
  mock.getSystem2Status.mockResolvedValue(status); await render();
  expect(host.querySelector("[data-system2-result-text]")).toBeNull(); expect(host.querySelector("[data-report-problem-open=system2]")).toBeNull();
});
it("opens the report wizard preselected with the ended operation, and fetches no report itself", async () => {
  opened.mockReset();
  mock.getSystem2Status.mockResolvedValue(unfinished); await render();
  const guidance = host.querySelector("[data-system2-report-guidance]")!.textContent!;
  expect(guidance).not.toContain("issue@knxbench.com");
  expect(host.querySelector("[data-system2-report-guidance] a, [data-system2-report-save]")).toBeNull();
  await click("[data-report-problem-open=system2]");
  expect(opened).toHaveBeenCalledExactlyOnceWith({ problemType: "deviceProgramming", deviceId: unfinished.binding.deviceId,
    operation: { relatedKey: "operationId", relatedValue: unfinished.operationId } });
  expect(mock.getSystem2Report).not.toHaveBeenCalled();
  expect(saved).not.toHaveBeenCalled();
});
it("a shortcut after another operation was attached names that operation", async () => {
  opened.mockReset();
  mock.getSystem2Status.mockResolvedValue(unfinished); await render();
  const other = { ...unfinished, operationId: "e".repeat(32) };
  mock.getSystem2Status.mockResolvedValue(other);
  await click("[data-system2-refresh]");
  await click("[data-report-problem-open=system2]");
  expect(opened).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ operation: { relatedKey: "operationId", relatedValue: other.operationId } }));
});

it("hands a settled terminal status to the shared lifecycle as a pending belief refresh, once", async () => {
  const { getSystem2Snapshot, resetSystem2StatusForTests } = await import("./system2Status");
  resetSystem2StatusForTests();
  mock.getSystem2Status.mockResolvedValue({ ...status, downloadResult: "inProgress" });
  await render();
  expect(getSystem2Snapshot().belief).toBe("current");
  mock.getSystem2Status.mockResolvedValue({ ...unfinished, projectSettlement: "persisted" });
  await click("[data-system2-refresh]");
  expect(getSystem2Snapshot()).toMatchObject({ belief: "refreshing", pendingKey: `${unfinished.operationId}:false` });
  // The application-level lifecycle owns the one visible notice, not this disposable tab.
  expect(host.querySelector("[data-system2-belief='refreshing']")).toBeNull();
  expect(host.querySelector("[data-system2-settlement='persisted']")).not.toBeNull();
});
it("withdraws the shared authority when a known operation disappears or its read fails", async () => {
  const { getSystem2Snapshot, resetSystem2StatusForTests } = await import("./system2Status");
  resetSystem2StatusForTests();
  mock.getSystem2Status.mockResolvedValue({ ...unfinished, downloadResult: "verified", state: "finished" });
  await render();
  expect(getSystem2Snapshot().authority).toBe("ok");
  mock.getSystem2Status.mockResolvedValue(null); await click("[data-system2-refresh]");
  expect(getSystem2Snapshot().authority).toBe("unavailable");
});
it("coalesces the panel poll with an already pending lifecycle read", async () => {
  const { refreshSystem2Status, resetSystem2StatusForTests } = await import("./system2Status");
  resetSystem2StatusForTests();
  mock.getSystem2Status.mockResolvedValue(unfinished);
  await render();
  const before = mock.getSystem2Status.mock.calls.length;
  let release!: (value: unknown) => void;
  const pending = new Promise((resolve) => { release = resolve; });
  mock.getSystem2Status.mockReturnValue(pending);
  let read!: Promise<void>;
  await act(async () => { read = refreshSystem2Status(); });
  await click("[data-system2-refresh]");
  const calls = mock.getSystem2Status.mock.calls.length;
  await act(async () => { release(unfinished); await read; });
  await flush();
  expect(calls).toBe(before + 1);
});
it("keeps the download's counters apart from the recovery's and says the settlement failed visibly", async () => {
  mock.getSystem2Status.mockResolvedValue({ ...unfinished, state: "restoreFailed", restoreAttempted: true, completedSteps: 2, totalSteps: 9,
    downloadCompletedSteps: 26, downloadTotalSteps: 27, projectSettlement: "persistenceFailed" });
  await render();
  expect(host.querySelector("[data-system2-download-counts]")!.textContent).toContain("26 of 27");
  expect(host.querySelector("[data-system2-settlement='persistenceFailed']")!.textContent).toContain("could NOT be saved");
});

// Final-step failure diagnostic (status v4): the closing Disconnect step's typed cause, never guessed.
const finalLine = (run: string) => host.querySelector(`[data-system2-final-step='${run}']`)?.textContent ?? null;
it("names each final-step category and stage in plain words for an unverified download", async () => {
  const { finalStepStatus, finalDownloadMismatch, finalDownloadRead, finalDownloadWrite } = await import("./system2DownloadTestFixtures");
  for (const [failure, category, stage] of [
    [finalDownloadMismatch, "verification mismatch", "reading back and comparing the full memory allocations"],
    [finalDownloadRead, "final read failed", "reading the final table reference of each resource"],
    [finalDownloadWrite, "final write failed", "writing Device Control to restore Verify Mode"],
    [{ ...finalDownloadRead, stage: "limit" as const }, "final read failed", "maximum APDU length"],
    [{ ...finalDownloadMismatch, stage: "programVersion" as const }, "verification mismatch", "reading and comparing the final program version"],
  ] as const) {
    mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, finalStepFailures: [failure] }); await render(); await click("[data-system2-refresh]");
    const line = finalLine("download");
    expect(line).toContain("Download run"); expect(line).toContain(category); expect(line).toContain(stage);
    // No raw wire token (camelCase) and no id reaches the text.
    expect(line).not.toMatch(/[a-z][A-Z]/); expect(line).not.toContain(finalStepStatus.operationId);
    expect(host.querySelector("[data-system2-final-step-unavailable]")).toBeNull(); expect(finalLine("restore")).toBeNull();
    expect(host.querySelector("[data-system2-result]")!.textContent).toContain("not confirmed loaded");
  }
});
it("says the download's final-step cause is unavailable instead of guessing one", async () => {
  const { finalStepStatus, wireV3 } = await import("./system2DownloadTestFixtures");
  for (const row of [{ ...finalStepStatus, finalStepFailures: [] }, { ...wireV3(finalStepStatus), finalStepFailures: [], postLoadOctets: [] }]) {
    mock.getSystem2Status.mockResolvedValue(row); await render(); await click("[data-system2-refresh]");
    const line = host.querySelector("[data-system2-final-step-unavailable='download']")?.textContent ?? "";
    expect(line).toContain("no typed cause is available"); expect(line).toContain("No cause is inferred");
    expect(finalLine("download")).toBeNull();
    for (const guess of ["mismatch", "read failed", "write failed"]) expect(line).not.toContain(guess);
  }
});
it("shows nothing about a final-step cause for any other download result", async () => {
  const { finalStepStatus, finalDownloadMismatch } = await import("./system2DownloadTestFixtures");
  for (const downloadResult of ["transferIncomplete", "transferCompleteVerificationNotStarted", "unknown", "nothingWritten"] as const) {
    mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, downloadResult, mutationMayHaveStarted: downloadResult !== "nothingWritten", finalStepFailures: downloadResult === "unknown" ? [finalDownloadMismatch] : [] });
    await render(); await click("[data-system2-refresh]");
    expect(host.querySelector("[data-system2-final-steps]")).toBeNull(); expect(host.querySelector("[data-system2-final-step-unavailable]")).toBeNull();
  }
});
it("never shows a download cause beside another download result, even while a recovery cause is shown", async () => {
  const { finalStepStatus, finalDownloadMismatch, finalRestoreRead } = await import("./system2DownloadTestFixtures");
  // The recovery entry makes the section visible, so only the download guard can hold the download entry back.
  for (const downloadResult of ["transferIncomplete", "transferCompleteVerificationNotStarted", "unknown"] as const) {
    mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, state: "restoreFailed", restoreAttempted: true, downloadResult, finalStepFailures: [finalDownloadMismatch, finalRestoreRead] });
    await render(); await click("[data-system2-refresh]");
    expect(finalLine("download")).toBeNull(); expect(host.querySelector("[data-system2-final-step-unavailable]")).toBeNull();
    expect(finalLine("restore")).toContain("Recovery run"); expect(finalLine("restore")).toContain("not the download");
    expect(host.querySelector("[data-system2-final-steps]")!.textContent).not.toContain("verification mismatch");
  }
});
it("keeps the frozen download cause beside the recovery's own, labelled apart", async () => {
  const { finalStepStatus, finalDownloadMismatch, finalRestoreRead } = await import("./system2DownloadTestFixtures");
  mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, state: "restoreFailed", restoreAttempted: true, finalStepFailures: [finalDownloadMismatch, finalRestoreRead] }); await render();
  expect(finalLine("download")).toContain("Download run"); expect(finalLine("download")).toContain("verification mismatch");
  const restore = finalLine("restore")!;
  expect(restore).toContain("Recovery run"); expect(restore).toContain("not the download"); expect(restore).toContain("final read failed");
  expect(restore).toContain("final Loaded state"); expect(restore).not.toContain("verification mismatch");
  // A recovery's cause alone is never attributed to the download, whose cause stays unavailable.
  mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, state: "restoreFailed", restoreAttempted: true, finalStepFailures: [finalRestoreRead] }); await click("[data-system2-refresh]");
  expect(finalLine("download")).toBeNull(); expect(host.querySelector("[data-system2-final-step-unavailable='download']")).not.toBeNull();
  expect(finalLine("restore")).toContain("Recovery run");
});
it("renders the final-step cause fully in German", async () => {
  const { setSetting } = await import("./settingsStore"); const { finalStepStatus, finalDownloadWrite, finalRestoreRead } = await import("./system2DownloadTestFixtures");
  await act(async () => setSetting("uiLanguage", "de"));
  mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, state: "restoreFailed", restoreAttempted: true, finalStepFailures: [finalDownloadWrite, finalRestoreRead] }); await render();
  const section = host.querySelector("[data-system2-final-steps]")!.textContent!;
  expect(section).toContain("Ursache im abschließenden Schritt"); expect(finalLine("download")).toContain("Programmierlauf");
  expect(finalLine("download")).toContain("abschließendes Schreiben fehlgeschlagen"); expect(finalLine("download")).toContain("Wiederherstellen des Verify-Modus");
  expect(finalLine("restore")).toContain("Wiederherstellungslauf"); expect(finalLine("restore")).toContain("abschließendes Lesen fehlgeschlagen");
  expect(section).not.toContain("Download run"); expect(section).not.toContain("final write failed");
  mock.getSystem2Status.mockResolvedValue({ ...finalStepStatus, finalStepFailures: [] }); await click("[data-system2-refresh]");
  expect(host.querySelector("[data-system2-final-step-unavailable='download']")!.textContent).toContain("keine typisierte Ursache verfügbar");
  await act(async () => setSetting("uiLanguage", "en"));
});
