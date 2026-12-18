//! The batch run: starts each device exactly as the single start does and stops at the first doubt.
//!
//! One task per batch (ADR-0172 §4–§6). For every device in order it takes
//! the reservation, registers the device's stop token and calls the single
//! start's own [`launch`]: prepared again, compared with the reviewed plan,
//! history start, its own tunnel, backup, settlement. It then waits for the
//! device's run to end and judges it ([`judge`]). Only a device that met every
//! condition lets the next one start; anything else, a stop request or a
//! closing server ends the batch with the rest `notStarted`. Between devices
//! the batch itself holds the reservation
//! ([`crate::device_download_batch::busy_except`]).

use std::net::SocketAddrV4;
use std::sync::Arc;
use std::time::Duration;

use crate::device_download::Written;
use crate::device_download_batch::{
    judge, DeviceState, DownloadBatch, NotStartedReason, RunDevice,
};
use crate::device_download_routes::{authorise, launch, lock_tunnel, DeviceStart, Expected};
use crate::errors::ApiError;
use crate::SharedState;

/// How often the run looks whether the device in progress has ended.
const END_POLL: Duration = Duration::from_millis(20);

/// Starts the run in the background; it owns the batch's end.
pub(crate) fn spawn(
    state: SharedState,
    batch: Arc<DownloadBatch>,
    gateway: SocketAddrV4,
    devices: Vec<RunDevice>,
    transport: crate::device_download_batch::BatchTransport,
) {
    tokio::spawn(run(state, batch, gateway, devices, transport));
}

/// Marks the batch ended however the run leaves, a panic included: a batch
/// that no longer runs never keeps the reservation.
struct EndOnDrop(Arc<DownloadBatch>);

impl Drop for EndOnDrop {
    fn drop(&mut self) {
        if self.0.is_running() {
            self.0.end(NotStartedReason::RunEnded);
        }
    }
}

async fn run(
    state: SharedState,
    batch: Arc<DownloadBatch>,
    gateway: SocketAddrV4,
    devices: Vec<RunDevice>,
    transport: crate::device_download_batch::BatchTransport,
) {
    let _end = EndOnDrop(Arc::clone(&batch));
    for device in &devices {
        if let Some(reason) = before_next(&state, &batch) {
            batch.end(reason);
            return;
        }
        let (result, go_on) = one_device(&state, &batch, gateway, device, transport).await;
        let reason = after_doubt(&state, &batch, &result);
        batch.set(device.plan.id, result);
        if !go_on {
            batch.end(reason);
            return;
        }
    }
    batch.end(NotStartedReason::RunEnded);
}

/// The reason not to start another device, if there is one.
fn before_next(state: &SharedState, batch: &DownloadBatch) -> Option<NotStartedReason> {
    if state.stop_admission.is_closed() {
        Some(NotStartedReason::ServerStop)
    } else if batch.stop_requested() {
        Some(NotStartedReason::StopRequest)
    } else {
        None
    }
}

/// The rest's reason after a device that did not qualify: a closing server
/// is named, since it may be why that device stopped.
fn after_doubt(
    state: &SharedState,
    batch: &DownloadBatch,
    device: &DeviceState,
) -> NotStartedReason {
    if state.stop_admission.is_closed() {
        NotStartedReason::ServerStop
    } else if batch.stop_requested() && matches!(device, DeviceState::NotStarted { .. }) {
        NotStartedReason::StopRequest
    } else {
        NotStartedReason::EarlierDevice
    }
}

/// A start that ended before the device's download ran: nothing was written.
fn refused(
    download_id: u64,
    error: &ApiError,
    connection: Option<crate::device_compare_routes::ComparisonConnection>,
) -> DeviceState {
    DeviceState::Failed {
        download_id,
        written: Written::No,
        stopped_in_step: None,
        error: error.message().to_string(),
        hint: None,
        kind: error.kind(),
        backup_file: None,
        connection,
    }
}

