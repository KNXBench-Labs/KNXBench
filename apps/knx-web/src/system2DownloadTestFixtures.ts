/** Public, synthetic System-2 transport witnesses. */
import type { System2FailureDiagnostic, System2FinalStepFailure, System2Preview, System2Status, System2StatusWireV1 } from "./system2DownloadApi";
/** The fixture project snapshot the System-2 preview is bound to. */
export const FIXTURE_INCARNATION = "server";
export const preview: System2Preview = {
  schemaVersion: 1, preparationId: "a".repeat(32),
  binding: { serverIncarnation: FIXTURE_INCARNATION, projectIncarnation: "1", projectRevision: "2", deviceId: 10 },
  address: "1.1.67", deviceName: "Configured button", programId: "M-0001_A-9205-04-9270", profileId: "bounded-profile",
  configurationSha256: "b".repeat(64), planSha256: "c".repeat(64), parameterValues: 3, groupLinks: 2, flagOverrides: 1,
  steps: ["Persist fresh actual prestate", "Write configured image"], dataOctets: 4, allocationOctets: 8, notWrittenOctets: 4,
  warnings: ["Indirect firmware effects remain unverified"], confirmationPhrase: "Confirm original target",
  hypothesisPhrase: "Accept experimental hypothesis", downloadPhrase: "Download configured plan", releasePhrase: "Accept best effort",
};
export const status: System2Status = {
  schemaVersion: 6, postLoadOctets: [], failureDiagnostics: [], finalStepFailures: [], downloadResult: "inProgress", restoreAttempted: false, downloadCompletedSteps: 0, downloadTotalSteps: null, projectSettlement: "notRecorded", operationId: "d".repeat(32), binding: preview.binding, address: preview.address, deviceName: preview.deviceName,
  state: "running", completedSteps: 0, totalSteps: null, backupAvailable: false, recoveryPhrase: null, downloadPhrase: null, releasePhrase: null, message: null, refusal: null,
  mutationMayHaveStarted: false, prestateDiffers: false, pointerObservations: [], programVersionObservation: null, prestateUnreadableAllocations: [], connection: null,
};
export const recoveryStatus: System2Status = {
  ...status, state: "interrupted", backupAvailable: true, mutationMayHaveStarted: true, recoveryPhrase: "Recover original actual state",
  downloadPhrase: preview.downloadPhrase, releasePhrase: preview.releasePhrase,
};
// Issue #30 shape: the device prestate differed, the download went on, recovery is unavailable.
export const prestateStatus: System2Status = {
  ...status, state: "finished", completedSteps: 8, totalSteps: 8, backupAvailable: true, mutationMayHaveStarted: true, prestateDiffers: true,
  pointerObservations: [{ run: "download", phase: "prestate", object: 3, operationIndex: null, expected: "00003c00", observed: "00000000", loadState: "Loaded" }],
};
// Amendment 3: in-procedure and refused PID 7 reads are observations too.
export const inProcedureStatus: System2Status = {
  ...status, state: "finished", completedSteps: 8, totalSteps: 8, backupAvailable: true, mutationMayHaveStarted: true, prestateDiffers: true,
  pointerObservations: [
    { run: "download", phase: "prestate", object: 3, operationIndex: null, expected: "00003c00", observed: "refused", loadState: "Loaded" },
    { run: "download", phase: "inProcedure", object: 3, operationIndex: 4, expected: "00003c00", observed: "00003d00", loadState: "Loading" },
    { run: "restore", phase: "final", object: 3, operationIndex: null, expected: "00003c00", observed: "refused", loadState: "Loaded" },
  ],
};
// Review: zero placeholders for an unreadable prestate are never a backup.
export const unreadableStatus: System2Status = {
  ...status, state: "finished", completedSteps: 8, totalSteps: 8, backupAvailable: true, mutationMayHaveStarted: true, prestateDiffers: true,
  prestateUnreadableAllocations: [{ object: 3, address: "3c00", length: 4 }],
};
/** The exact pre-diagnostic wire keyset: no `failureDiagnostics`, schema version 1. */
export function wireV1(row: System2Status): System2StatusWireV1 {
  const { failureDiagnostics: _omitted, finalStepFailures: _final, downloadResult: _result, restoreAttempted: _r, downloadCompletedSteps: _c, downloadTotalSteps: _t, projectSettlement: _s, postLoadOctets: _p, connection: _cn, ...rest } = row;
  return { ...rest, schemaVersion: 1 };
}
/** The exact version-2 wire keyset: diagnostics, no `downloadResult`. */
export function wireV2(row: System2Status) {
  const { downloadResult: _result, restoreAttempted: _r, downloadCompletedSteps: _c, downloadTotalSteps: _t, projectSettlement: _s, finalStepFailures: _f, postLoadOctets: _p, connection: _cn, ...rest } = row;
  return { ...rest, schemaVersion: 2 as const };
}
/** The exact version-3 wire keyset: result and settlement, no `finalStepFailures`. */
export function wireV3(row: System2Status) {
  const { finalStepFailures: _final, postLoadOctets: _p, connection: _cn, ...rest } = row;
  return { ...rest, schemaVersion: 3 as const };
}
/** The exact version-4 wire keyset: final-step list, no `postLoadOctets`. */
export function wireV4(row: System2Status) {
  const { postLoadOctets: _p, connection: _cn, ...rest } = row;
  return { ...rest, schemaVersion: 4 as const };
}
/** The exact version-5 wire keyset: post-load octets, no `connection`. */
export function wireV5(row: System2Status) {
  const { connection: _cn, ...rest } = row;
  return { ...rest, schemaVersion: 5 as const };
}
/** Opened-tunnel transport facts of a v6 explicit-TCP status. */
export const tcpConnection = { requestedTransport: "tcp", actualTransport: "tcp", assignedAddress: "1.1.250", skippedFramesBeforeDisconnect: 3 } as const;
/** All-null transport facts: the TCP run never opened a tunnel. */
export const tcpConnectionUnopened = { requestedTransport: "tcp", actualTransport: null, assignedAddress: null, skippedFramesBeforeDisconnect: null } as const;
/** The exact version-6 wire keyset of an explicit-TCP start answer, opened tunnel. */
export const tcpStatus: System2Status = { ...status, schemaVersion: 6, connection: tcpConnection };
// Issue #30: the UP258 firmware clears its hidden download flag; a verified download tolerates it.
export const postLoadStatus: System2Status = {
  ...status, state: "finished", completedSteps: 27, totalSteps: 27, backupAvailable: true, mutationMayHaveStarted: true,
  downloadResult: "verified", downloadCompletedSteps: 27, downloadTotalSteps: 27,
  postLoadOctets: [{ run: "download", object: 3, address: "3cf4", written: "01", observed: "00", prestate: "00" }],
};
// Closed-reason, typed pointer-width observations (S2-01); one per run at most.
export const downloadDiagnostic: System2FailureDiagnostic = { run: "download", reason: "unsupportedWidth", object: 3, propertyId: 7, elements: 1, octets: 3 };
export const restoreDiagnostic: System2FailureDiagnostic = { run: "restore", reason: "elementCount", object: 3, propertyId: 7, elements: 2, octets: 8 };
export const zeroDiagnostic: System2FailureDiagnostic = { run: "download", reason: "zeroElementsWithData", object: 4, propertyId: 7, elements: 0, octets: 5 };
export const downloadFailedStatus: System2Status = {
  ...status, state: "failed", mutationMayHaveStarted: true, failureDiagnostics: [downloadDiagnostic],
};
export const restoreFailedStatus: System2Status = {
  ...recoveryStatus, state: "restoreFailed", failureDiagnostics: [downloadDiagnostic, restoreDiagnostic],
};
// Closed final-step (Disconnect) failures: category and stage only, at most one per run.
export const finalDownloadMismatch: System2FinalStepFailure = { run: "download", category: "verificationMismatch", stage: "allocation" };
export const finalDownloadRead: System2FinalStepFailure = { run: "download", category: "readFailed", stage: "pointer" };
export const finalDownloadWrite: System2FinalStepFailure = { run: "download", category: "writeFailed", stage: "verifyModeWrite" };
export const finalRestoreRead: System2FinalStepFailure = { run: "restore", category: "readFailed", stage: "loadedState" };
/** A transfer that completed and stopped inside the final step, as the v4 server reports it. */
export const finalStepStatus: System2Status = {
  ...status, state: "failed", completedSteps: 26, totalSteps: 27, mutationMayHaveStarted: true, downloadResult: "transferCompleteVerificationUnfinished",
  downloadCompletedSteps: 26, downloadTotalSteps: 27, projectSettlement: "persisted", finalStepFailures: [finalDownloadMismatch],
};
