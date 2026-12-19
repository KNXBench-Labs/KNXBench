//! Process-owned configured System-2 service; no request/component owns its task.
mod dto;
mod routes;
mod settlement;
#[cfg(test)]
mod settlement_observation;
pub(crate) mod static_files;
mod storage;
#[cfg(test)]
mod test_observation;
#[cfg(test)]
pub(crate) mod tests;
mod worker;
pub(crate) use routes::routes;
pub(crate) use storage::ROOT_NAME;

use crate::{errors::ApiError, SharedState};
use dto::{refuse, Binding, Metadata, Status};
use knx_app::{
    property_validation::{
        private_projection::AdmittedPrivateProjection, DownloadFacts, DownloadResult,
        ExecutionBuild, LocalOutcome, OperationProgress, PointerObservationPhase,
        PointerObservationRun, System2DrainOutcome, System2OperationControl, System2Report,
        System2Settlement,
    },
    system2_validation_preparation::ProjectHardwareSource,
};
use knx_core::commissioning::load_state::LoadState;
use settlement::Receipt;
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{sync::watch, task::JoinHandle};

#[derive(Clone)]
struct Preparation {
    id: String,
    metadata: Metadata,
    source: ProjectHardwareSource,
}
struct Record {
    metadata: Metadata,
    progress: OperationProgress,
    updates: Option<watch::Receiver<OperationProgress>>,
    task: Option<JoinHandle<()>>,
    control_id: String,
    message: Option<&'static str>,
    /// Volatile worker refusal kind; deliberately absent from durable evidence.
    refusal: Option<&'static str>,
    /// Volatile receipt of this process's terminal project settlement.
    settlement: Receipt,
    /// Volatile transport facts of this process's explicit-TCP operation; never persisted.
    connection: Option<crate::device_compare_routes::ComparisonConnection>,
}
fn initial(outcome: LocalOutcome) -> OperationProgress {
    OperationProgress {
        outcome,
        completed_steps: 0,
        total_steps: None,
        backup_available: false,
        restore_available: false,
        mutation_possible: false,
        recovery_phrases: None,
        prestate_differs: false,
        prestate_unreadable_allocations: Vec::new(),
        pointer_observations: Vec::new(),
        post_load_octets: Vec::new(),
        program_version_observation: None,
        failure_diagnostics: Vec::new(),
        final_step_failures: Vec::new(),
        download: DownloadFacts {
            result: DownloadResult::InProgress,
            outcome,
            completed_steps: 0,
            total_steps: None,
        },
        restore_attempted: false,
    }
}
impl Record {
    fn view(&self) -> Status {
        let mut p = self
            .updates
            .as_ref()
            .map(|r| r.borrow().clone())
            .unwrap_or_else(|| self.progress.clone());
        let running = self.task.as_ref().is_some_and(|t| !t.is_finished());
        if self.task.as_ref().is_some_and(JoinHandle::is_finished)
            && matches!(p.outcome, LocalOutcome::Running | LocalOutcome::Restoring)
        {
            p.outcome = LocalOutcome::Interrupted;
        }
        // App may publish its durable result before IP teardown. Do not offer a
        // recovery or a new operation while that retained future still owns guards.
        if running || self.control_id.ends_with("-restore") {
            p.recovery_phrases = None;
        }
        if self.control_id.ends_with("-restore")
            && !matches!(
                p.outcome,
                LocalOutcome::Restoring | LocalOutcome::Restored | LocalOutcome::RestoreFailed
            )
        {
            // An accepted recovery that ended before App's RestoreStarted has
            // no restore outcome. Never project the OLD download's Finished as
            // a completed recovery; the durable command remains consumed.
            p.outcome = LocalOutcome::Interrupted;
        }
        // A worker that ended unexpectedly did not end by its own checkpoint: never a finished
        // or verified claim, whatever the journal had reached.
        let worker_lost = self.refusal == Some("system2WorkerEnded");
        if worker_lost && p.outcome == LocalOutcome::Finished {
            p.outcome = LocalOutcome::Interrupted;
        }
        if worker_lost && p.download.result == DownloadResult::Verified {
            p.download.result = DownloadResult::Unknown;
        }
        let phrases = p.recovery_phrases;
        // A live task has no final result yet, whatever App already published.
        let download_result = if running && !p.restore_attempted {
            DownloadResult::InProgress
        } else {
            let outcome = if p.download.outcome == LocalOutcome::Running {
                // The journal never recorded the download's end (worker ended it): the status
                // outcome is the best fact, and `settled` keeps it from promoting anything.
                p.outcome
            } else {
                p.download.outcome
            };
            DownloadResult::settled(outcome, p.mutation_possible, p.download.result)
        };
        Status {
            schema_version: dto::STATUS_SCHEMA_VERSION,
            metadata: (&self.metadata).into(),
            state: if running
                && !matches!(p.outcome, LocalOutcome::Running | LocalOutcome::Restoring)
            {
                if self.control_id.ends_with("-restore") {
                    "restoring"
                } else {
                    "running"
                }
            } else {
                match p.outcome {
                    LocalOutcome::Running => "running",
                    LocalOutcome::Restoring => "restoring",
                    LocalOutcome::Finished => "finished",
                    LocalOutcome::Failed => "failed",
                    LocalOutcome::Cancelled => "cancelled",
                    LocalOutcome::Interrupted => "interrupted",
                    LocalOutcome::Restored => "restored",
                    LocalOutcome::RestoreFailed => "restoreFailed",
                }
            },
            completed_steps: p.completed_steps,
            total_steps: p.total_steps,
            backup_available: p.backup_available,
            recovery_phrase: phrases.as_ref().map(|p| p.recovery_phrase.clone()),
            download_phrase: phrases.as_ref().map(|p| p.download_phrase.clone()),
            release_phrase: phrases.map(|p| p.release_phrase),
            message: self.message,
            refusal: self.refusal,
            mutation_may_have_started: p.mutation_possible,
            prestate_differs: p.prestate_differs,
            prestate_unreadable_allocations: p
                .prestate_unreadable_allocations
                .iter()
                .map(|a| dto::UnreadableAllocation {
                    object: a.object,
                    address: format!("{:04x}", a.address),
                    length: a.length,
                })
                .collect(),
            pointer_observations: p
                .pointer_observations
                .iter()
                .map(|o| dto::PointerObservation {
                    run: match o.run {
                        PointerObservationRun::Download => "download",
                        PointerObservationRun::Restore => "restore",
                    },
                    phase: match o.phase {
                        PointerObservationPhase::Prestate => "prestate",
                        PointerObservationPhase::InProcedure => "inProcedure",
                        PointerObservationPhase::Final => "final",
                    },
                    object: o.record.object,
                    operation_index: o.operation_index,
                    expected: dto::hex(&o.record.expected),
                    observed: o
                        .record
                        .observed
                        .map_or_else(|| "refused".into(), |p| dto::hex(p.octets())),
                    load_state: LoadState::from_octet(o.record.state)
                        .map(|s| s.to_string())
                        .unwrap_or_else(|_| "Unknown".into()),
                })
                .collect(),
            post_load_octets: p
                .post_load_octets
                .iter()
                .map(|o| dto::PostLoadOctet {
                    run: match o.run {
                        PointerObservationRun::Download => "download",
                        PointerObservationRun::Restore => "restore",
                    },
                    object: o.record.object,
                    address: format!("{:04x}", o.record.address),
                    written: dto::hex(&[o.record.written]),
                    observed: dto::hex(&[o.record.observed]),
                    prestate: o.record.prestate.map(|p| dto::hex(&[p])),
                })
                .collect(),
            program_version_observation: p.program_version_observation.as_ref().map(
                |(expected, observed)| dto::ProgramVersionObservation {
                    expected: dto::hex(expected),
                    observed: dto::hex(observed),
                },
            ),
            failure_diagnostics: p.failure_diagnostics,
            final_step_failures: p.final_step_failures,
            download_result,
            restore_attempted: p.restore_attempted,
            download_completed_steps: p.download.completed_steps,
            download_total_steps: p.download.total_steps,
            project_settlement: self.settlement,
            connection: self.connection.clone(),
        }
    }
}
struct Inner {
    preparation: Option<Preparation>,
    current: Option<Record>,
    selection_unavailable: bool,
}
/// The one actual task, local status and private durable evidence owner.
pub struct System2Service {
    #[cfg(test)]
    settlement_observer: Mutex<Option<Arc<settlement_observation::Observation>>>,
    #[cfg(test)]
    observation: Option<Arc<test_observation::Observation>>,
    #[cfg(test)]
    admission_reads: Mutex<Option<Arc<storage::AdmissionReadCounts>>>,
    pub control: System2OperationControl,
    command: tokio::sync::Mutex<()>,
    inner: Mutex<Inner>,
    storage: Mutex<Option<Arc<storage::Storage>>>,
    storage_unavailable: bool,
}

