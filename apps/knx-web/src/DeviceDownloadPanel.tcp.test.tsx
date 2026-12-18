/** Device-download TCP lane: transport select, strict start body, refusals, connection facts. */
// @vitest-environment happy-dom

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

const apiMock = vi.hoisted(() => ({
  planDeviceDownload: vi.fn(),
  startDeviceDownload: vi.fn(),
  pollDeviceDownload: vi.fn(),
  discoverBusInterfaces: vi.fn(),
  serverVersion: vi.fn(),
  busActivity: vi.fn(),
  getDeviceReadiness: vi.fn(),
  getDeviceDownloadReport: vi.fn(),
  currentProject: vi.fn(),
  stopBusMonitor: vi.fn(),
  cancelLineScan: vi.fn(),
  stopAddressProgramming: vi.fn(),
  noteRefusal: vi.fn(),
}));

vi.mock("./api", () => ({
  ...apiMock,
  errorMessage: (error: unknown) => (error instanceof Error ? error.message : String(error)),
  errorStatus: (error: unknown) =>
    error && typeof error === "object" && "status" in error ? (error as { status: number }).status : undefined,
}));

import DeviceDownloadPanel from "./DeviceDownloadPanel";
import { messages as en } from "./messages/en";
import type { ProjectTree } from "./bindings/ProjectTree";
import type { DeviceDownloadStatusResponse, DeviceDownloadScopeAdvice } from "./api";
import type { DeviceDownloadBinding } from "./deviceDownloadTcpApi";
import { resetBusDiscoveryForTests } from "./busDiscovery";
import { resetSettingsForTests } from "./settingsStore";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const BINDING: DeviceDownloadBinding = { serverIncarnation: "srv", projectIncarnation: 1, revision: 5 };
const OPENED = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.9", skippedFramesBeforeDisconnect: 7 } as const;
const UNOPENED = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null } as const;

let host: HTMLDivElement;
let root: Root;
const fetchMock = vi.fn();

function project(): ProjectTree {
  const device = (id: number, address: string | null, name: string) => ({ id, name, address, description: null, com_object_count: 0 });
  return {
    schema_version: 1, errors: 0, warnings: 0, can_undo: false, can_redo: false, is_modified: false,
    group_address_style: "ThreeLevel", server_incarnation: "srv", project_incarnation: 1,
    installations: [{
      id: 0, name: "Test", buildings: [], group_addresses: [], group_ranges: [],
      topology: [{ id: 1, name: "Area", address: 1, lines: [{ id: 2, name: "Line", address: 1,
        devices: [device(10, "1.1.67", "Push button 2-fold")] }] }],
      unassigned: [],
    }],
  };
}

function advice(overrides: Partial<DeviceDownloadScopeAdvice> = {}): DeviceDownloadScopeAdvice {
  return { basis: "projectFlags", write: "parameters", address: "current", mediumPending: false, fullyProgrammed: false, ...overrides };
}

const PLAN = {
  planId: 7, address: "1.1.67", deviceId: 10, deviceName: "Push button 2-fold", programId: "M-0083_A-0027-15-0BAC",
  maskVersion: 0x0701, manufacturer: 0x0083, parameterValues: 3, groupLinks: 1,
  segments: [{ id: "S", address: 0x4000, size: 4, written: 4 }], dataOctets: 4, steps: ["connect"],
  confirmationPhrase: "I confirm download to 1.1.67", support: { level: "verified", evidence: "MDT", inferences: [] },
  untestedAcknowledgement: null, partial: false, notWritten: [], warnings: [],
  scope: "complete", scopeFromChanges: false, scopeAdvice: advice(),
};

function notFound(): Error {
  const error = new Error("no download to a device yet") as Error & { status: number };
  error.status = 404;
  return error;
}

function statusView(connection?: unknown): DeviceDownloadStatusResponse {
  return {
    downloadId: 7, address: "1.1.67", deviceName: "Push button 2-fold", steps: 3, dataOctets: 1416,
    status: { state: "running" }, nextSince: 1, events: [], backupFile: null,
    ...(connection === undefined ? {} : { connection }),
  } as unknown as DeviceDownloadStatusResponse;
}

function jsonResponse(body: unknown, status = 200): Response {
  return { ok: status >= 200 && status < 300, status, json: async () => body } as unknown as Response;
}

async function flush() {
  await act(async () => { for (let i = 0; i < 10; i += 1) await Promise.resolve(); });
}

const button = (label: string, scope: ParentNode = host) => {
  const found = [...scope.querySelectorAll("button")].find((b) => b.textContent === label);
  if (!found) throw new Error(`button not found: ${label}`);
  return found;
};
const transportSelect = () => host.querySelector<HTMLSelectElement>('select[name="device-download-transport"]')!;

