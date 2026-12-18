/** Batch review: reasons, deselection, acknowledgements, batch consent, start and polling. */
// @vitest-environment happy-dom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ProjectTree } from "./bindings/ProjectTree";
import type * as Api from "./api";

const locale = vi.hoisted(() => ({ value: "en" as "en" | "de" }));
vi.mock("./i18n", async (importOriginal) => {
  const original = await importOriginal<typeof import("./i18n")>();
  const translators = { en: original.translateFor.bind(null, "en"), de: original.translateFor.bind(null, "de") };
  return { ...original, useTranslate: () => translators[locale.value] };
});
const consentMock = vi.hoisted(() => ({ requestBatch: vi.fn(), request: vi.fn() }));
vi.mock("./useProgrammingConsent", () => ({
  useProgrammingConsent: () => ({ request: consentMock.request, requestBatch: consentMock.requestBatch, dialog: null }),
}));
const apiMock = vi.hoisted(() => ({
  planDeviceDownloadBatch: vi.fn(),
  startDeviceDownloadBatch: vi.fn(),
  pollDeviceDownloadBatch: vi.fn(),
  stopDeviceDownloadBatch: vi.fn(),
  currentProject: vi.fn(),
  errorStatus: (error: unknown) => (error as { status?: number }).status,
  errorMessage: (error: unknown) => (error as Error).message,
}));
vi.mock("./api", () => apiMock);
const tcpApiMock = vi.hoisted(() => ({ startDeviceDownloadBatchTcp: vi.fn() }));
vi.mock("./deviceDownloadTcpApi", async (importOriginal) => {
  const original = await importOriginal<typeof import("./deviceDownloadTcpApi")>();
  return { ...original, startDeviceDownloadBatchTcp: tcpApiMock.startDeviceDownloadBatchTcp };
});

import DeviceDownloadBatch from "./DeviceDownloadBatch";
import { DeviceDownloadTcpRefusal, type DeviceDownloadBinding } from "./deviceDownloadTcpApi";
import { messages as en } from "./messages/en";
import { messages as de } from "./messages/de";

const PROJECT = { snapshot_revision: 1, server_incarnation: "batch-test", project_incarnation: 1 } as unknown as ProjectTree;

const REVIEW: Api.DeviceDownloadBatchReview = {
  batchId: 40,
  devices: [
    { deviceId: 1, address: null, name: "Loose actuator", status: "notInBatch", reason: { code: "noAddress" } },
    { deviceId: 2, address: "1.1.4", name: "Address pending", status: "notInBatch", reason: { code: "addressPending" } },
    { deviceId: 3, address: "1.1.8", name: "Dimmer", status: "inBatch", planId: 41, programId: "M-0001_A-1", scope: "complete",
      steps: 12, dataOctets: 40, support: "verified", inferences: [], warnings: [],
      confirmationPhrase: "I confirm download to 1.1.8", untestedAcknowledgement: null },
    { deviceId: 4, address: "1.1.9", name: "Blind", status: "inBatch", planId: 42, programId: "M-0001_A-2", scope: "parameters",
      steps: 8, dataOctets: 4, support: "untested", inferences: [], warnings: [],
      confirmationPhrase: "I confirm download to 1.1.9", untestedAcknowledgement: "I accept an untested download to 1.1.9" },
    { deviceId: 5, address: "1.1.10", name: "Old program", status: "notInBatch",
      reason: { code: "unsupported", category: "modules", detail: "parameter in a module instance" } },
  ],
};

const notFound = Object.assign(new Error("no batch download yet"), { status: 404 });
const BINDING: DeviceDownloadBinding = { serverIncarnation: "batch-test", projectIncarnation: 1, revision: 1 };