pub(crate) struct DiagnosticBundleAdmission {
    metadata: Metadata,
    progress: OperationProgress,
    projection: AdmittedPrivateProjection,
}

impl DiagnosticBundleAdmission {
    pub(crate) fn project_context(&self) -> crate::diagnostic_bundle_context::ProjectContext {
        crate::diagnostic_bundle_context::ProjectContext {
            server_incarnation: self.metadata.binding.server_incarnation.clone(),
            project_incarnation: self
                .metadata
                .binding
                .project_incarnation
                .parse()
                .expect("validated project incarnation"),
            revision: self
                .metadata
                .binding
                .project_revision
                .parse()
                .expect("validated project revision"),
        }
    }

    pub(crate) fn device_id(&self) -> u32 {
        self.metadata.binding.device_id
    }

    pub(crate) fn address(&self) -> &str {
        &self.metadata.address
    }

    pub(crate) fn projection_bytes(&self) -> &[u8] {
        self.projection.bytes()
    }

    pub(crate) fn report(&self) -> Option<System2Report> {
        System2Report::from_progress(
            &self.progress,
            ExecutionBuild::Unknown,
            &crate::version_string(),
        )
    }
}

impl System2Service {
    /// Reattach the durable selected operation locally. Never opens a socket or
    /// resumes a download; an unfinished intact journal reopens as Interrupted.
    pub fn new(data_dir: &Path) -> Self {
        let opened = storage::Storage::open(data_dir, false);
        let storage_unavailable = opened.is_err();
        let storage = opened.ok().flatten().map(Arc::new);
        let mut inner = Inner {
            preparation: None,
            current: None,
            selection_unavailable: false,
        };
        if let Some(root) = &storage {
            let selected = root
                .selected()
                .and_then(|id| id.map(|id| load_record(root, &id)).transpose());
            match selected {
                Ok(record) => inner.current = record,
                Err(_) => inner.selection_unavailable = true,
            }
        }
        Self {
            #[cfg(test)]
            settlement_observer: Mutex::new(None),
            #[cfg(test)]
            observation: None,
            #[cfg(test)]
            admission_reads: Mutex::new(None),
            control: System2OperationControl::new(),
            command: tokio::sync::Mutex::new(()),
            inner: Mutex::new(inner),
            storage: Mutex::new(storage),
            storage_unavailable,
        }
    }