async function render(withBinding: boolean) {
  await act(async () => root.render(<DeviceDownloadPanel project={project()} binding={withBinding ? BINDING : undefined} />));
  await flush();
}

async function showPlan() {
  const select = host.querySelector<HTMLSelectElement>("select[data-download-device]")!;
  const option = [...select.options].find((o) => o.textContent?.startsWith("1.1.67 — "))!;
  await act(async () => { select.value = option.value; select.dispatchEvent(new Event("change", { bubbles: true })); });
  const gateway = host.querySelector<HTMLInputElement>('.device-download-config input:not([type="radio"])')!;
  const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!;
  await act(async () => { setter.call(gateway, "192.0.2.10:3671"); gateway.dispatchEvent(new Event("input", { bubbles: true })); });
  await act(async () => button(en["deviceDownload.preparePlan"]).click());
  await flush();
}

async function chooseTransport(value: "udp" | "tcp") {
  await act(async () => {
    transportSelect().value = value;
    transportSelect().dispatchEvent(new Event("change", { bubbles: true }));
  });
}

async function startAndConsent() {
  await act(async () => button(en["deviceDownload.start"].replace("{address}", "1.1.67")).click());
  await flush();
  const dialog = document.querySelector<HTMLElement>(".programming-consent-dialog")!;
  await act(async () => button(en["programmingConsent.confirm"], dialog).click());
  await flush();
}

beforeEach(() => {
  window.localStorage.clear(); resetSettingsForTests(); resetBusDiscoveryForTests();
  vi.stubGlobal("fetch", fetchMock);
  fetchMock.mockReset();
  apiMock.pollDeviceDownload.mockReset().mockRejectedValue(notFound());
  apiMock.planDeviceDownload.mockReset().mockResolvedValue(PLAN);
  apiMock.startDeviceDownload.mockReset().mockResolvedValue({ downloadId: 7 });
  apiMock.discoverBusInterfaces.mockReset();
  apiMock.serverVersion.mockReset().mockResolvedValue({ version: "0.1.0-alpha.1" });
  apiMock.busActivity.mockReset().mockResolvedValue({ serverIncarnation: "srv", coverage: "partial", historyState: "disabled",
    sessions: [], oneShot: [], oneShotDropped: 0, busyLocks: [], untracked: [] });
  apiMock.getDeviceReadiness.mockReset().mockResolvedValue({ devices: [], counts: {} });
  apiMock.getDeviceDownloadReport.mockReset().mockResolvedValue({ report: null });
  apiMock.currentProject.mockReset();
  apiMock.stopBusMonitor.mockReset();
  apiMock.cancelLineScan.mockReset();
  apiMock.stopAddressProgramming.mockReset();
  apiMock.noteRefusal.mockReset();
  host = document.createElement("div"); document.body.appendChild(host); root = createRoot(host);
});

afterEach(async () => {
  await act(async () => root.unmount());
  host.remove();
  vi.unstubAllGlobals();
  resetBusDiscoveryForTests();
});

it("defaults to UDP: the legacy start is called and the TCP endpoint is never fetched", async () => {
  await render(true);
  await showPlan();
  expect(transportSelect().value).toBe("udp");
  await startAndConsent();
  expect(apiMock.startDeviceDownload).toHaveBeenCalledTimes(1);
  expect(apiMock.startDeviceDownload).toHaveBeenCalledWith(7, "192.0.2.10:3671", "I confirm download to 1.1.67");
  expect(fetchMock).not.toHaveBeenCalled();
  expect(host.querySelector(".device-download-connection")).toBeNull();
});

it("sends the strict TCP body to /start/tcp only and shows the launch facts", async () => {
  fetchMock.mockResolvedValue(jsonResponse({ downloadId: 9, connection: OPENED }));
  await render(true);
  await showPlan();
  await chooseTransport("tcp");
  expect(host.querySelector(".device-download-plan")).not.toBeNull();
  await startAndConsent();
  expect(fetchMock).toHaveBeenCalledTimes(1);
  const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
  expect(url).toBe("/api/device-download/start/tcp");
  expect(init.method).toBe("POST");
  const body = JSON.parse(String(init.body));
  expect(body).toEqual({
    planId: 7, gateway: "192.0.2.10:3671", confirmation: "I confirm download to 1.1.67", binding: BINDING,
  });
  expect("acceptUntested" in body).toBe(false);
  expect(apiMock.startDeviceDownload).not.toHaveBeenCalled();
  const line = host.querySelector(".device-download-connection");
  expect(line).not.toBeNull();
  expect(line!.textContent).toContain("Opened TCP");
  expect(line!.textContent).toContain("1.1.9");
  expect(line!.textContent).toContain("7");
  // A successful start consumed the plan, so the select is gone; the reset is
  // asserted on the refusal paths below, where the plan stays.
  expect(transportSelect()).toBeNull();
});