let host: HTMLDivElement; let root: Root;
beforeEach(() => {
  locale.value = "en";
  vi.useFakeTimers({ shouldAdvanceTime: true });
  apiMock.pollDeviceDownloadBatch.mockRejectedValue(notFound);
  apiMock.planDeviceDownloadBatch.mockResolvedValue(REVIEW);
  consentMock.requestBatch.mockResolvedValue(true);
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(async () => {
  await act(async () => root.unmount()); host.remove();
  vi.useRealTimers(); vi.clearAllMocks();
});

async function render(props: Partial<Parameters<typeof DeviceDownloadBatch>[0]> = {}) {
  await act(async () => root.render(<DeviceDownloadBatch project={PROJECT} gateway="192.0.2.10:3671" disabled={false}
    openRequest={null} binding={BINDING} {...props} />));
}
const q = <T extends Element = HTMLElement>(selector: string) => host.querySelector<T>(selector);
const startButton = () => q<HTMLButtonElement>("[data-batch-start]")!;
async function openReview() {
  await act(async () => q<HTMLButtonElement>("[data-batch-open]")!.click());
}
async function type(input: HTMLInputElement, value: string) {
  await act(async () => {
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    setter.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

it("plans nothing until asked, then lists every pending device with its reason", async () => {
  await render();
  expect(apiMock.planDeviceDownloadBatch).not.toHaveBeenCalled();
  expect(q("[data-batch-open]")!.textContent).toBe(en["deviceDownload.batch.open"]);
  await openReview();
  expect(apiMock.planDeviceDownloadBatch).toHaveBeenCalledTimes(1);
  const rows = [...host.querySelectorAll<HTMLElement>("[data-batch-review] [data-batch-device]")];
  expect(rows.map((row) => row.dataset.batchStatus)).toEqual(["notInBatch", "notInBatch", "inBatch", "inBatch", "notInBatch"]);
  expect(rows[0].textContent).toContain(en["deviceDownload.batch.reason.noAddress"]);
  expect(rows[1].textContent).toContain(en["deviceDownload.batch.reason.addressPending"]);
  expect(rows[4].textContent).toContain("not supported: parameter in a module instance");
  expect(rows[0].querySelector("input[type=checkbox]")).toBeNull();
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
});

it("keeps start disabled until every selected untested device is acknowledged, or deselected", async () => {
  await render();
  await openReview();
  expect(startButton().disabled).toBe(true);
  expect(q("[data-batch-blocked]")!.textContent).toBe(en["deviceDownload.batch.blocked.acknowledgement"]);
  const ack = q<HTMLInputElement>("[data-batch-device='1.1.9'] [data-batch-ack]")!;
  await type(ack, "I accept an untested download to 1.1.8");
  expect(startButton().disabled).toBe(true);
  await type(ack, "I accept an untested download to 1.1.9");
  expect(startButton().disabled).toBe(false);
  expect(startButton().textContent).toBe(en["deviceDownload.batch.start.other"].replace("{count}", "2"));
  // Deselecting the untested device also unblocks, and hides its prompt.
  await type(ack, "");
  await act(async () => q<HTMLInputElement>("[data-batch-device='1.1.9'] input[type=checkbox]")!.click());
  expect(q("[data-batch-device='1.1.9'] [data-batch-ack]")).toBeNull();
  expect(startButton().disabled).toBe(false);
  expect(startButton().textContent).toBe(en["deviceDownload.batch.start.one"].replace("{count}", "1"));
  // Deselecting every device blocks again.
  await act(async () => q<HTMLInputElement>("[data-batch-device='1.1.8'] input[type=checkbox]")!.click());
  expect(startButton().disabled).toBe(true);
  expect(q("[data-batch-blocked]")!.textContent).toBe(en["deviceDownload.batch.blocked.none"]);
});

it("needs a gateway", async () => {
  await render({ gateway: " " });
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  expect(startButton().disabled).toBe(true);
  expect(q("[data-batch-blocked]")!.textContent).toBe(en["deviceDownload.batch.blocked.gateway"]);
});

it("asks the batch question with the selected devices and sends nothing on a no", async () => {
  consentMock.requestBatch.mockResolvedValue(false);
  await render();
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  await act(async () => startButton().click());
  expect(consentMock.requestBatch).toHaveBeenCalledWith(["1.1.8 — Dimmer", "1.1.9 — Blind"]);
  expect(consentMock.request).not.toHaveBeenCalled();
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
});

it("starts exactly the selected devices with their phrases and polls a result per device", async () => {
  const onBusyChange = vi.fn();
  const onProjectChanged = vi.fn();
  apiMock.startDeviceDownloadBatch.mockResolvedValue({ batchId: 40 });
  const running: Api.DeviceDownloadBatchStatus = { batchId: 40, state: "running", transport: "udp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "running", downloadId: 41 },
    { deviceId: 4, address: "1.1.9", name: "Blind", state: "waiting", downloadId: 42 },
    { deviceId: 2, address: "1.1.4", name: "Address pending", state: "notInBatch", reason: { code: "addressPending" } },
  ] };
  const ended: Api.DeviceDownloadBatchStatus = { ...running, state: "ended", devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "unconfirmed", downloadId: 41, doubt: "restartUnconfirmed",
      written: "yes", restart: "unconfirmed", restartNote: null },
    { deviceId: 4, address: "1.1.9", name: "Blind", state: "notStarted", downloadId: 42, reason: "earlierDevice" },
    running.devices[2],
  ] };
  apiMock.currentProject.mockResolvedValue(PROJECT);
  await render({ onBusyChange, onProjectChanged });
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  apiMock.pollDeviceDownloadBatch.mockResolvedValueOnce(running).mockResolvedValue(ended);
  await act(async () => startButton().click());
  expect(apiMock.startDeviceDownloadBatch).toHaveBeenCalledWith(40, "192.0.2.10:3671", [
    { address: "1.1.8", confirmation: "I confirm download to 1.1.8" },
    { address: "1.1.9", confirmation: "I confirm download to 1.1.9", acceptUntested: "I accept an untested download to 1.1.9" },
  ]);
  expect(q("[data-batch-run]")!.dataset.batchRun).toBe("running");
  expect(q("[data-batch-run] [role=status]")!.textContent)
    .toContain(en["deviceDownload.batch.running"].replace("{position}", "1").replace("{total}", "2"));
  expect(onBusyChange).toHaveBeenLastCalledWith(true);
  await act(async () => { await vi.advanceTimersByTimeAsync(600); });
  expect(q("[data-batch-run]")!.dataset.batchRun).toBe("ended");
  const states = [...host.querySelectorAll<HTMLElement>("[data-batch-run] [data-batch-device]")];
  expect(states.map((row) => row.dataset.batchState)).toEqual(["unconfirmed", "notStarted", "notInBatch"]);
  expect(states[0].textContent).toContain(en["deviceDownload.batch.state.restartUnconfirmed"]);
  expect(states[1].textContent).toContain(en["deviceDownload.batch.notStarted.earlierDevice"]);
  expect(onProjectChanged).toHaveBeenCalledWith(PROJECT);
  expect(onBusyChange).toHaveBeenLastCalledWith(false);
});

it("stop after this device asks the server once", async () => {
  const running: Api.DeviceDownloadBatchStatus = { batchId: 40, state: "running", transport: "udp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "running", downloadId: 41 },
  ] };
  apiMock.pollDeviceDownloadBatch.mockResolvedValueOnce(running).mockResolvedValue({ ...running, stopRequested: true });
  apiMock.stopDeviceDownloadBatch.mockResolvedValue({ stop: "afterThisDevice" });
  await render();
  const stop = q<HTMLButtonElement>("[data-batch-stop]")!;
  expect(stop.textContent).toBe(en["deviceDownload.batch.stop"]);
  await act(async () => stop.click());
  expect(apiMock.stopDeviceDownloadBatch).toHaveBeenCalledWith(40);
  expect(q<HTMLButtonElement>("[data-batch-stop]")!.disabled).toBe(true);
  expect(q("[data-batch-run] [role=status]")!.textContent).toContain(en["deviceDownload.batch.stopRequested"]);
});

it("a pending-block request waits while another download is busy, then opens the review once", async () => {
  const onOpenHandled = vi.fn();
  await render({ openRequest: 3, onOpenHandled, disabled: true });
  expect(onOpenHandled).not.toHaveBeenCalled();
  expect(apiMock.planDeviceDownloadBatch).not.toHaveBeenCalled();
  await render({ openRequest: 3, onOpenHandled });
  expect(onOpenHandled).toHaveBeenCalledWith(3);
  expect(apiMock.planDeviceDownloadBatch).toHaveBeenCalledTimes(1);
  // The effect re-runs when `disabled` flips; the same nonce is not replayed.
  await render({ openRequest: 3, onOpenHandled, disabled: true });
  await render({ openRequest: 3, onOpenHandled });
  expect(apiMock.planDeviceDownloadBatch).toHaveBeenCalledTimes(1);
  expect(onOpenHandled).toHaveBeenCalledTimes(1);
});

it("speaks German", async () => {
  locale.value = "de";
  await render();
  expect(q("[data-batch-open]")!.textContent).toBe(de["deviceDownload.batch.open"]);
  await openReview();
  expect(host.textContent).toContain(de["deviceDownload.batch.reason.addressPending"]);
  expect(startButton().textContent).toBe(de["deviceDownload.batch.start.other"].replace("{count}", "2"));
});

it("keeps the review through a reload of the same project state and drops it on an edit", async () => {
  await render();
  await openReview();
  expect(q("[data-batch-review]")).not.toBeNull();
  await render({ project: { ...PROJECT } as ProjectTree });
  expect(q("[data-batch-review]")).not.toBeNull();
  await render({ project: { ...PROJECT, snapshot_revision: 2 } as unknown as ProjectTree });
  expect(q("[data-batch-review]")).toBeNull();
});

it("starts exactly the selected devices: a deselected one is neither asked about nor sent", async () => {
  apiMock.startDeviceDownloadBatch.mockResolvedValue({ batchId: 40 });
  await render();
  await openReview();
  await act(async () => q<HTMLInputElement>("[data-batch-device='1.1.9'] input[type=checkbox]")!.click());
  await act(async () => startButton().click());
  expect(consentMock.requestBatch).toHaveBeenCalledWith(["1.1.8 — Dimmer"]);
  expect(apiMock.startDeviceDownloadBatch).toHaveBeenCalledWith(40, "192.0.2.10:3671", [
    { address: "1.1.8", confirmation: "I confirm download to 1.1.8" },
  ]);
});

it("a review dropped while the confirmation is open cannot start, whatever the answer", async () => {
  let answer: (yes: boolean) => void = () => {};
  consentMock.requestBatch.mockImplementation(() => new Promise<boolean>((resolve) => { answer = resolve; }));
  await render();
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  await act(async () => startButton().click());
  expect(consentMock.requestBatch).toHaveBeenCalledTimes(1);
  // A project edit drops the review while the question is open.
  await render({ project: { ...PROJECT, snapshot_revision: 2 } as unknown as ProjectTree });
  await act(async () => answer(true));
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
});

it("a review replaced on the server is dropped with a sentence, not offered again", async () => {
  apiMock.startDeviceDownloadBatch.mockRejectedValue(Object.assign(new Error("that batch is no longer the one shown"),
    { status: 409, body: { kind: "downloadPlanStale" } }));
  await render();
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  await act(async () => startButton().click());
  expect(q("[data-batch-review]")).toBeNull();
  expect(q("[data-batch-error]")!.textContent).toBe(en["deviceDownload.batch.reviewReplaced"]);
  expect(q("[data-batch-open]")).not.toBeNull();
});

it("shows each device's size, warnings and assumptions before the confirmation", async () => {
  apiMock.planDeviceDownloadBatch.mockResolvedValue({ ...REVIEW, devices: REVIEW.devices.map((row) => row.address === "1.1.8"
    ? { ...row, warnings: ["memory block 0x4000 is written without read-back"], inferences: ["load procedure assumed from mask 0701"] } : row) });
  await render();
  await openReview();
  const row = q("[data-batch-device='1.1.8']")!;
  expect(row.textContent).toContain("12 steps");
  expect(row.textContent).toContain("40 octets");
  const notes = row.querySelector("[data-batch-notes]")!;
  expect(notes.querySelector("summary")!.textContent).toBe("2 warnings and assumptions");
  expect(notes.textContent).toContain("memory block 0x4000 is written without read-back");
  expect(notes.textContent).toContain("load procedure assumed from mask 0701");
  expect(q("[data-batch-device='1.1.9'] [data-batch-notes]")).toBeNull();
});

it("a failed row says what was written and where the backup is, in both languages", async () => {
  const ended: Api.DeviceDownloadBatchStatus = { batchId: 40, state: "ended", transport: "udp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "failed", downloadId: 41, written: "partially", stoppedInStep: 7,
      error: "write to 0x4000 not confirmed", hint: "check the line", kind: null, backupFile: "backups/1.1.8.json" },
    { deviceId: 5, address: "1.1.10", name: "Blind", state: "done", downloadId: 43, written: "yes", restart: "notInPlan" },
    { deviceId: 6, address: "1.1.11", name: "Switch", state: "unconfirmed", downloadId: 44, doubt: "identityMismatch",
      written: "yes", restart: "acknowledged", restartNote: null },
  ] };
  apiMock.pollDeviceDownloadBatch.mockResolvedValue(ended);
  await render();
  const failed = q("[data-batch-run] [data-batch-device='1.1.8']")!;
  expect(failed.textContent).toContain("write to 0x4000 not confirmed");
  expect(failed.textContent).toContain(en["deviceDownload.batch.written.partially"]);
  expect(failed.textContent).toContain("check the line");
  expect(failed.textContent).toContain(en["deviceDownload.backupKept"].replace("{file}", "backups/1.1.8.json"));
  expect(q("[data-batch-run] [data-batch-device='1.1.10']")!.textContent).toContain(en["deviceDownload.batch.state.doneNoRestart"]);
  const doubtful = q("[data-batch-run] [data-batch-device='1.1.11']")!.textContent!;
  expect(doubtful).toContain(en["deviceDownload.batch.doubt.identityMismatch"]);
  expect(doubtful).not.toContain("identityMismatch");
  locale.value = "de";
  await render({ project: { ...PROJECT } as ProjectTree });
  const german = q("[data-batch-run] [data-batch-device='1.1.8']")!.textContent!;
  expect(german).toContain(de["deviceDownload.batch.written.partially"]);
  expect(german).toContain(de["deviceDownload.backupKept"].replace("{file}", "backups/1.1.8.json"));
});