    #[cfg(test)]
    pub(crate) fn observe_command_project_blocked(
        &self,
        binding: &crate::domain::SnapshotBinding,
        command: &knx_core::Command,
    ) {
        if let Some(observer) = self.settlement_observer.lock().unwrap().as_ref() {
            observer.command_blocked(binding, command);
        }
    }

    #[cfg(test)]
    fn observe_bundle_admission(&self, counts: Arc<storage::AdmissionReadCounts>) {
        *self
            .admission_reads
            .lock()
            .expect("admission observer lock") = Some(counts);
    }
    fn root(&self, state: &crate::AppState) -> Result<Arc<storage::Storage>, ApiError> {
        if self.storage_unavailable {
            return Err(refuse("system2EvidenceUnavailable"));
        }
        let mut root = self
            .storage
            .lock()
            .map_err(|_| refuse("system2Unavailable"))?;
        if root.is_none() {
            *root = storage::Storage::open(&state.data_dir, true)
                .map_err(|_| refuse("system2EvidenceUnavailable"))?
                .map(Arc::new);
        }
        root.clone()
            .ok_or_else(|| refuse("system2EvidenceUnavailable"))
    }

    pub(crate) async fn diagnostic_bundle_admission(
        &self,
        state: &crate::AppState,
        id: String,
    ) -> Result<Option<DiagnosticBundleAdmission>, ()> {
        if !dto::valid_id(&id) {
            return Ok(None);
        }
        let _command = self.command.try_lock().map_err(|_| ())?;
        self.no_live_task().map_err(|_| ())?;
        let root = self.root(state).map_err(|_| ())?;
        #[cfg(test)]
        let admission_reads = self.admission_reads.lock().map_err(|_| ())?.clone();
        tokio::task::spawn_blocking(move || {
            if !root.ids().map_err(|_| ())?.contains(&id) {
                return Ok(None);
            }
            #[cfg(test)]
            let admission = match admission_reads {
                Some(counts) => root.bundle_admission_counted(&id, &counts),
                None => root.bundle_admission(&id),
            };
            #[cfg(not(test))]
            let admission = root.bundle_admission(&id);
            Ok(admission
                .map_err(|_| ())?
                .map(|admission| DiagnosticBundleAdmission {
                    metadata: admission.metadata,
                    progress: admission.progress,
                    projection: admission.projection,
                }))
        })
        .await
        .map_err(|_| ())?
    }
    fn idle(&self) -> Result<(), ApiError> {
        if !self.control.snapshot().accepting {
            return Err(refuse("system2AdmissionClosed"));
        }
        if matches!(
            self.control.snapshot().settlement,
            System2Settlement::Running { .. } | System2Settlement::Uncertain { .. }
        ) {
            return Err(refuse("system2Busy"));
        }
        let inner = self
            .inner
            .lock()
            .map_err(|_| refuse("system2Unavailable"))?;
        if inner
            .current
            .as_ref()
            .is_some_and(|r| r.task.as_ref().is_some_and(|t| !t.is_finished()))
        {
            return Err(refuse("system2Busy"));
        }
        Ok(())
    }
    /// Read-only admission: refuses only while a task is actually live. A quarantined
    /// coordinator (failed teardown) must not lock a historical report away.
    fn no_live_task(&self) -> Result<(), ApiError> {
        let inner = self
            .inner
            .lock()
            .map_err(|_| refuse("system2Unavailable"))?;
        if inner
            .current
            .as_ref()
            .is_some_and(|r| r.task.as_ref().is_some_and(|t| !t.is_finished()))
        {
            return Err(refuse("system2Busy"));
        }
        Ok(())
    }
    fn publish_settlement(&self, id: &str, receipt: Receipt) {
        let mut inner = self.inner.lock().expect("System-2 status poisoned");
        if let Some(record) = inner
            .current
            .as_mut()
            .filter(|r| r.metadata.operation_id == id)
        {
            record.settlement = receipt;
        }
    }
    fn status(&self) -> Result<Option<Status>, ApiError> {
        if self.storage_unavailable {
            return Err(refuse("system2EvidenceUnavailable"));
        }
        let inner = self
            .inner
            .lock()
            .map_err(|_| refuse("system2Unavailable"))?;
        if inner.selection_unavailable {
            return Err(refuse("system2SelectionRequired"));
        }
        Ok(inner.current.as_ref().map(Record::view))
    }
    fn publish_progress(&self, id: &str, receiver: watch::Receiver<OperationProgress>) {
        let mut inner = self.inner.lock().expect("System-2 status poisoned");
        if let Some(record) = inner
            .current
            .as_mut()
            .filter(|r| r.metadata.operation_id == id)
        {
            record.updates = Some(receiver);
        }
    }
    /// Updates the volatile explicit-TCP transport facts of the current operation.
    fn publish_connection(
        &self,
        id: &str,
        connection: crate::device_compare_routes::ComparisonConnection,
    ) {
        let mut inner = self.inner.lock().expect("System-2 status poisoned");
        if let Some(record) = inner
            .current
            .as_mut()
            .filter(|r| r.metadata.operation_id == id)
        {
            record.connection = Some(connection);
        }
    }
    fn publish_end(
        &self,
        id: &str,
        fallback: LocalOutcome,
        message: Option<&'static str>,
        refusal: Option<&'static str>,
    ) {
        let mut inner = self.inner.lock().expect("System-2 status poisoned");
        if let Some(record) = inner
            .current
            .as_mut()
            .filter(|r| r.metadata.operation_id == id)
        {
            if record.updates.is_none() {
                record.progress.outcome = fallback;
            }
            record.message = message;
            record.refusal = refusal;
        }
    }
    async fn wait_task(&self) {
        std::future::poll_fn(|cx| {
            let Ok(mut inner) = self.inner.lock() else {
                return std::task::Poll::Ready(());
            };
            let Some(record) = inner.current.as_mut() else {
                return std::task::Poll::Ready(());
            };
            let Some(task) = record.task.as_mut() else {
                return std::task::Poll::Ready(());
            };
            match std::future::Future::poll(std::pin::Pin::new(task), cx) {
                std::task::Poll::Pending => std::task::Poll::Pending,
                std::task::Poll::Ready(_) => {
                    record.task = None;
                    if let Some(updates) = record.updates.take() {
                        record.progress = updates.borrow().clone();
                    }
                    if matches!(
                        record.progress.outcome,
                        LocalOutcome::Running | LocalOutcome::Restoring
                    ) {
                        record.progress.outcome = LocalOutcome::Interrupted;
                        record.progress.recovery_phrases = None;
                    }
                    std::task::Poll::Ready(())
                }
            }
        })
        .await;
    }
    async fn join_finished(&self) {
        // Only take an already finished task. A timeout/waiter cancellation can
        // never detach a live future or lose its store/tunnel ownership.
        let task = {
            let mut inner = self.inner.lock().expect("System-2 status poisoned");
            inner.current.as_mut().and_then(|r| {
                if r.task.as_ref().is_some_and(JoinHandle::is_finished) {
                    if let Some(updates) = r.updates.take() {
                        r.progress = updates.borrow().clone();
                    }
                    if matches!(
                        r.progress.outcome,
                        LocalOutcome::Running | LocalOutcome::Restoring
                    ) {
                        r.progress.outcome = LocalOutcome::Interrupted;
                        r.progress.recovery_phrases = None;
                    }
                    r.task.take()
                } else {
                    None
                }
            })
        };
        if let Some(task) = task {
            let _ = task.await;
        }
    }
}
fn load_record(root: &storage::Storage, id: &str) -> std::io::Result<Record> {
    Ok(Record { metadata: root.metadata(id)?, progress: root.progress(id)?.unwrap_or_else(journalless), updates: None, task: None, control_id: id.into(), message: Some("Original retained operation; no automatic resume or retry. Recovery remains experimental best-effort."), refusal: None, settlement: Receipt::NotRecorded, connection: None })
}
/// Retained operation without a journal or observed record (lost, never written, or deleted).
fn journalless() -> OperationProgress {
    // Neither a journal nor an observed record survives: the absence of evidence is not
    // evidence that nothing was written. Uncertain, never "nothing written".
    OperationProgress {
        mutation_possible: true,
        download: DownloadFacts {
            result: DownloadResult::Unknown,
            outcome: LocalOutcome::Interrupted,
            completed_steps: 0,
            total_steps: None,
        },
        ..initial(LocalOutcome::Interrupted)
    }
}
fn binding(state: &crate::AppState, device: u32) -> Binding {
    use std::sync::atomic::Ordering;
    Binding {
        server_incarnation: state.server_incarnation.clone(),
        project_incarnation: state.project_incarnation.load(Ordering::SeqCst).to_string(),
        project_revision: state.project_revision.load(Ordering::SeqCst).to_string(),
        device_id: device,
    }
}
fn check_binding(state: &crate::AppState, expected: &Binding) -> Result<(), ApiError> {
    if &binding(state, expected.device_id) != expected {
        return Err(refuse("system2PreparationStale"));
    }
    Ok(())
}
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|_| refuse("system2Unavailable"))?
}