it("adds acceptUntested to the TCP body only when the plan requires one", async () => {
  fetchMock.mockResolvedValue(jsonResponse({ downloadId: 9, connection: OPENED }));
  apiMock.planDeviceDownload.mockResolvedValue({ ...PLAN, untestedAcknowledgement: "ACK-PHRASE" });
  await render(true);
  await showPlan();
  const ack = host.querySelector<HTMLInputElement>("input[data-untested-acknowledgement]")!;
  const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")!.set!;
  await act(async () => { setter.call(ack, "ACK-PHRASE"); ack.dispatchEvent(new Event("input", { bubbles: true })); });
  await chooseTransport("tcp");
  await startAndConsent();
  const body = JSON.parse(String((fetchMock.mock.calls[0] as [string, RequestInit])[1].body));
  expect(body.acceptUntested).toBe("ACK-PHRASE");
  expect(apiMock.startDeviceDownload).not.toHaveBeenCalled();
});

it("disables the TCP option without a binding and a guarded TCP start contacts nothing", async () => {
  await render(false);
  await showPlan();
  const tcpOption = transportSelect().querySelector<HTMLOptionElement>('option[value="tcp"]')!;
  expect(tcpOption.disabled).toBe(true);
  await chooseTransport("tcp");
  await startAndConsent();
  expect(host.querySelector(".form-error")!.textContent).toBe(en["deviceDownload.tcpNeedsProject"]);
  expect(fetchMock).not.toHaveBeenCalled();
  expect(apiMock.startDeviceDownload).not.toHaveBeenCalled();
  expect(transportSelect().value).toBe("udp");
});

it("maps a 404 TCP refusal, keeps the plan and never calls the legacy start", async () => {
  fetchMock.mockResolvedValue(jsonResponse({ error: "no tcp route" }, 404));
  await render(true);
  await showPlan();
  await chooseTransport("tcp");
  await startAndConsent();
  expect(fetchMock).toHaveBeenCalledTimes(1);
  expect(apiMock.startDeviceDownload).not.toHaveBeenCalled();
  expect(host.querySelector(".form-error")!.textContent).toBe(en["deviceDownload.tcpUnsupported"]);
  expect(host.querySelector(".device-download-plan")).not.toBeNull();
  expect(button(en["deviceDownload.start"].replace("{address}", "1.1.67"))).toBeDefined();
  expect(host.querySelector(".device-download-connection")).toBeNull();
  expect(transportSelect().value).toBe("udp");
});

it("shows a refusal's well-formed unopened facts line and the refusal detail", async () => {
  fetchMock.mockResolvedValue(jsonResponse({ error: "tunnel closed", connection: UNOPENED }, 500));
  await render(true);
  await showPlan();
  await chooseTransport("tcp");
  await startAndConsent();
  expect(fetchMock).toHaveBeenCalledTimes(1);
  expect(apiMock.startDeviceDownload).not.toHaveBeenCalled();
  expect(host.querySelector(".form-error")!.textContent).toBe("tunnel closed");
  const line = host.querySelector(".device-download-connection");
  expect(line).not.toBeNull();
  expect(line!.textContent).toBe(en["deviceDownload.connectionUnavailable"]);
  expect(host.querySelector(".device-download-plan")).not.toBeNull();
  expect(transportSelect().value).toBe("udp");
});

it("shows a TCP poll's connection facts with the disconnect numbers", async () => {
  apiMock.pollDeviceDownload.mockReset().mockResolvedValue(statusView(OPENED));
  await render(true);
  await flush();
  const line = host.querySelector(".device-download-connection");
  expect(line).not.toBeNull();
  expect(line!.textContent).toContain("Opened TCP");
  expect(line!.textContent).toContain("1.1.9");
  expect(line!.textContent).toContain("7");
  expect(host.querySelector(".form-error")).toBeNull();
});

it("flags a malformed connection sample in a status view as invalid", async () => {
  apiMock.pollDeviceDownload.mockReset().mockResolvedValue(statusView({ skippedFramesBeforeDisconnect: -1 }));
  await render(true);
  await flush();
  expect(host.querySelector(".device-download-connection")).toBeNull();
  expect(host.querySelector(".form-error")!.textContent).toBe(en["deviceDownload.connectionInvalid"]);
});

it("shows no facts line and no error for a UDP status view without the key", async () => {
  apiMock.pollDeviceDownload.mockReset().mockResolvedValue(statusView());
  await render(true);
  await flush();
  expect(host.querySelector(".device-download-connection")).toBeNull();
  expect(host.querySelector(".form-error")).toBeNull();
});