it("a batch replaced elsewhere does not leave the panel running forever", async () => {
  const running: Api.DeviceDownloadBatchStatus = { batchId: 40, state: "running", transport: "udp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "running", downloadId: 41 },
  ] };
  const onBusyChange = vi.fn();
  const onProjectChanged = vi.fn();
  apiMock.currentProject.mockResolvedValue(PROJECT);
  apiMock.pollDeviceDownloadBatch.mockResolvedValueOnce(running).mockRejectedValue(notFound);
  await render({ onBusyChange, onProjectChanged });
  expect(q("[data-batch-run]")!.dataset.batchRun).toBe("running");
  await act(async () => { await vi.advanceTimersByTimeAsync(600); });
  expect(q("[data-batch-run]")).toBeNull();
  expect(onBusyChange).toHaveBeenLastCalledWith(false);
  // Our batch ended before it was replaced and may have written: reload once.
  expect(onProjectChanged).toHaveBeenCalledTimes(1);
});

it("links the reason start is disabled to the start button", async () => {
  await render();
  await openReview();
  expect(startButton().getAttribute("aria-describedby")).toBe("device-download-batch-blocked");
  expect(document.getElementById("device-download-batch-blocked")!.textContent).toBe(en["deviceDownload.batch.blocked.acknowledgement"]);
});