/// One device, from the reservation to its judged end.
async fn one_device(
    state: &SharedState,
    batch: &DownloadBatch,
    gateway: SocketAddrV4,
    device: &RunDevice,
    transport: crate::device_download_batch::BatchTransport,
) -> (DeviceState, bool) {
    let id = device.plan.id;
    let locks = match lock_tunnel(state, Some(batch.id)).await {
        Ok(locks) => locks,
        Err(error) => return (refused(id, &error, None), false),
    };
    // As the single start: registered under the reservation, before any
    // history, tunnel or spawn (ADR-0153 §5).
    let stop = match state.stop_admission.register_download() {
        Ok(stop) => stop,
        Err(_) => {
            return (
                DeviceState::NotStarted {
                    download_id: id,
                    reason: NotStartedReason::ServerStop,
                },
                false,
            )
        }
    };
    // A stop after this device may have arrived while the reservation was
    // taken: nothing has started for this device yet.
    if batch.stop_requested() {
        return (
            DeviceState::NotStarted {
                download_id: id,
                reason: NotStartedReason::StopRequest,
            },
            false,
        );
    }
    // Checked before the batch started; checked again as the single start does.
    let authorisation = match authorise(device.plan.target, &device.confirmation) {
        Ok(authorisation) => authorisation,
        Err(error) => return (refused(id, &error, None), false),
    };
    batch.set(
        id,
        DeviceState::Running {
            download_id: id,
            connection: None,
        },
    );
    let knx_transport = transport.knx_net();
    let started = launch(
        state,
        locks,
        stop,
        DeviceStart {
            id,
            target: device.plan.target,
            partial: device.plan.partial,
            changes: true,
            gateway,
            authorisation,
            accept_untested: device.accept_untested.as_deref(),
            expected: Expected::Reviewed(&device.plan.plan),
            batch: Some(batch.id),
        },
        knx_transport,
    )
    .await;
    // The launch facts of a TCP device; a UDP device carries none.
    let launch_connection = match started {
        Ok(connection) if transport == crate::device_download_batch::BatchTransport::Tcp => {
            batch.set(
                id,
                DeviceState::Running {
                    download_id: id,
                    connection: connection.clone(),
                },
            );
            connection
        }
        Ok(_) => None,
        Err(error) => {
            // A TCP connect failure is the device's ordinary failure, with
            // all-null facts rather than an omitted one.
            let connection =
                (transport == crate::device_download_batch::BatchTransport::Tcp)
                    .then(crate::device_compare_routes::ComparisonConnection::unopened);
            return (refused(id, &error, connection), false);
        }
    };
    let (status, backup_file) = wait_for_end(state, id).await;
    let connection = launch_connection.or_else(|| {
        state
            .device_download
            .try_lock()
            .ok()
            .and_then(|guard| {
                guard
                    .as_ref()
                    .filter(|session| session.id() == id)
                    .and_then(|session| session.connection())
            })
    });
    let (mut state_out, go_on) = judge(id, status, backup_file);
    match &mut state_out {
        DeviceState::Done { connection: slot, .. }
        | DeviceState::Unconfirmed { connection: slot, .. }
        | DeviceState::Failed { connection: slot, .. }
        | DeviceState::Stopped { connection: slot, .. } => *slot = connection,
        DeviceState::Waiting { .. }
        | DeviceState::NotStarted { .. }
        | DeviceState::NotInBatch { .. }
        | DeviceState::Deselected
        | DeviceState::Running { .. } => {}
    }
    (state_out, go_on)
}

/// Waits until the download `id` has ended, cleanup included, and returns
/// its final status and backup file (relative to the data directory).
async fn wait_for_end(state: &SharedState, id: u64) -> (crate::DownloadStatus, Option<String>) {
    loop {
        // `try_lock`: never queue in front of the status readers, which
        // `try_lock` this reservation themselves; a held lock waits a round.
        if let Ok(guard) = state.device_download.try_lock() {
            match guard.as_ref() {
                Some(session) if session.id() == id => {
                    if !session.is_running() {
                        let backup = session.backup_file().map(|path| {
                            path.strip_prefix(&state.data_dir)
                                .unwrap_or(&path)
                                .display()
                                .to_string()
                        });
                        return (session.status(), backup);
                    }
                }
                // The batch holds the reservation, so nothing replaces its
                // session; if something did, its outcome is not known here.
                _ => return (crate::DownloadStatus::Running, None),
            }
        }
        tokio::time::sleep(END_POLL).await;
    }
}