/// Independent lifecycle facts; no timeout result claims rollback or completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct System2Drain {
    pub outcome: System2DrainOutcome,
    pub work_outstanding: bool,
    pub second_signal: bool,
}
pub async fn drain_device_system2(
    state: &crate::AppState,
    limit: Duration,
    second_signal: impl std::future::Future<Output = ()>,
) -> System2Drain {
    state.device_system2.control.close_admission();
    let (outcome, second_signal) = tokio::select! {
        biased;
        outcome = tokio::time::timeout(limit, async {
            let outcome = state.device_system2.control.drain(limit).await;
            if matches!(&outcome, System2DrainOutcome::Settled(_)) { state.device_system2.wait_task().await; }
            outcome
        }) => (outcome.unwrap_or_else(|_| System2DrainOutcome::TimedOut(state.device_system2.control.snapshot())), false),
        () = second_signal => (System2DrainOutcome::TimedOut(state.device_system2.control.snapshot()), true),
    };
    let outstanding_task = state
        .device_system2
        .inner
        .lock()
        .map(|i| {
            i.current
                .as_ref()
                .is_some_and(|r| r.task.as_ref().is_some_and(|t| !t.is_finished()))
        })
        .unwrap_or(true);
    let work_outstanding = outstanding_task || !matches!(&outcome, System2DrainOutcome::Settled(_));
    if !work_outstanding {
        state.device_system2.join_finished().await;
    }
    System2Drain {
        outcome,
        work_outstanding,
        second_signal,
    }
}