it("a gateway kind does not hide a partial write, and a stopped row names its backup", async () => {
  apiMock.pollDeviceDownloadBatch.mockResolvedValue({ batchId: 40, state: "ended", transport: "udp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "failed", downloadId: 41, written: "partially", stoppedInStep: 4,
      error: "the gateway closed the connection.", hint: null, kind: "gatewayTimeout", backupFile: null },
    { deviceId: 4, address: "1.1.9", name: "Blind", state: "stopped", downloadId: 42, backupFile: "backups/1.1.9.json" },
  ] } satisfies Api.DeviceDownloadBatchStatus);
  await render();
  const failed = q("[data-batch-run] [data-batch-device='1.1.8']")!.textContent!;
  expect(failed).not.toContain(en["deviceDownload.batch.state.gatewayFailed"]);
  expect(failed).toContain("Failed: the gateway closed the connection. " + en["deviceDownload.batch.written.partially"]);
  expect(q("[data-batch-run] [data-batch-device='1.1.9']")!.textContent)
    .toContain(en["deviceDownload.backupKept"].replace("{file}", "backups/1.1.9.json"));
});

it("offers UDP by default and choosing TCP contacts nothing, then starts on the strict route only", async () => {
  apiMock.pollDeviceDownloadBatch.mockRejectedValue(notFound);
  tcpApiMock.startDeviceDownloadBatchTcp.mockResolvedValue({ batchId: 40 });
  const running: Api.DeviceDownloadBatchStatus = { batchId: 40, state: "running", transport: "tcp", stopRequested: false, devices: [
    { deviceId: 3, address: "1.1.8", name: "Dimmer", state: "running", downloadId: 41,
      connection: { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "15.15.255", skippedFramesBeforeDisconnect: 3 } },
  ] };
  await render();
  // No select and no status before the review opens; opening the review is the only request so far.
  expect(q("[data-batch-transport]")).toBeNull();
  expect(q("[data-batch-run]")).toBeNull();
  await openReview();
  expect(apiMock.planDeviceDownloadBatch).toHaveBeenCalledTimes(1);
  const select = q<HTMLSelectElement>("[data-batch-transport]")!;
  expect(select.value).toBe("udp");
  await act(async () => {
    select.value = "tcp"; select.dispatchEvent(new Event("change", { bubbles: true }));
  });
  // Choosing TCP is a local decision: still no download request of any kind.
  expect(apiMock.planDeviceDownloadBatch).toHaveBeenCalledTimes(1);
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
  expect(tcpApiMock.startDeviceDownloadBatchTcp).not.toHaveBeenCalled();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  apiMock.pollDeviceDownloadBatch.mockResolvedValue(running);
  await act(async () => startButton().click());
  expect(tcpApiMock.startDeviceDownloadBatchTcp).toHaveBeenCalledWith({ batchId: 40, gateway: "192.0.2.10:3671",
    devices: [
      { address: "1.1.8", confirmation: "I confirm download to 1.1.8" },
      { address: "1.1.9", confirmation: "I confirm download to 1.1.9", acceptUntested: "I accept an untested download to 1.1.9" },
    ], binding: BINDING });
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
  // A successful start leaves the review and shows the TCP batch's transport.
  expect(q("[data-batch-review]")).toBeNull();
  expect(q("[data-batch-run]")!.dataset.batchTransport).toBe("tcp");
  const facts = q("[data-batch-run] [data-batch-device='1.1.8'] [data-batch-connection]")!.textContent!;
  expect(facts).toContain(en["deviceDownload.actualConnection"]
    .replace("{transport}", "TCP").replace("{address}", "15.15.255").replace("{skipped}", "3"));
  locale.value = "de";
  await render();
  expect(q("[data-batch-run] [data-batch-device='1.1.8'] [data-batch-connection]")!.textContent)
    .toContain(de["deviceDownload.actualConnection"]
      .replace("{transport}", "TCP").replace("{address}", "15.15.255").replace("{skipped}", "3"));
  locale.value = "en";
});

it("renders unavailable and invalid connection samples distinctly, and hides absent ones", async () => {
  const facts = (state: Api.DeviceDownloadBatchDeviceState["state"], extra: Partial<Api.DeviceDownloadBatchStatusRow>) =>
    ({ deviceId: 3, address: "1.1.8", name: "Dimmer", state, downloadId: 41, ...extra }) as Api.DeviceDownloadBatchStatusRow;
  apiMock.pollDeviceDownloadBatch.mockResolvedValue({ batchId: 40, state: "running", transport: "tcp", stopRequested: false, devices: [
    facts("running", { connection: { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null } }),
    facts("waiting", { connection: { requestedTransport: "tcp", actualTransport: "tcp" } }),
    facts("waiting", {}),
  ].map((row, index) => ({ ...row, deviceId: 3 + index, address: `1.1.${8 + index}` })) });
  await render();
  expect(q("[data-batch-device='1.1.8'] [data-batch-connection]")!.textContent).toBe(en["deviceDownload.connectionUnavailable"]);
  expect(q("[data-batch-device='1.1.9'] [data-batch-connection]")!.textContent).toBe(en["deviceDownload.connectionInvalid"]);
  expect(q("[data-batch-device='1.1.10'] [data-batch-connection]")).toBeNull();
});

it("TCP without a project binding is refused locally with zero requests and keeps the review", async () => {
  await render({ binding: undefined });
  await openReview();
  expect(q<HTMLSelectElement>("[data-batch-transport] option[value=tcp]")!.disabled).toBe(true);
  const select = q<HTMLSelectElement>("[data-batch-transport]")!;
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  await act(async () => { select.value = "tcp"; select.dispatchEvent(new Event("change", { bubbles: true })); });
  // Blocked before any question and before any request.
  expect(consentMock.requestBatch).not.toHaveBeenCalled();
  expect(startButton().disabled).toBe(true);
  expect(q("[data-batch-blocked]")!.textContent).toBe(en["deviceDownload.batch.blocked.tcpNeedsProject"]);
  await act(async () => startButton().click());
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
  expect(tcpApiMock.startDeviceDownloadBatchTcp).not.toHaveBeenCalled();
  expect(q("[data-batch-review]")).not.toBeNull();
  // Switching back to UDP unblocks.
  await act(async () => { select.value = "udp"; select.dispatchEvent(new Event("change", { bubbles: true })); });
  expect(startButton().disabled).toBe(false);
});

it("a refused TCP start maps 404/405, metadata refusals and other failures, keeps the review, and never falls back to UDP", async () => {
  tcpApiMock.startDeviceDownloadBatchTcp.mockRejectedValue(new DeviceDownloadTcpRefusal(404, null, null));
  await render();
  await openReview();
  await type(q<HTMLInputElement>("[data-batch-ack]")!, "I accept an untested download to 1.1.9");
  const select = q<HTMLSelectElement>("[data-batch-transport]")!;
  const chooseTcp = async () => act(async () => {
    select.value = "tcp"; select.dispatchEvent(new Event("change", { bubbles: true }));
  });
  await chooseTcp();
  await act(async () => startButton().click());
  expect(q("[data-batch-error]")!.textContent).toBe(en["deviceDownload.tcpUnsupported"]);
  expect(q("[data-batch-review]")).not.toBeNull();
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
  // The transport choice returned to the UDP default after the refusal.
  expect(q<HTMLSelectElement>("[data-batch-transport]")!.value).toBe("udp");
  tcpApiMock.startDeviceDownloadBatchTcp.mockRejectedValue(new DeviceDownloadTcpRefusal(0, null, null));
  await chooseTcp();
  await act(async () => startButton().click());
  expect(q("[data-batch-error]")!.textContent).toBe(en["deviceDownload.tcpMetadata"]);
  tcpApiMock.startDeviceDownloadBatchTcp.mockRejectedValue(new DeviceDownloadTcpRefusal(502, "broken tunnel", null));
  await chooseTcp();
  await act(async () => startButton().click());
  expect(q("[data-batch-error]")!.textContent).toBe("broken tunnel");
  expect(apiMock.startDeviceDownloadBatch).not.toHaveBeenCalled();
  expect(tcpApiMock.startDeviceDownloadBatchTcp).toHaveBeenCalledTimes(3);
});
