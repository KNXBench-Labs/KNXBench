//! The server's domain operations behind the HTTP routes.

// apps/knx-server/src/domain.rs
//! Moved from `apps/knx-desktop/src-tauri/src/lib.rs` (the web/Docker
//! deployment target, see the design doc linked from the plan this task
//! belongs to) — these functions know nothing about Tauri or HTTP, only
//! `knx-core`/`knx-app`/`knx-store`/`knx-etsproj`/`knx-projection`.
//! `routes.rs`/`fs_routes.rs` are the only places that translate them to
//! JSON.
//!
//! Two independent file formats meet here, same as before the move:
//! `open_project`/`open_project_impl` import an ETS `.knxproj` (always
//! through a throwaway in-memory store — never touches a `.knxdb` file);
//! `save_project`/`save_project_as`/`open_native_project` persist/restore
//! this app's own project state as a `.knxdb` SQLite file. Neither path
//! calls into the other.

use knx_app::project_history::SaveAsError;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64URL;
use base64::Engine as _;
use knx_app::comparison::{load_comparison_input, ComparisonInput, ComparisonInputKind};
use knx_app::{AppError, ImportOptions};
use knx_productdb::device_evaluation::{
    decompose_module_qualified, resolve_mi_authority, take_digits, EvaluationFinding, MiAuthority,
};
use knx_projection::ProjectTree;
use sha2::{Digest, Sha256};

use crate::bus::{BusSession, GatewayConnector, RealConnector};
use crate::bus_scan::LineScanSession;
use crate::load_progress::{LoadHandle, LoadOperations, LoadPhase};
use crate::session_log::{self, LogEntry, SessionLog, Severity};
use crate::CatalogueOwner;

pub struct AppState {
    pub project: Mutex<Option<knx_core::Project>>,
    /// Last project state established by a successful open, import, new, or
    /// save operation. This session-only snapshot is compared with `project`
    /// and is never written as separate `.knxdb` metadata.
    pub clean_project: Mutex<Option<knx_core::Project>>,
    /// RFC3339 timestamp (`session_log::now()`'s own format) of the last
    /// successful `save_project`/`save_project_as` *of the project currently
    /// open*, or `None` if it has not been saved since it was created,
    /// opened or imported — replacing the project resets it, so the status
    /// bar can never show a previous project's save time. Set in lockstep with `clean_project` — both
    /// are the save's authoritative record, so a failed save (or a failed
    /// autosave, which calls the exact same functions) leaves this
    /// unchanged along with it. Never derived from wall-clock elapsed time
    /// client-side; the server is the only clock the UI's status bar
    /// trusts, same reasoning as `session_log`'s own timestamps.
    pub last_saved_at: Mutex<Option<String>>,
    /// The `.knxdb` file the in-memory project was last saved to or loaded
    /// from, if any. `None` until `save_project_as`/`open_native_project`
    /// sets it; plain `save_project` requires it already set.
    /// [`crate::store_path::StorePath::known`] answers while a save holds it.
    pub store_path: crate::store_path::StorePath,
    /// Digest of `store_path` for [`ProjectTree::view_key`]. A *leaf* lock:
    /// written right after `store_path` changes and read by `tree_with_state`,
    /// it is never held while another lock is taken, so it adds no ordering.
    pub view_path_key: Mutex<Option<String>>,
    /// Opaque passthrough entries + manufacturer manifest carried by the
    /// current project, if any. `open_project` (ETS import) fills this from
    /// the throwaway in-memory store before it's dropped; `open_native_project`
    /// fills it from the `.knxdb` just loaded. Every `save_project`/
    /// `save_project_as` writes it back into the target `.knxdb` — without
    /// this, a server-side ETS import followed by Save As silently produced
    /// a `.knxdb` with empty opaque/manifest tables, since the import-time
    /// connection was never the same one Save touched (finding B1 of the
    /// since-withdrawn export-UI plan). `None` for a fresh, never-imported
    /// project. The bytes are evidence of what the source file said
    /// (ADR-0006), which the import report and diagnostics read back.
    pub opaque: Mutex<Vec<knx_store::StoredOpaqueEntry>>,
    /// Session-only memo of the parsed original topology member for the saved-folder
    /// currency check; keyed by the verified digest, never saved.
    pub folder_baselines: knx_app::saved_folder_currency::BaselineCache,
    pub manufacturer_refs: std::sync::Arc<Mutex<Vec<knx_store::ManufacturerRef>>>,
    /// Per-device parameter values the last completed download wrote
    /// (ADR-0173), bound to the open project incarnation: replaced with the
    /// project, loaded from and written to its native file, never part of
    /// `project`, its undo history or a version. A leaf lock: taken while
    /// `project` is held and released before any other lock is taken.
    pub parameter_baselines: Mutex<knx_core::commissioning::parameter_baseline::ParameterBaselines>,
    /// Live inverses or admitted native snapshot entries for undo/redo.
    /// Native open recovers the persisted stack; new/import starts a fresh one.
    pub command_stack: Mutex<knx_core::CommandStack>,
    /// Compare-and-write generation of the native recovery journal. Zero means
    /// a legacy/new project without a persisted editor workspace.
    /// Locking it waits for the background journal writer (ADR-0166).
    pub history_generation: crate::journal_writer::HistoryGeneration,
    /// What this server last wrote to the recovery journal (issue #35): the
    /// next write keeps the stack rows it proves unchanged instead of
    /// re-encoding every undo state. Correctness never depends on it being
    /// current: the store keeps a row only while its stored hash matches.
    pub persisted_history: std::sync::Arc<Mutex<Option<PersistedHistory>>>,
    /// Timings of the recent journal writes, for the diagnostic bundle (issue #35).
    pub journal_writes: std::sync::Arc<Mutex<crate::journal_write_log::RecentJournalWrites>>,
    /// (errors, warnings) from the initial import's `ImportReport`,
    /// reapplied to every tree rebuilt after a command/undo/redo — edits
    /// don't change what import lost. `(0, 0)` for a `.knxdb` native load.
    pub import_counts: Mutex<(usize, usize)>,
    /// Published under the project lock with the counters. Native files do not
    /// persist an ImportReport; their zero counters must not look measured.
    pub import_report_available: AtomicBool,
    pub import_report_historical: AtomicBool,
    /// Opaque identity for this `AppState` lifetime. It scopes snapshot
    /// revisions and bus-session counters across server restarts, but is not
    /// an authentication token and is never derived from credentials.
    pub server_incarnation: String,
    /// Monotone ordering for UI-facing snapshots. Incremented only while
    /// `project` is held, whenever project-owned state or its clean/save
    /// metadata changes; never serialized into a project file.
    pub project_revision: AtomicU64,
    /// Transient load generation; changes only after a successful project replacement.
    pub project_incarnation: AtomicU64,
    /// The shared product database, opened once at startup from
    /// `knx_productdb::default_path()`. `None` if no path could be
    /// derived or the file failed to open/migrate — never a startup error
    /// (ADR-0012: the server runs without products), but never silent
    /// either: [`Self::product_db_unavailable`] keeps the reason. A file
    /// that does not exist yet is created, so it never lands here.
    /// The managed owner wraps the connection in one mutex and tracks its
    /// generation/health; reads go through a scoped lease, mutations through
    /// the managed guard (WP-04.3 stage B, ADR-0150).
    pub product_db: Option<CatalogueOwner>,
    /// Why the user's product database is not open, when
    /// [`Self::with_user_product_db`] tried and failed (a newer schema
    /// than this build reads, an unreadable file, no location). `None`
    /// when it is open or was never asked for (tests). Routes that need
    /// products refuse with [`Self::product_db_missing`], which names it.
    pub product_db_unavailable: Option<String>,
    /// In-memory record of import diagnostics and operational feedback for
    /// this server run (T11) — never persisted, never reset by anything
    /// other than a successful `open_project`/`open_native_project`. See
    /// `session_log.rs` for the append rules every call site below follows.
    pub session_log: Mutex<SessionLog>,
    /// Opens a tunnel to a KNXnet/IP gateway (T15, design spec §3 D6) —
    /// `RealConnector` in production, `crate::fake::FakeConnector` in
    /// tests via the `AppState { connector: ..., ..Default::default() }`
    /// struct-update pattern `tests/http_product_install.rs:40-67` already
    /// uses for `product_db`. Not a `Mutex`: the trait object itself is
    /// stateless/`Sync` (it only ever opens tunnels; each open tunnel's own
    /// state lives in `bus_session` below).
    pub connector: Box<dyn GatewayConnector>,
    /// Passive filesystem-only candidate listing, independent of the live bus connector/session.
    pub serial_candidates: std::sync::Arc<dyn crate::serial_candidates::SerialCandidateScanner>,
    /// Effective tunnel endpoint mode selected at process startup.
    pub tunnel_return_path: knx_net::TunnelReturnPath,
    /// At most one open monitor session (T15, design spec §4.1: "a monitor
    /// session is ... `AppState.bus_session: Mutex<Option<BusSession>>`
    /// holds at most one"). `tokio::sync::Mutex`, not `std::sync::Mutex`
    /// (Task 3 addition, was `std::sync::Mutex` through Task 2, when
    /// nothing read or wrote it yet): `POST /api/bus/write`'s handler
    /// (`bus_routes.rs`) must hold this lock across `BusSession::send`'s
    /// own `.await` — the same tunnel a concurrent `/stop` could otherwise
    /// tear down mid-send — and a `std::sync::MutexGuard` cannot cross an
    /// `.await` (not `Send`). `POST /monitor/start` also holds it for the
    /// duration of `BusSession::start`'s `.await` on purpose: only one
    /// session may ever exist, so serializing concurrent `start` attempts
    /// through this same lock is the correct behaviour, not a cost to
    /// avoid. An `Arc` so a TCP stop can move the owned guard into the task that
    /// finishes the stop, keeping the reservation through cleanup.
    pub bus_session: std::sync::Arc<tokio::sync::Mutex<Option<BusSession>>>,
    /// Serializes the complete project-style mutation, fresh context snapshot
    /// and active-session publication. It is deliberately distinct from both
    /// `project` and `bus_session`: those two locks are acquired in separate
    /// phases and are never held together.
    #[doc(hidden)]
    pub group_address_style_publication: tokio::sync::Mutex<()>,
    /// Monotonic source of [`BusSession`] ids (T15 task 3, design spec
    /// §4.1's "session identity": "a `Uuid`-or-incrementing `id`... though
    /// this slice only ever has one [at a time]"). Starts at 1, incremented
    /// on every successful `POST /api/bus/monitor/start`, never reused —
    /// so a client that polls across a stop/restart can tell from
    /// `sessionId` alone that it is looking at a genuinely new session, not
    /// reused bookkeeping for an old one. `AtomicU64`, not behind the
    /// `bus_session` mutex: a new id is read-and-incremented once per
    /// `start`, before a `BusSession` exists to guard it, and this counter
    /// has no other state to stay consistent with.
    pub next_bus_session_id: std::sync::atomic::AtomicU64,
    /// At most one line scan, retained after completion so the final batch
    /// remains pollable until a later scan replaces it.
    pub line_scan_session: Arc<tokio::sync::Mutex<Option<LineScanSession>>>,
    pub next_line_scan_session_id: std::sync::atomic::AtomicU64,
    /// The plan last shown for a download to a device (ADR-0045 §3), kept
    /// so `POST /api/device-download/start` can prove it writes exactly
    /// that plan. Cleared once written.
    pub device_download_plan: Mutex<Option<crate::ShownDownload>>,
    /// The plug-in data adoption plan last previewed (ADR-0136 amendment),
    /// kept so apply writes exactly that plan. Taken when applied or found
    /// stale, replaced by a newer preview, dropped by cancel.
    pub plugin_data_plan: Mutex<Option<crate::ShownAdoption>>,
    /// At most one download to a device, retained after it ends so its
    /// final state stays readable. `tokio::sync::Mutex`: `start` holds it
    /// across the tunnel connect, so a second start waits and then sees
    /// the first one running.
    pub device_download: tokio::sync::Mutex<Option<crate::DeviceDownloadSession>>,
    /// At most one batch download (ADR-0172), retained after it ends so its
    /// per-device results stay readable until the next batch replaces it.
    /// While it runs it holds the download reservation, also between devices.
    pub device_download_batch: Mutex<Option<Arc<crate::DownloadBatch>>>,
    /// Plan ids, never reused; a download keeps its plan's id.
    pub next_device_download_id: std::sync::atomic::AtomicU64,
    /// The management-session timing for downloads. The Standard's figures
    /// in production; tests shorten it, the way the CLI's tests do.
    pub device_download_timing: knx_net::SessionTiming,
    /// The management-session timing for the experimental System2 download
    /// and recovery worker: the owner-approved patient profile, a local wait
    /// policy and not a standard timing. Ordinary downloads keep
    /// `device_download_timing`; tests shorten this one too.
    pub system2_timing: knx_net::SessionTiming,
    /// Read-only diagnostic cross-process lease directory (ADR-0134). `None`
    /// uses the per-user runtime location shared with `knx device diagnostics`;
    /// tests inject an owned directory so they never touch the user's lease.
    pub diagnostic_lease_dir: Option<std::path::PathBuf>,
    /// At most one individual-address programming (ADR-0046), retained
    /// after it ends so its result stays readable. `tokio::sync::Mutex` for
    /// the same reason as `device_download`.
    pub address_programming: tokio::sync::Mutex<Option<crate::AddressProgrammingSession>>,
    pub next_address_programming_id: std::sync::atomic::AtomicU64,
    /// Server-lifetime, bounded evidence for short bus actions. Never a
    /// persistent audit trail or a replacement for per-action result routes.
    pub one_shot_activity: std::sync::Arc<crate::one_shot_activity::OneShotLog>,
    /// The Standard's figures in production; tests shorten them.
    pub address_programming_timing: knx_net::SessionTiming,
    /// Quiet time between two button rounds (`ButtonWait::DEFAULT_PAUSE`
    /// in production).
    pub address_programming_pause: std::time::Duration,
    /// The single project load this server run may have in flight, and
    /// the snapshot `GET /api/project/load-progress` answers with
    /// (ADR-0023). `Arc`, not a plain field: a [`LoadHandle`] outlives the
    /// request that created it — the work runs on a blocking thread the
    /// client is free to stop waiting for.
    pub load_operations: std::sync::Arc<LoadOperations>,
    /// Root directory web-originated file access is confined to:
    /// `fs_routes.rs`'s `/api/fs/*` routes entirely, plus any *relative*
    /// path a `/api/project/*` route is given (`crate::paths`). Absolute
    /// paths — what the Tauri build's native dialogs return — bypass it by
    /// design. Irrelevant to every function in this file: the route layer
    /// has already resolved the path by the time it calls in here.
    pub data_dir: PathBuf,
    /// Serializes the read-modify-write of `settings.json`
    /// (`crate::settings`). It guards a file, not a value, which is why it
    /// holds nothing: two windows changing two different preferences at
    /// the same instant would otherwise both write back the document they
    /// read, and the later write would silently drop the earlier one.
    pub settings_lock: Mutex<()>,
    /// Serializes the read-merge-write of `achievements.json`
    /// (`crate::achievements`), for the same reason as `settings_lock`: two
    /// windows reporting at the same instant must both land.
    pub achievements_lock: Mutex<()>,
    /// Committed catalog requests by client `requestId` (DATA-03), so a
    /// resent batch replays instead of applying twice. Cleared together with
    /// the command stack whenever the open project is replaced. Lock order:
    /// after `project`.
    pub catalog_requests: Mutex<crate::catalog_requests::CatalogRequestLedger>,
    /// The one remembered legacy password's file (ADR-0094, L3), or `None`
    /// when this server has nowhere to keep one. Only
    /// [`Self::with_user_product_db`] sets it (`$XDG_CONFIG_HOME/knx/…`),
    /// so a test never reads or writes the developer's own.
    pub legacy_password: Option<knx_app::legacy::RememberedPassword>,
    /// The online product catalogues (ADR-0176), or `None` when this server has no user
    /// directories to keep an index, downloads and credentials in; only
    /// [`Self::with_user_product_db`] sets it, so a test never reaches the developer's own.
    pub online_catalogue: Option<std::sync::Arc<crate::online_catalogue::OnlineCatalogue>>,
    /// Closed by the first stop signal: from then on no route opens a new
    /// tunnel (Goal A3, KL-163). See `graceful_stop`.
    pub stop_admission: crate::StopAdmission,
    /// One process-owned job service, shared by routes, runtime workers and
    /// standalone/embedded shutdown. Never construct a second runtime owner.
    pub catalogue_jobs: std::sync::Arc<crate::catalogue_jobs::CatalogueUpdateJobs>,
    /// Actual configured System-2 task, preparation, status and durable recovery owner.
    pub device_system2: std::sync::Arc<crate::System2Service>,
    /// One JSONL recording per device operation under `data_dir/diagnostics`
    /// (DIAG-03). Disabled in the test `Default` and by `KNX_DIAGNOSTIC_RECORDING=off`.
    pub recordings: std::sync::Arc<knx_app::operation_recording::RecordingStore>,
    #[doc(hidden)]
    pub diagnostic_results: crate::device_diagnostics_routes::Results,
    #[doc(hidden)]
    pub support_results: crate::support_routes::Results,
}

impl AppState {
    /// The production state: [`Self::new`] plus the user's own product
    /// database at `knx_productdb::default_path()`, opened (and created or
    /// migrated if needed). Only the server and desktop binaries call this.
    pub fn with_user_product_db(data_dir: PathBuf) -> Self {
        let mut state = Self::with_product_db_at(data_dir, knx_productdb::default_path());
        state.legacy_password = knx_app::legacy::default_remembered_password_path()
            .map(knx_app::legacy::RememberedPassword::at);
        state.online_catalogue =
            crate::online_catalogue::OnlineCatalogue::from_environment().map(std::sync::Arc::new);
        // A user's server answers edits first and journals them after (ADR-0166).
        state.journal().run_in_background();
        state
    }

    /// The writer that journals project commands (ADR-0166).
    pub fn journal(&self) -> &crate::journal_writer::JournalWriter {
        &self.history_generation.writer
    }

    fn journal_cells(&self) -> crate::journal_writer::JournalCells {
        crate::journal_writer::JournalCells {
            generation: std::sync::Arc::clone(&self.history_generation.value),
            store_path: self.store_path.known_cell(),
            manufacturer_refs: std::sync::Arc::clone(&self.manufacturer_refs),
            persisted: std::sync::Arc::clone(&self.persisted_history),
            writes: std::sync::Arc::clone(&self.journal_writes),
        }
    }

    /// [`Self::new`] plus the product database at `path` (`None`: no
    /// location could be derived), opened, created or migrated. A file
    /// that cannot be opened — typically one a newer KNXBench already
    /// migrated past this build — leaves the server running without
    /// products and says why: on stderr, in the session log and in every
    /// refusal of a route that needs products. The file is not touched.
    pub fn with_product_db_at(data_dir: PathBuf, path: Option<PathBuf>) -> Self {
        let opened = match &path {
            Some(path) => knx_productdb::open_and_migrate(path).map_err(|error| {
                format!(
                    "the product database at {} cannot be opened: {error}",
                    path.display()
                )
            }),
            None => Err(
                "no product database location: neither XDG_DATA_HOME nor HOME is set".to_string(),
            ),
        };
        let (product_db, unavailable) = match (opened, path.clone()) {
            (Ok(products), Some(configured)) => {
                match CatalogueOwner::adopt_opened(products, configured) {
                    Ok(owner) => (Some(owner), None),
                    Err(error) => (
                        None,
                        Some(format!(
                            "the product database could not be adopted: {error}"
                        )),
                    ),
                }
            }
            (Ok(_), None) => (
                None,
                Some(
                    "no product database location: neither XDG_DATA_HOME nor HOME is set"
                        .to_string(),
                ),
            ),
            (Err(reason), _) => (None, Some(reason)),
        };
        let mut state = Self::with_product_db(data_dir, product_db);
        if let Some(reason) = &unavailable {
            eprintln!("warning: {reason}");
        }
        state.product_db_unavailable = unavailable;
        if let Some(entry) = state.product_db_log_entry() {
            state
                .session_log
                .lock()
                .expect("state mutex poisoned")
                .push(entry);
        }
        state
    }

    /// The session-log line naming why the product database is not open,
    /// if a startup attempt failed. Kept across log resets, so opening or
    /// importing a project does not hide it (see [`restart_session_log`]).
    fn product_db_log_entry(&self) -> Option<LogEntry> {
        self.product_db_unavailable.as_ref().map(|reason| LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Error,
            source: "product database".to_string(),
            message: reason.clone(),
            location: None,
            diagnostic: None,
            detail: None,
        })
    }

    /// The refusal of a route that needs the product database while none is
    /// open: the startup reason when there is one, else the plain fact.
    pub fn product_db_missing(&self) -> String {
        self.product_db_missing_or(NO_PRODUCT_DATABASE)
    }

    /// [`Self::product_db_missing`] for a refusal with its own wording: the
    /// startup reason when there is one, else `generic` unchanged.
    pub fn product_db_missing_or(&self, generic: &str) -> String {
        self.product_db_unavailable
            .clone()
            .unwrap_or_else(|| generic.to_string())
    }

    pub(crate) fn product_database_availability(&self) -> ProductDatabaseAvailability {
        if self.product_db.is_some() {
            ProductDatabaseAvailability::Open
        } else if self.product_db_unavailable.is_some() {
            ProductDatabaseAvailability::Unavailable
        } else {
            ProductDatabaseAvailability::NotConfigured
        }
    }

    /// State rooted at `data_dir` with **no** product database: nothing
    /// outside `data_dir` is opened, created or migrated, so a test built on
    /// it never depends on, or changes, the developer's own product
    /// database (AR18 review M8, re-check N4). A caller that needs products
    /// sets `product_db` itself.
    pub fn new(data_dir: PathBuf) -> Self {
        Self::with_product_db(data_dir, None)
    }

    /// [`Self::new`] with the product database given rather than opened
    /// from the user's default location.
    fn with_product_db(data_dir: PathBuf, product_db: Option<CatalogueOwner>) -> Self {
        let server_incarnation = new_server_incarnation();
        let device_system2 = std::sync::Arc::new(crate::System2Service::new(&data_dir));
        let recordings = std::sync::Arc::new(crate::operation_recordings::store(&data_dir, false));
        Self {
            device_system2,
            recordings,
            project: Mutex::new(None),
            clean_project: Mutex::new(None),
            last_saved_at: Mutex::new(None),
            store_path: Default::default(),
            view_path_key: Mutex::new(None),
            opaque: Mutex::new(Vec::new()),
            folder_baselines: Default::default(),
            manufacturer_refs: Default::default(),
            parameter_baselines: Mutex::new(Default::default()),
            command_stack: Mutex::new(knx_core::CommandStack::new()),
            history_generation: Default::default(),
            persisted_history: Default::default(),
            journal_writes: Default::default(),
            import_counts: Mutex::new((0, 0)),
            import_report_available: AtomicBool::new(true),
            import_report_historical: AtomicBool::new(false),
            server_incarnation: server_incarnation.clone(),
            project_revision: AtomicU64::new(0),
            project_incarnation: AtomicU64::new(0),
            product_db,
            product_db_unavailable: None,
            session_log: Mutex::new(SessionLog::default()),
            connector: Box::new(RealConnector::default()),
            serial_candidates: std::sync::Arc::new(crate::serial_candidates::LocalSerialCandidates),
            tunnel_return_path: knx_net::TunnelReturnPath::default(),
            bus_session: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            group_address_style_publication: tokio::sync::Mutex::new(()),
            next_bus_session_id: std::sync::atomic::AtomicU64::new(1),
            line_scan_session: Arc::new(tokio::sync::Mutex::new(None)),
            next_line_scan_session_id: std::sync::atomic::AtomicU64::new(1),
            device_download_plan: Mutex::new(None),
            device_download_batch: Mutex::new(None),
            plugin_data_plan: Mutex::new(None),
            device_download: tokio::sync::Mutex::new(None),
            diagnostic_results: Default::default(),
            support_results: Default::default(),
            next_device_download_id: std::sync::atomic::AtomicU64::new(1),
            device_download_timing: knx_net::SessionTiming::default(),
            system2_timing: knx_net::SessionTiming::patient_system2(),
            diagnostic_lease_dir: None,
            address_programming: tokio::sync::Mutex::new(None),
            next_address_programming_id: std::sync::atomic::AtomicU64::new(1),
            one_shot_activity: std::sync::Arc::new(
                crate::one_shot_activity::OneShotLog::persistent(
                    data_dir.join("activity-history.sqlite"),
                    server_incarnation,
                ),
            ),
            address_programming_timing: knx_net::SessionTiming::default(),
            address_programming_pause:
                knx_net::commissioning::programming_button_wait::ButtonWait::DEFAULT_PAUSE,
            load_operations: std::sync::Arc::new(LoadOperations::default()),
            data_dir,
            settings_lock: Mutex::new(()),
            achievements_lock: Mutex::new(()),
            catalog_requests: Mutex::new(Default::default()),
            legacy_password: None,
            online_catalogue: None,
            stop_admission: Default::default(),
            catalogue_jobs: std::sync::Arc::new(crate::catalogue_jobs::CatalogueUpdateJobs::new(
                crate::catalogue_jobs::Incarnation::mint(),
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProductDatabaseAvailability {
    Open,
    Unavailable,
    NotConfigured,
}

/// Converts the process flag value into the effective tunnel response mode.
pub fn tunnel_return_path_from_flag(value: Option<&str>) -> knx_net::TunnelReturnPath {
    let enabled = value.is_some_and(|value| {
        !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "" | "0" | "false" | "no" | "off"
        )
    });
    if enabled {
        knx_net::TunnelReturnPath::RouteBack
    } else {
        knx_net::TunnelReturnPath::LocalAddress
    }
}

impl ProductDatabaseAvailability {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Unavailable => "unavailable",
            Self::NotConfigured => "notConfigured",
        }
    }
}

/// What a route that needs products says when no product database was
/// ever asked for (tests) and no startup reason exists.
pub const NO_PRODUCT_DATABASE: &str = "no product database configured";

/// Clears the session log for a newly opened, imported or created project,
/// keeping the one line that still holds: why the product database is not
/// open. Lock order as before: only `session_log` is held.
fn restart_session_log(state: &AppState) -> std::sync::MutexGuard<'_, SessionLog> {
    let mut log = state.session_log.lock().expect("state mutex poisoned");
    log.reset();
    if let Some(entry) = state.product_db_log_entry() {
        log.push(entry);
    }
    log
}

fn new_server_incarnation() -> String {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).expect("OS randomness unavailable for server incarnation");
    B64URL.encode(bytes)
}

impl Default for AppState {
    /// Test-only convenience — production always calls `AppState::with_user_product_db`
    /// with `KNX_DATA_DIR`. Falls back to the OS temp dir so tests that
    /// never touch `/api/fs/*` don't need to care.
    ///
    /// No product database: the user's real one (`~/.local/share/knx/
    /// products.sqlite`) is neither opened, created nor migrated, so a
    /// test result never depends on what the developer happens to have
    /// installed (AR18 review M8). A test that needs products sets
    /// `product_db` itself.
    fn default() -> Self {
        let mut state = Self::with_product_db(std::env::temp_dir(), None);
        // Test conveniences never share a durable activity database.
        state.one_shot_activity = std::sync::Arc::default();
        // Nor do they leave recordings in the shared temporary directory.
        state.recordings = std::sync::Arc::new(crate::operation_recordings::store(
            &std::env::temp_dir(),
            true,
        ));
        state
    }
}

/// Fills in `tree.errors`/`tree.warnings` from `report`, keeping a genuine
/// `Severity::Error` (data actually lost or misread) distinct from
/// everything else merely worth a look — the same split
/// `apps/knx-cli/src/main.rs`'s `error_count()` draws, since `ImportReport`
/// keeps both severities in one `errors` Vec. `knx_app::import_finding_counts`
/// is the one rule, shared with a reopened project's historical report:
/// hundreds of retained manufacturer files with one shared notice count
/// once, not once per file (#7), as the session log groups them.
fn apply_report_counts(tree: &mut ProjectTree, report: &knx_etsproj::ImportReport) {
    tree.import_report_available = Some(true);
    (tree.errors, tree.warnings) = knx_app::import_finding_counts(report);
}

/// Shared by `open_project_impl` (display-only) and `open_project`
/// (display + replaces `state`'s project) so there is exactly one import
/// implementation instead of two. `product_db` is locked by the caller —
/// this function only borrows it for the duration of the import call.
type ImportedOpaqueData = (
    Vec<knx_store::StoredOpaqueEntry>,
    Vec<knx_store::ManufacturerRef>,
);

fn import_and_project(
    path: &Path,
    product_db: Option<&knx_productdb::Connection>,
    password: Option<&knx_etsproj::ProjectPassword>,
    progress: &LoadHandle,
) -> Result<
    (
        ProjectTree,
        knx_core::Project,
        ImportedOpaqueData,
        knx_etsproj::ImportReport,
    ),
    AppError,
> {
    let conn = knx_store::open_and_migrate_in_memory()?;
    let imported = knx_app::import_ets_project_with_password(
        path,
        &conn,
        ImportOptions { product_db },
        password,
        progress,
    )?;
    progress.phase(LoadPhase::BuildProjectTree);
    let mut tree = knx_projection::build_project_tree(&imported.project);
    apply_report_counts(&mut tree, &imported.report);
    // The opaque/manifest rows the import just wrote live only in `conn`,
    // which is dropped at the end of this function — read them out now so
    // a later `open_project` can carry them into `state` (see `AppState::opaque`'s
    // doc comment for why this matters).
    let mut opaque = knx_store::load_opaque(&conn)?;
    knx_app::import_evidence::capture_primary(&mut opaque, &imported.report)
        .map_err(AppError::Evidence)?;
    let manufacturer_refs = knx_store::load_manufacturer_refs(&conn)?;
    Ok((
        tree,
        imported.project,
        (opaque, manufacturer_refs),
        imported.report,
    ))
}

/// Imports `path` and projects it without touching `state` — what
/// `open_reference_project.rs` exercises directly, no server needed. Never
/// enriched from a product database: there is no `state` here to read one
/// from, and this path exists specifically for a server-free golden test
/// whose counts must stay deterministic.
pub fn open_project_impl(path: &Path) -> Result<ProjectTree, AppError> {
    let progress = detached_progress(crate::load_progress::LoadKind::Import, path);
    let outcome = import_and_project(path, None, None, &progress).map(|(tree, ..)| tree);
    match &outcome {
        Ok(_) => progress.succeed(),
        Err(e) => progress.fail(e.to_string()),
    }
    outcome
}

/// A progress handle for a caller with nobody watching. Entry points that
/// have no `AppState` — the golden-test import, the native open behind it,
/// the right-hand side of a diff — still owe the pipeline an observer, so
/// they get one wired to a registry no route can see. The handle keeps the
/// registry alive and drops it with itself.
pub(crate) fn detached_progress(kind: crate::load_progress::LoadKind, path: &Path) -> LoadHandle {
    std::sync::Arc::new(LoadOperations::default())
        .begin(kind, file_name_of(path), None)
        .expect("a fresh registry has no operation in flight")
}

/// The file name a snapshot names its source by — never the full path:
/// the browser renders this, and a path says more about the machine than
/// a progress line needs to.
pub(crate) fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

/// Imports `path`, replaces `state`'s project, and resets undo history and
/// import counts — what the `/api/project/import` route calls. Enriched
/// from `state.product_db` when one is configured (the bonus fix this
/// task adds: nothing previously wired a connection in for this path to
/// use, unlike `knx import --product-db` on the CLI). Also carries the
/// import's opaque passthrough + manufacturer manifest into `state.opaque`/
/// `state.manufacturer_refs`, so a later Save doesn't silently drop them.
pub fn open_project(
    state: &AppState,
    path: &Path,
    progress: &LoadHandle,
) -> Result<ProjectTree, String> {
    open_project_with_password(state, path, None, true, progress).map_err(|failure| failure.message)
}

/// A failed project load: the message every caller already shows, plus a
/// stable `kind` when the client can do something specific about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFailure {
    pub message: String,
    /// `Some` only for a refusal the client acts on rather than just
    /// displaying: [`PASSWORD_REQUIRED`] (ask for the project password)
    /// and [`PASSWORD_WRONG`] (ask again).
    pub kind: Option<&'static str>,
}

impl From<String> for LoadFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            kind: None,
        }
    }
}

/// [`LoadFailure::kind`] of a `.knxdb` open refused before anything was
/// written: not a KNXBench file, no such file, no saved project, or a newer
/// schema. The route answers `422`.
pub const PROJECT_NOT_OPENABLE: &str = "projectNotOpenable";
/// [`LoadFailure::kind`] of an import refused because of the file itself
/// (not a ZIP, a refused archive, not a KNX project). The route answers `422`.
pub const PROJECT_NOT_IMPORTABLE: &str = "projectNotImportable";
/// [`LoadFailure::kind`] of a protected `.knxproj` imported without a password.
pub const PASSWORD_REQUIRED: &str = "projectPasswordRequired";
/// [`LoadFailure::kind`] of a protected `.knxproj` imported with a wrong password.
pub const PASSWORD_WRONG: &str = "projectPasswordWrong";
/// [`LoadFailure::kind`] of an open or import that would throw away the
/// open project's unsaved edits (AR18 review F1). The route answers `409`;
/// resending with `discardChanges: true` is the caller's explicit consent,
/// exactly as for [`new_project_impl`].
pub const UNSAVED_CHANGES: &str = "projectUnsavedChanges";

/// Whether the open project differs from its clean snapshot — the same
/// predicate [`new_project_impl`] guards with.
fn has_unsaved_changes(state: &AppState) -> bool {
    let project = state.project.lock().expect("state mutex poisoned");
    let clean = state.clean_project.lock().expect("state mutex poisoned");
    project
        .as_ref()
        .is_some_and(|project| project_is_modified(project, clean.as_ref()))
}

/// The refusal for an open or import over unsaved edits, logged like the
/// one for a new project.
fn unsaved_changes_refusal(state: &AppState, source: &str) -> LoadFailure {
    let message = "the open project has unsaved changes; save it first or resend with \
                   discardChanges: true"
        .to_string();
    state
        .session_log
        .lock()
        .expect("state mutex poisoned")
        .push(LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Warning,
            source: source.to_string(),
            message: format!("refused to {source}: the open project has unsaved edits"),
            location: None,
            diagnostic: None,
            detail: None,
        });
    LoadFailure {
        message,
        kind: Some(UNSAVED_CHANGES),
    }
}

fn load_failure_kind(error: &AppError) -> Option<&'static str> {
    use knx_etsproj::{ContainerError, ImportFailure};
    match error {
        AppError::Import(ImportFailure::Container(ContainerError::PasswordProtected {
            ..
        })) => Some(PASSWORD_REQUIRED),
        AppError::Import(ImportFailure::Container(ContainerError::WrongPassword { .. })) => {
            Some(PASSWORD_WRONG)
        }
        // The file itself is the problem — not a ZIP, a refused archive
        // (duplicate or colliding names, over budget, a member that lies
        // about its size), not a KNX project, or a schema without a table.
        // The caller's to fix: `422`, not an internal error (AR18 re-check
        // N5; formerly the disclosed non-ZIP `500`).
        // A path that does not exist is the caller's to fix too, as it is
        // for Open (`projectNotOpenable`) — AR18 re-check round 2, N8.
        AppError::Import(ImportFailure::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            Some(PROJECT_NOT_IMPORTABLE)
        }
        AppError::Import(
            ImportFailure::Container(_)
            | ImportFailure::Detect(_)
            | ImportFailure::Parse(_)
            | ImportFailure::UnsupportedLegacyFormat { .. }
            | ImportFailure::NoKnownSchemaTable { .. },
        ) => Some(PROJECT_NOT_IMPORTABLE),
        AppError::Evidence(_) => Some(PROJECT_NOT_IMPORTABLE),
        _ => None,
    }
}

/// [`open_project`] for a `.knxproj` that may be password-protected
/// (KNOWN_LIMITATIONS §13). The password only reaches the container
/// decryptor: it is not kept in `state`, and neither the returned failure,
/// the session log nor the load-progress record carries it (container
/// errors name the nested entry, never the password).
///
/// Refuses with [`UNSAVED_CHANGES`] when the open project has unsaved edits,
/// unless `discard_changes` is set: checked before the import starts, and
/// again atomically at the replacement, so an edit made while the file was
/// being read is not lost either.
pub fn open_project_with_password(
    state: &AppState,
    path: &Path,
    password: Option<&knx_etsproj::ProjectPassword>,
    discard_changes: bool,
    progress: &LoadHandle,
) -> Result<ProjectTree, LoadFailure> {
    if !discard_changes && has_unsaved_changes(state) {
        return Err(unsaved_changes_refusal(state, "import"));
    }
    let imported = match state.product_db.as_ref() {
        Some(owner) => owner
            .with_read(|conn| import_and_project(path, Some(conn), password, progress))
            .map_err(|e| LoadFailure {
                message: format!("the product database is unavailable: {e}"),
                kind: None,
            })?,
        None => import_and_project(path, None, password, progress),
    }
    .map_err(|e| LoadFailure {
        message: e.to_string(),
        kind: load_failure_kind(&e),
    });
    let (tree, project, (opaque, manufacturer_refs), report) = match imported {
        Ok(v) => v,
        Err(failure) => {
            state
                .session_log
                .lock()
                .expect("state mutex poisoned")
                .push(LogEntry {
                    timestamp: session_log::now(),
                    severity: Severity::Error,
                    source: "import".to_string(),
                    message: failure.message.clone(),
                    location: None,
                    diagnostic: None,
                    detail: None,
                });
            return Err(failure);
        }
    };
    let mut tree = replace_unless_unsaved(
        state,
        project,
        (tree.errors, tree.warnings),
        None,
        opaque,
        manufacturer_refs,
        discard_changes,
    )
    .map_err(|UnsavedChanges| unsaved_changes_refusal(state, "import"))?;
    // Until it is saved, an imported project's local view state follows its
    // source file. View state only: a reader between the replacement and this
    // line sees no key and simply remembers nothing for that one reply.
    let import_key = view_digest(&format!("import\0{}", path.display()));
    *state.view_path_key.lock().expect("state mutex poisoned") = Some(import_key.clone());
    tree.view_key = Some(import_key);

    let mut log = restart_session_log(state);
    for entry in session_log::from_import_report(&report) {
        log.push(entry);
    }
    let counts_summary = report
        .counts
        .rows
        .iter()
        .map(|c| format!("{}: {}/{}", c.entity, c.mapped, c.read))
        .collect::<Vec<_>>()
        .join(", ");
    log.push(LogEntry {
        timestamp: session_log::now(),
        severity: Severity::Info,
        source: "import".to_string(),
        message: format!("imported {} ({counts_summary})", report.source.file_name),
        location: None,
        diagnostic: None,
        detail: None,
    });
    drop(log);

    Ok(tree)
}

/// Persists `project` to a fresh or existing `.knxdb` file at `path`,
/// overwriting whatever it held. `opaque`/`manufacturer_refs` are written
/// alongside it — empty slices are a harmless no-op insert, so a native
/// (`.knxdb`-only) project with nothing to carry costs nothing extra. This
/// is what makes a server-side ETS-import → Save-As keep its opaque
/// passthrough and manufacturer manifest data instead of silently saving
/// an empty one (final review finding B1).
pub fn save_project_as_impl(
    path: &Path,
    project: &knx_core::Project,
    opaque: &[knx_store::StoredOpaqueEntry],
    manufacturer_refs: &[knx_store::ManufacturerRef],
) -> Result<(), String> {
    let conn = knx_store::open_and_migrate(path).map_err(|e| e.to_string())?;
    // One transaction for all three (AR18 review M2).
    knx_store::save_project_with_passthrough(&conn, project, opaque, manufacturer_refs)
        .map_err(|e| e.to_string())
}

/// Shared by `open_native_project_impl` (display-only) and
/// `open_native_project` (display + replaces `state`'s project) — same
/// reasoning as `import_and_project` above. Also reads back
/// opaque/manifest rows already on disk, so `state.opaque`/
/// `state.manufacturer_refs` stay accurate after a native load too, not
/// just after an ETS import.
fn load_native(path: &Path, progress: &LoadHandle) -> Result<NativeLoad, LoadFailure> {
    // The five phases a native open really has (ADR-0023): the store open
    // (legacy migration happens only in a temporary copy), the normalized read, the
    // two passthrough reads, and the projection. Each is announced before
    // its own work, so the label names what is running.
    progress.phase(LoadPhase::OpenStore);
    let admitted = knx_store::open_existing_read_only(path).map_err(|e| {
        // A file that is not a KNXBench project, or holds none, is the
        // caller's to fix — refused (422) untouched, not a server fault
        // (AR18 review M1b/M1c).
        let kind = matches!(
            e,
            knx_store::MigrationError::ForeignDatabase
                | knx_store::MigrationError::NotFound
                | knx_store::MigrationError::NothingSaved
                | knx_store::MigrationError::FutureSchemaVersion { .. }
        )
        .then_some(PROJECT_NOT_OPENABLE);
        LoadFailure {
            message: e.to_string(),
            kind,
        }
    })?;
    let conn = admitted.conn;
    let read = conn
        .unchecked_transaction()
        .map_err(|e| LoadFailure::from(e.to_string()))?;
    progress.phase(LoadPhase::LoadStoredProject);
    let (project, allocator_repair) =
        knx_store::load_project_reporting(&read).map_err(|e| LoadFailure::from(e.to_string()))?;
    progress.phase(LoadPhase::LoadOpaque);
    let opaque = knx_store::load_opaque(&read).map_err(|e| LoadFailure::from(e.to_string()))?;
    progress.phase(LoadPhase::LoadManufacturerRefs);
    let manufacturer_refs =
        knx_store::load_manufacturer_refs(&read).map_err(|e| LoadFailure::from(e.to_string()))?;
    progress.phase(LoadPhase::BuildProjectTree);
    let recovered = knx_store::project_history::load_editor_with_trust(&read)
        .map_err(|e| LoadFailure::from(e.to_string()))?;
    // File-level, outside every history image (ADR-0173).
    let baselines = knx_store::parameter_baseline::load_all(&read)
        .map_err(|e| LoadFailure::from(e.to_string()))?;
    let (project, opaque, manufacturer_refs) = match &recovered {
        Some(history) => (
            history.working.project.clone(),
            history.working.opaque.clone(),
            history.working.manufacturer_refs.clone(),
        ),
        None => (project, opaque, manufacturer_refs),
    };
    read.commit()
        .map_err(|e| LoadFailure::from(e.to_string()))?;
    let mut tree = knx_projection::build_project_tree(&project);
    let evidence = knx_app::import_evidence::read(&opaque).map_err(|message| LoadFailure {
        message,
        kind: Some(PROJECT_NOT_OPENABLE),
    })?;
    tree.import_report_available = Some(evidence.is_some());
    tree.import_report_historical = Some(evidence.is_some());
    if let Some(evidence) = evidence {
        (tree.errors, tree.warnings) = evidence.counts();
    }
    Ok((
        tree,
        project,
        (opaque, manufacturer_refs),
        allocator_repair,
        recovered,
        baselines,
    ))
}

/// What `load_native` read: the projection, the project, its passthrough
/// data, and any id-allocator repair the load made (ADR-0039 Decision 7).
type NativeLoad = (
    ProjectTree,
    knx_core::Project,
    ImportedOpaqueData,
    Option<knx_store::AllocatorRepair>,
    Option<knx_store::project_history::EditorHistory>,
    knx_core::commissioning::parameter_baseline::ParameterBaselines,
);

/// The session-log line for an allocator repair: a warning, because the
/// file on disk held a counter below an id in use — something a pre-ADR-0039
/// build could write — and the user should know the file was inconsistent.
fn allocator_repair_log_entry(repair: &knx_store::AllocatorRepair) -> LogEntry {
    LogEntry {
        timestamp: session_log::now(),
        severity: Severity::Warning,
        source: "open".to_string(),
        message: "raised a stored id counter that was below an id already in use; \
                  no project content was changed"
            .to_string(),
        location: None,
        diagnostic: None,
        detail: Some(format!(
            "stored: {:?}\nrepaired: {:?}",
            repair.stored, repair.repaired
        )),
    }
}

/// Loads a `.knxdb` file at `path` and projects it, without touching
/// `state`. No `ImportReport` exists for a native load — nothing was
/// reinterpreted from an external format. Numeric counters remain backward-
/// compatible placeholders; `import_report_available = false` exposes their
/// unavailability rather than claiming a new compatibility assessment.
pub fn open_native_project_impl(path: &Path) -> Result<ProjectTree, String> {
    let progress = detached_progress(crate::load_progress::LoadKind::Open, path);
    let outcome = load_native(path, &progress)
        .map(|(tree, ..)| tree)
        .map_err(|failure| failure.message);
    match &outcome {
        Ok(_) => progress.succeed(),
        Err(e) => progress.fail(e.clone()),
    }
    outcome
}

/// Loads a `.knxdb` file at `path`, replaces `state`'s project, and points
/// `store_path` at it — what the `/api/project/open` route calls. Refuses
/// over unsaved edits like [`open_project_with_password`].
pub fn open_native_project(
    state: &AppState,
    path: &Path,
    discard_changes: bool,
    progress: &LoadHandle,
) -> Result<ProjectTree, LoadFailure> {
    if !discard_changes && has_unsaved_changes(state) {
        return Err(unsaved_changes_refusal(state, "open"));
    }
    let loaded = load_native(path, progress);
    let (loaded_tree, project, (opaque, manufacturer_refs), allocator_repair, recovered, baselines) =
        match loaded {
            Ok(v) => v,
            Err(failure) => {
                state
                    .session_log
                    .lock()
                    .expect("state mutex poisoned")
                    .push(LogEntry {
                        timestamp: session_log::now(),
                        severity: Severity::Error,
                        source: "open".to_string(),
                        message: failure.message.clone(),
                        location: None,
                        diagnostic: None,
                        detail: None,
                    });
                return Err(failure);
            }
        };
    // Bound to the loaded (recovered) working image that is about to be published:
    // `load_native` admitted its envelope and derived `loaded_tree`'s counters from it.
    // Computed before publication, appended only after the replacement succeeded.
    let stored_findings = knx_app::import_evidence::read(&opaque)
        .ok()
        .flatten()
        .map(|evidence| {
            crate::historical_import_log::project(
                &evidence.report,
                (loaded_tree.errors, loaded_tree.warnings),
            )
        });
    let tree = replace_unless_unsaved_with_history(
        state,
        project,
        (loaded_tree.errors, loaded_tree.warnings),
        Some(path.to_path_buf()),
        opaque,
        manufacturer_refs,
        discard_changes,
        (recovered, baselines),
    )
    .map_err(|UnsavedChanges| unsaved_changes_refusal(state, "open"))?;
    let reinstalled = reinstall_manufacturer_files(state, path, progress);

    let mut log = restart_session_log(state);
    log.push(LogEntry {
        timestamp: session_log::now(),
        severity: Severity::Info,
        source: "open".to_string(),
        message: format!("opened {}", path.display()),
        location: None,
        diagnostic: None,
        detail: None,
    });
    match stored_findings {
        Some(Ok(findings)) if !findings.is_empty() => {
            log.push(LogEntry {
                timestamp: session_log::now(),
                severity: Severity::Info,
                source: "open".to_string(),
                message: format!(
                    "restored {} import finding(s) from the stored import report; \
                     their times are those of this opening, not of the import",
                    findings.len()
                ),
                location: None,
                diagnostic: None,
                detail: None,
            });
            for entry in findings {
                log.push(entry);
            }
        }
        Some(Err(mismatch)) => log.push(LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Warning,
            source: "open".to_string(),
            message: "the stored import findings could not be listed; the counters and the \
                      full stored import report remain authoritative"
                .to_string(),
            location: None,
            diagnostic: None,
            detail: Some(mismatch),
        }),
        _ => {}
    }
    if let Some(repair) = &allocator_repair {
        log.push(allocator_repair_log_entry(repair));
    }
    for entry in reinstalled {
        log.push(entry);
    }
    drop(log);

    Ok(tree)
}

/// The only way [`new_project_impl`] can refuse: the project already open
/// has applied edits that creating a new one would throw away. Typed rather
/// than stringly so the route can answer `409 Conflict` — "you could have
/// avoided this" — instead of the blanket `400` every other in-memory
/// failure gets (see `errors.rs`'s own doc comment on that split).
#[derive(Debug, PartialEq, Eq)]
pub struct UnsavedChanges;

/// Creates an empty project in `state`, replacing whatever was open, and
/// resets every piece of per-project state `open_native_project` resets —
/// plus `store_path`, which that function *sets* and this one must clear:
/// a new project has never been saved anywhere, and leaving the previous
/// file's path behind would let the next plain Save overwrite that file
/// with this empty project.
///
/// The blank project is one [`knx_core::Installation`] and nothing else;
/// [`new_seeded_project_impl`] adds the wizard's optional starting
/// structure (ADR-0093), and only what that structure names.
/// `Command::CreateDevice` (`knx-core/src/command.rs:892-895`) needs
/// `installations.first_mut()` to exist, but takes `line: Option<LineId>`
/// and parks a device with no line in `topology.unassigned`
/// (`command.rs:906-916`), which `topology.rs:44-45` calls "valid project
/// state, not an error". So no area and no line are required to place a
/// device, and none is invented here. `info.project_id` is seeded because
/// no command in `knx-core` can set it afterwards, and an unnamed project
/// id is a hole in the provenance the import model otherwise always
/// carries.
///
/// Names are the caller's, never this layer's invention: an absent name
/// leaves the installation unnamed, exactly what the ETS mapper produces
/// for an `Installation` with no `Name` attribute
/// (`knx-etsproj/src/map.rs:564`, `unwrap_or_default()`). The localized
/// default label belongs to the frontend's message catalogue, not to a
/// hardcoded string down here.
///
/// `group_address_style` only sets the *initial* style for a brand-new
/// project — restyling one that already has group addresses is
/// `set_group_address_style_impl`'s job, not this one's, and it refuses
/// the whole restyle unless every existing address survives it
/// (`knx_core::Command::SetGroupAddressStyle`, KNOWN_LIMITATIONS.md §84).
/// An absent style here keeps `Project::new`'s own `ThreeLevel` default,
/// so every existing caller behaves exactly as before; the route above
/// refuses an unrecognised one rather than guessing.
///
/// Refuses with [`UnsavedChanges`] when the open project differs from its
/// clean snapshot, unless `discard_changes` is set. This uses the same
/// normalized content predicate published on [`ProjectTree`], independently
/// of whether the command stack currently has an undo entry.
pub fn new_project_impl(
    state: &AppState,
    name: Option<String>,
    installation_name: Option<String>,
    language: Option<String>,
    group_address_style: Option<knx_core::GroupAddressStyle>,
    discard_changes: bool,
) -> Result<ProjectTree, UnsavedChanges> {
    new_project_impl_with_pause(
        state,
        blank_project(name, installation_name, language, group_address_style),
        "created a new project with one empty installation".to_string(),
        discard_changes,
        || {},
    )
}

/// Why [`new_seeded_project_impl`] refused. In both cases the open project
/// is exactly as it was.
#[derive(Debug, PartialEq, Eq)]
pub enum NewProjectError {
    UnsavedChanges,
    /// The starting structure was refused before anything was replaced.
    InvalidSeed(knx_app::project_seed::SeedError),
}

/// The fields of a new project the wizard sends (ADR-0093). Optional
/// metadata behaves exactly as for [`new_project_impl`].
#[derive(Debug, Default)]
pub struct NewProjectSpec {
    pub name: Option<String>,
    pub installation_name: Option<String>,
    pub language: Option<String>,
    pub group_address_style: Option<knx_core::GroupAddressStyle>,
    pub seed: knx_app::project_seed::ProjectSeed,
}

/// [`new_project_impl`] plus a starting structure (ADR-0093): the seed is
/// applied to the replacement *before* the unsaved-changes guard and the
/// state replacement, through the same core commands the explorer uses. A
/// refused seed therefore replaces nothing, and an accepted one arrives
/// together with the project in one step — no undo entries, because there
/// is nothing older in this project to go back to.
pub fn new_seeded_project_impl(
    state: &AppState,
    spec: NewProjectSpec,
    discard_changes: bool,
) -> Result<ProjectTree, NewProjectError> {
    let mut replacement = blank_project(
        spec.name,
        spec.installation_name,
        spec.language,
        spec.group_address_style,
    );
    let summary = knx_app::project_seed::apply_project_seed(
        &mut replacement,
        knx_core::InstallationId(0),
        &spec.seed,
    )
    .map_err(NewProjectError::InvalidSeed)?;
    let message = if summary.is_empty() {
        "created a new project with one empty installation".to_string()
    } else {
        format!(
            "created a new project with {} area(s), {} line(s), {} building part(s) and {} group range(s)",
            summary.areas, summary.lines, summary.building_parts, summary.group_ranges
        )
    };
    new_project_impl_with_pause(state, replacement, message, discard_changes, || {})
        .map_err(|UnsavedChanges| NewProjectError::UnsavedChanges)
}

fn blank_project(
    name: Option<String>,
    installation_name: Option<String>,
    language: Option<String>,
    group_address_style: Option<knx_core::GroupAddressStyle>,
) -> knx_core::Project {
    let language = language.unwrap_or_else(|| DEFAULT_NEW_PROJECT_LANGUAGE.to_string());
    let mut replacement = knx_core::Project::new(knx_core::Language(language));
    replacement.info.project_id = new_project_id();
    replacement.info.name = name.unwrap_or_default();
    if let Some(style) = group_address_style {
        replacement.info.group_address_style = style;
    }
    replacement.installations.push(knx_core::Installation {
        id: knx_core::InstallationId(0),
        name: installation_name.unwrap_or_default(),
        default_line: None,
        multicast_address: None,
        completion: knx_core::CompletionStatus::default(),
        topology: knx_core::Topology {
            areas: Vec::new(),
            lines: Vec::new(),
            unassigned: Vec::new(),
        },
        buildings: Vec::new(),
        group_ranges: Vec::new(),
        group_addresses: Vec::new(),
        parameters: Vec::new(),
    });
    replacement
}

fn new_project_impl_with_pause(
    state: &AppState,
    replacement: knx_core::Project,
    created_message: String,
    discard_changes: bool,
    after_guard: impl FnOnce(),
) -> Result<ProjectTree, UnsavedChanges> {
    // The clean predicate and complete replacement share the same helper and
    // project lock. Any concurrent command waits there and is then applied to
    // the new project; no accepted edit can enter after the guard and vanish.
    let tree = replace_project_state_transaction(
        state,
        replacement,
        (0, 0),
        None,
        Vec::new(),
        Vec::new(),
        (None, Default::default()),
        |project, clean_project| {
            discard_changes
                || !project.is_some_and(|project| project_is_modified(project, clean_project))
        },
        after_guard,
    );
    let tree = match tree {
        Ok(tree) => tree,
        Err(UnsavedChanges) => {
            state
                .session_log
                .lock()
                .expect("state mutex poisoned")
                .push(LogEntry {
                    timestamp: session_log::now(),
                    severity: Severity::Warning,
                    source: "new".to_string(),
                    message: "refused to create a new project: the open one has unsaved edits"
                        .to_string(),
                    location: None,
                    diagnostic: None,
                    detail: None,
                });
            return Err(UnsavedChanges);
        }
    };

    let mut log = restart_session_log(state);
    log.push(LogEntry {
        timestamp: session_log::now(),
        severity: Severity::Info,
        source: "new".to_string(),
        message: created_message,
        location: None,
        diagnostic: None,
        detail: None,
    });
    drop(log);

    Ok(tree)
}

/// `StringTable`'s default language for a project nobody stated one for.
/// Matches every other `Project::new` call site in this repository; the
/// caller can say otherwise.
const DEFAULT_NEW_PROJECT_LANGUAGE: &str = "en";

/// A project id no other project shares: `P-KB-` and 128 random bits in hex.
/// The `P-` prefix follows the ids of imported `.knxproj` files (`P-0512`);
/// `KB-` marks a project created in KNXBench. Device identity across saves and
/// restores is judged within one project id (ADR-0173 §2), so two projects
/// created independently must never share one (a constant `P-0001` did).
/// The server already needs the operating system's random source to start
/// (its incarnation id); without it here there is no id worth inventing.
fn new_project_id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("operating-system random source for a new project id");
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("P-KB-{hex}")
}

/// Pushes one info entry on `Ok`, one error entry on `Err` — shared by
/// every operation that reports outcomes to the session log
/// (`save_project`/`save_project_as`/`undo_impl`/
/// `redo_impl`/`apply`/`create_device_impl`), none of which ever reset the
/// log (see `session_log.rs`'s own doc comment). `detail`, when given,
/// carries extra context the caller doesn't want duplicated into
/// `source`/`message` (e.g. a command's full `Debug` dump — see
/// `command_name` below).
fn log_outcome<T>(
    state: &AppState,
    source: &str,
    success_message: String,
    detail: Option<String>,
    result: &Result<T, String>,
) {
    let (severity, message) = match result {
        Ok(_) => (Severity::Info, success_message),
        Err(e) => (Severity::Error, e.clone()),
    };
    state
        .session_log
        .lock()
        .expect("state mutex poisoned")
        .push(LogEntry {
            timestamp: session_log::now(),
            severity,
            source: source.to_string(),
            message,
            location: None,
            detail,
            diagnostic: None,
        });
}

/// The command's own variant name (`"SetIndividualAddress"`, `"Batch"`,
/// ...) — the first token of its `Debug` form, up to the first
/// `(`/`{`/space. Cheap, and needs no match arm per `Command` variant to
/// stay in sync as `knx-core` grows new ones. Used for `source`/`message`
/// on `apply()`/`create_device_impl`'s log entries so a `Command::Batch`
/// or `Command::CreateDevice` (whose full `Debug` form can run to
/// multiple KB) doesn't get that dump stored — and rendered — twice per
/// entry; the full dump still goes into `detail` once.
fn command_name(cmd: &knx_core::Command) -> String {
    let debug = format!("{cmd:?}");
    debug
        .split(['(', '{', ' '])
        .next()
        .unwrap_or(&debug)
        .to_string()
}

/// Save As that replaces an existing native project at `path`; see
/// [`save_project_as_with`] for the form that asks first.
pub fn save_project_as(state: &AppState, path: &Path) -> Result<(), String> {
    save_project_as_with(state, path, true).map_err(|e| e.to_string())
}

/// Save As to `path`. An existing file is refused with
/// [`SaveAsError::Exists`] unless `overwrite` is set (owner request
/// 2026-10-14). That refusal is a question for the user, not a failed save,
/// so it changes nothing and is not logged; every other outcome is.
pub fn save_project_as_with(
    state: &AppState,
    path: &Path,
    overwrite: bool,
) -> Result<(), SaveAsError> {
    let previous = state
        .store_path
        .lock()
        .expect("state mutex poisoned")
        .clone();
    let result = save_editor_state(state, Some((path, overwrite)));
    if result != Err(SaveAsError::Exists) {
        log_outcome(
            state,
            "save",
            format!("saved as {}", path.display()),
            None,
            &result.clone().map_err(|e| e.to_string()),
        );
    }
    if result.is_ok() {
        carry_manufacturer_files(state, path, previous.as_deref(), "save");
    }
    result
}

/// ADR-0128 (GitHub #21): after a successful save, the file carries every
/// manufacturer file its saved manifest names, so it reopens with its
/// application programs next to any product database. Runs after the save
/// released every project lock; takes only `product_db`. A failure here
/// leaves the saved project intact and is logged, never hidden: the save
/// itself succeeded.
pub(crate) fn carry_manufacturer_files(
    state: &AppState,
    path: &Path,
    previous: Option<&Path>,
    source: &str,
) {
    let outcome = (|| {
        let target = knx_store::open_existing_and_migrate(path).map_err(|e| e.to_string())?;
        // An earlier copy can supply what this product database lacks.
        let earlier = previous
            .filter(|earlier| *earlier != path)
            .and_then(|earlier| knx_store::open_existing_read_only(earlier).ok());
        let fallbacks: Vec<&knx_store::Connection> =
            earlier.iter().map(|earlier| &earlier.conn).collect();
        let embedded = match state.product_db.as_ref() {
            Some(owner) => owner
                .with_read(|conn| {
                    knx_app::manufacturer_files::embed_into(&target, Some(conn), &fallbacks)
                        .map_err(|e| e.to_string())
                })
                .map_err(|e| format!("the product database is unavailable: {e}"))?,
            None => knx_app::manufacturer_files::embed_into(&target, None, &fallbacks)
                .map_err(|e| e.to_string()),
        };
        embedded
    })();
    let entry = match outcome {
        Ok(report) if report.unavailable.is_empty() => {
            if report.stored == 0 {
                return;
            }
            LogEntry {
                timestamp: session_log::now(),
                severity: Severity::Info,
                source: source.to_string(),
                message: format!(
                    "the project file now carries {} manufacturer file(s) itself, \
                     so it opens with its application programs on any computer",
                    report.stored
                ),
                location: None,
                diagnostic: None,
                detail: None,
            }
        }
        Ok(report) => LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Warning,
            source: source.to_string(),
            message: format!(
                "{} manufacturer file(s) of this project are not in the product database, \
                 so the project file cannot carry them; restore them from the original \
                 .knxproj (a device's Parameters tab) and save again",
                report.unavailable.len()
            ),
            location: None,
            diagnostic: None,
            detail: Some(
                report
                    .unavailable
                    .iter()
                    .map(|r| r.source_path.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
        },
        Err(message) => LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Warning,
            source: source.to_string(),
            message: "the project was saved, but its manufacturer files could not be \
                      stored in the file"
                .to_string(),
            location: None,
            diagnostic: None,
            detail: Some(message),
        },
    };
    state
        .session_log
        .lock()
        .expect("state mutex poisoned")
        .push(entry);
}

/// ADR-0128: after an open, installs into the product database whatever
/// manifest entry it lacks, from the bytes the file carries. Returns the
/// log lines; the open itself never fails because of this.
fn reinstall_manufacturer_files(
    state: &AppState,
    path: &Path,
    progress: &LoadHandle,
) -> Vec<LogEntry> {
    let entry = |severity, message: String, detail: Option<String>| LogEntry {
        timestamp: session_log::now(),
        severity,
        source: "open".to_string(),
        message,
        location: None,
        diagnostic: None,
        detail,
    };
    let refs = state
        .manufacturer_refs
        .lock()
        .expect("state mutex poisoned")
        .clone();
    let Some(owner) = state.product_db.as_ref() else {
        return Vec::new();
    };
    if refs.is_empty() {
        return Vec::new();
    }
    let carrier = match knx_store::open_existing_read_only(path) {
        Ok(carrier) => carrier,
        Err(e) => {
            return vec![entry(
                Severity::Warning,
                "could not read the manufacturer files this project file carries".to_string(),
                Some(e.to_string()),
            )]
        }
    };
    owner
        .with_legacy_mutation(
            knx_productdb::managed_catalogue::LegacyMutationKind::DirectPackage,
            |conn| -> Result<Vec<LogEntry>, std::convert::Infallible> {
                let missing = match knx_app::manufacturer_files::missing_from_products(conn, &refs) {
                    Ok(missing) if missing.is_empty() => return Ok(Vec::new()),
                    Ok(missing) => missing,
                    Err(e) => {
                        return Ok(vec![entry(
                            Severity::Warning,
                            "could not check the product database for this project's manufacturer files"
                                .to_string(),
                            Some(e.to_string()),
                        )])
                    }
                };
                let report = knx_app::manufacturer_files::reinstall_from_file(
                    conn,
                    &carrier.conn,
                    &missing,
                    progress,
                );
                let mut entries = Vec::new();
                if !report.installed.is_empty() {
                    entries.push(entry(
                        Severity::Info,
                        format!(
                            "installed {} manufacturer file(s) this project file carries into the \
                             product database",
                            report.installed.len()
                        ),
                        Some(report.installed.join("\n")),
                    ));
                }
                if !report.unavailable.is_empty() {
                    entries.push(entry(
                        Severity::Warning,
                        format!(
                            "{} manufacturer file(s) of this project are neither in the product database \
                             nor in the project file (saved by an older KNXBench); devices using them \
                             cannot show parameters until you restore them from the original .knxproj \
                             (a device's Parameters tab)",
                            report.unavailable.len()
                        ),
                        Some(
                            report
                                .unavailable
                                .iter()
                                .map(|r| r.source_path.as_str())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        ),
                    ));
                }
                for (r, reason) in &report.failed {
                    entries.push(entry(
                        Severity::Warning,
                        format!(
                            "the carried manufacturer file {} could not be installed",
                            r.source_path
                        ),
                        Some(reason.clone()),
                    ));
                }
                Ok(entries)
            },
            |result| match result {
                Ok(_) => knx_productdb::managed_catalogue::LegacySettlementHint::SuccessfulReturn,
                Err(_) => unreachable!("Infallible work cannot fail"),
            },
        )
        .map(|result| match result {
            Ok(entries) => entries,
            Err(never) => match never {},
        })
        .unwrap_or_default()
}

#[cfg(test)]
thread_local! {
    /// Runs on the saving thread while the file write would start (#36 tests).
    pub(crate) static DURING_SAVE_WRITE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

fn save_editor_state(
    state: &AppState,
    destination: Option<(&Path, bool)>,
) -> Result<(), SaveAsError> {
    if destination.is_some_and(|(path, overwrite)| !overwrite && path.symlink_metadata().is_ok()) {
        return Err(SaveAsError::Exists);
    }
    // Never hold the product owner and project locks together. Acquire exact
    // sources from a frozen input, then refuse a changed revision before writing.
    let (source_devices, source_refs, source_revision) = {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project
            .as_ref()
            .ok_or_else(|| SaveAsError::Failed("no project open".into()))?;
        (
            knx_app::catalogue_sources::device_dependencies(
                project,
                state
                    .clean_project
                    .lock()
                    .expect("state mutex poisoned")
                    .as_ref(),
            ),
            state
                .manufacturer_refs
                .lock()
                .expect("state mutex poisoned")
                .clone(),
            state.project_revision.load(Ordering::SeqCst),
        )
    };
    let acquired = match state.product_db.as_ref() {
        Some(owner) => owner
            .with_read(|conn| {
                knx_app::catalogue_sources::acquire_for_save(
                    &source_devices,
                    &source_refs,
                    Some(conn),
                )
            })
            .map_err(|e| {
                SaveAsError::Failed(format!("the product database is unavailable: {e}"))
            })?,
        None => knx_app::catalogue_sources::acquire_for_save(&source_devices, &source_refs, None),
    }
    .map_err(SaveAsError::Failed)?;
    let project_guard = state.project.lock().expect("state mutex poisoned");
    if state.project_revision.load(Ordering::SeqCst) != source_revision {
        return Err(SaveAsError::Failed(
            "project changed while acquiring catalogue sources; save again".into(),
        ));
    }
    let project = project_guard
        .as_ref()
        .ok_or_else(|| SaveAsError::Failed("no project open".to_string()))?;
    let stack_guard = state.command_stack.lock().expect("state mutex poisoned");
    let mut store_path = state.store_path.lock().expect("state mutex poisoned");
    let mut generation = state
        .history_generation
        .lock()
        .expect("state mutex poisoned");
    // Under the project lock and after the flush above: every job so far is
    // older than the state this save writes.
    let through = state.journal().sequence();
    let snapshot = knx_store::project_history::NativeSnapshot {
        project: project.clone(),
        opaque: state.opaque.lock().expect("state mutex poisoned").clone(),
        manufacturer_refs: acquired.refs.clone(),
    };
    let stack = stack_guard.clone();
    // Only Save As copies the baselines: its destination holds none of this
    // project's yet. A plain save goes to the file every settlement and mark
    // already wrote them to, so it leaves its rows alone (ADR-0173 §7).
    // Settlement takes the store path before it changes baselines, so none
    // can land between this copy and the write below.
    let baselines = destination.is_some().then(|| {
        state
            .parameter_baselines
            .lock()
            .expect("state mutex poisoned")
            .clone()
    });
    // #36: the file write takes seconds on large projects. It writes the frozen
    // copy above, so readers of the project need not wait for it. Store path and
    // generation stay held: every writer (journal write, Save As, version
    // actions, project replacement) takes one of them before writing, so none
    // can interleave, and no lock is taken below that a waiting writer holds.
    // An edit meanwhile hands over a job without a file instead of waiting for
    // the store path (`enqueue_native_working`).
    drop(stack_guard);
    drop(project_guard);
    #[cfg(test)]
    DURING_SAVE_WRITE.with(|hook| {
        if let Some(hook) = hook.borrow_mut().take() {
            hook();
        }
    });
    let new_generation = match destination {
        Some((path, overwrite)) => knx_app::project_history::save_as_with_sources(
            path,
            &snapshot,
            &stack,
            overwrite,
            &acquired.files,
            baselines.as_ref(),
        )?,
        None => knx_app::project_history::save_with_sources(
            store_path.as_deref().ok_or_else(|| {
                SaveAsError::Failed("no save location yet — use Save As".to_string())
            })?,
            &snapshot,
            &stack,
            *generation,
            &acquired.files,
            None,
        )
        .map_err(SaveAsError::Failed)?,
    };
    // The file now holds the baselines of the saved project's devices only.
    // Its id-only rule is the file's: this map was replaced with the project
    // (`replace_project_state_transaction`), and a save is admitted only at
    // the generation the server holds, so every id here names the device of
    // this project's own command history (ADR-0039 never reissues one).
    state
        .parameter_baselines
        .lock()
        .expect("state mutex poisoned")
        .retain_devices_of(&snapshot.project);
    *state
        .manufacturer_refs
        .lock()
        .expect("state mutex poisoned") = acquired.refs;
    if let Some((path, _)) = destination {
        // Set while the generation is held: a journal job handed over during
        // this write is resolved against the path under that lock.
        store_path.set(Some(path.to_path_buf()));
        *state.view_path_key.lock().expect("state mutex poisoned") = Some(view_key_of_path(path));
    }
    *generation = new_generation;
    state.journal().superseded(through);
    // The saved state is the frozen copy; a command applied while the file was
    // written stays unsaved and is journaled after this save.
    *state.clean_project.lock().expect("state mutex poisoned") = Some(snapshot.project);
    *state.last_saved_at.lock().expect("state mutex poisoned") = Some(session_log::now());
    next_project_revision(state);
    for message in acquired.warnings {
        state
            .session_log
            .lock()
            .expect("state mutex poisoned")
            .push(LogEntry {
                timestamp: session_log::now(),
                severity: Severity::Warning,
                source: "save".into(),
                message,
                location: None,
                diagnostic: None,
                detail: None,
            });
    }
    Ok(())
}

#[cfg(test)]
fn save_project_with(
    state: &AppState,
    write: impl FnOnce(
        &Path,
        &knx_core::Project,
        &[knx_store::StoredOpaqueEntry],
        &[knx_store::ManufacturerRef],
    ) -> Result<(), String>,
) -> Result<(), String> {
    // Save, Save As and whole-project replacement share the project-led
    // order documented by `replace_project_state`: project -> store path ->
    // clean baseline -> opaque -> manufacturer refs (replacement also takes
    // command stack/import counts before store path). The file path and every
    // byte written therefore belong to one project snapshot, and replacement
    // cannot land before that exact snapshot becomes the clean baseline.
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let store_path = state.store_path.lock().expect("state mutex poisoned");
    let path = store_path
        .as_deref()
        .ok_or("no save location yet — use Save As")?;
    let mut clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let mut last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let opaque = state.opaque.lock().expect("state mutex poisoned");
    let manufacturer_refs = state
        .manufacturer_refs
        .lock()
        .expect("state mutex poisoned");
    write(path, project, &opaque, &manufacturer_refs)?;
    *clean_project = Some(project.clone());
    *last_saved_at = Some(session_log::now());
    next_project_revision(state);
    Ok(())
}

pub fn save_project(state: &AppState) -> Result<(), String> {
    let result = save_editor_state(state, None).map_err(|e| e.to_string());
    log_outcome(state, "save", "saved".to_string(), None, &result);
    if result.is_ok() {
        let path = state
            .store_path
            .lock()
            .expect("state mutex poisoned")
            .clone();
        if let Some(path) = path {
            carry_manufacturer_files(state, &path, None, "save");
        }
    }
    result
}

/// Writes the live project's group addresses to `path` as "KNXBench
/// group-address CSV v1" text (`knx_csv::export_group_addresses`, design
/// §3) — the same file `resolve_new_project_path` writes for `.knxproj`
/// export, this format is entirely orthogonal to it. Never mutates the
/// project. Every warning `knx_csv` produces (today: a contested
/// `DatapointType`) is pushed into the session log individually, not just
/// returned in the response body — CLAUDE.md forbids silently discarding
/// information for being "merely" a warning.
pub fn export_group_addresses_csv_impl(
    state: &AppState,
    path: &Path,
) -> Result<knx_csv::CsvExport, String> {
    export_group_addresses_csv_from_impl(state, path, None)
}

/// [`export_group_addresses_csv_impl`] for installation `installation`
/// (MODEL-01); `None` keeps the first one. An unknown installation writes
/// nothing.
pub fn export_group_addresses_csv_from_impl(
    state: &AppState,
    path: &Path,
    installation: Option<u8>,
) -> Result<knx_csv::CsvExport, String> {
    let result = (|| -> Result<knx_csv::CsvExport, String> {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_ref().ok_or("no project open")?;
        let export = knx_csv::export_group_addresses_from(
            project,
            installation.map(knx_core::InstallationId),
        )
        .map_err(|error| error.to_string())?;
        std::fs::write(path, export.text.as_bytes()).map_err(|e| e.to_string())?;
        Ok(export)
    })();

    if let Ok(export) = &result {
        let mut log = state.session_log.lock().expect("state mutex poisoned");
        for warning in &export.warnings {
            log.push(LogEntry {
                timestamp: session_log::now(),
                severity: Severity::Warning,
                source: "csv-export".to_string(),
                message: warning.detail.clone(),
                location: warning.row.map(|row| format!("row {row}")),
                diagnostic: None,
                detail: None,
            });
        }
    }

    log_outcome(
        state,
        "csv-export",
        match &result {
            Ok(export) => format!(
                "exported group addresses to {} ({} warning(s))",
                path.display(),
                export.warnings.len()
            ),
            Err(_) => String::new(),
        },
        None,
        &result,
    );

    result
}

/// Renders the live project into one self-contained "project
/// documentation" HTML file at `path` (`knx_report::render_html`, design
/// doc `docs/superpowers/specs/2026-09-10-project-documentation-export-design.md`)
/// — never called or logged as an ETS report, because no ETS-produced
/// report sample exists anywhere in this repository to be compatible
/// with. Never mutates the project. The clock read for the document's
/// generation timestamp happens right here, nowhere inside `knx-report`
/// itself — that crate's own doc comment holds it to reading only its
/// `ReportOptions` argument, which is what keeps its tests deterministic.
/// Every warning the render found (a device in no line, an address in no
/// range, a dangling building-part parent, an orphaned communication
/// object, a dangling group link, a malformed override) is pushed into
/// the session log individually, not just returned in the response body —
/// same reasoning as `export_group_addresses_csv_impl` above.
fn documentation_options(
    state: &AppState,
    project: &knx_core::Project,
    generated_at: chrono::DateTime<chrono::Utc>,
    language: knx_report::ReportLanguage,
    sections: std::collections::BTreeSet<knx_report::ReportSection>,
) -> knx_report::ReportOptions {
    let sections_for_absent = sections.clone();
    match state.product_db.as_ref() {
        Some(owner) => owner
            .with_read(|conn| {
                Ok::<_, std::convert::Infallible>(knx_app::documentation::report_options(
                    project,
                    Some(conn),
                    generated_at,
                    language,
                    sections,
                ))
            })
            .unwrap_or_else(|_| {
                Ok(knx_app::documentation::report_options(
                    project,
                    None,
                    generated_at,
                    language,
                    sections_for_absent,
                ))
            })
            .unwrap(),
        None => {
            knx_app::documentation::report_options(project, None, generated_at, language, sections)
        }
    }
}

pub fn preview_documentation_impl(
    state: &AppState,
    language: knx_report::ReportLanguage,
    sections: std::collections::BTreeSet<knx_report::ReportSection>,
) -> Result<knx_report::HtmlReport, String> {
    let project = state
        .project
        .lock()
        .expect("state mutex poisoned")
        .clone()
        .ok_or("no project open")?;
    let options = documentation_options(state, &project, chrono::Utc::now(), language, sections);
    Ok(knx_report::render_html(&project, &options))
}

pub fn export_documentation_impl(
    state: &AppState,
    path: &Path,
    language: knx_report::ReportLanguage,
    sections: std::collections::BTreeSet<knx_report::ReportSection>,
) -> Result<knx_report::HtmlReport, String> {
    let result = (|| -> Result<knx_report::HtmlReport, String> {
        let project = state
            .project
            .lock()
            .expect("state mutex poisoned")
            .clone()
            .ok_or("no project open")?;
        let options =
            documentation_options(state, &project, chrono::Utc::now(), language, sections);
        let report = knx_report::render_html(&project, &options);
        std::fs::write(path, report.html.as_bytes()).map_err(|e| e.to_string())?;
        Ok(report)
    })();

    if let Ok(report) = &result {
        let mut log = state.session_log.lock().expect("state mutex poisoned");
        for warning in &report.warnings {
            log.push(LogEntry {
                timestamp: session_log::now(),
                severity: Severity::Warning,
                source: "doc-export".to_string(),
                message: warning.detail.clone(),
                location: Some(warning.location.clone()),
                diagnostic: None,
                detail: None,
            });
        }
    }

    log_outcome(
        state,
        "doc-export",
        match &result {
            Ok(report) => format!(
                "exported documentation to {} ({} warning(s))",
                path.display(),
                report.warnings.len()
            ),
            Err(_) => String::new(),
        },
        None,
        &result,
    );

    result
}

/// What one project comparison produced: the detected input kind, the ETS
/// import report when the right-hand side was a raw `.knxproj`, and the
/// diff itself.
pub struct ProjectDiffOutcome {
    pub input_kind: ComparisonInputKind,
    pub import_report: Option<knx_etsproj::ImportReport>,
    pub diff: knx_diff::ProjectDiff,
}

/// Why [`diff_project_impl`] did not compare.
pub enum DiffProjectError {
    /// The caller's to fix: no project open, a missing file, an unsupported
    /// extension, an input kind that disagrees with the file, or a load
    /// failure.
    Rejected(String),
    /// The `.knxproj` imported, but its report carries error-level
    /// diagnostics. A lossy import is not a comparison (same rule as
    /// `knx diff`), so the report travels back instead of a diff. Boxed:
    /// the report dwarfs the `Ok` side.
    ImportRefused(Box<knx_etsproj::ImportReport>),
}

/// Computes what changed between the server's live, possibly edited,
/// in-memory project (`left`) and the `.knxdb` or `.knxproj` file at `path`
/// (`right`) — "what would Save change", deliberately not a re-read of
/// `store_path` (design spec
/// `docs/superpowers/specs/2026-09-10-project-diff-design.md` §7). Never
/// mutates the project, never touches the session log: every import
/// diagnostic goes back in the outcome instead.
///
/// `right` is loaded through `knx_app::comparison::load_comparison_input`,
/// the same loader `knx diff` uses, so there is exactly one comparison
/// import path. That loader checks existence before anything touches
/// `knx-store`, whose `open_and_migrate` would otherwise create an empty
/// `.knxdb` for a typo'd path and report every entity in `left` as removed
/// (regression-tested in `tests/http_project_diff.rs`).
///
/// `requested_kind`, when given, must agree with the kind the extension
/// names: a caller that says `knxproj` about a `.knxdb` file is told so
/// rather than silently served the other format.
///
/// The load runs without the project lock, so a slow `.knxproj` import
/// does not stall every other route.
pub fn diff_project_impl(
    state: &AppState,
    path: &Path,
    requested_kind: Option<ComparisonInputKind>,
) -> Result<ProjectDiffOutcome, DiffProjectError> {
    let rejected = |message: String| DiffProjectError::Rejected(message);
    if state
        .project
        .lock()
        .expect("state mutex poisoned")
        .is_none()
    {
        return Err(rejected("no project open".into()));
    }
    let input_kind = ComparisonInputKind::of_path(path).ok_or_else(|| {
        rejected(format!(
            "unsupported comparison input {}; expected .knxdb or .knxproj",
            path.display()
        ))
    })?;
    if requested_kind.is_some_and(|requested| requested != input_kind) {
        return Err(rejected(format!(
            "requested input kind does not match {}",
            path.display()
        )));
    }

    let ComparisonInput {
        project: right,
        import_report,
    } = load_comparison_input(path).map_err(|e| rejected(e.to_string()))?;
    let import_report = match import_report {
        Some(report) if report.error_count() > 0 => {
            return Err(DiffProjectError::ImportRefused(Box::new(report)))
        }
        other => other,
    };

    let project = state.project.lock().expect("state mutex poisoned");
    let left = project
        .as_ref()
        .ok_or_else(|| rejected("no project open".into()))?;
    Ok(ProjectDiffOutcome {
        input_kind,
        import_report,
        diff: knx_diff::diff_projects(left, &right),
    })
}

/// Reads `path` as "KNXBench group-address CSV v1" text, plans the edit
/// against the live project (`knx_csv::parse_group_addresses` +
/// `knx_csv::plan_import`, design §4), and — unless any row is a
/// row-level error — applies the single resulting `Command::Batch` through
/// [`apply`], exactly like every other project-editing route.
///
/// Every problem and ignored column `knx_csv` reports reaches the session
/// log via [`session_log::from_csv_import_report`] before the
/// all-or-nothing decision below is even made, so a rejected file still
/// leaves its diagnostics behind — only the project itself stays
/// untouched. `Err` carries every offending row's number and detail, for
/// the route to surface as a `400` (never a `500`: a CSV a user hand-edited
/// wrong is their mistake to fix, not this server's fault).
pub struct CsvImportOutcome {
    pub tree: knx_projection::ProjectTree,
    pub report: knx_csv::CsvImportReport,
    pub applied: bool,
    /// Opaque token binding the exact CSV bytes to the current project
    /// revision. Present only when destructive operations need confirmation.
    pub confirmation_token: Option<String>,
}

pub fn import_group_addresses_csv_impl(
    state: &AppState,
    path: &Path,
    confirmation_token: Option<&str>,
) -> Result<CsvImportOutcome, String> {
    import_group_addresses_csv_into_impl(state, path, confirmation_token, None)
}

/// [`import_group_addresses_csv_impl`] into installation `installation`
/// (MODEL-01); `None` keeps the first one. The confirmation token of a
/// destructive preview also binds the installation.
pub fn import_group_addresses_csv_into_impl(
    state: &AppState,
    path: &Path,
    confirmation_token: Option<&str>,
    installation: Option<u8>,
) -> Result<CsvImportOutcome, String> {
    import_group_addresses_csv_encoded_impl(
        state,
        path,
        confirmation_token,
        installation,
        knx_csv::CsvEncoding::Utf8,
        knx_csv::CsvImportOptions::default(),
    )
}

/// [`import_group_addresses_csv_into_impl`] decoding the file in the
/// encoding and with the options the user chose (KL-038b); nothing is
/// guessed. A destructive preview's confirmation token binds the raw bytes,
/// the encoding and the options.
pub fn import_group_addresses_csv_encoded_impl(
    state: &AppState,
    path: &Path,
    confirmation_token: Option<&str>,
    installation: Option<u8>,
    encoding: knx_csv::CsvEncoding,
    options: knx_csv::CsvImportOptions,
) -> Result<CsvImportOutcome, String> {
    let installation = installation.map(knx_core::InstallationId);
    let result = (|| -> Result<CsvImportOutcome, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let text = knx_csv::decode_csv_bytes(&bytes, encoding)?;
        let planned = plan_csv_import(state, &text, installation, options)?;
        let source = CsvSource {
            bytes: &bytes,
            encoding,
            options,
        };
        apply_planned_csv_import(state, source, planned, confirmation_token)
    })();

    log_outcome(
        state,
        "csv-import",
        match &result {
            Ok(outcome) => format!(
                "{} {} (created {}, updated {}, readdressed {}, deleted {}, unchanged {}, \
                 descriptions cleared {})",
                if outcome.applied {
                    "imported"
                } else {
                    "previewed"
                },
                path.display(),
                outcome.report.created,
                outcome.report.updated,
                outcome.report.readdressed,
                outcome.report.deleted,
                outcome.report.unchanged,
                outcome.report.descriptions_cleared
            ),
            Err(_) => String::new(),
        },
        None,
        &result,
    );

    result
}

/// The raw import bytes, the encoding they were decoded with and the import
/// options, all bound into a destructive preview's confirmation token.
#[derive(Clone, Copy)]
struct CsvSource<'a> {
    bytes: &'a [u8],
    encoding: knx_csv::CsvEncoding,
    options: knx_csv::CsvImportOptions,
}

/// A CSV import plan, the project revision it was computed against and the
/// installation it targets.
struct PlannedCsvImport {
    plan: knx_csv::ImportPlan,
    revision: u64,
    installation: Option<knx_core::InstallationId>,
}

/// Parses `text` and plans it against the live project under one lock
/// acquisition, recording the revision the plan is valid for.
fn plan_csv_import(
    state: &AppState,
    text: &str,
    installation: Option<knx_core::InstallationId>,
    options: knx_csv::CsvImportOptions,
) -> Result<PlannedCsvImport, String> {
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let parsed = knx_csv::parse_group_addresses(text, project.info.group_address_style);
    Ok(PlannedCsvImport {
        plan: knx_csv::plan_import_with(project, &parsed, installation, options),
        revision: current_project_revision(state),
        installation,
    })
}

/// Logs `planned`'s diagnostics, enforces the destructive-change
/// confirmation, and applies the plan **only at the revision it was planned
/// against** (ADR-0039 Decision 4): the plan's ids, matches and range
/// placement describe that revision, so an edit in between refuses it
/// instead of applying a stale view. The user simply imports again.
fn apply_planned_csv_import(
    state: &AppState,
    source: CsvSource<'_>,
    planned: PlannedCsvImport,
    confirmation_token: Option<&str>,
) -> Result<CsvImportOutcome, String> {
    let PlannedCsvImport {
        plan,
        revision: planned_revision,
        installation,
    } = planned;
    {
        let mut log = state.session_log.lock().expect("state mutex poisoned");
        for entry in session_log::from_csv_import_report(&plan.report) {
            log.push(entry);
        }
    }

    let error_rows: Vec<String> = plan
        .report
        .problems
        .iter()
        .filter(|p| p.severity == knx_csv::Severity::Error)
        .map(|p| match p.row {
            Some(row) => format!("row {row}: {}", p.detail),
            None => p.detail.clone(),
        })
        .collect();
    if !error_rows.is_empty() {
        return Err(format!(
            "{} error(s), nothing applied: {}",
            error_rows.len(),
            error_rows.join("; ")
        ));
    }

    let destructive = !plan.report.destructive_changes.is_empty();
    let expected_token = destructive.then(|| {
        let mut hasher = Sha256::new();
        hasher.update(state.server_incarnation.as_bytes());
        hasher.update(planned_revision.to_le_bytes());
        // A preview for one installation must not confirm another one's
        // plan: the same address names different entries there.
        match installation {
            None => hasher.update([0u8]),
            Some(id) => hasher.update([1u8, id.0]),
        }
        // A preview decoded in one encoding must not confirm the other.
        hasher.update(source.encoding.label().as_bytes());
        hasher.update([0u8]);
        // A preview that clears descriptions must not confirm one that keeps
        // them, nor the other way round.
        hasher.update([u8::from(source.options.clear_blank_descriptions)]);
        hasher.update(source.bytes);
        format!("{:x}", hasher.finalize())
    });
    if destructive && confirmation_token != expected_token.as_deref() {
        if confirmation_token.is_some() {
            return Err(
                "CSV confirmation is stale or the file/project changed; preview again".to_string(),
            );
        }
        return Ok(CsvImportOutcome {
            tree: current_tree(state)?,
            report: plan.report,
            applied: false,
            confirmation_token: expected_token,
        });
    }

    // Every applied plan is bound to its planned revision, destructive or
    // not (ADR-0039 Decision 4): the id backstop would catch a colliding
    // create, but a plan whose matches or range placement went stale must
    // not apply at all.
    let (tree, applied) = match plan.command {
        Some(cmd) => (apply_at_revision(state, planned_revision, cmd)?, true),
        // Every row was `unchanged` (or the file was empty of data
        // rows) — nothing to apply, but still a successful import that
        // needs a current tree in the response.
        None => (current_tree(state)?, false),
    };
    Ok(CsvImportOutcome {
        tree,
        report: plan.report,
        applied,
        confirmation_token: None,
    })
}

/// Projects one device's detail. `Err` names the device id when it no
/// longer exists in `project` — a stale selection after an edit, for
/// instance.
pub fn device_detail_impl(
    project: &knx_core::Project,
    device_id: u32,
) -> Result<knx_projection::DeviceDetail, String> {
    knx_projection::build_device_detail(project, knx_core::DeviceId(device_id))
        .ok_or_else(|| format!("device {device_id} not found"))
}

/// Everything ISSUE-08's activation/channel overlay needs from the project,
/// gathered while only `project` is locked (same discipline as
/// [`knx_app::com_object_language::ComObjectTextInput`]). `None` when the device states no program.
struct ActivationInput {
    program_ref: String,
    stored: Vec<(String, String)>,
    module_instances: Vec<knx_core::ModuleInstance>,
    /// `ComObjectNode::id` -> (`source.ets_id`, own `ModuleInstanceId`).
    com_objects: HashMap<u32, (String, Option<knx_core::ModuleInstanceId>)>,
}

fn activation_input(
    project: &knx_core::Project,
    device: knx_core::DeviceId,
) -> Option<ActivationInput> {
    let dev = project.devices.get(device)?;
    if dev.program_ref.is_empty() {
        return None;
    }
    let (stored, module_instances) = device_parameter_inputs(project, device);
    Some(ActivationInput {
        program_ref: dev.program_ref.clone(),
        stored,
        module_instances,
        com_objects: dev
            .com_objects
            .iter()
            .filter_map(|id| project.devices.com_object(*id))
            .map(|com| (com.id.0, (com.source.ets_id.clone(), com.module_instance)))
            .collect(),
    })
}

/// A device's stored parameter values and imported `ModuleInstance`s: the
/// two project-side inputs of [`evaluate_device`], read the same way for
/// the parameter panel and the device detail.
fn device_parameter_inputs(
    project: &knx_core::Project,
    device: knx_core::DeviceId,
) -> (Vec<(String, String)>, Vec<knx_core::ModuleInstance>) {
    // Every installation, in order: a device's values live in the
    // installation that holds them (MODEL-01), not necessarily the first.
    // A value stored twice stays visible to the panel's duplicate diagnostics.
    let stored: Vec<(String, String)> = project
        .installations
        .iter()
        .flat_map(|installation| &installation.parameters)
        .filter(|p| p.device == device)
        .map(|p| (p.source.ets_id.clone(), p.raw.clone()))
        .collect();
    let module_instances: Vec<knx_core::ModuleInstance> = project
        .devices
        .module_instances()
        .filter(|m| m.device == device)
        .cloned()
        .collect();
    (stored, module_instances)
}

/// ISSUE-08: sets each communication object's product `function_text`, then
/// evaluates the device's `Dynamic` tree with the same [`evaluate_device`]
/// the parameter panel uses and sets `activation`/`channel` (which also
/// substitutes an active module object's `function_text` arguments).
/// Leaves every object `NotEvaluated` when the program is not installed or
/// has no `Dynamic` tree: nothing was evaluated, so nothing may be claimed.
fn apply_com_object_activation(
    products: &knx_productdb::Connection,
    detail: &mut knx_projection::DeviceDetail,
    input: ActivationInput,
    language: Option<&str>,
) -> Result<Option<EvaluatedTexts>, String> {
    let Some(program_id) = knx_productdb::query::resolve_program(products, &input.program_ref)
        .map_err(|e| e.to_string())?
    else {
        knx_projection::mark_product_priority_unavailable(
            &mut detail.com_objects,
            knx_projection::ProductPriorityUnavailable::ProgramNotInDatabase,
        );
        return Ok(None);
    };
    apply_function_texts(products, detail, &input, &program_id, language)?;
    let trees = knx_productdb::dynamic::load_program_trees(products, &program_id)
        .map_err(|e| e.to_string())?;
    if !trees.has_program_tree() {
        return Ok(None);
    }
    // The shared evaluation itself, not the panel's DTO wrapper: the name fill
    // below needs its instance evidence (ADR-0126).
    let evaluation = knx_productdb::device_evaluation::evaluate_device(
        products,
        &program_id,
        input.stored,
        &input.module_instances,
    )
    .map_err(|e| e.to_string())?;
    let parameters = knx_productdb::text_parameters::TextParameters::load(products, &program_id)
        .map_err(|e| e.to_string())?;
    let texts = knx_productdb::text_parameters::DeviceTexts {
        parameters: &parameters,
        evaluation: &evaluation,
        module_instances: &input.module_instances,
    };
    let by_id: HashMap<knx_core::ModuleInstanceId, &knx_core::ModuleInstance> =
        input.module_instances.iter().map(|m| (m.id, m)).collect();
    let keys: HashMap<u32, crate::com_object_activation::ComObjectKey<'_>> = input
        .com_objects
        .iter()
        .map(|(id, (ets_id, instance))| {
            use crate::com_object_activation::ObjectScope;
            let scope = match instance {
                // An own instance the project does not hold is no owner either.
                Some(own) => by_id
                    .get(own)
                    .copied()
                    .map_or(ObjectScope::UnresolvedModule, ObjectScope::Module),
                None if names_module_object(ets_id) => ObjectScope::UnresolvedModule,
                None => ObjectScope::Unscoped,
            };
            (
                *id,
                crate::com_object_activation::ComObjectKey {
                    lookup_id: knx_productdb::com_object_lookup_id(
                        &program_id,
                        ets_id,
                        instance.is_some(),
                    ),
                    scope,
                },
            )
        })
        .collect();
    let channel_texts = match language {
        Some(lang) => knx_productdb::query::channel_texts(products, &program_id, lang)
            .map_err(|e| e.to_string())?,
        None => HashMap::new(),
    };
    crate::com_object_activation::apply(
        &mut detail.com_objects,
        &keys,
        &input.module_instances,
        &evaluation.activation,
        &channel_texts,
        evaluation.stale.is_empty(),
        Some(&texts),
    )
    .map_err(|error| error.to_string())?;
    drop(keys);
    Ok(Some(EvaluatedTexts {
        program_id,
        evaluation,
        parameters,
        module_instances: input.module_instances,
    }))
}

/// Whether an object's own source id names a module object (`MD-…`), even
/// when its `ModuleInstance` was never imported: the same recognition
/// `knx_app::com_object_folders` and the saved-priority readers use.
fn names_module_object(ets_id: &str) -> bool {
    ets_id.starts_with("MD-")
}

/// What filling object names needs once the translation overlay has run
/// (ADR-0126): the evaluation [`apply_com_object_activation`] already made.
struct EvaluatedTexts {
    program_id: String,
    evaluation: knx_productdb::device_evaluation::DeviceEvaluation,
    parameters: knx_productdb::text_parameters::TextParameters,
    module_instances: Vec<knx_core::ModuleInstance>,
}

/// ADR-0126: fills each product-supplied object name's `{{0}}`, after the
/// translation overlay, and records where the inserted text came from.
fn apply_name_fill(
    detail: &mut knx_projection::DeviceDetail,
    evaluated: &EvaluatedTexts,
    input: &knx_app::com_object_text_fill::NameFillInput,
) -> Result<(), String> {
    let names: HashMap<knx_core::ComObjectInstanceId, String> = detail
        .com_objects
        .iter()
        .filter_map(|com| {
            com.name
                .clone()
                .map(|name| (knx_core::ComObjectInstanceId(com.id), name))
        })
        .collect();
    let texts = knx_productdb::text_parameters::DeviceTexts {
        parameters: &evaluated.parameters,
        evaluation: &evaluated.evaluation,
        module_instances: &evaluated.module_instances,
    };
    let filled = knx_app::com_object_text_fill::fill_object_names_with(
        &texts,
        &evaluated.program_id,
        input,
        &names,
    )?;
    for com in &mut detail.com_objects {
        if let Some(name) = filled.get(&knx_core::ComObjectInstanceId(com.id)) {
            com.name = Some(name.text.clone());
            com.name_fill = crate::com_object_activation::text_fill(name.source, &name.template);
        }
    }
    Ok(())
}

/// ISSUE-08: the product's `FunctionText` for every object, as the program
/// states it (`ComObjectRef` over `ComObject`), in `language` when
/// translated. Module placeholders stay until
/// `com_object_activation::apply` knows the object's own module scope.
fn apply_function_texts(
    products: &knx_productdb::Connection,
    detail: &mut knx_projection::DeviceDetail,
    input: &ActivationInput,
    program_id: &str,
    language: Option<&str>,
) -> Result<(), String> {
    let lookup_ids: HashMap<u32, String> = input
        .com_objects
        .iter()
        .map(|(id, (ets_id, instance))| {
            (
                *id,
                knx_productdb::com_object_lookup_id(program_id, ets_id, instance.is_some()),
            )
        })
        .collect();
    let refs: Vec<&str> = lookup_ids.values().map(String::as_str).collect();
    let views = knx_productdb::query::com_object_views(products, program_id, &refs, language)
        .map_err(|e| e.to_string())?;
    for com in &mut detail.com_objects {
        let view = lookup_ids.get(&com.id).and_then(|lookup| views.get(lookup));
        com.function_text = view.and_then(|view| view.function_text.clone());
        apply_product_priority(com, view)?;
    }
    Ok(())
}

/// WP-06 (ADR-0158 §3): an omitted saved Priority takes the product's selected
/// literal and its layer, from the same views as the function text. A saved
/// declaration is never replaced; see `docs/contracts/effective-object-priority.md`.
fn apply_product_priority(
    com: &mut knx_projection::ComObjectNode,
    view: Option<&knx_productdb::query::ComObjectView>,
) -> Result<(), String> {
    use knx_productdb::query::ValueLayer;
    use knx_projection::ProductPriorityLayer as Layer;
    let Some(view) = view else {
        knx_projection::mark_product_priority_unavailable(
            std::slice::from_mut(com),
            knx_projection::ProductPriorityUnavailable::ProductObjectNotFound,
        );
        return Ok(());
    };
    let selected = match (view.priority.as_deref(), view.priority_layer) {
        (None, _) => None,
        (Some(raw), Some(ValueLayer::Program)) => Some((raw, Layer::Program)),
        (Some(raw), Some(ValueLayer::ProgramRef)) => Some((raw, Layer::ProgramRef)),
        // The query states a layer for every present literal; never guess one.
        (Some(_), None) => return Err("product priority literal without its layer".into()),
    };
    knx_projection::apply_product_priority(com, selected);
    Ok(())
}

/// ISSUE-08: the master data's display text for the datapoint type each
/// object shows (`dpt`, else `program_dpt`), in `language` when the master
/// data translates it. An id the master data does not know keeps `None`:
/// the canonical id is still shown, and no text is invented.
fn apply_dpt_texts(
    products: &knx_productdb::Connection,
    detail: &mut knx_projection::DeviceDetail,
    language: Option<&str>,
) -> Result<(), String> {
    // (text, the stored language that answered it — AR10).
    let mut texts: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    for com in &mut detail.com_objects {
        let Some(id) = com.dpt.clone().or_else(|| com.program_dpt.clone()) else {
            continue;
        };
        if !texts.contains_key(&id) {
            let row = knx_productdb::query::datapoint_type(products, &id, language)
                .map_err(|e| e.to_string())?;
            let entry = row.map_or((None, None), |row| (row.text, row.text_language));
            texts.insert(id.clone(), entry);
        }
        let (text, text_language) = texts[&id].clone();
        com.dpt_text = text;
        com.dpt_text_language = text_language;
    }
    Ok(())
}

/// Builds one device's detail panel, overlaying two independent things from
/// the product database on top of what `device_detail_impl` alone can know:
///
/// 1. **`DeviceProductNode` resolution (T16).** Whether the device's stated
///    `product_ref`/`program_ref` resolve against an installed product
///    database is a database fact, not a translation — it is resolved
///    whenever a ref is present, `language` or not, overwriting
///    `build_device_detail`'s `NoDatabase` placeholder with `Resolved`,
///    `NoDatabase` (confirmed) or `NotInDatabase`. See
///    `knx_projection::DeviceProductNode::resolution`'s doc comment for why
///    that placeholder is safe to overwrite unconditionally.
/// 2. **Communication object `name`/`description` translation (T33 Task 2;
///    Global Constraint 2 is the invariant this guards: only a
///    `Program`/`ProgramRef`-layer value is product-supplied text, so only
///    those may be overlaid — `Instance`/`Inferred`/`UserEdit` are the
///    project's own words and are never translated).** This part alone
///    needs `language: Some(_)`.
///
/// `language: None` with no product ref stated, or no product database
/// open, issues no product-database query at all and returns
/// `device_detail_impl` with only the saved project folders added.
///
/// 3. **Saved project folders (WP-06a)**, last and without the product
///    database: read from the device's retained `GroupObjectTree` under the
///    same project lock as the detail, applied after the activation overlay
///    so an evaluated-inactive object gets no folder.
pub fn device_detail(
    state: &AppState,
    device_id: u32,
    language: Option<&str>,
) -> Result<knx_projection::DeviceDetail, String> {
    let mut folders = None;
    let mut captions = None;
    let mut currency = None;
    let mut detail = device_detail_with_product_data(
        state,
        device_id,
        language,
        &mut folders,
        &mut captions,
        &mut currency,
    )?;
    if let Some(folders) = folders {
        crate::com_object_folders::apply_project_folders(&mut detail, &folders);
    }
    if let Some(currency) = currency {
        crate::com_object_folders::apply_folder_currency(&mut detail, currency);
    }
    if let Some(captions) = captions {
        if crate::com_object_folders::apply_product_captions(&mut detail, &captions).is_err() {
            eprintln!("warning: optional product folder caption copy budget exhausted");
        }
    }
    Ok(detail)
}

fn device_detail_with_product_data(
    state: &AppState,
    device_id: u32,
    language: Option<&str>,
    folders: &mut Option<
        std::collections::BTreeMap<
            knx_core::ComObjectInstanceId,
            knx_app::com_object_folders::SavedFolder,
        >,
    >,
    captions: &mut Option<knx_productdb::com_object_folder_captions::FolderCaptions>,
    currency: &mut Option<knx_app::saved_folder_currency::SavedTreeCurrency>,
) -> Result<knx_projection::DeviceDetail, String> {
    // Step 1: lock `project` (and, in the established order, `opaque` for the
    // retained object tree); never `product_db` at the same time.
    let (mut detail, overlay_input, activation_input, name_input, caption_schema, download_input) = {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_ref().ok_or("no project open")?;
        let detail = device_detail_impl(project, device_id)?;
        *folders = knx_app::com_object_folders::FolderInput::collect(
            project,
            knx_core::DeviceId(device_id),
        )
        .map(|input| {
            let opaque = state.opaque.lock().expect("state mutex poisoned");
            let placed = knx_app::com_object_folders::saved_folders(&input, &opaque);
            // Re-read the original only when a saved Folder could be shown at all.
            let any_folder = placed
                .values()
                .any(|f| matches!(f, knx_app::com_object_folders::SavedFolder::Folder { .. }));
            if any_folder {
                *currency = knx_app::saved_folder_currency::CurrencyInput::collect(
                    project,
                    knx_core::DeviceId(device_id),
                )
                .map(|input| {
                    knx_app::saved_folder_currency::saved_tree_currency_cached(
                        input,
                        &opaque,
                        &state.folder_baselines,
                    )
                });
            }
            placed
        });
        let activation_input = activation_input(project, knx_core::DeviceId(device_id));
        let name_input = knx_app::com_object_text_fill::NameFillInput::collect(
            project,
            knx_core::DeviceId(device_id),
        );
        let overlay_input = language.and_then(|_| {
            knx_app::com_object_language::ComObjectTextInput::collect(
                project,
                knx_core::DeviceId(device_id),
            )
        });
        let caption_schema = folders.as_ref().is_some_and(|folders| folders.values().any(|folder| {
            matches!(folder, knx_app::com_object_folders::SavedFolder::Folder { path }
                if path.iter().any(|node| node.kind == knx_app::com_object_folders::TreeNodeKind::Folder))
        })).then_some(project.info.ets_schema_version);
        (
            detail,
            overlay_input,
            activation_input,
            name_input,
            caption_schema,
            crate::object_last_download::ComparisonInput::collect(
                state,
                project,
                knx_core::DeviceId(device_id),
            ),
        )
    };

    detail.last_download = Some(crate::object_last_download::last_download(
        state,
        &download_input,
    ));

    if activation_input.is_none() {
        knx_projection::mark_product_priority_unavailable(
            &mut detail.com_objects,
            knx_projection::ProductPriorityUnavailable::NoProgramReference,
        );
    }

    // T16: a product/program ref is present, so `resolution` needs a real
    // answer regardless of `language` — see this function's own doc comment.
    let needs_product_lookup = !matches!(
        detail.product.resolution,
        knx_projection::ProductResolution::NoReference
    );

    if !needs_product_lookup
        && activation_input.is_none()
        && (language.is_none() || overlay_input.is_none())
    {
        return Ok(detail);
    }

    let Some(owner) = state.product_db.as_ref() else {
        if needs_product_lookup {
            detail.product.resolution = knx_projection::ProductResolution::NoDatabase;
        }
        knx_projection::mark_product_priority_unavailable(
            &mut detail.com_objects,
            knx_projection::ProductPriorityUnavailable::NoProductDatabase,
        );
        return Ok(detail);
    };

    // Step 2: lock only `product_db` (`project`'s lock above is already
    // dropped — the two mutexes are never held at once). Shared by both
    // overlays below rather than locked twice.
    owner
        .with_read(|products| -> Result<knx_projection::DeviceDetail, String> {
            if needs_product_lookup {
                let product_ref = detail.product.product_ref.as_deref().unwrap_or_default();
                let program_ref = detail.product.program_ref.as_deref().unwrap_or_default();
                match knx_productdb::query::device_product(
                    products,
                    product_ref,
                    program_ref,
                    language,
                )
                .map_err(|e| e.to_string())?
                {
                    Some(row) => {
                        detail.product.resolution = knx_projection::ProductResolution::Resolved;
                        let details = knx_productdb::query::device_product_details(
                            products,
                            product_ref,
                            program_ref,
                        )
                        .map_err(|e| e.to_string())?
                        .into_iter()
                        .map(|section| knx_projection::ProductDetailSection {
                            kind: section.kind,
                            id: section.id,
                            fields: section
                                .fields
                                .into_iter()
                                .map(|field| knx_projection::ProductDetailField {
                                    key: field.key,
                                    value: field.value,
                                })
                                .collect(),
                        })
                        .collect();
                        detail.product.catalog = Some(knx_projection::DeviceProductCatalog {
                            details: Some(details),
                            manufacturer_id: row.manufacturer_id,
                            manufacturer_name: row.manufacturer_name,
                            product_text: row.product_text,
                            order_number: row.order_number,
                            hardware_name: row.hardware_name,
                            hardware_version: row.hardware_version,
                            hardware_serial_number: row.hardware_serial_number,
                            catalog_item_name: row.catalog_item_name,
                            catalog_item_number: row.catalog_item_number,
                            application_program_id: row.application_program_id,
                            application_name: row.application_name,
                            application_number: row.application_number,
                            application_version: row.application_version,
                            mask_version: row.mask_version,
                            product_text_language: row.product_text_language,
                            catalog_item_name_language: row.catalog_item_name_language,
                            application_name_language: row.application_name_language,
                            product_source_language: row.product_source_language,
                            catalog_item_source_language: row.catalog_item_source_language,
                            application_source_language: row.application_source_language,
                        });
                    }
                    None => {
                        detail.product.resolution =
                            knx_projection::ProductResolution::NotInDatabase;
                        detail.product.catalog = None;
                    }
                }
            }

            if let Some(schema) = caption_schema {
                use knx_productdb::com_object_folder_captions::{
                    localized_folder_captions, CaptionEvidence, CaptionIssue,
                };
                match localized_folder_captions(
                    products,
                    detail.product.product_ref.as_deref().unwrap_or_default(),
                    detail.product.program_ref.as_deref().unwrap_or_default(),
                    schema,
                    language,
                )
                .map_err(|e| e.to_string())?
                {
                    CaptionEvidence::Declared(declared) => *captions = Some(declared),
                    CaptionEvidence::Unavailable(CaptionIssue::ResourceLimit) => {
                        eprintln!(
                            "warning: optional product folder caption evidence resource limit"
                        );
                    }
                    CaptionEvidence::Unavailable(_) => {}
                }
            }
            apply_dpt_texts(products, &mut detail, language)?;
            let evaluated = match activation_input {
                Some(input) => apply_com_object_activation(products, &mut detail, input, language)?,
                None => None,
            };

            if let (Some(lang), Some(overlay_input)) = (language, overlay_input) {
                // T33/§37: the shared rule — product-layer text only, and only where a
                // translation answered; see `knx_app::com_object_language`.
                let translated = knx_app::com_object_language::translate_com_object_texts(
                    products,
                    &overlay_input,
                    lang,
                )
                .map_err(|e| e.to_string())?;
                for com in &mut detail.com_objects {
                    let Some(text) = translated.get(&knx_core::ComObjectInstanceId(com.id)) else {
                        continue;
                    };
                    if let Some(name) = &text.name {
                        com.name = Some(name.clone());
                    }
                    if let Some(description) = &text.description {
                        com.description = Some(description.clone());
                    }
                }
            }

            // ADR-0126: the name as shown, translated or not, gets its `{{0}}` filled.
            if let (Some(evaluated), Some(name_input)) = (evaluated, name_input) {
                apply_name_fill(&mut detail, &evaluated, &name_input)?;
            }

            Ok(detail)
        })
        .map_err(|e| format!("catalogue owner unavailable: {e}"))?
}

/// Rebuilds `tree` from `project` and overlays the counts/undo-redo state
/// that `build_project_tree` alone cannot know about.
pub(crate) fn tree_with_state(
    project: &knx_core::Project,
    clean_project: Option<&knx_core::Project>,
    stack: &knx_core::CommandStack,
    import_counts: (usize, usize),
    snapshot_revision: u64,
    state: &AppState,
    last_saved_at: Option<&str>,
) -> knx_projection::ProjectTree {
    let mut tree = knx_projection::build_project_tree(project);
    tree.errors = import_counts.0;
    tree.warnings = import_counts.1;
    tree.import_report_available = Some(state.import_report_available.load(Ordering::Relaxed));
    tree.import_report_historical = Some(state.import_report_historical.load(Ordering::Relaxed));
    tree.can_undo = stack.can_undo();
    tree.can_redo = stack.can_redo();
    tree.is_modified = project_is_modified(project, clean_project);
    tree.server_incarnation = Some(state.server_incarnation.clone());
    tree.snapshot_revision = Some(snapshot_revision);
    tree.project_incarnation = Some(state.project_incarnation.load(Ordering::Relaxed));
    tree.comparison_revisions = Some(
        project
            .devices
            .iter()
            .map(|d| (d.id.0, stack.comparison_revision(d.id)))
            .collect(),
    );
    tree.last_saved_at = last_saved_at.map(str::to_owned);
    tree.view_key = view_key(state);
    tree
}

/// Truncated SHA-256 over a domain-separated label, so neither a path nor a
/// project name leaves the server through `view_key`.
fn view_digest(label: &str) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(format!("knxbench-view-key-v1\0{label}").as_bytes());
    digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn view_key_of_path(path: &Path) -> String {
    view_digest(&format!("file\0{}", path.display()))
}

/// [`ProjectTree::view_key`]: the file the project was opened from, imported
/// from or saved to. Not the project id: every new project is `P-0001`.
fn view_key(state: &AppState) -> Option<String> {
    state
        .view_path_key
        .lock()
        .expect("state mutex poisoned")
        .clone()
}

pub(crate) fn current_project_revision(state: &AppState) -> u64 {
    state.project_revision.load(Ordering::Relaxed)
}

/// Called while `state.project` is held, so the number is ordered with the
/// project mutation/baseline publication it identifies. Exception: Save bumps it
/// after its file write without the project lock (#36); it still holds the store
/// path, and paths that snapshot before taking the store path recheck the revision.
pub(crate) fn next_project_revision(state: &AppState) -> u64 {
    state.project_revision.fetch_add(1, Ordering::Relaxed) + 1
}

fn project_is_modified(
    project: &knx_core::Project,
    clean_project: Option<&knx_core::Project>,
) -> bool {
    clean_project.is_none_or(|clean| !project.same_user_content_as(clean))
}

impl AppState {
    /// Whether closing now would discard edits: the same predicate the
    /// project tree publishes as `is_modified`, for a caller that cannot ask
    /// the frontend (the desktop shell after its web process died, §133).
    /// Locks `project` before `clean_project`, the order every replacement
    /// transaction uses.
    pub fn has_unsaved_changes(&self) -> bool {
        let project = self.project.lock().expect("state mutex poisoned");
        let clean_project = self.clean_project.lock().expect("state mutex poisoned");
        project
            .as_ref()
            .is_some_and(|project| project_is_modified(project, clean_project.as_ref()))
    }
}

/// The project replacement behind the unsaved-edits guard of
/// [`new_project_impl`], evaluated under the same project lock as the
/// replacement itself.
fn replace_unless_unsaved(
    state: &AppState,
    replacement: knx_core::Project,
    replacement_import_counts: (usize, usize),
    replacement_store_path: Option<PathBuf>,
    replacement_opaque: Vec<knx_store::StoredOpaqueEntry>,
    replacement_manufacturer_refs: Vec<knx_store::ManufacturerRef>,
    discard_changes: bool,
) -> Result<ProjectTree, UnsavedChanges> {
    replace_unless_unsaved_with_history(
        state,
        replacement,
        replacement_import_counts,
        replacement_store_path,
        replacement_opaque,
        replacement_manufacturer_refs,
        discard_changes,
        (None, Default::default()),
    )
}

/// What a native open recovered beside the project: its editor history and
/// the file's parameter baselines (ADR-0173). Other replacements have none.
type RecoveredState = (
    Option<knx_store::project_history::EditorHistory>,
    knx_core::commissioning::parameter_baseline::ParameterBaselines,
);

#[allow(clippy::too_many_arguments)]
fn replace_unless_unsaved_with_history(
    state: &AppState,
    replacement: knx_core::Project,
    replacement_import_counts: (usize, usize),
    replacement_store_path: Option<PathBuf>,
    replacement_opaque: Vec<knx_store::StoredOpaqueEntry>,
    replacement_manufacturer_refs: Vec<knx_store::ManufacturerRef>,
    discard_changes: bool,
    recovered: RecoveredState,
) -> Result<ProjectTree, UnsavedChanges> {
    replace_project_state_transaction(
        state,
        replacement,
        replacement_import_counts,
        replacement_store_path,
        replacement_opaque,
        replacement_manufacturer_refs,
        recovered,
        |project, clean_project| {
            discard_changes
                || !project.is_some_and(|project| project_is_modified(project, clean_project))
        },
        || {},
    )
}

/// An unconditional replacement with a hook inside the lock, for the
/// publication-order tests; production replacements go through
/// [`replace_unless_unsaved`] or [`new_project_impl`].
#[cfg(test)]
fn replace_project_state_with_pause(
    state: &AppState,
    replacement: knx_core::Project,
    replacement_import_counts: (usize, usize),
    replacement_store_path: Option<PathBuf>,
    replacement_opaque: Vec<knx_store::StoredOpaqueEntry>,
    replacement_manufacturer_refs: Vec<knx_store::ManufacturerRef>,
    while_locked_before_publication: impl FnOnce(),
) -> ProjectTree {
    replace_project_state_transaction(
        state,
        replacement,
        replacement_import_counts,
        replacement_store_path,
        replacement_opaque,
        replacement_manufacturer_refs,
        (None, Default::default()),
        |_, _| true,
        while_locked_before_publication,
    )
    .expect("unconditional project replacement cannot be refused")
}

#[allow(clippy::too_many_arguments)]
fn replace_project_state_transaction(
    state: &AppState,
    replacement: knx_core::Project,
    replacement_import_counts: (usize, usize),
    replacement_store_path: Option<PathBuf>,
    replacement_opaque: Vec<knx_store::StoredOpaqueEntry>,
    replacement_manufacturer_refs: Vec<knx_store::ManufacturerRef>,
    (recovered, replacement_baselines): RecoveredState,
    can_replace: impl FnOnce(Option<&knx_core::Project>, Option<&knx_core::Project>) -> bool,
    after_guard: impl FnOnce(),
) -> Result<ProjectTree, UnsavedChanges> {
    // Publication and readers use this one order: project -> command stack
    // -> import counts -> store path -> clean project -> opaque ->
    // manufacturer refs. Holding `project` first prevents observers, Save,
    // Save As and download from seeing any partially replaced state.
    let mut project = state.project.lock().expect("state mutex poisoned");
    let mut stack = state.command_stack.lock().expect("state mutex poisoned");
    let mut import_counts = state.import_counts.lock().expect("state mutex poisoned");
    let mut store_path = state.store_path.lock().expect("state mutex poisoned");
    let mut clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let mut last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let mut opaque = state.opaque.lock().expect("state mutex poisoned");
    let mut manufacturer_refs = state
        .manufacturer_refs
        .lock()
        .expect("state mutex poisoned");
    let mut catalog_requests = state.catalog_requests.lock().expect("state mutex poisoned");

    if !can_replace(project.as_ref(), clean_project.as_ref()) {
        return Err(UnsavedChanges);
    }
    after_guard();
    // A recorded request belongs to the project it was committed into.
    catalog_requests.clear();

    let (clean_replacement, recovered_stack, generation, trust) = match recovered {
        Some(mut history) => {
            let trust = history.take_trust();
            (
                history.baseline.project,
                knx_core::CommandStack::from_snapshot_states(history.undo, history.redo),
                history.generation,
                Some(trust),
            )
        }
        None => (replacement.clone(), knx_core::CommandStack::new(), 0, None),
    };
    state.project_incarnation.fetch_add(1, Ordering::Relaxed);
    // The opened journal's rows are exactly the recovered stack's states, so
    // even the first edit after opening re-encodes only what it changes.
    let persisted = trust.map(|trust| PersistedHistory {
        project: replacement.clone(),
        stack: recovered_stack.clone(),
        trust,
    });
    *project = Some(replacement);
    // Bound to this incarnation: a replaced project's baselines never carry over.
    *state
        .parameter_baselines
        .lock()
        .expect("state mutex poisoned") = replacement_baselines;
    *stack = recovered_stack;
    *state
        .history_generation
        .lock()
        .expect("state mutex poisoned") = generation;
    // The flush above wrote the old project's last edits; nothing of it remains
    // to write. A write that had failed held unsaved edits the user agreed to
    // discard (`can_replace`); the server log still says so.
    if let crate::journal_writer::JournalStatus::Failed { message } = state.journal().status() {
        eprintln!(
            "warning: discarded edits the journal could not write to the previous project ({message})"
        );
    }
    state.journal().superseded(state.journal().sequence());
    *state
        .persisted_history
        .lock()
        .expect("state mutex poisoned") = persisted;
    *import_counts = replacement_import_counts;
    // Only native-open replacements carry a store path. Save As sets one
    // later without replacing the live import evidence. Publish atomically.
    // Native load admitted the complete envelope before reaching publication.
    let restored_report = replacement_store_path.is_some()
        && knx_app::import_evidence::contains_primary(&replacement_opaque);
    state
        .import_report_historical
        .store(restored_report, Ordering::Relaxed);
    state.import_report_available.store(
        replacement_store_path.is_none() || restored_report,
        Ordering::Relaxed,
    );
    let path_key = replacement_store_path.as_deref().map(view_key_of_path);
    store_path.set(replacement_store_path);
    *state.view_path_key.lock().expect("state mutex poisoned") = path_key;
    *clean_project = Some(clean_replacement);
    // `last_saved_at` describes the project on screen, not the session: a
    // project that replaced the previous one (new, open, import) has not
    // been saved by this session yet, whatever the previous one had.
    *last_saved_at = None;
    *opaque = replacement_opaque;
    *manufacturer_refs = replacement_manufacturer_refs;
    Ok(tree_with_state(
        project.as_ref().expect("replacement project is present"),
        clean_project.as_ref(),
        &stack,
        *import_counts,
        next_project_revision(state),
        state,
        last_saved_at.as_deref(),
    ))
}

/// Current save metadata and tree are read under the same project lock.
#[derive(serde::Serialize)]
pub struct CurrentProject {
    #[serde(flatten)]
    pub tree: knx_projection::ProjectTree,
    pub has_store_path: bool,
}

/// Rebuilds the open project's public tree from the server's current state.
pub fn current_project_tree(state: &AppState) -> Result<CurrentProject, String> {
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    // Not the path lock: a Save holds it while it writes (#36).
    let has_store_path = state.store_path.known().is_some();
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    Ok(CurrentProject {
        tree: tree_with_state(
            project,
            clean_project.as_ref(),
            &stack,
            import_counts,
            current_project_revision(state),
            state,
            last_saved_at.as_deref(),
        ),
        has_store_path,
    })
}

/// Takes the public tree and the bus decoder/write context from the same
/// project-locked revision. Style publication uses this after its mutation so
/// an unrelated edit that completed in between is either included in both
/// snapshots or in neither, never only in the running session context.
pub(crate) fn current_project_tree_and_group_address_context(
    state: &AppState,
) -> Result<(ProjectTree, crate::bus::GroupAddressContext), String> {
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let tree = tree_with_state(
        project,
        clean_project.as_ref(),
        &stack,
        import_counts,
        current_project_revision(state),
        state,
        last_saved_at.as_deref(),
    );
    let context = crate::bus::GroupAddressContext::from_project(Some(project));
    Ok((tree, context))
}

fn current_tree(state: &AppState) -> Result<knx_projection::ProjectTree, String> {
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    let counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    Ok(tree_with_state(
        project,
        clean_project.as_ref(),
        &stack,
        counts,
        current_project_revision(state),
        state,
        last_saved_at.as_deref(),
    ))
}

fn persist_native_working(
    state: &AppState,
    project: &knx_core::Project,
    stack: &knx_core::CommandStack,
) -> Result<(), String> {
    persist_native_working_reported(state, project, stack, &[]).map(|_| ())
}

/// [`persist_native_working`] that also says whether a file was written:
/// `false` is a project without a store path, which has nothing to persist.
/// `baselines` are parameter baseline edits written in the same transaction
/// as the journal (ADR-0173 §7); the caller applies them in memory after a
/// success, and for a project without a file.
fn persist_native_working_reported(
    state: &AppState,
    project: &knx_core::Project,
    stack: &knx_core::CommandStack,
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
) -> Result<bool, String> {
    let started = std::time::Instant::now();
    let path = state.store_path.lock().expect("state mutex poisoned");
    persist_native_working_held(state, &path, started, (project, stack), baselines)
}

/// [`persist_native_working_reported`] with the store path already held by the
/// caller; `started` is when the caller began waiting for it.
fn persist_native_working_held(
    state: &AppState,
    path: &crate::store_path::StorePathGuard<'_>,
    started: std::time::Instant,
    (project, stack): (&knx_core::Project, &knx_core::CommandStack),
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
) -> Result<bool, String> {
    let Some(path) = path.as_deref() else {
        return Ok(false);
    };
    let mut report = knx_store::project_history::JournalWriteReport::default();
    // Waiting for the store path counts in the total, as the caller waited too.
    report.phase("storeWait", started);
    // Read before the write: the state written is at least this new.
    let through = state.journal().sequence();
    let result = write_native_journal(state, path, (project, stack), &mut report, baselines);
    state
        .journal_writes
        .lock()
        .expect("state mutex poisoned")
        .record(crate::journal_write_log::JournalWriteRecord {
            at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            total: started.elapsed(),
            ok: result.is_ok(),
            report,
        });
    if result.is_ok() {
        // The newest state is in the file; an older pending one must not follow it.
        state.journal().superseded(through);
    }
    result.map(|()| true)
}

/// Runs a failed background journal write again with the current state, not
/// the one that failed: another writer may have stored newer content since.
/// Under the project lock, as every synchronous journal writer runs.
pub fn retry_journal(state: &AppState) {
    let project = state.project.lock().expect("state mutex poisoned");
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    state.journal().clear_failure();
    if let Some(project) = project.as_ref() {
        // A refusal here is impossible: the failure was just cleared.
        let _ = enqueue_native_working(state, project, &stack);
    }
}

/// Hands the newest state of an acknowledged project command to the
/// background journal writer (ADR-0166). Refused while its last write failed.
/// While a Save holds the store path to write its file (#36), the job names no
/// file: the writer resolves it once the save has finished (see
/// [`crate::journal_writer::JournalJob::path`]), so the caller never waits for
/// the write while it holds the project.
fn enqueue_native_working(
    state: &AppState,
    project: &knx_core::Project,
    stack: &knx_core::CommandStack,
) -> Result<(), String> {
    let path = match state.store_path.lock_if_free() {
        Some(held) => match held.clone() {
            Some(path) => Some(path),
            None => return Ok(()),
        },
        None => None,
    };
    state.journal().refuse_if_failed()?;
    let snapshot = knx_store::project_history::NativeSnapshot {
        project: project.clone(),
        opaque: state.opaque.lock().expect("state mutex poisoned").clone(),
        manufacturer_refs: state
            .manufacturer_refs
            .lock()
            .expect("state mutex poisoned")
            .clone(),
    };
    state.journal().enqueue(crate::journal_writer::JournalJob {
        sequence: 0,
        path,
        snapshot,
        stack: stack.clone(),
        cells: state.journal_cells(),
    });
    Ok(())
}

/// The journal write of [`persist_native_working_reported`], reporting its phases.
fn write_native_journal(
    state: &AppState,
    path: &std::path::Path,
    (project, stack): (&knx_core::Project, &knx_core::CommandStack),
    report: &mut knx_store::project_history::JournalWriteReport,
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
) -> Result<(), String> {
    let started = std::time::Instant::now();
    let mut generation = state
        .history_generation
        .lock()
        .expect("state mutex poisoned");
    let snapshot = knx_store::project_history::NativeSnapshot {
        project: project.clone(),
        opaque: state.opaque.lock().expect("state mutex poisoned").clone(),
        manufacturer_refs: state
            .manufacturer_refs
            .lock()
            .expect("state mutex poisoned")
            .clone(),
    };
    let mut persisted = state
        .persisted_history
        .lock()
        .expect("state mutex poisoned");
    // A failed write leaves no claim about the file: the next one rewrites fully.
    let trust = persisted.take().map_or_else(Default::default, |earlier| {
        earlier.into_trust(project, stack)
    });
    report.phase("prepare", started);
    let (next, trust) = knx_app::project_history::persist_working_trusting(
        path,
        &snapshot,
        stack,
        (*generation, &trust),
        report,
        baselines,
    )?;
    *generation = next;
    let started = std::time::Instant::now();
    *persisted = Some(PersistedHistory::new(project.clone(), stack.clone(), trust));
    report.phase("retain", started);
    Ok(())
}

/// The project, stack and journal knowledge of this server's last journal
/// write: stored row hashes, retained context and saved baseline (ADR-0165).
/// Holds full copies of the project, stack and retained context, so the
/// history occupies memory about twice and the retained context once more.
pub struct PersistedHistory {
    project: knx_core::Project,
    stack: knx_core::CommandStack,
    pub(crate) trust: knx_store::project_history::JournalTrust,
}

impl PersistedHistory {
    pub(crate) fn new(
        project: knx_core::Project,
        stack: knx_core::CommandStack,
        trust: knx_store::project_history::JournalTrust,
    ) -> Self {
        Self {
            project,
            stack,
            trust,
        }
    }

    /// Consumes the cache into the knowledge still valid for `stack` over `project`: stored rows below
    /// the prefix both histories provably share, and the retained context and
    /// baseline, which the store checks against the file itself.
    pub(crate) fn into_trust(
        self,
        project: &knx_core::Project,
        stack: &knx_core::CommandStack,
    ) -> knx_store::project_history::JournalTrust {
        let shared = stack.shared_snapshot_prefix(project, &self.stack, &self.project);
        let rows = &self.trust.rows;
        let rows = knx_store::project_history::StackRows {
            undo: rows.undo[..shared.undo.min(rows.undo.len())].to_vec(),
            redo: rows.redo[..shared.redo.min(rows.redo.len())].to_vec(),
        };
        self.trust.with_rows(rows)
    }
}

/// Applies `mutation` to copies and publishes them once journaled: written before
/// on a synchronous server, handed to the background writer on a user's server
/// (ADR-0166), which refuses while its last write failed.
fn durable_mutation<T>(
    state: &AppState,
    project: &mut knx_core::Project,
    stack: &mut knx_core::CommandStack,
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
    mutation: impl FnOnce(&mut knx_core::Project, &mut knx_core::CommandStack) -> Result<T, String>,
) -> Result<T, String> {
    let mut candidate = project.clone();
    let mut candidate_stack = stack.clone();
    let result = mutation(&mut candidate, &mut candidate_stack)?;
    let baselines = effective_baseline_edits(state, baselines);
    if !baselines.is_empty() {
        // Baseline edits ride the same transaction as the journal, so they
        // are written now, never handed to the background writer.
        persist_native_working_reported(state, &candidate, &candidate_stack, &baselines)?;
        apply_baseline_edits(state, &baselines);
    } else if state.journal().is_background() {
        enqueue_native_working(state, &candidate, &candidate_stack)?;
    } else {
        persist_native_working(state, &candidate, &candidate_stack)?;
    }
    *project = candidate;
    *stack = candidate_stack;
    Ok(result)
}

/// The edits of `edits` that change anything: removing a baseline the
/// server does not hold is dropped, so a manual mark of a device without one
/// keeps the ordinary (background) journal path of ADR-0166. The file holds
/// no baseline the server lacks: every one reached both together. Called
/// while `project` is held, so no settlement records one in between.
fn effective_baseline_edits(
    state: &AppState,
    edits: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
) -> Vec<knx_core::commissioning::parameter_baseline::BaselineEdit> {
    if edits.is_empty() {
        return Vec::new();
    }
    let held = state
        .parameter_baselines
        .lock()
        .expect("state mutex poisoned");
    edits
        .iter()
        .filter(|edit| held.would_change(edit))
        .cloned()
        .collect()
}

/// Applies persisted (or, without a file, session-only) baseline edits to
/// the baselines the server holds. Called while `project` is held.
fn apply_baseline_edits(
    state: &AppState,
    edits: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
) {
    if edits.is_empty() {
        return;
    }
    let mut baselines = state
        .parameter_baselines
        .lock()
        .expect("state mutex poisoned");
    for edit in edits {
        baselines.apply(edit);
    }
}

/// What a bus write did to the programming belief, for the session log.
pub(crate) struct Settled {
    pub message: String,
    /// Correlation shown with the entry (e.g. `download 7`); never a cause.
    pub detail: Option<String>,
    /// Whether the project or its history changed; a message alone is only
    /// logged.
    pub changed: bool,
    /// Parameter baseline edits of the settlement (`apply_settlement`),
    /// persisted with the flags and applied only if that succeeds.
    pub baselines: Vec<knx_core::commissioning::parameter_baseline::BaselineEdit>,
}

/// What `settle_programming` did, as it happened. Callers that only want the
/// effect on the project ignore it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettleOutcome {
    /// No project was open.
    NoProject,
    /// Another project was opened, created or imported since the write began.
    OtherProject,
    /// The settler found nothing to settle (for example the device is gone).
    Declined,
    /// The settler only logged; the project did not change.
    LoggedOnly,
    /// Applied and written to the project file.
    Persisted,
    /// Applied in memory; the project has no file to write.
    SessionOnly,
    /// Not applied: the project file could not be written.
    PersistFailed,
}

/// Applies a bus write's effect on the programming belief (ADR-0129). A
/// write is not an edit: no undo step, but the change is persisted like one
/// and published as a new revision. Skipped, and logged, when another
/// project was opened, created or imported since the write began.
///
/// A settlement records a hardware fact, so a running Save never refuses it;
/// it waits for that Save without holding the project, then starts over (WP-31).
pub(crate) fn settle_programming(
    state: &AppState,
    incarnation: u64,
    source: &str,
    settle: impl FnOnce(&mut knx_core::Project, &mut knx_core::CommandStack) -> Option<Settled>,
) -> SettleOutcome {
    let started = std::time::Instant::now();
    loop {
        let mut lock = state.project.lock().expect("state mutex poisoned");
        let Some(project) = lock.as_mut() else {
            return SettleOutcome::NoProject;
        };
        if state.project_incarnation.load(Ordering::Relaxed) != incarnation {
            log_outcome::<()>(
                state,
                source,
                "Programming state not updated: another project is open now".into(),
                None,
                &Ok(()),
            );
            return SettleOutcome::OtherProject;
        }
        let mut stack = state.command_stack.lock().expect("state mutex poisoned");
        // Busy only while a Save writes (the probe `lock_unless_saving` uses). Wait
        // for it with nothing held: taking the project under the path would
        // reverse the Save's lock order. The settlement is computed afresh after.
        let Some(path) = state.store_path.lock_if_free() else {
            drop(stack);
            drop(lock);
            drop(state.store_path.lock().expect("state mutex poisoned"));
            continue;
        };
        let mut candidate = project.clone();
        let mut candidate_stack = stack.clone();
        let Some(settled) = settle(&mut candidate, &mut candidate_stack) else {
            return SettleOutcome::Declined;
        };
        let (outcome, result) = if settled.changed {
            let persisted = persist_native_working_held(
                state,
                &path,
                started,
                (&candidate, &candidate_stack),
                &settled.baselines,
            );
            drop(path);
            match persisted {
                Ok(written) => {
                    *project = candidate;
                    *stack = candidate_stack;
                    apply_baseline_edits(state, &settled.baselines);
                    next_project_revision(state);
                    let outcome = if written {
                        SettleOutcome::Persisted
                    } else {
                        SettleOutcome::SessionOnly
                    };
                    (outcome, Ok(()))
                }
                Err(error) => (SettleOutcome::PersistFailed, Err(error)),
            }
        } else {
            (SettleOutcome::LoggedOnly, Ok(()))
        };
        log_outcome(state, source, settled.message, settled.detail, &result);
        return outcome;
    }
}

fn apply(state: &AppState, cmd: knx_core::Command) -> Result<knx_projection::ProjectTree, String> {
    apply_with_expected_revision(state, None, cmd)
}

fn apply_at_revision(
    state: &AppState,
    expected_revision: u64,
    cmd: knx_core::Command,
) -> Result<knx_projection::ProjectTree, String> {
    apply_with_expected_revision(state, Some(expected_revision), cmd)
}

pub(crate) struct RenameExpectation {
    pub server_incarnation: String,
    pub snapshot_revision: u64,
    pub expected_name: String,
    pub project_incarnation: u64,
}
#[derive(Debug)]
pub(crate) enum RenameError {
    Conflict(String),
    Invalid(String),
    Failure(String),
}
impl fmt::Display for RenameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict(s) | Self::Invalid(s) | Self::Failure(s) => f.write_str(s),
        }
    }
}
pub(crate) fn rename_impl(
    state: &AppState,
    cmd: knx_core::Command,
    expectation: RenameExpectation,
) -> Result<ProjectTree, RenameError> {
    apply_guarded(state, None, cmd, Some(expectation))
}

fn apply_with_expected_revision(
    state: &AppState,
    expected_revision: Option<u64>,
    cmd: knx_core::Command,
) -> Result<knx_projection::ProjectTree, String> {
    apply_guarded(state, expected_revision, cmd, None).map_err(|e| e.to_string())
}

fn apply_guarded(
    state: &AppState,
    expected_revision: Option<u64>,
    cmd: knx_core::Command,
    rename: Option<RenameExpectation>,
) -> Result<ProjectTree, RenameError> {
    // Captured before `do_command` consumes `cmd` below: `cmd_desc` is the
    // full `Debug` dump, kept for `detail`; `cmd_name` is the short variant
    // name, used for `source`/`message` (see `command_name`'s doc comment).
    let cmd_desc = format!("{cmd:?}");
    let cmd_name = command_name(&cmd);
    let mut project = state.project.lock().expect("state mutex poisoned");
    let project = project
        .as_mut()
        .ok_or_else(|| RenameError::Conflict("no project open".into()))?;
    if let Some(ref expected) = rename {
        if !snapshot_is_current(
            state,
            &expected.server_incarnation,
            expected.project_incarnation,
            expected.snapshot_revision,
        ) {
            return Err(RenameError::Conflict(
                "Project changed; refresh before renaming. Your draft has not been applied.".into(),
            ));
        }
        let current = cmd
            .rename_target_name(project)
            .map_err(|e| RenameError::Invalid(e.to_string()))?
            .ok_or_else(|| RenameError::Invalid("not a name-only command".into()))?;
        if current != expected.expected_name {
            return Err(RenameError::Conflict(
                "Name changed; refresh before renaming.".into(),
            ));
        }
        if cmd.rename_value() == Some(current) {
            let stack = state.command_stack.lock().expect("state mutex poisoned");
            let clean = state.clean_project.lock().expect("state mutex poisoned");
            let saved = state.last_saved_at.lock().expect("state mutex poisoned");
            return Ok(tree_with_state(
                project,
                clean.as_ref(),
                &stack,
                *state.import_counts.lock().expect("state mutex poisoned"),
                current_project_revision(state),
                state,
                saved.as_deref(),
            ));
        }
        knx_core::names::validate_edited_name(cmd.rename_value().unwrap())
            .map_err(|e| RenameError::Invalid(e.to_string()))?;
    }
    if let Some(expected) = expected_revision {
        let current = current_project_revision(state);
        if current != expected {
            return Err(RenameError::Failure(format!(
                "CSV import is stale: planned against project revision {expected}, current revision is {current}; import or preview again"
            )));
        }
    }
    // #13: a sentence with names, read before the command changes them.
    let message = crate::log_text::describe(project, &cmd).unwrap_or_else(|| cmd_name.clone());
    commit_locked(state, project, &cmd_name, &message, cmd_desc, |p, s| {
        s.do_command(p, cmd).map_err(|e| e.to_string())
    })
    .map_err(RenameError::Failure)
}

/// The snapshot a client read before asking for a bound write.
pub(crate) struct SnapshotBinding {
    pub server_incarnation: String,
    pub project_incarnation: u64,
    pub snapshot_revision: u64,
}

#[derive(Debug)]
pub(crate) enum BoundCommandError {
    NoProject,
    /// A Save holds the project file and this write is a file transaction;
    /// nothing ran. Retryable.
    Saving,
    /// The binding no longer names the live project; nothing ran.
    Stale,
    /// The command refused; nothing changed.
    Refused(String),
    /// The command ran on a copy but could not be persisted; nothing was
    /// published.
    Failure(String),
}

/// Runs one command for a client bound to a snapshot (ADR-0124 routes,
/// [revision-bound writes](../../docs/contracts/revision-bound-writes.md)).
/// The binding is checked while `state.project` is held; `build` runs on the
/// candidate copy, so IDs it allocates are discarded with a refusal or a
/// persistence failure.
pub(crate) fn apply_bound_command(
    state: &AppState,
    binding: &SnapshotBinding,
    label: &str,
    detail: String,
    build: impl FnOnce(&mut knx_core::Project) -> Result<knx_core::Command, String>,
) -> Result<(), BoundCommandError> {
    apply_bound(state, binding, label, None, detail, build).map(|_| ())
}

/// [`apply_bound_command`] for a command built before the lock: the log
/// line is the command's plain sentence (#13), and the new tree is returned.
#[cfg(test)]
pub(crate) fn apply_bound_prepared(
    state: &AppState,
    binding: &SnapshotBinding,
    label: &str,
    cmd: knx_core::Command,
) -> Result<ProjectTree, BoundCommandError> {
    apply_bound_prepared_with(state, binding, label, cmd, Vec::new())
}

/// [`apply_bound_prepared`] whose write also applies `baselines`, outside
/// the undoable command and in the same transaction as the journal
/// (ADR-0173 §3). Nothing changes unless the command commits.
pub(crate) fn apply_bound_prepared_with(
    state: &AppState,
    binding: &SnapshotBinding,
    label: &str,
    cmd: knx_core::Command,
    baselines: Vec<knx_core::commissioning::parameter_baseline::BaselineEdit>,
) -> Result<ProjectTree, BoundCommandError> {
    // Described from the project as it is now; if it changes before the
    // command runs, the binding check refuses the command anyway.
    #[cfg(not(test))]
    let message = state
        .project
        .lock()
        .expect("state mutex poisoned")
        .as_ref()
        .and_then(|project| crate::log_text::describe(project, &cmd));
    #[cfg(test)]
    let message = {
        let project = match state.project.try_lock() {
            Ok(project) => project,
            Err(std::sync::TryLockError::WouldBlock) => {
                // The signal follows a REAL failed attempt inside this domain command.
                // It does not claim that the subsequent blocking lock is already scheduled.
                state
                    .device_system2
                    .observe_command_project_blocked(binding, &cmd);
                state.project.lock().expect("state mutex poisoned")
            }
            Err(std::sync::TryLockError::Poisoned(error)) => {
                drop(error);
                state.project.lock().expect("state mutex poisoned")
            }
        };
        project
            .as_ref()
            .and_then(|project| crate::log_text::describe(project, &cmd))
    };
    let detail = format!("{cmd:?}");
    apply_bound_with(
        state,
        binding,
        (label, message, detail),
        &baselines,
        move |_| Ok(cmd),
    )
}

pub(crate) fn apply_bound(
    state: &AppState,
    binding: &SnapshotBinding,
    label: &str,
    message: Option<String>,
    detail: String,
    build: impl FnOnce(&mut knx_core::Project) -> Result<knx_core::Command, String>,
) -> Result<ProjectTree, BoundCommandError> {
    apply_bound_with(state, binding, (label, message, detail), &[], build)
}

fn apply_bound_with(
    state: &AppState,
    binding: &SnapshotBinding,
    (label, message, detail): (&str, Option<String>, String),
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
    build: impl FnOnce(&mut knx_core::Project) -> Result<knx_core::Command, String>,
) -> Result<ProjectTree, BoundCommandError> {
    let mut lock = state.project.lock().expect("state mutex poisoned");
    let project = lock.as_mut().ok_or(BoundCommandError::NoProject)?;
    if !snapshot_is_current(
        state,
        &binding.server_incarnation,
        binding.project_incarnation,
        binding.snapshot_revision,
    ) {
        return Err(BoundCommandError::Stale);
    }
    // A write that changes a baseline is a file transaction (ADR-0173 §7): refused
    // while a Save writes instead of holding the project for the rest of it (WP-31).
    // Held project: a free path means no Save can start before we are done.
    if !effective_baseline_edits(state, baselines).is_empty()
        && state.store_path.lock_unless_saving().is_err()
    {
        return Err(BoundCommandError::Saving);
    }
    let mut refused = false;
    let message = message.as_deref().unwrap_or(label);
    let names = (label, message, detail);
    let result = commit_locked_with(state, project, names, baselines, |p, s| {
        let outcome = build(p).and_then(|cmd| s.do_command(p, cmd).map_err(|e| e.to_string()));
        refused = outcome.is_err();
        outcome
    });
    match result {
        Ok(tree) => Ok(tree),
        Err(message) if refused => Err(BoundCommandError::Refused(message)),
        Err(message) => Err(BoundCommandError::Failure(message)),
    }
}

/// Whether a client's binding (server run, opened project, snapshot
/// revision) still names the live project. Read while `state.project` is
/// held, so it is ordered with every mutation that bumps the revision.
pub(crate) fn snapshot_is_current(
    state: &AppState,
    server_incarnation: &str,
    project_incarnation: u64,
    snapshot_revision: u64,
) -> bool {
    server_incarnation == state.server_incarnation
        && project_incarnation == state.project_incarnation.load(Ordering::Relaxed)
        && snapshot_revision == current_project_revision(state)
}

/// The commit half of every guarded command, run while the caller holds
/// `state.project`: `mutation` runs on a copy that is journaled (`durable_mutation`;
/// in the background on a user's server, ADR-0166) and published, then the
/// revision, tree and session log follow. A failed mutation, a refused hand-over
/// or a failed synchronous write publishes nothing.
fn commit_locked(
    state: &AppState,
    project: &mut knx_core::Project,
    cmd_name: &str,
    message: &str,
    cmd_desc: String,
    mutation: impl FnOnce(&mut knx_core::Project, &mut knx_core::CommandStack) -> Result<(), String>,
) -> Result<ProjectTree, String> {
    commit_locked_with(state, project, (cmd_name, message, cmd_desc), &[], mutation)
}

/// [`commit_locked`] whose durable write also carries parameter baseline
/// edits outside the undoable command (ADR-0173 §3: a manual mark).
fn commit_locked_with(
    state: &AppState,
    project: &mut knx_core::Project,
    (cmd_name, message, cmd_desc): (&str, &str, String),
    baselines: &[knx_core::commissioning::parameter_baseline::BaselineEdit],
    mutation: impl FnOnce(&mut knx_core::Project, &mut knx_core::CommandStack) -> Result<(), String>,
) -> Result<ProjectTree, String> {
    let mut stack = state.command_stack.lock().expect("state mutex poisoned");
    let result = durable_mutation(state, project, &mut stack, baselines, mutation);
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let revision = if result.is_ok() {
        next_project_revision(state)
    } else {
        current_project_revision(state)
    };
    let tree = tree_with_state(
        project,
        clean_project.as_ref(),
        &stack,
        import_counts,
        revision,
        state,
        last_saved_at.as_deref(),
    );

    log_outcome(
        state,
        cmd_name,
        message.to_string(),
        Some(cmd_desc),
        &result,
    );

    result.map(|()| tree)
}

pub fn set_individual_address_impl(
    state: &AppState,
    device_id: u32,
    address: Option<String>,
) -> Result<knx_projection::ProjectTree, String> {
    let address = match address {
        Some(s) => Some(
            s.parse::<knx_core::IndividualAddress>()
                .map_err(|e| e.to_string())?,
        ),
        None => None,
    };
    let device = knx_core::DeviceId(device_id);
    if let Some(address) = address.filter(|a| a.device() == 0) {
        if let Some(evidence) = coupler_evidence(state, device)? {
            return apply(
                state,
                knx_core::Command::SetCouplerIndividualAddress {
                    device,
                    address,
                    evidence,
                },
            );
        }
    }
    apply(
        state,
        knx_core::Command::SetIndividualAddress { device, address },
    )
}

/// MODEL-03: manufacturer evidence that `device`'s hardware is a coupler,
/// read from the product database (`Hardware/@IsCoupler`). `None` when the
/// device, the database or a true flag is missing; the plain command then
/// keeps refusing a new device octet 0. The project and product locks are
/// taken one after the other, never together (see `device_detail`).
fn coupler_evidence(
    state: &AppState,
    device: knx_core::DeviceId,
) -> Result<Option<knx_core::CouplerEvidence>, String> {
    let product_ref = {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_ref().ok_or("no project open")?;
        match project.devices.get(device) {
            Some(d) => d.product_ref.clone(),
            None => return Ok(None),
        }
    };
    let is_coupler = match state.product_db.as_ref() {
        Some(owner) => owner
            .with_read(|products| {
                knx_productdb::query::product_hardware_is_coupler(products, &product_ref)
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| format!("the product database is unavailable: {e}"))??,
        None => return Ok(None),
    };
    Ok((is_coupler == Some(true)).then_some(knx_core::CouplerEvidence { product_ref }))
}

pub fn set_com_object_dpt_impl(
    state: &AppState,
    com_object_id: u32,
    dpt: Option<String>,
) -> Result<knx_projection::ProjectTree, String> {
    let dpt = match dpt {
        Some(s) => Some(knx_core::DptRef::parse(&s).map_err(|e| e.to_string())?),
        None => None,
    };
    apply(
        state,
        knx_core::Command::SetComObjectDpt {
            com_object: knx_core::ComObjectInstanceId(com_object_id),
            dpt,
        },
    )
}

pub fn set_device_description_impl(
    state: &AppState,
    device_id: u32,
    description: Option<String>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::SetDeviceDescription {
            device: knx_core::DeviceId(device_id),
            description,
        },
    )
}

/// Sets or removes (`None`) one group address's description through the
/// validated, undoable `SetGroupAddressDescription` (ADR-0164), byte-exact.
pub fn set_group_address_description_impl(
    state: &AppState,
    group_address_id: u32,
    description: Option<String>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::SetGroupAddressDescription {
            id: knx_core::GroupAddressId(group_address_id),
            description,
        },
    )
}

pub fn set_com_object_description_impl(
    state: &AppState,
    com_object_id: u32,
    description: Option<String>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::SetComObjectDescription {
            com_object: knx_core::ComObjectInstanceId(com_object_id),
            description,
        },
    )
}

/// Parses the wire-format flag name (`"Read"`, `"Write"`, `"Transmit"`,
/// `"Update"`, `"Communication"`, `"ReadOnInit"` — `ComFlagKind`'s own
/// `Debug` form) the same way `parse_direction` parses `"Send"`/`"Receive"`
/// for group links.
fn parse_com_flag_kind(flag: &str) -> Result<knx_core::ComFlagKind, String> {
    match flag {
        "Read" => Ok(knx_core::ComFlagKind::Read),
        "Write" => Ok(knx_core::ComFlagKind::Write),
        "Transmit" => Ok(knx_core::ComFlagKind::Transmit),
        "Update" => Ok(knx_core::ComFlagKind::Update),
        "Communication" => Ok(knx_core::ComFlagKind::Communication),
        "ReadOnInit" => Ok(knx_core::ComFlagKind::ReadOnInit),
        other => Err(format!(
            "unknown com-object flag '{other}', expected one of Read/Write/Transmit/Update/Communication/ReadOnInit"
        )),
    }
}

pub fn set_com_object_flag_impl(
    state: &AppState,
    com_object_id: u32,
    flag: String,
    value: bool,
) -> Result<knx_projection::ProjectTree, String> {
    let flag = parse_com_flag_kind(&flag)?;
    apply(
        state,
        knx_core::Command::SetComObjectFlag {
            com_object: knx_core::ComObjectInstanceId(com_object_id),
            flag,
            value,
        },
    )
}

/// Sets (`Some` exact token) or clears (`None`) the user's priority edit of
/// one object; any other token is refused before a command exists
/// (docs/contracts/object-priority-edit.md).
pub fn set_com_object_priority_impl(
    state: &AppState,
    com_object_id: u32,
    priority: Option<&str>,
) -> Result<knx_projection::ProjectTree, String> {
    let priority = priority
        .map(|raw| {
            knx_core::ObjectPriority::parse(raw).ok_or_else(|| {
                format!("unknown priority '{raw}', expected one of Low/High/Alert or null")
            })
        })
        .transpose()?;
    apply(
        state,
        knx_core::Command::SetComObjectPriority {
            com_object: knx_core::ComObjectInstanceId(com_object_id),
            priority,
        },
    )
}

/// Restyles the whole project — `Command::SetGroupAddressStyle` itself
/// checks every existing group address against the target style first and
/// refuses the whole change, naming the offending address, if even one
/// does not fit (KNOWN_LIMITATIONS.md §84). Undoable like every other
/// command, through the same `apply`/`CommandStack` path.
pub fn set_group_address_style_impl(
    state: &AppState,
    style: knx_core::GroupAddressStyle,
) -> Result<knx_projection::ProjectTree, String> {
    apply(state, knx_core::Command::SetGroupAddressStyle { style })
}

/// Allocates a fresh `GroupAddressId` and creates a new group address in
/// `installations[0]` — the only installation any `Command` targets
/// (`Command::apply`'s own doc comment). `address` is parsed against the
/// project's own `GroupAddressStyle`. `entry.source` gets a synthetic,
/// stable id (`KB-GA-<id>`) instead of the empty string this used to
/// write — a UI-created entity has no ETS origin to preserve, but an
/// empty `ets_id` collides with every other one, which the provenance
/// model (ADR-0004) depends on being distinct (KNOWN_LIMITATIONS.md #21).
/// `range_id` stays
/// optional: forcing every UI-created address into a range needs a range
/// *picker* in the UI, which does not exist yet (Sub-Project 2) — until
/// then, a `None` range keeps behaving exactly as before, and a `Some`
/// range is now validated (`Command::CreateGroupAddress`'s own
/// in-range check) rather than trusted blindly.
pub fn create_group_address_impl(
    state: &AppState,
    name: String,
    address: String,
    range_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    create_group_address_in_impl(state, name, address, range_id, None)
}

/// [`create_group_address_impl`] with an explicit target installation (MODEL-01). `None` keeps
/// the first installation; with a parent the parent's installation wins and
/// a conflicting target is refused by the core.
pub fn create_group_address_in_impl(
    state: &AppState,
    name: String,
    address: String,
    range_id: Option<u32>,
    installation: Option<u8>,
) -> Result<knx_projection::ProjectTree, String> {
    let cmd = {
        let mut project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_mut().ok_or("no project open")?;
        let style = project.info.group_address_style;
        let address = knx_core::GroupAddress::parse(&address, style).map_err(|e| e.to_string())?;
        let id = project
            .ids
            .next_group_address_id()
            .map_err(|error| error.to_string())?;
        knx_core::Command::CreateGroupAddress {
            entry: knx_core::GroupAddressEntry {
                id,
                source: knx_core::SourceRef {
                    path: format!("KB-GA-{}", id.0),
                    ets_id: format!("KB-GA-{}", id.0),
                },
                name,
                address,
                central: false,
                unfiltered: false,
                range: range_id.map(knx_core::GroupRangeId),
                declared_dpt: Default::default(),
                description: None,
            },
            installation: installation.map(knx_core::InstallationId),
        }
    };
    apply(state, cmd)
}

pub fn delete_group_address_impl(
    state: &AppState,
    id: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteGroupAddress {
            id: knx_core::GroupAddressId(id),
        },
    )
}

pub fn create_area_impl(
    state: &AppState,
    name: String,
    address: u8,
) -> Result<knx_projection::ProjectTree, String> {
    create_area_in_impl(state, name, address, None)
}

/// [`create_area_impl`] with an explicit target installation (MODEL-01). `None` keeps
/// the first installation; with a parent the parent's installation wins and
/// a conflicting target is refused by the core.
pub fn create_area_in_impl(
    state: &AppState,
    name: String,
    address: u8,
    installation: Option<u8>,
) -> Result<knx_projection::ProjectTree, String> {
    let cmd = {
        let mut project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_mut().ok_or("no project open")?;
        let id = project
            .ids
            .next_area_id()
            .map_err(|error| error.to_string())?;
        knx_core::Command::CreateArea {
            area: knx_core::Area {
                id,
                source: knx_core::SourceRef {
                    path: format!("KB-Area-{}", id.0),
                    ets_id: format!("KB-Area-{}", id.0),
                },
                name,
                address,
                completion: knx_core::CompletionStatus::Editing,
                lines: vec![],
            },
            installation: installation.map(knx_core::InstallationId),
        }
    };
    apply(state, cmd)
}

pub fn delete_area_impl(state: &AppState, id: u32) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteArea {
            id: knx_core::AreaId(id),
        },
    )
}

/// MODEL-01: renames installation `id` as one undoable command. A blank
/// name is refused; the name is stored trimmed.
pub fn rename_installation_impl(
    state: &AppState,
    id: u8,
    name: String,
) -> Result<knx_projection::ProjectTree, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("installation name must not be blank".into());
    }
    apply(
        state,
        knx_core::Command::RenameInstallation {
            id: knx_core::InstallationId(id),
            name: name.to_string(),
        },
    )
}

/// [`rename_installation_impl`] bound to the caller's snapshot and the name
/// it expects to replace (contract: revision-bound writes). Trimmed and
/// refused when blank exactly like the unbound form; the check, the command,
/// its persistence and the new revision happen under one project lock.
pub(crate) fn rename_installation_bound_impl(
    state: &AppState,
    id: u8,
    name: String,
    expectation: RenameExpectation,
) -> Result<knx_projection::ProjectTree, RenameError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(RenameError::Invalid(
            "installation name must not be blank".into(),
        ));
    }
    rename_impl(
        state,
        knx_core::Command::RenameInstallation {
            id: knx_core::InstallationId(id),
            name: name.to_string(),
        },
        expectation,
    )
}

pub fn rename_area_impl(
    state: &AppState,
    id: u32,
    name: String,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::RenameArea {
            id: knx_core::AreaId(id),
            name,
        },
    )
}

pub fn create_line_impl(
    state: &AppState,
    area_id: u32,
    name: String,
    address: u8,
    medium_ref: String,
) -> Result<knx_projection::ProjectTree, String> {
    let cmd = {
        let mut project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_mut().ok_or("no project open")?;
        let id = project
            .ids
            .next_line_id()
            .map_err(|error| error.to_string())?;
        knx_core::Command::CreateLine {
            area: knx_core::AreaId(area_id),
            line: knx_core::Line {
                id,
                source: knx_core::SourceRef {
                    path: format!("KB-Line-{}", id.0),
                    ets_id: format!("KB-Line-{}", id.0),
                },
                name,
                address,
                medium_ref,
                domain_address: None,
                domain_address_is_checked: None,
                ip_routing_multicast_address: None,
                multicast_ttl: None,
                completion: knx_core::CompletionStatus::Editing,
                devices: vec![],
            },
        }
    };
    apply(state, cmd)
}

pub fn delete_line_impl(state: &AppState, id: u32) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteLine {
            id: knx_core::LineId(id),
        },
    )
}

pub fn rename_line_impl(
    state: &AppState,
    id: u32,
    name: String,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::RenameLine {
            id: knx_core::LineId(id),
            name,
        },
    )
}

/// MODEL-02: keep exactly one placement of a multiply placed device.
/// `keep_line` and `keep_unassigned_installation` are mutually exclusive;
/// exactly one must be given.
pub fn repair_device_placement_impl(
    state: &AppState,
    device: u32,
    keep_line: Option<u32>,
    keep_unassigned_installation: Option<u8>,
) -> Result<knx_projection::ProjectTree, String> {
    let keep = match (keep_line, keep_unassigned_installation) {
        (Some(line), None) => knx_core::DevicePlacementSlot::Line(knx_core::LineId(line)),
        (None, Some(installation)) => {
            knx_core::DevicePlacementSlot::Unassigned(knx_core::InstallationId(installation))
        }
        _ => return Err("give exactly one of keepLineId or keepUnassignedInstallationId".into()),
    };
    apply(
        state,
        knx_core::Command::RepairDevicePlacement {
            device: knx_core::DeviceId(device),
            keep,
        },
    )
}

/// MODEL-02: keep exactly one area reference of a multiply owned line.
pub fn repair_line_owner_impl(
    state: &AppState,
    line: u32,
    keep_area: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::RepairLineOwner {
            line: knx_core::LineId(line),
            keep: knx_core::AreaId(keep_area),
        },
    )
}

pub fn move_line_to_area_impl(
    state: &AppState,
    id: u32,
    area_id: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::MoveLineToArea {
            id: knx_core::LineId(id),
            area: knx_core::AreaId(area_id),
        },
    )
}

pub fn move_device_to_line_impl(
    state: &AppState,
    device_id: u32,
    line_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::MoveDeviceToLine {
            device: knx_core::DeviceId(device_id),
            line: line_id.map(knx_core::LineId),
        },
    )
}

pub fn create_group_range_impl(
    state: &AppState,
    name: String,
    start: String,
    end: String,
    parent_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    create_group_range_in_impl(state, name, start, end, parent_id, None)
}

/// [`create_group_range_impl`] with an explicit target installation (MODEL-01). `None` keeps
/// the first installation; with a parent the parent's installation wins and
/// a conflicting target is refused by the core.
pub fn create_group_range_in_impl(
    state: &AppState,
    name: String,
    start: String,
    end: String,
    parent_id: Option<u32>,
    installation: Option<u8>,
) -> Result<knx_projection::ProjectTree, String> {
    let cmd = {
        let mut project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_mut().ok_or("no project open")?;
        let style = project.info.group_address_style;
        let start = knx_core::GroupAddress::parse(&start, style).map_err(|e| e.to_string())?;
        let end = knx_core::GroupAddress::parse(&end, style).map_err(|e| e.to_string())?;
        let id = project
            .ids
            .next_group_range_id()
            .map_err(|error| error.to_string())?;
        knx_core::Command::CreateGroupRange {
            range: knx_core::GroupRange {
                id,
                source: knx_core::SourceRef {
                    path: format!("KB-Range-{}", id.0),
                    ets_id: format!("KB-Range-{}", id.0),
                },
                name,
                start,
                end,
                parent: parent_id.map(knx_core::GroupRangeId),
                children: vec![],
            },
            installation: installation.map(knx_core::InstallationId),
        }
    };
    apply(state, cmd)
}

pub fn delete_group_range_impl(
    state: &AppState,
    id: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteGroupRange {
            id: knx_core::GroupRangeId(id),
        },
    )
}

pub fn rename_group_range_impl(
    state: &AppState,
    id: u32,
    name: String,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::RenameGroupRange {
            id: knx_core::GroupRangeId(id),
            name,
        },
    )
}

pub fn move_group_range_impl(
    state: &AppState,
    id: u32,
    parent_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::MoveGroupRange {
            id: knx_core::GroupRangeId(id),
            parent: parent_id.map(knx_core::GroupRangeId),
        },
    )
}

fn parse_building_part_kind(kind: &str) -> Result<knx_core::BuildingPartType, String> {
    match kind {
        "Building" => Ok(knx_core::BuildingPartType::Building),
        "Floor" => Ok(knx_core::BuildingPartType::Floor),
        "Room" => Ok(knx_core::BuildingPartType::Room),
        "Corridor" => Ok(knx_core::BuildingPartType::Corridor),
        "DistributionBoard" => Ok(knx_core::BuildingPartType::DistributionBoard),
        "BuildingPart" => Ok(knx_core::BuildingPartType::BuildingPart),
        "Stairway" => Ok(knx_core::BuildingPartType::Stairway),
        "RoomPart" => Ok(knx_core::BuildingPartType::RoomPart),
        "Area" => Ok(knx_core::BuildingPartType::Area),
        "Ground" => Ok(knx_core::BuildingPartType::Ground),
        "Segment" => Ok(knx_core::BuildingPartType::Segment),
        other => Err(format!(
            "unknown building-part kind '{other}', expected one of Building/Floor/Room/Corridor/DistributionBoard/BuildingPart/Stairway/RoomPart/Area/Ground/Segment"
        )),
    }
}

pub fn create_building_part_impl(
    state: &AppState,
    name: String,
    kind: String,
    parent_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    create_building_part_in_impl(state, name, kind, parent_id, None)
}

/// [`create_building_part_impl`] with an explicit target installation (MODEL-01). `None` keeps
/// the first installation; with a parent the parent's installation wins and
/// a conflicting target is refused by the core.
pub fn create_building_part_in_impl(
    state: &AppState,
    name: String,
    kind: String,
    parent_id: Option<u32>,
    installation: Option<u8>,
) -> Result<knx_projection::ProjectTree, String> {
    let kind = parse_building_part_kind(&kind)?;
    let cmd = {
        let mut project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_mut().ok_or("no project open")?;
        let id = project
            .ids
            .next_building_part_id()
            .map_err(|error| error.to_string())?;
        knx_core::Command::CreateBuildingPart {
            part: knx_core::BuildingPart {
                id,
                source: knx_core::SourceRef {
                    path: format!("KB-Building-{}", id.0),
                    ets_id: format!("KB-Building-{}", id.0),
                },
                name,
                number: None,
                kind,
                default_line: None,
                completion: knx_core::CompletionStatus::Editing,
                children: vec![],
                devices: vec![],
                parent: parent_id.map(knx_core::BuildingPartId),
            },
            installation: installation.map(knx_core::InstallationId),
        }
    };
    apply(state, cmd)
}

pub fn delete_building_part_impl(
    state: &AppState,
    id: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteBuildingPart {
            id: knx_core::BuildingPartId(id),
        },
    )
}

pub fn rename_building_part_impl(
    state: &AppState,
    id: u32,
    name: String,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::RenameBuildingPart {
            id: knx_core::BuildingPartId(id),
            name,
        },
    )
}

pub fn move_building_part_impl(
    state: &AppState,
    id: u32,
    parent_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::MoveBuildingPart {
            id: knx_core::BuildingPartId(id),
            parent: parent_id.map(knx_core::BuildingPartId),
        },
    )
}

pub fn move_device_to_building_part_impl(
    state: &AppState,
    device_id: u32,
    part_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::MoveDeviceToBuildingPart {
            device: knx_core::DeviceId(device_id),
            part: part_id.map(knx_core::BuildingPartId),
        },
    )
}

fn parse_direction(direction: &str) -> Result<knx_core::Direction, String> {
    match direction {
        "Send" => Ok(knx_core::Direction::Send),
        "Receive" => Ok(knx_core::Direction::Receive),
        other => Err(format!(
            "unknown direction '{other}', expected 'Send', 'Receive' or 'Both'"
        )),
    }
}

pub fn link_com_object_impl(
    state: &AppState,
    com_object_id: u32,
    ga_id: u32,
    direction: String,
) -> Result<knx_projection::ProjectTree, String> {
    let command_for = |direction| knx_core::Command::LinkComObject {
        com_object: knx_core::ComObjectInstanceId(com_object_id),
        ga: knx_core::GroupAddressId(ga_id),
        direction,
    };
    let command = if direction == "Both" {
        knx_core::Command::Batch(vec![
            command_for(knx_core::Direction::Send),
            command_for(knx_core::Direction::Receive),
        ])
    } else {
        command_for(parse_direction(&direction)?)
    };
    apply(state, command)
}

pub fn unlink_com_object_impl(
    state: &AppState,
    com_object_id: u32,
    ga_id: u32,
    direction: String,
) -> Result<knx_projection::ProjectTree, String> {
    let command_for = |direction| knx_core::Command::UnlinkComObject {
        com_object: knx_core::ComObjectInstanceId(com_object_id),
        ga: knx_core::GroupAddressId(ga_id),
        direction,
    };
    let command = if direction == "Both" {
        knx_core::Command::Batch(vec![
            command_for(knx_core::Direction::Send),
            command_for(knx_core::Direction::Receive),
        ])
    } else {
        command_for(parse_direction(&direction)?)
    };
    apply(state, command)
}

pub fn catalog_manufacturers_impl(
    state: &AppState,
) -> Result<Vec<(String, Option<String>)>, String> {
    let products = state
        .product_db
        .as_ref()
        .ok_or_else(|| state.product_db_missing())?;
    products
        .with_read(knx_productdb::query::manufacturers)
        .map_err(|e| format!("the product database is unavailable: {e}"))?
        .map_err(|e| e.to_string())
}

pub fn catalog_items_impl(
    state: &AppState,
    manufacturer: Option<String>,
    search: Option<String>,
    language: Option<String>,
) -> Result<Vec<knx_productdb::query::CatalogItemRow>, String> {
    let products = state
        .product_db
        .as_ref()
        .ok_or_else(|| state.product_db_missing())?;
    products
        .with_read(|conn| {
            knx_productdb::query::catalog_items(
                conn,
                manufacturer.as_deref(),
                search.as_deref(),
                language.as_deref(),
            )
        })
        .map_err(|e| format!("the product database is unavailable: {e}"))?
        .map_err(|e| e.to_string())
}

/// Every language identifier the installed product database has any
/// translation rows for, database-wide. Unlike `catalog_manufacturers_impl`/
/// `catalog_items_impl`, "no product database configured" is not an error
/// here: the Settings panel that lists these languages must still render on
/// a fresh install that has not imported a single package yet, so `None`
/// yields an empty list, not `Err`. Follows `assemble_parameter_panel`'s own
/// `let Some(products_mutex) = state.product_db.as_ref() else { .. }` idiom.
pub fn product_languages_impl(
    state: &AppState,
) -> Result<Vec<knx_productdb::query::TranslationLanguage>, String> {
    let products_mutex = state.product_db.as_ref();
    match products_mutex {
        None => Ok(Vec::new()),
        Some(owner) => owner
            .with_read(knx_productdb::query::translation_languages)
            .map_err(|e| format!("the product database is unavailable: {e}"))?
            .map_err(|e| e.to_string()),
    }
}

/// Installs one standalone manufacturer package into the shared catalog.
/// Multipart parsing and response serialization remain at the HTTP boundary.
#[derive(Debug)]
pub enum CatalogInstallError {
    BadRequest(knx_productdb::PackageError),
    Internal(String),
}

impl fmt::Display for CatalogInstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadRequest(error) => error.fmt(f),
            Self::Internal(error) => f.write_str(error),
        }
    }
}

pub fn install_catalog_package_impl(
    state: &AppState,
    source_name: &str,
    bytes: &[u8],
) -> Result<knx_productdb::InstallReport, CatalogInstallError> {
    let owner = state
        .product_db
        .as_ref()
        .ok_or_else(|| CatalogInstallError::Internal(state.product_db_missing()))?;
    owner
        .with_legacy_mutation(
            knx_productdb::managed_catalogue::LegacyMutationKind::DirectPackage,
            |conn| knx_productdb::install_package(conn, source_name, bytes),
            |result| match result {
                Ok(_) => knx_productdb::managed_catalogue::LegacySettlementHint::SuccessfulReturn,
                Err(knx_productdb::PackageError::Database(
                    knx_productdb::ProductDbError::Sqlite(_)
                    | knx_productdb::ProductDbError::FutureVersion { .. },
                )) => knx_productdb::managed_catalogue::LegacySettlementHint::Uncertain,
                Err(_) => {
                    knx_productdb::managed_catalogue::LegacySettlementHint::PreCommitSemanticRefusal
                }
            },
        )
        .map_err(|error| {
            CatalogInstallError::Internal(format!("catalogue owner unavailable: {error}"))
        })?
        .map_err(|error| match &error {
            knx_productdb::PackageError::Database(
                knx_productdb::ProductDbError::Sqlite(_)
                | knx_productdb::ProductDbError::FutureVersion { .. },
            ) => CatalogInstallError::Internal(error.to_string()),
            _ => CatalogInstallError::BadRequest(error),
        })
}

/// Why a legacy product database upload was not imported (ADR-0094, L3).
/// No variant carries a password.
#[derive(Debug)]
pub enum LegacyInstallError {
    /// Encrypted, and neither a password nor a remembered one was there.
    PasswordRequired(String),
    /// The given password does not open the file.
    WrongPassword(String),
    /// None was given, and the remembered one does not open the file.
    RememberedDoesNotFit(String),
    /// None was given, and the remembered one cannot be read.
    RememberedUnusable(String),
    BadRequest(String),
    Internal(String),
}

/// A finished legacy import and what happened to the password.
#[derive(Debug)]
pub struct LegacyInstallOutcome {
    pub report: knx_productdb::legacy::LegacyPublishReport,
    pub password: knx_app::legacy::PasswordUsed,
    /// The given password is now the remembered one.
    pub remembered: bool,
    /// Why remembering was asked for but did not happen.
    pub remember_problem: Option<String>,
}

/// Imports a legacy product database: decrypts with the given password, or
/// the remembered one when none was given, publishes it, and only then
/// remembers the given password if asked to.
pub fn install_legacy_impl(
    state: &AppState,
    source_name: &str,
    bytes: &[u8],
    password: Option<knx_app::legacy::LegacyPassword>,
    remember: bool,
) -> Result<LegacyInstallOutcome, LegacyInstallError> {
    use knx_app::legacy::{open_with_password_policy, LegacyOpenError, PasswordUsed};
    use knx_productdb::legacy::{LegacyError, LegacyPublishError};
    let (payload, used) =
        open_with_password_policy(bytes, password.as_ref(), state.legacy_password.as_ref())
            .map_err(|error| {
                let message = error.to_string();
                match error {
                    LegacyOpenError::Legacy(LegacyError::PasswordRequired) => {
                        LegacyInstallError::PasswordRequired(message)
                    }
                    LegacyOpenError::Legacy(
                        LegacyError::WrongPassword | LegacyError::WrongPasswordOrCorrupt,
                    ) => LegacyInstallError::WrongPassword(message),
                    LegacyOpenError::RememberedDoesNotFit => {
                        LegacyInstallError::RememberedDoesNotFit(message)
                    }
                    LegacyOpenError::Remembered(_) => {
                        LegacyInstallError::RememberedUnusable(message)
                    }
                    LegacyOpenError::Legacy(_) => LegacyInstallError::BadRequest(message),
                }
            })?;
    let report = {
        let owner = state
            .product_db
            .as_ref()
            .ok_or_else(|| LegacyInstallError::Internal(state.product_db_missing()))?;
        owner
            .with_legacy_mutation(
                knx_productdb::managed_catalogue::LegacyMutationKind::LegacyPublish,
                |conn| knx_productdb::legacy::publish_legacy(conn, source_name, bytes, &payload),
                |result| match result {
                    Ok(_) => {
                        knx_productdb::managed_catalogue::LegacySettlementHint::SuccessfulReturn
                    }
                    Err(LegacyPublishError::Legacy(_)) => {
                        knx_productdb::managed_catalogue::LegacySettlementHint::PreCommitSemanticRefusal
                    }
                    Err(LegacyPublishError::Store(_)) => {
                        knx_productdb::managed_catalogue::LegacySettlementHint::Uncertain
                    }
                },
            )
            .map_err(|error| {
                LegacyInstallError::Internal(format!("catalogue owner unavailable: {error}"))
            })?
            .map_err(|error| match error {
                LegacyPublishError::Legacy(e) => LegacyInstallError::BadRequest(e.to_string()),
                LegacyPublishError::Store(e) => LegacyInstallError::Internal(e.to_string()),
            })?
    };
    let (remembered, remember_problem) = match (remember, used) {
        (true, PasswordUsed::Given) => match (password.as_ref(), state.legacy_password.as_ref()) {
            (Some(password), Some(store)) => match store.store(password) {
                Ok(()) => (true, None),
                Err(e) => (false, Some(e.to_string())),
            },
            _ => (
                false,
                Some("this server has no configuration directory to remember a password in".into()),
            ),
        },
        _ => (false, None),
    };
    Ok(LegacyInstallOutcome {
        report,
        password: used,
        remembered,
        remember_problem,
    })
}

/// Whether this server can remember a legacy password and whether it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyPasswordStatus {
    pub available: bool,
    pub remembered: bool,
    /// Why the remembered file cannot be used (for example too open).
    pub problem: Option<String>,
}

pub fn legacy_password_status_impl(state: &AppState) -> LegacyPasswordStatus {
    match &state.legacy_password {
        None => LegacyPasswordStatus {
            available: false,
            remembered: false,
            problem: None,
        },
        Some(store) => match store.load() {
            Ok(password) => LegacyPasswordStatus {
                available: true,
                remembered: password.is_some(),
                problem: None,
            },
            Err(e) => LegacyPasswordStatus {
                available: true,
                remembered: store.is_set(),
                problem: Some(e.to_string()),
            },
        },
    }
}

/// Forgets the remembered legacy password; `true` when there was one.
pub fn forget_legacy_password_impl(state: &AppState) -> Result<bool, String> {
    match &state.legacy_password {
        None => Ok(false),
        Some(store) => store.forget().map_err(|e| e.to_string()),
    }
}

/// A catalog-created device and every fact the caller needs to present before
/// closing the catalog dialog.  The domain command remains the sole mutation;
/// diagnostics explain the product-data evidence around it.
#[derive(Debug)]
pub struct CreateDeviceResponse {
    pub tree: ProjectTree,
    pub diagnostics: Vec<CreationDiagnostic>,
    pub items: Vec<CreatedCatalogDevice>,
    /// The request ID was already committed: `items`/`diagnostics` are the
    /// recorded outcome, nothing was applied now, and `tree` is the current
    /// project (which may since have been edited or undone).
    pub replayed: bool,
}

#[derive(Debug, Clone)]
pub struct CreatedCatalogDevice {
    pub index: u32,
    pub device_id: knx_core::DeviceId,
    pub name: String,
    /// The allocated address (MODEL-04), `None` when allocation was not
    /// requested.
    pub address: Option<knx_core::IndividualAddress>,
    pub diagnostics: Vec<CreationDiagnostic>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreationDiagnostic {
    ProgramlessProduct {
        catalog_item_id: String,
    },
    AmbiguousDpt {
        ref_id: String,
        alternatives: Vec<String>,
    },
    ComObjectRefMissing {
        ref_id: String,
    },
    /// A device-level enrichment pass (unlike this create's own upfront
    /// `resolve_catalog_item_program` chain check) found its program
    /// reference unresolvable. Kept distinct from `ComObjectRefMissing` —
    /// conflating a missing *program* with a missing *com-object* would
    /// mislabel the problem for anyone reading the diagnostic.
    ProgramRefMissing {
        program_ref: String,
    },
    /// Manufacturer product programs can contain `Dynamic` and module
    /// activation semantics.  This static seed deliberately does not infer
    /// either; the warning makes that boundary visible for every such create.
    DynamicOrModuleNotEvaluated {
        program_id: String,
    },
}

impl CreationDiagnostic {
    fn from_enrichment(issue: knx_productdb::EnrichmentIssue) -> Self {
        match issue {
            knx_productdb::EnrichmentIssue::ProgramMissing { program_ref, .. } => {
                Self::ProgramRefMissing { program_ref }
            }
            knx_productdb::EnrichmentIssue::ComObjectRefMissing { ref_id, .. } => {
                Self::ComObjectRefMissing { ref_id }
            }
            knx_productdb::EnrichmentIssue::AmbiguousDpt {
                ref_id,
                alternatives,
            } => Self::AmbiguousDpt {
                ref_id,
                alternatives,
            },
        }
    }

    /// Ready-to-display wording for API consumers that don't want to build
    /// their own sentence from the structured fields (design doc §"the
    /// creation response carries ... structured diagnostics"; mirrors the
    /// `detail` convention `ProductDbError::Package` already uses for
    /// package-install errors). `CatalogBrowser.tsx` prefers this over its
    /// own client-side formatting.
    pub fn detail(&self) -> String {
        match self {
            Self::ProgramlessProduct { .. } => {
                "This product explicitly has no application program; it was created without communication objects.".to_string()
            }
            Self::AmbiguousDpt {
                ref_id,
                alternatives,
            } => format!(
                "No DPT was inferred for {ref_id}; alternatives: {}.",
                alternatives.join(", ")
            ),
            Self::ComObjectRefMissing { ref_id } => format!(
                "Communication-object reference is missing from the installed program: {ref_id}."
            ),
            Self::ProgramRefMissing { program_ref } => format!(
                "The installed application program reference is missing: {program_ref}."
            ),
            Self::DynamicOrModuleNotEvaluated { program_id } => format!(
                "Dynamic and module activation was not evaluated for {program_id}; only static product data was seeded."
            ),
        }
    }
}

/// Creates a device from a product-database catalog entry (design doc §3).
/// Only a product whose hardware explicitly declares it programless may be
/// created without a program; every dangling catalog relation is rejected.
pub fn create_device_impl(
    state: &AppState,
    line_id: Option<u32>,
    catalog_item_id: String,
    name: String,
) -> Result<CreateDeviceResponse, String> {
    create_devices_impl(state, line_id, catalog_item_id, name, 1)
}

/// The first batch child reserves IDs; each catalog item then contributes
/// `children_per_item` children (its `CreateDevice`, plus its
/// `SetIndividualAddress` when addresses are allocated). Keep the underlying
/// typed error's wording while identifying a late failure's exact device; do
/// not report an ID reservation as a device.
fn catalog_creation_error(
    quantity: u32,
    children_per_item: usize,
    error: knx_core::CommandError,
) -> String {
    match error {
        knx_core::CommandError::BatchItem { index, source }
            if index > 0 && index <= quantity as usize * children_per_item =>
        {
            let item = (index - 1) / children_per_item + 1;
            format!("item {item}: {source}")
        }
        other => other.to_string(),
    }
}

/// Names for a catalog batch. Without `unique` this is the original rule:
/// one device keeps the caller's exact name, several get `"<base> <n>"` for
/// n = 1…quantity, even if another device already has that name. With
/// `unique` (MODEL-04) a name already used by any project device is skipped:
/// one device keeps its exact name when free, else takes the first free
/// `"<base> <n>"` from n = 2; several take the first free indexed names.
fn catalog_device_names(
    project: &knx_core::Project,
    name: &str,
    base: &str,
    quantity: u32,
    unique: bool,
) -> Vec<String> {
    if !unique {
        return if quantity == 1 {
            vec![name.to_string()]
        } else {
            (1..=quantity).map(|n| format!("{base} {n}")).collect()
        };
    }
    let used: std::collections::HashSet<&str> =
        project.devices.iter().map(|d| d.name.as_str()).collect();
    if quantity == 1 && !used.contains(name) {
        return vec![name.to_string()];
    }
    let first = if quantity == 1 { 2 } else { 1 };
    (first..)
        .map(|n| format!("{base} {n}"))
        .filter(|candidate| !used.contains(candidate.as_str()))
        .take(quantity as usize)
        .collect()
}

/// Creates one or more devices as a single undoable command. No physical
/// addresses are inferred: placement and individual addressing are distinct
/// operations, even when the requested line has no available address.
pub fn create_devices_impl(
    state: &AppState,
    line_id: Option<u32>,
    catalog_item_id: String,
    name: String,
    quantity: u32,
) -> Result<CreateDeviceResponse, String> {
    create_catalog_devices_impl(
        state,
        CatalogCreateRequest {
            line_id,
            catalog_item_id,
            name,
            quantity,
            ..Default::default()
        },
    )
    .map_err(|error| error.to_string())
}

/// One catalog creation request as the HTTP route receives it.
#[derive(Debug, Clone, Default)]
pub struct CatalogCreateRequest {
    pub line_id: Option<u32>,
    pub catalog_item_id: String,
    pub name: String,
    pub quantity: u32,
    /// DATA-03 replay token, see `catalog_requests`.
    pub request_id: Option<String>,
    /// MODEL-04: give each new device the lowest free address on `line_id`.
    pub allocate_addresses: bool,
    /// MODEL-04: skip generated names already used in the project.
    pub unique_names: bool,
    /// ADR-0093: the installation a line-less device goes to. With a line or
    /// building part it must agree with theirs; absent keeps the old rule.
    pub installation_id: Option<u8>,
    /// ADR-0093: the building part (e.g. room) every new device is placed
    /// in, in the same undoable step.
    pub building_part_id: Option<u32>,
    /// ADR-0093: what the preview showed. When given, the request is refused
    /// with [`CatalogCreateError::PreviewStale`] unless the names and
    /// addresses about to be created are exactly these, in order.
    pub expected: Option<Vec<ExpectedCatalogDevice>>,
}

/// One device as the add-device wizard's preview showed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedCatalogDevice {
    pub name: String,
    pub address: Option<knx_core::IndividualAddress>,
}

/// Why a catalog create or preview was refused. Nothing was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogCreateError {
    Refused(String),
    /// The project changed since the preview: the request would now create
    /// other names or addresses than the ones the user confirmed.
    PreviewStale(String),
    /// A Save is writing the project file (WP-31): try again in a moment.
    Saving,
}

impl From<crate::store_path::ProjectSaving> for CatalogCreateError {
    fn from(_: crate::store_path::ProjectSaving) -> Self {
        CatalogCreateError::Saving
    }
}

impl From<String> for CatalogCreateError {
    fn from(reason: String) -> Self {
        CatalogCreateError::Refused(reason)
    }
}

impl From<&str> for CatalogCreateError {
    fn from(reason: &str) -> Self {
        CatalogCreateError::Refused(reason.to_string())
    }
}

impl std::fmt::Display for CatalogCreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CatalogCreateError::Refused(reason) | CatalogCreateError::PreviewStale(reason) => {
                f.write_str(reason)
            }
            CatalogCreateError::Saving => f.write_str("the project is being saved; try again"),
        }
    }
}

/// What `POST /api/devices/preview` answers: exactly what the create would
/// do now, computed on a copy of the project. Nothing is reserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogPreview {
    pub items: Vec<CatalogPreviewItem>,
    pub diagnostics: Vec<CreationDiagnostic>,
    /// The installation the devices would land in.
    pub installation_id: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogPreviewItem {
    pub index: u32,
    pub name: String,
    pub address: Option<knx_core::IndividualAddress>,
}

/// [`create_devices_impl`] with the optional request features. A committed
/// `request_id` replays its recorded outcome instead of applying again; the
/// same ID with different content is refused. See `catalog_requests`.
pub fn create_catalog_devices_impl(
    state: &AppState,
    request: CatalogCreateRequest,
) -> Result<CreateDeviceResponse, CatalogCreateError> {
    let CatalogCreateRequest {
        line_id,
        catalog_item_id,
        name,
        quantity,
        request_id,
        allocate_addresses,
        unique_names,
        installation_id,
        building_part_id,
        expected,
    } = request;
    if allocate_addresses && line_id.is_none() {
        return Err("address allocation needs a target line".into());
    }
    let options = CatalogCreateOptions {
        allocate_addresses,
        unique_names,
        installation_id,
        building_part_id,
    };
    let request = match request_id {
        None => None,
        Some(id) => {
            crate::catalog_requests::validate_request_id(&id)?;
            let fingerprint = crate::catalog_requests::CatalogRequestFingerprint {
                line_id,
                catalog_item_id: catalog_item_id.clone(),
                name: name.clone(),
                quantity,
                allocate_addresses,
                unique_names,
                installation_id,
                building_part_id,
                expected: expected.as_ref().map(|items| {
                    items
                        .iter()
                        .map(|item| (item.name.clone(), item.address))
                        .collect()
                }),
            };
            Some((id, fingerprint))
        }
    };
    // Answer a resend before consulting the product database: the product
    // may have changed since, but the committed outcome has not.
    if let Some((id, fingerprint)) = &request {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_ref().ok_or("no project open")?;
        if let Some(replay) = replay_catalog_request(state, project, id, fingerprint)? {
            return Ok(replay);
        }
    }
    create_devices_recorded(
        state,
        CatalogBatchRequest {
            line_id,
            catalog_item_id,
            name,
            quantity,
            options,
        },
        expected,
        request,
    )
}

#[derive(Debug, Clone, Copy, Default)]
struct CatalogCreateOptions {
    allocate_addresses: bool,
    unique_names: bool,
    installation_id: Option<u8>,
    building_part_id: Option<u32>,
}

/// The parts of a catalog request that decide what is created, shared by
/// the create and the preview.
struct CatalogBatchRequest {
    line_id: Option<u32>,
    catalog_item_id: String,
    name: String,
    quantity: u32,
    options: CatalogCreateOptions,
}

/// ADR-0093 `POST /api/devices/preview`: builds the very batch a create
/// would apply now and runs it, plus the enrichment pass, on a copy of the
/// project. The live project, its ID allocators, the undo stack, the replay
/// ledger and the session log are untouched.
pub fn preview_catalog_devices_impl(
    state: &AppState,
    request: CatalogCreateRequest,
) -> Result<CatalogPreview, CatalogCreateError> {
    if request.allocate_addresses && request.line_id.is_none() {
        return Err("address allocation needs a target line".into());
    }
    let batch = CatalogBatchRequest {
        line_id: request.line_id,
        catalog_item_id: request.catalog_item_id,
        name: request.name,
        quantity: request.quantity,
        options: CatalogCreateOptions {
            allocate_addresses: request.allocate_addresses,
            unique_names: request.unique_names,
            installation_id: request.installation_id,
            building_part_id: request.building_part_id,
        },
    };
    let product = read_catalog_product(state, &batch)?;
    let project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_ref().ok_or("no project open")?;
    let installation = resolve_catalog_installation(project, batch.line_id, batch.options)?;
    let plan = plan_catalog_batch(project, &batch, installation, &product)?;
    let mut copy = project.clone();
    plan.command
        .apply(&mut copy)
        .map_err(|error| catalog_creation_error(batch.quantity, plan.children_per_item, error))?;
    let mut diagnostics = Vec::new();
    let mut items = Vec::with_capacity(plan.created.len());
    for planned in &plan.created {
        let mut issues = Vec::new();
        for (com_id, ref_id, view) in &planned.enrich_inputs {
            knx_productdb::enrich::apply(&mut copy, *com_id, ref_id, view, &mut issues);
        }
        diagnostics.extend(product.base_diagnostics.iter().cloned());
        diagnostics.extend(issues.into_iter().map(CreationDiagnostic::from_enrichment));
        items.push(CatalogPreviewItem {
            index: planned.index,
            name: planned.name.clone(),
            address: planned.address,
        });
    }
    Ok(CatalogPreview {
        items,
        diagnostics,
        installation_id: plan.installation.map(|i| i.0),
    })
}

/// The recorded outcome for a committed request, with the current tree.
/// The caller holds `project`; the ledger lock is taken after it.
fn replay_catalog_request(
    state: &AppState,
    project: &knx_core::Project,
    id: &str,
    fingerprint: &crate::catalog_requests::CatalogRequestFingerprint,
) -> Result<Option<CreateDeviceResponse>, String> {
    let ledger = state.catalog_requests.lock().expect("state mutex poisoned");
    let Some(recorded) = ledger.lookup(id, fingerprint)? else {
        return Ok(None);
    };
    let recorded = recorded.clone();
    drop(ledger);
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    Ok(Some(CreateDeviceResponse {
        tree: tree_with_state(
            project,
            clean_project.as_ref(),
            &stack,
            import_counts,
            current_project_revision(state),
            state,
            last_saved_at.as_deref(),
        ),
        diagnostics: recorded.diagnostics,
        items: recorded.items,
        replayed: true,
    }))
}

/// Product facts a catalog create needs, read while only `product_db` is
/// locked (design doc §3.1) and dropped before `project` is locked, so the
/// two mutexes are never held at once.
struct CatalogProduct {
    product_ref: String,
    program_ref: String,
    seeds: Vec<(String, knx_productdb::query::ComObjectView)>,
    base_diagnostics: Vec<CreationDiagnostic>,
}

fn read_catalog_product(
    state: &AppState,
    request: &CatalogBatchRequest,
) -> Result<CatalogProduct, CatalogCreateError> {
    const MAX_CATALOG_QUANTITY: u32 = 32;
    if !(1..=MAX_CATALOG_QUANTITY).contains(&request.quantity) {
        return Err(
            format!("catalog quantity must be between 1 and {MAX_CATALOG_QUANTITY}").into(),
        );
    }
    if request.name.trim().is_empty() {
        return Err("device name must not be blank".into());
    }
    let owner = state
        .product_db
        .as_ref()
        .ok_or_else(|| state.product_db_missing())?;
    owner
        .with_read(|products| -> Result<CatalogProduct, CatalogCreateError> {
            let item = knx_productdb::query::catalog_item(products, &request.catalog_item_id)
                .map_err(|e| e.to_string())?
                .ok_or("catalog item not found")?;
            let mut seeds: Vec<(String, knx_productdb::query::ComObjectView)> = Vec::new();
            let mut diagnostics = Vec::new();
            let (product_ref, program_ref) =
                match knx_productdb::query::resolve_catalog_item_program(products, &item)
                    .map_err(|error| error.to_string())?
                {
                    knx_productdb::query::CatalogItemProgram::Program {
                        product_ref_id,
                        hardware2program_ref_id,
                        program_id,
                    } => {
                        for ref_id in
                            knx_productdb::query::com_object_ref_ids(products, &program_id)
                                .map_err(|e| e.to_string())?
                        {
                            let view = knx_productdb::query::com_object_view(
                                products,
                                &program_id,
                                &ref_id,
                                None,
                            )
                            .map_err(|e| e.to_string())?
                            .ok_or_else(|| {
                                format!(
                                    "catalog communication-object reference is missing: {ref_id}"
                                )
                            })?;
                            seeds.push((ref_id, view));
                        }
                        diagnostics
                            .push(CreationDiagnostic::DynamicOrModuleNotEvaluated { program_id });
                        (product_ref_id, hardware2program_ref_id)
                    }
                    knx_productdb::query::CatalogItemProgram::Programless { product_ref_id } => {
                        diagnostics.push(CreationDiagnostic::ProgramlessProduct {
                            catalog_item_id: item.id,
                        });
                        (product_ref_id, String::new())
                    }
                };
            Ok(CatalogProduct {
                product_ref,
                program_ref,
                seeds,
                base_diagnostics: diagnostics,
            })
        })
        .map_err(|e| {
            CatalogCreateError::from(format!("the product database is unavailable: {e}"))
        })?
}

struct PlannedCatalogDevice {
    index: u32,
    device_id: knx_core::DeviceId,
    name: String,
    address: Option<knx_core::IndividualAddress>,
    enrich_inputs: Vec<(
        knx_core::ComObjectInstanceId,
        String,
        knx_productdb::query::ComObjectView,
    )>,
}

/// The batch a catalog request would apply to `project` now. Pure: it reads
/// the project and works on a copy of its ID allocators.
struct CatalogPlan {
    command: knx_core::Command,
    /// The allocators after this batch; adopted only for an unbatched single
    /// create, whose command does not carry `ReserveIds`.
    ids: knx_core::IdAllocators,
    created: Vec<PlannedCatalogDevice>,
    batched: bool,
    children_per_item: usize,
    installation: Option<knx_core::InstallationId>,
    allocated: bool,
}

/// The single installation that owns building part `id`, if exactly one does.
fn building_part_installation(
    project: &knx_core::Project,
    id: u32,
) -> Result<knx_core::InstallationId, String> {
    let owners: Vec<_> = project
        .installations
        .iter()
        .filter(|i| {
            i.buildings
                .iter()
                .any(|part| part.id == knx_core::BuildingPartId(id))
        })
        .map(|i| i.id)
        .collect();
    match owners.as_slice() {
        [owner] => Ok(*owner),
        [] => Err(format!("building part {id} not found")),
        _ => Err(format!(
            "building part {id} is listed by several installations; repair it first"
        )),
    }
}

/// Where a catalog request's devices go: the installation of the line, of
/// the building part, or the one named explicitly, which must all agree.
/// `None` keeps the core's rule (first installation, unassigned).
fn resolve_catalog_installation(
    project: &knx_core::Project,
    line_id: Option<u32>,
    options: CatalogCreateOptions,
) -> Result<Option<knx_core::InstallationId>, String> {
    // Locate the owning installation first. A line in the second installation
    // must not be forced into the first one, and an unknown line, building
    // part or installation must not consume IDs or create any devices.
    let line_installation = line_id
        .map(|id| {
            project
                .installations
                .iter()
                .find(|i| {
                    i.topology
                        .lines
                        .iter()
                        .any(|line| line.id == knx_core::LineId(id))
                })
                .map(|i| i.id)
                .ok_or_else(|| format!("item 1: target line {id} not found"))
        })
        .transpose()?;
    let part_installation = options
        .building_part_id
        .map(|id| building_part_installation(project, id))
        .transpose()?;
    let explicit = options
        .installation_id
        .map(|id| {
            project
                .installations
                .iter()
                .find(|i| i.id == knx_core::InstallationId(id))
                .map(|i| i.id)
                .ok_or_else(|| format!("installation {id} not found"))
        })
        .transpose()?;
    if let (Some(line), Some(explicit)) = (line_installation, explicit) {
        if line != explicit {
            return Err(format!(
                "the target line belongs to installation {}, not to the requested installation {}",
                line.0, explicit.0
            ));
        }
    }
    let installation = line_installation.or(explicit);
    if let (Some(part), Some(chosen), Some(part_id)) =
        (part_installation, installation, options.building_part_id)
    {
        if part != chosen {
            return Err(format!(
                "building part {part_id} belongs to installation {}, not installation {}",
                part.0, chosen.0
            ));
        }
    }
    Ok(installation.or(part_installation))
}

fn plan_catalog_batch(
    project: &knx_core::Project,
    request: &CatalogBatchRequest,
    installation: Option<knx_core::InstallationId>,
    product: &CatalogProduct,
) -> Result<CatalogPlan, String> {
    let CatalogBatchRequest {
        line_id,
        name,
        quantity,
        options,
        ..
    } = request;
    let (line_id, quantity, options) = (*line_id, *quantity, *options);
    let base_name = name.trim();

    let mut ids = project.ids.clone();
    // The core allocator increments u32 counters. Check the complete batch
    // before touching any counter: an imported project may already be close
    // to exhaustion, and wrapping would risk duplicate IDs in a release build.
    let max_id = u128::from(u32::MAX);
    if u128::from(ids.peek_device()) + u128::from(quantity) > max_id
        || u128::from(ids.peek_com_object_instance())
            + (product.seeds.len() as u128) * u128::from(quantity)
            > max_id
    {
        return Err("catalog ID range exhausted".into());
    }
    // MODEL-04: both choices are made from the project as it is now, under
    // the same lock that applies the batch, and refuse the whole request
    // before any ID is reserved. The core re-validates every address.
    let addresses = match (options.allocate_addresses, line_id) {
        (true, Some(line)) => Some(
            knx_core::free_line_addresses(project, knx_core::LineId(line), quantity as usize)
                .map_err(|error| error.to_string())?,
        ),
        _ => None,
    };
    // The original single-create API stores the caller's exact name. The web
    // UI trims its own input, but direct clients may have deliberate spacing
    // that a new batch feature must not erase.
    let names = catalog_device_names(project, name, base_name, quantity, options.unique_names);
    let part = options.building_part_id.map(knx_core::BuildingPartId);
    let batched = quantity > 1 || addresses.is_some() || part.is_some();
    let children_per_item = 1 + usize::from(addresses.is_some()) + usize::from(part.is_some());
    let mut commands = Vec::with_capacity(quantity as usize * children_per_item);
    let mut created = Vec::with_capacity(quantity as usize);
    for (index, device_name) in (1..=quantity).zip(names) {
        let device_id = ids.next_device_id().map_err(|error| error.to_string())?;
        let address = addresses.as_ref().map(|all| all[index as usize - 1]);
        let mut com_objects = Vec::with_capacity(product.seeds.len());
        let mut enrich_inputs = Vec::with_capacity(product.seeds.len());
        for (ref_id, view) in &product.seeds {
            let com_id = ids
                .next_com_object_instance_id()
                .map_err(|error| error.to_string())?;
            com_objects.push(knx_core::ComObjectInstance {
                priority_edit: None,
                saved_instance_priority: Default::default(),
                id: com_id,
                source: knx_core::SourceRef {
                    path: ref_id.clone(),
                    ets_id: ref_id.clone(),
                },
                device: device_id,
                number: view.number.unwrap_or(0) as u16,
                text: knx_core::Override::Absent,
                description: knx_core::Override::Absent,
                dpt: knx_core::Override::Absent,
                flags: knx_core::ResolvedFlags::none(),
                size: None,
                is_active: true,
                links: vec![],
                module_instance: None,
            });
            enrich_inputs.push((com_id, ref_id.clone(), view.clone()));
        }
        commands.push(knx_core::Command::CreateDevice {
            device: knx_core::DeviceInstance {
                id: device_id,
                source: knx_core::SourceRef {
                    path: format!("KB-DEV-{}", device_id.0),
                    ets_id: format!("KB-DEV-{}", device_id.0),
                },
                name: device_name.clone(),
                description: None,
                address: None,
                product_ref: product.product_ref.clone(),
                program_ref: product.program_ref.clone(),
                commissioning: knx_core::CommissioningState::default(),
                visibility_calculated: true,
                com_objects: com_objects.iter().map(|c| c.id).collect(),
                binary_data: vec![],
            },
            com_objects,
            program_defaults: Vec::new(),
            installation,
            line: line_id.map(knx_core::LineId),
        });
        if let Some(address) = address {
            commands.push(knx_core::Command::SetIndividualAddress {
                device: device_id,
                address: Some(address),
            });
        }
        if let Some(part) = part {
            commands.push(knx_core::Command::MoveDeviceToBuildingPart {
                device: device_id,
                part: Some(part),
            });
        }
        created.push(PlannedCatalogDevice {
            index,
            device_id,
            name: device_name,
            address,
            enrich_inputs,
        });
    }
    let command = if !batched {
        commands.pop().expect("exactly one device requested")
    } else {
        // Reserve and create as one undoable command. The core's Batch
        // rollback restores the complete project if any item fails.
        let mut batch = Vec::with_capacity(commands.len() + 1);
        batch.push(knx_core::Command::ReserveIds {
            through: ids.clone(),
        });
        batch.extend(commands);
        knx_core::Command::Batch(batch)
    };
    Ok(CatalogPlan {
        command,
        ids,
        created,
        batched,
        children_per_item,
        installation,
        allocated: addresses.is_some(),
    })
}

/// `Ok` when the plan creates exactly the previewed names and addresses.
fn check_expected(
    plan: &CatalogPlan,
    expected: &[ExpectedCatalogDevice],
) -> Result<(), CatalogCreateError> {
    let planned: Vec<_> = plan
        .created
        .iter()
        .map(|item| (item.name.as_str(), item.address))
        .collect();
    let previewed: Vec<_> = expected
        .iter()
        .map(|item| (item.name.as_str(), item.address))
        .collect();
    if planned == previewed {
        return Ok(());
    }
    let describe = |items: &[(&str, Option<knx_core::IndividualAddress>)]| {
        items
            .iter()
            .map(|(name, address)| match address {
                Some(address) => format!("{name} @ {address}"),
                None => (*name).to_string(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    Err(CatalogCreateError::PreviewStale(format!(
        "the project changed since the preview: it would now create [{}] instead of [{}]; preview again",
        describe(&planned),
        describe(&previewed)
    )))
}

fn create_devices_recorded(
    state: &AppState,
    request: CatalogBatchRequest,
    expected: Option<Vec<ExpectedCatalogDevice>>,
    replay: Option<(String, crate::catalog_requests::CatalogRequestFingerprint)>,
) -> Result<CreateDeviceResponse, CatalogCreateError> {
    // Step 1 (design doc §3.1): everything the product database can tell us.
    let product = read_catalog_product(state, &request)?;
    let quantity = request.quantity;

    // Step 2 (design doc §3.2): allocate ids and build the command,
    // holding `project`'s own lock continuously through step 3 below —
    // `product_db` is no longer held.
    let mut project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_mut().ok_or("no project open")?;
    // A concurrent identical request may have committed while the product
    // database was read; this check under `project` is the authoritative one.
    if let Some((id, fingerprint)) = &replay {
        if let Some(replay) = replay_catalog_request(state, project, id, fingerprint)? {
            return Ok(replay);
        }
    }
    // WP-31: refuse while a Save writes, before any ID is reserved or the project mutated;
    // the persist below would otherwise block on the store path with the project held.
    drop(state.store_path.lock_unless_saving()?);
    let installation = match resolve_catalog_installation(project, request.line_id, request.options)
    {
        Ok(installation) => installation,
        Err(reason) => {
            // Placement refusals used to fail inside `CreateDevice::apply`,
            // which logged them. Keep that audit trail even though they are
            // now rejected before reserving IDs and building the batch.
            let source = if quantity == 1 {
                "CreateDevice"
            } else {
                "Batch"
            };
            log_outcome(
                state,
                source,
                source.into(),
                None,
                &Err::<(), _>(reason.clone()),
            );
            return Err(reason.into());
        }
    };
    let plan = plan_catalog_batch(project, &request, installation, &product)?;
    if let Some(expected) = &expected {
        check_expected(&plan, expected)?;
    }
    let CatalogPlan {
        command: cmd,
        ids,
        created,
        batched,
        children_per_item,
        allocated,
        ..
    } = plan;
    // Captured before `do_command` consumes `cmd` below — same convention
    // `apply()` uses, whose `log_outcome` helper this reuses so device
    // creation shows up in the session log too (it can't call `apply()`
    // itself: this function's return type carries creation diagnostics
    // `apply()` doesn't produce, and needs the enrichment pass below run
    // under the same `project` lock before releasing it).
    let cmd_desc = if !batched {
        format!("{cmd:?}")
    } else if allocated {
        format!("Catalog batch create: {quantity} devices with allocated addresses")
    } else {
        format!("Catalog batch create: {quantity} devices")
    };
    let cmd_name = command_name(&cmd);
    let original_project = project;
    let mut candidate = original_project.clone();
    let project = &mut candidate;
    let mut candidate_stack = state
        .command_stack
        .lock()
        .expect("state mutex poisoned")
        .clone();
    let result = candidate_stack
        .do_command(project, cmd)
        .map_err(|error| catalog_creation_error(quantity, children_per_item, error));
    if result.is_err() {
        log_outcome(
            state,
            &cmd_name,
            cmd_name.clone(),
            Some(cmd_desc.clone()),
            &result,
        );
    }
    result?;
    if !batched {
        // Retain the legacy single-command undo/log shape, without leaking
        // allocator IDs when that command was rejected.
        project.ids = ids;
    }

    // Step 3 (design doc §3.3): seed enrichment once, same mapping
    // `knx_productdb::enrich()` uses on import, not pushed onto the undo
    // stack — undoing `CreateDevice` removes the device regardless of
    // which slots got filled. `DeleteDevice`'s inverse carries both halves
    // of the enriched state back: the filled `Override<T>` slots travel
    // inside `ComObjectInstance`, the ADR-0027 side-table entries travel
    // in `CreateDevice::program_defaults`. `issues` (ambiguous DPT lists)
    // are returned as creation diagnostics.
    let mut diagnostics = Vec::new();
    let mut items = Vec::with_capacity(created.len());
    for planned in created {
        let mut issues = Vec::new();
        for (com_id, ref_id, view) in &planned.enrich_inputs {
            knx_productdb::enrich::apply(project, *com_id, ref_id, view, &mut issues);
        }
        let mut item_diagnostics = product.base_diagnostics.clone();
        item_diagnostics.extend(issues.into_iter().map(CreationDiagnostic::from_enrichment));
        diagnostics.extend(item_diagnostics.iter().cloned());
        items.push(CreatedCatalogDevice {
            index: planned.index,
            device_id: planned.device_id,
            name: planned.name,
            address: planned.address,
            diagnostics: item_diagnostics,
        });
    }
    let persistence = persist_native_working(state, project, &candidate_stack);
    log_outcome(
        state,
        &cmd_name,
        cmd_name.clone(),
        Some(cmd_desc),
        &persistence,
    );
    persistence.map_err(CatalogCreateError::from)?;
    *original_project = project.clone();
    *state.command_stack.lock().expect("state mutex poisoned") = candidate_stack;
    if let Some((id, fingerprint)) = replay {
        state
            .catalog_requests
            .lock()
            .expect("state mutex poisoned")
            .record(
                id,
                fingerprint,
                crate::catalog_requests::RecordedCatalogRequest {
                    diagnostics: diagnostics.clone(),
                    items: items.clone(),
                },
            );
    }
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    Ok(CreateDeviceResponse {
        tree: tree_with_state(
            project,
            clean_project.as_ref(),
            &stack,
            import_counts,
            next_project_revision(state),
            state,
            last_saved_at.as_deref(),
        ),
        diagnostics,
        items,
        replayed: false,
    })
}

pub fn delete_device_impl(
    state: &AppState,
    id: u32,
) -> Result<knx_projection::ProjectTree, String> {
    apply(
        state,
        knx_core::Command::DeleteDevice {
            id: knx_core::DeviceId(id),
        },
    )
}

pub fn reconcile_scan_impl(
    state: &AppState,
    range: knx_net::ScannedRange,
    results: &[(knx_core::IndividualAddress, knx_net::ProbeOutcome)],
    excluded: &HashSet<knx_core::IndividualAddress>,
    selected_unexpected: Vec<knx_core::IndividualAddress>,
    selected_missing: Vec<knx_core::IndividualAddress>,
) -> Result<knx_projection::ProjectTree, String> {
    let unexpected_set: HashSet<_> = selected_unexpected.iter().copied().collect();
    if unexpected_set.len() != selected_unexpected.len() {
        return Err("unexpected selection contains duplicate addresses".into());
    }
    let missing_set: HashSet<_> = selected_missing.iter().copied().collect();
    if missing_set.len() != selected_missing.len() {
        return Err("missing selection contains duplicate addresses".into());
    }

    let mut project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_mut().ok_or("no project open")?;
    let project_addresses: Vec<_> = project
        .devices
        .iter()
        .filter_map(|device| device.address)
        .collect();
    let comparison = knx_net::compare_with_project(&range, results, excluded, &project_addresses);
    let allowed_unexpected: HashSet<_> = comparison.unexpected.into_iter().collect();
    let allowed_missing: HashSet<_> = comparison.missing.into_iter().collect();
    if !unexpected_set.is_subset(&allowed_unexpected) {
        return Err("unexpected selection is not part of the current scan comparison".into());
    }
    if !missing_set.is_subset(&allowed_missing) {
        return Err("missing selection is not part of the current scan comparison".into());
    }

    let stack = &mut *state.command_stack.lock().expect("state mutex poisoned");
    if selected_unexpected.is_empty() && selected_missing.is_empty() {
        let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
        let clean_project = state.clean_project.lock().expect("state mutex poisoned");
        let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
        return Ok(tree_with_state(
            project,
            clean_project.as_ref(),
            stack,
            import_counts,
            current_project_revision(state),
            state,
            last_saved_at.as_deref(),
        ));
    }

    let mut commands = Vec::new();
    for address in selected_missing {
        let ids: Vec<_> = project
            .devices
            .iter()
            .filter(|device| device.address == Some(address))
            .map(|device| device.id)
            .collect();
        let [id] = ids.as_slice() else {
            return Err(format!(
                "missing address {address} must resolve to exactly one project device"
            ));
        };
        commands.push(knx_core::Command::DeleteDevice { id: *id });
    }

    if !selected_unexpected.is_empty() {
        let matching_placement = project.installations.iter().find_map(|installation| {
            installation
                .topology
                .lines
                .iter()
                .find(|line| {
                    line.address == range.line
                        && installation
                            .topology
                            .area_of(line.id)
                            .is_some_and(|area| area.address == range.area)
                })
                .map(|line| (installation.id, line.id))
        });
        let (installation, line) = match matching_placement {
            Some((installation, line)) => (Some(installation), Some(line)),
            None => (
                project
                    .installations
                    .first()
                    .map(|installation| installation.id),
                None,
            ),
        };
        let mut ids = project.ids.clone();
        let mut create_commands = Vec::new();
        for address in selected_unexpected {
            let device_id = ids.next_device_id().map_err(|error| error.to_string())?;
            let source_id = format!("KB-SCAN-{:04X}", address.raw());
            create_commands.push(knx_core::Command::CreateDevice {
                device: knx_core::DeviceInstance {
                    id: device_id,
                    source: knx_core::SourceRef {
                        path: source_id.clone(),
                        ets_id: source_id,
                    },
                    name: format!("Scanned device {address}"),
                    description: None,
                    address: Some(address),
                    product_ref: String::new(),
                    program_ref: String::new(),
                    commissioning: knx_core::CommissioningState::default(),
                    visibility_calculated: true,
                    com_objects: Vec::new(),
                    binary_data: Vec::new(),
                },
                com_objects: Vec::new(),
                program_defaults: Vec::new(),
                installation,
                line,
            });
        }
        commands.push(knx_core::Command::ReserveIds { through: ids });
        commands.extend(create_commands);
    }

    let command = knx_core::Command::Batch(commands);
    let command_detail = format!("{command:?}");
    let result = durable_mutation(state, project, stack, &[], |p, s| {
        s.do_command(p, command).map_err(|e| e.to_string())
    });
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let revision = if result.is_ok() {
        next_project_revision(state)
    } else {
        current_project_revision(state)
    };
    let tree = tree_with_state(
        project,
        clean_project.as_ref(),
        stack,
        import_counts,
        revision,
        state,
        last_saved_at.as_deref(),
    );
    log_outcome(
        state,
        "Batch",
        "scan reconciliation".to_string(),
        Some(command_detail),
        &result,
    );
    result.map(|()| tree)
}

/// Builds a `Command::Batch` of one `DeleteDevice` per id, refusing an
/// empty `ids` up front (a `Batch([])` would apply as a documented no-op —
/// see `Command::Batch`'s own doc comment — but an empty batch reaching
/// here means the caller should not have enabled the action at all).
pub fn batch_delete_devices_impl(
    state: &AppState,
    ids: Vec<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    if ids.is_empty() {
        return Err("ids must not be empty".into());
    }
    apply(
        state,
        knx_core::Command::Batch(
            ids.into_iter()
                .map(|id| knx_core::Command::DeleteDevice {
                    id: knx_core::DeviceId(id),
                })
                .collect(),
        ),
    )
}

/// See `batch_delete_devices_impl` — same shape, `DeleteGroupAddress`.
pub fn batch_delete_group_addresses_impl(
    state: &AppState,
    ids: Vec<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    if ids.is_empty() {
        return Err("ids must not be empty".into());
    }
    apply(
        state,
        knx_core::Command::Batch(
            ids.into_iter()
                .map(|id| knx_core::Command::DeleteGroupAddress {
                    id: knx_core::GroupAddressId(id),
                })
                .collect(),
        ),
    )
}

/// See `batch_delete_devices_impl` — same shape, `MoveDeviceToLine`. Every
/// device in `device_ids` moves to the same `line_id` (or unassigned, if
/// `None`), mirroring `move_device_to_line_impl`'s own placement rule.
pub fn batch_move_devices_to_line_impl(
    state: &AppState,
    device_ids: Vec<u32>,
    line_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    if device_ids.is_empty() {
        return Err("deviceIds must not be empty".into());
    }
    let line = line_id.map(knx_core::LineId);
    apply(
        state,
        knx_core::Command::Batch(
            device_ids
                .into_iter()
                .map(|device_id| knx_core::Command::MoveDeviceToLine {
                    device: knx_core::DeviceId(device_id),
                    line,
                })
                .collect(),
        ),
    )
}

/// See `batch_move_devices_to_line_impl` — same shape,
/// `MoveDeviceToBuildingPart`.
pub fn batch_move_devices_to_building_part_impl(
    state: &AppState,
    device_ids: Vec<u32>,
    building_part_id: Option<u32>,
) -> Result<knx_projection::ProjectTree, String> {
    if device_ids.is_empty() {
        return Err("deviceIds must not be empty".into());
    }
    let part = building_part_id.map(knx_core::BuildingPartId);
    apply(
        state,
        knx_core::Command::Batch(
            device_ids
                .into_iter()
                .map(|device_id| knx_core::Command::MoveDeviceToBuildingPart {
                    device: knx_core::DeviceId(device_id),
                    part,
                })
                .collect(),
        ),
    )
}

pub fn undo_impl(state: &AppState) -> Result<knx_projection::ProjectTree, String> {
    let mut project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_mut().ok_or("no project open")?;
    let mut stack = state.command_stack.lock().expect("state mutex poisoned");
    let result = durable_mutation(state, project, &mut stack, &[], |p, s| {
        s.undo(p).map_err(|e| e.to_string())
    });
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let revision = if result.is_ok() {
        next_project_revision(state)
    } else {
        current_project_revision(state)
    };
    let tree = tree_with_state(
        project,
        clean_project.as_ref(),
        &stack,
        import_counts,
        revision,
        state,
        last_saved_at.as_deref(),
    );
    log_outcome(state, "undo", "undo".to_string(), None, &result);
    result.map(|()| tree)
}

pub fn redo_impl(state: &AppState) -> Result<knx_projection::ProjectTree, String> {
    let mut project = state.project.lock().expect("state mutex poisoned");
    let project = project.as_mut().ok_or("no project open")?;
    let mut stack = state.command_stack.lock().expect("state mutex poisoned");
    let result = durable_mutation(state, project, &mut stack, &[], |p, s| {
        s.redo(p).map_err(|e| e.to_string())
    });
    let import_counts = *state.import_counts.lock().expect("state mutex poisoned");
    let clean_project = state.clean_project.lock().expect("state mutex poisoned");
    let last_saved_at = state.last_saved_at.lock().expect("state mutex poisoned");
    let revision = if result.is_ok() {
        next_project_revision(state)
    } else {
        current_project_revision(state)
    };
    let tree = tree_with_state(
        project,
        clean_project.as_ref(),
        &stack,
        import_counts,
        revision,
        state,
        last_saved_at.as_deref(),
    );
    log_outcome(state, "redo", "redo".to_string(), None, &result);
    result.map(|()| tree)
}

// --- Parameter editor (T18 slice 3 task 3, design D20-D26) -----------

/// ISSUE-08: `NoBranchMatched` is the one evaluator diagnostic that reports
/// an expected state rather than a gap (see
/// `knx_productdb::dynamic::Diagnostic::may_hide_refs`); `Info` for it,
/// `Warning` for everything else. `UnresolvedTextPlaceholder` hides no ref
/// either, but leaves a raw `{{Name}}` in visible text, so it stays a warning.
fn diagnostic_severity(
    diagnostic: &knx_productdb::dynamic::Diagnostic,
) -> crate::routes::ParameterDiagnosticSeverityDto {
    match diagnostic {
        knx_productdb::dynamic::Diagnostic::NoBranchMatched { .. } => {
            crate::routes::ParameterDiagnosticSeverityDto::Info
        }
        _ => crate::routes::ParameterDiagnosticSeverityDto::Warning,
    }
}

/// A `Diagnostic`'s machine-readable tag (KNOWN_LIMITATIONS.md §66) paired
/// with its fixed, hand-authored English sentence (design D26) — no
/// `node_id`, no internal identifiers, just what a device-panel user
/// needs to know. The `Debug` form still reaches the wire, unabridged, as
/// `ParameterDiagnosticDto::detail`; only the tag and the English sentence
/// come from here.
fn diagnostic_kind_and_message(
    diagnostic: &knx_productdb::dynamic::Diagnostic,
) -> (crate::routes::ParameterDiagnosticKindDto, &'static str) {
    use crate::routes::ParameterDiagnosticKindDto as Kind;
    use knx_productdb::dynamic::Diagnostic;
    match diagnostic {
        Diagnostic::EvaluationWorkBudgetExhausted { .. } => (
            Kind::EvaluationWorkBudgetExhausted,
            "This program exceeded the evaluation work limit; its incomplete parameter panel is read-only.",
        ),
        Diagnostic::NoBranchMatched { .. } => (
            Kind::NoBranchMatched,
            "A choice did not match any of its options.",
        ),
        Diagnostic::UnparsableTest { .. } => (
            Kind::UnparsableTest,
            "A choice's condition could not be understood.",
        ),
        Diagnostic::UnresolvedParamRef { .. } => (
            Kind::UnresolvedParamRef,
            "A choice's controlling parameter could not be found.",
        ),
        Diagnostic::UnsupportedControlKind { .. } => (
            Kind::UnsupportedControlKind,
            "A choice's controlling parameter uses an unsupported type; its branches were not evaluated.",
        ),
        Diagnostic::NonNumericValue { .. } => (
            Kind::NonNumericValue,
            "A choice's controlling value was not a valid number.",
        ),
        Diagnostic::UnexpectedTypeNoneShape { .. } => (
            Kind::UnexpectedTypeNoneShape,
            "An unusual choice structure was skipped.",
        ),
        Diagnostic::UnrecognizedNode { .. } => (
            Kind::UnrecognizedNode,
            "An unrecognized program element was skipped.",
        ),
        Diagnostic::RefBelowSkippedNode { .. } => (
            Kind::RefBelowSkippedNode,
            "A parameter, object or module inside a skipped element was not evaluated.",
        ),
        Diagnostic::ModuleDefNotFound { .. } => (
            Kind::ModuleDefNotFound,
            "A module could not be found in this program.",
        ),
        Diagnostic::ModuleCycleDetected { .. } => (
            Kind::ModuleCycleDetected,
            "A module refers back to one of its own enclosing modules and was not expanded.",
        ),
        Diagnostic::ModuleNestingTooDeep { .. } => (
            Kind::ModuleNestingTooDeep,
            "A module is nested deeper than this program will expand.",
        ),
        Diagnostic::ModuleExpansionBudgetExhausted { .. } => {
            // Fix round 2: this one diagnostic variant now covers two
            // distinct budgets (module-expansion count and total
            // activated-ref count, see the type's own doc comment) —
            // the wording stays generic on purpose so it reads sensibly
            // for either.
            (
                Kind::ModuleExpansionBudgetExhausted,
                "This program's modules are too numerous to fully expand; the rest were skipped.",
            )
        }
        Diagnostic::MissingValue { .. } => (
            Kind::MissingValue,
            "A choice's controlling parameter has no value.",
        ),
        Diagnostic::ModuleWithoutId { .. } => (
            Kind::ModuleWithoutId,
            "A module instance has no identifier and cannot be matched to stored values.",
        ),
        // Fix round 1 (merge): main's module-argument work (T12) added
        // these three variants against the pre-T14 `diagnostic_message`,
        // which returned a bare string. Folded into the Kind-tagged shape
        // here so they get the same §66 translation path as everything
        // else in this match, instead of staying English-only by accident
        // of merge order.
        Diagnostic::ModuleArgumentNotBound { .. } => (
            Kind::ModuleArgumentNotBound,
            "A module argument could not be matched to the module's declaration and was ignored.",
        ),
        Diagnostic::UnsupportedModuleArgumentKind { .. } => (
            Kind::UnsupportedModuleArgumentKind,
            "A module argument uses a kind this build does not interpret and was ignored.",
        ),
        Diagnostic::UnresolvedTextPlaceholder { .. } => (
            Kind::UnresolvedTextPlaceholder,
            "A text placeholder had no matching module argument and was left as written.",
        ),
        Diagnostic::AssignedControllerDiffers { .. } => (
            Kind::AssignedControllerDiffers,
            "A hidden choice's controlling parameter is set by an assignment KNXBench does not run, to a different value; the result is incomplete.",
        ),
    }
}

/// ADR-0063: preserve the same full identity that Core dedup and section
/// grouping use. Legacy innermost fields remain display context only; they
/// cannot distinguish nameless nested instances. Web's manual `sameScope`
/// adoption remains UI-owned, not solved merely by this additive wire field.
fn module_scope_dto(scope: &knx_productdb::dynamic::ModuleScope) -> crate::routes::ModuleScopeDto {
    crate::routes::ModuleScopeDto {
        node_chain: scope.node_chain(),
        module_node: scope.module_node,
        module_id: scope.module_id.clone(),
        module_def_id: scope.module_def_id.clone(),
    }
}

/// The trailing `_M-<digits>` component of a program-side `Module/@Id`,
/// split into `module_id`'s own prefix (D39: "its text before `_M-<n>`")
/// and the digits. Same hand-rolled greedy-rightmost scan as
/// `decompose_module_qualified`, anchored at the string's end instead of
/// allowing a suffix after it — equivalent to `^(.*)_M-(\d+)$`. `None`
/// when `module_id` has no such trailing component at all, a shape this
/// slice's corpus evidence (E1) never shows but does not assume either.
fn module_id_own_prefix(module_id: &str) -> Option<&str> {
    const MARKER: &str = "_M-";
    let mut best: Option<usize> = None;
    let mut search_from = 0;
    while let Some(relative) = module_id
        .get(search_from..)
        .and_then(|tail| tail.find(MARKER))
    {
        let start = search_from + relative;
        let after_marker = &module_id[start + MARKER.len()..];
        if let Some((_digits, rest)) = take_digits(after_marker) {
            if rest.is_empty() {
                best = Some(start);
            }
        }
        search_from = start + 1;
    }
    best.map(|start| &module_id[..start])
}

/// D39's write target: `format!("{module_id}_MI-{digits}_{suffix}")`,
/// where `suffix` is `declared_id` with `module_id`'s own prefix and one
/// `_` stripped — reproduces the corpus's real stored ids exactly (E1).
/// `None` when `declared_id` does not actually start with that prefix, or
/// `module_id` has no `_M-<n>` shape to strip at all; never invented.
fn module_scoped_write_id(module_id: &str, mi_digits: &str, declared_id: &str) -> Option<String> {
    let prefix = module_id_own_prefix(module_id)?;
    let suffix = declared_id.strip_prefix(prefix)?.strip_prefix('_')?;
    Some(format!("{module_id}_MI-{mi_digits}_{suffix}"))
}

/// Everything `parameter_panel_impl`/`set_parameter_value_impl` share:
/// the assembled read model, plus the raw program-level ingredients D24's
/// write validation needs (kind/bounds/enum live on a declared
/// `ParameterRef` independent of whether it is currently active).
struct PanelAssembly {
    dto: crate::routes::ParameterPanelDto,
    program_id: Option<String>,
    views_by_id: HashMap<String, knx_productdb::query::ParameterView>,
    ref_ids: HashSet<String>,
}

fn empty_assembly(stale: Vec<(String, String)>) -> PanelAssembly {
    PanelAssembly {
        dto: crate::routes::ParameterPanelDto {
            program_id: None,
            source_language: None,
            sections: vec![],
            instance_values: vec![],
            stale: stale
                .into_iter()
                .map(|(ets_id, raw)| crate::routes::StaleParameterDto { ets_id, raw })
                .collect(),
            diagnostics: vec![],
            tree: None,
            unresolved_program: None,
            last_download: None,
        },
        program_id: None,
        views_by_id: HashMap::new(),
        ref_ids: HashSet::new(),
    }
}

/// [`empty_assembly`] for a device whose program did not resolve: names
/// the gap when the device refers to a program at all (ADR-0128).
fn unresolved_assembly(
    stale: Vec<(String, String)>,
    program_ref: &str,
    product_database: bool,
    missing_files: usize,
) -> PanelAssembly {
    let mut assembly = empty_assembly(stale);
    if !program_ref.is_empty() {
        assembly.dto.unresolved_program = Some(crate::routes::UnresolvedProgramDto {
            program_ref: program_ref.to_string(),
            product_database,
            missing_files,
        });
    }
    assembly
}

/// One device's evaluated `Dynamic` tree, from its stored parameter values
/// (design D21/D42), in the server's DTO terms. The evaluation itself lives
/// in `knx_productdb::device_evaluation` (ADR-0090), shared with the MCP
/// adapter; this keeps the panel's stale/diagnostic wording unchanged.
struct DeviceEvaluation {
    caption_fills: crate::parameter_captions::CaptionFills,
    ref_ids: HashSet<String>,
    supplied: HashMap<String, String>,
    validated_scoped: HashMap<(String, String), String>,
    stale: Vec<crate::routes::StaleParameterDto>,
    instance_values: Vec<crate::routes::StaleParameterDto>,
    /// Pass A/B diagnostics, in the order the panel has always listed them.
    diagnostics: Vec<crate::routes::ParameterDiagnosticDto>,
    values: knx_productdb::dynamic::ValueMap,
    activation: knx_productdb::dynamic::Activation,
}

fn evaluate_device(
    products: &knx_productdb::Connection,
    program_id: &str,
    stored: Vec<(String, String)>,
    module_instances: &[knx_core::ModuleInstance],
    language: Option<&str>,
) -> Result<DeviceEvaluation, String> {
    let mut evaluation = knx_productdb::device_evaluation::evaluate_device(
        products,
        program_id,
        stored,
        module_instances,
    )
    .map_err(|e| e.to_string())?;
    let caption_fills = crate::parameter_captions::apply(
        products,
        program_id,
        &mut evaluation,
        module_instances,
        language,
    )?;
    let mut instance_values: Vec<_> = evaluation
        .instance_scoped_ids
        .iter()
        .filter(|(ets_id, _)| !evaluation.scoped_ids.contains_key(*ets_id))
        .filter_map(|(ets_id, (module, instance, declared))| {
            evaluation
                .values
                .get_instance(module, instance, declared)
                .map(|raw| crate::routes::StaleParameterDto {
                    ets_id: ets_id.clone(),
                    raw: raw.into(),
                })
        })
        .collect();
    instance_values.sort_by(|a, b| a.ets_id.cmp(&b.ets_id));
    Ok(DeviceEvaluation {
        caption_fills,
        instance_values,
        ref_ids: evaluation.ref_ids,
        supplied: evaluation.supplied,
        validated_scoped: evaluation.validated_scoped,
        stale: evaluation
            .stale
            .into_iter()
            .map(|s| crate::routes::StaleParameterDto {
                ets_id: s.ets_id,
                raw: s.raw,
            })
            .collect(),
        diagnostics: evaluation.findings.iter().map(finding_dto).collect(),
        values: evaluation.values,
        activation: evaluation.activation,
    })
}

/// The panel's wording for one evaluation finding, unchanged from before
/// the evaluation moved to `knx-productdb`.
fn finding_dto(finding: &EvaluationFinding) -> crate::routes::ParameterDiagnosticDto {
    match finding {
        EvaluationFinding::DuplicateUnscopedValue { ets_id, kept_raw } => {
            crate::routes::ParameterDiagnosticDto {
                scope: None,
                kind: crate::routes::ParameterDiagnosticKindDto::DuplicateUnscopedValue,
                severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
                message: "Two stored values target the same parameter; the later one is ignored."
                    .to_string(),
                detail: format!(
                    "'{ets_id}' has more than one stored row for this device; keeping '{kept_raw}'."
                ),
            }
        }
        EvaluationFinding::DuplicateModuleScopedValue {
            scope,
            winner_ets_id,
            ets_id,
            module_id,
            declared_id,
        } => crate::routes::ParameterDiagnosticDto {
            scope: scope.as_ref().map(|s| module_scope_dto(s)),
            kind: crate::routes::ParameterDiagnosticKindDto::DuplicateModuleScopedValue,
            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
            message:
                "Two stored values target the same module-scoped parameter; the later one is ignored."
                    .to_string(),
            detail: format!(
                "'{winner_ets_id}' and '{ets_id}' both resolve to module '{module_id}' parameter '{declared_id}'; keeping '{winner_ets_id}'."
            ),
        },
    }
}

/// Builds a device's parameter panel (design D20-D23, D26): project state
/// and product database are each locked at most once, never together
/// (Step 1 below locks only `project`; Step 2 locks only `product_db` —
/// the reverse order from `create_device_impl`, per this task's own
/// brief, since here the program reference comes from already-loaded
/// project state rather than the other way around).
fn assemble_parameter_panel(
    state: &AppState,
    device_id: u32,
    language: Option<&str>,
) -> Result<PanelAssembly, String> {
    // The project and the device's baseline are read under one project lock.
    let (project, baseline) = {
        let project = state.project.lock().expect("state mutex poisoned");
        let project = project.as_ref().ok_or("no project open")?.clone();
        let baseline = state
            .parameter_baselines
            .lock()
            .expect("state mutex poisoned")
            .get(knx_core::DeviceId(device_id))
            .cloned();
        (project, baseline)
    };
    let mut assembly = assemble_parameter_panel_for_project(state, &project, device_id, language)?;
    assembly.dto.last_download = Some(crate::parameter_baseline::last_download(
        state,
        &project,
        knx_core::DeviceId(device_id),
        baseline.as_ref(),
    ));
    Ok(assembly)
}

/// Shared read projection, also used to preflight the complete prospective command.
/// The caller owns the project snapshot; catalogue locks never overlap its lock.
fn assemble_parameter_panel_for_project(
    state: &AppState,
    project: &knx_core::Project,
    device_id: u32,
    language: Option<&str>,
) -> Result<PanelAssembly, String> {
    let device = knx_core::DeviceId(device_id);
    let (program_ref, stored, module_instances, object_metadata) = {
        let dev = project
            .devices
            .get(device)
            .ok_or_else(|| format!("device {device_id} not found"))?;
        // D39/D40: this device's own imported `ModuleInstance`s — the
        // project's own answer to "which channel is this," read once here
        // while `project` is locked, cloned so the lock can drop before
        // `product_db` is taken (same discipline as `stored`).
        let (stored, module_instances) = device_parameter_inputs(project, device);
        let object_metadata = dev
            .com_objects
            .iter()
            .filter_map(|id| {
                let object = project.devices.com_object(*id)?;
                let has_dpt = matches!(&object.dpt, knx_core::Override::Value(_))
                    || project
                        .devices
                        .program_defaults(*id)
                        .and_then(|defaults| defaults.dpt.as_ref())
                        .is_some();
                (object.device == device).then(|| crate::parameter_objects::ObjectMetadataInput {
                    id: id.0,
                    reference: object.source.ets_id.clone(),
                    module_based: object.module_instance.is_some(),
                    dpt_resolved: has_dpt,
                })
            })
            .collect::<Vec<_>>();
        (
            dev.program_ref.clone(),
            stored,
            module_instances,
            object_metadata,
        )
    };

    let Some(owner) = state.product_db.as_ref() else {
        return Ok(unresolved_assembly(stored, &program_ref, false, 0));
    };
    // ADR-0128: the manifest, cloned before `product_db` is taken, so an
    // unresolved program can say whether the project's files are missing.
    let manufacturer_refs = state
        .manufacturer_refs
        .lock()
        .expect("state mutex poisoned")
        .clone();

    // Step 2: lock only `product_db` (`project`'s lock above is already
    // dropped — the two mutexes are never held at once).
    owner
        .with_read(|products| -> Result<PanelAssembly, String> {
            let program_id = knx_productdb::query::resolve_program(products, &program_ref)
                .map_err(|e| e.to_string())?;
            let Some(program_id) = program_id else {
                let missing =
                    knx_app::manufacturer_files::missing_from_products(products, &manufacturer_refs)
                        .map_err(|e| e.to_string())?;
                return Ok(unresolved_assembly(
                    stored,
                    &program_ref,
                    true,
                    missing.len(),
                ));
            };

    let device_evaluation = evaluate_device(products, &program_id, stored, &module_instances, language)?;
    let productdb_evaluation = knx_productdb::device_evaluation::DeviceEvaluation {
        values: device_evaluation.values.clone(),
        activation: device_evaluation.activation.clone(),
        ..Default::default()
    };
    let DeviceEvaluation {
        mut caption_fills,
        ref_ids,
        supplied,
        validated_scoped,
        stale,
        instance_values,
        diagnostics: evaluation_diagnostics,
        values,
        activation,
    } = device_evaluation;
    // ADR-0177: axis captions with a declared `TextParameterRefId` resolve the
    // named text parameter in the program scope, reusing the device's own
    // evaluated values via a borrowed view (no second evaluation).
    {
        let mut parameters =
            knx_productdb::text_parameters::TextParameters::load(products, &program_id)
                .map_err(|e| e.to_string())?;
        let layout_for_axes =
            knx_productdb::parameter_layout::load(products, &program_id).map_err(|e| e.to_string())?;
        // ADR-0177: axis `TextParameterRefId`s are not modelled on
        // `dynamic_node`; load their facts directly so the reference resolves.
        let axis_ref_ids: Vec<&str> = layout_for_axes
            .program_grids()
            .flat_map(|grid| grid.rows.iter().chain(grid.columns.iter()))
            .filter_map(|axis| axis.text_parameter_ref_id.as_deref())
            .collect();
        parameters
            .extend_facts(products, &program_id, &axis_ref_ids)
            .map_err(|e| e.to_string())?;
        let values_view = knx_productdb::device_evaluation::DeviceEvaluation {
            supplied: supplied.clone(),
            validated_scoped: validated_scoped.clone(),
            values: values.clone(),
            ..Default::default()
        };
        let texts = knx_productdb::text_parameters::DeviceTexts {
            parameters: &parameters,
            evaluation: &values_view,
            module_instances: &module_instances,
        };
        caption_fills.load_axis_texts(&layout_for_axes, &program_id, &texts)?;
    }
    // ADR-0062: a truncated traversal cannot rule out unseen duplicate
    // module authority. Preserve its prefix for inspection, never for writes.
    let resource_limited = activation.diagnostics.iter().any(|scoped| {
        matches!(
            scoped.diagnostic,
            knx_productdb::dynamic::Diagnostic::EvaluationWorkBudgetExhausted { .. }
                | knx_productdb::dynamic::Diagnostic::ModuleExpansionBudgetExhausted { .. }
        )
    });
    // `language` is the request-supplied display language (T26 Task 2);
    // `None` keeps today's untranslated behaviour exactly as Task 1 left it.
    let views = knx_productdb::query::parameter_views(products, &program_id, language)
        .map_err(|e| e.to_string())?;
    // AR10: the declared language of the untranslated texts, so a field
    // whose `textLanguage` is `null` says what it fell back to.
    let source_language = knx_productdb::query::program_default_language(products, &program_id)
        .map_err(|e| e.to_string())?;
    let object_control_ids =
        crate::parameter_objects::unscoped_object_ids(products, &program_id, &object_metadata)?;
    let views_by_id: HashMap<String, knx_productdb::query::ParameterView> =
        views.iter().cloned().map(|v| (v.id.clone(), v)).collect();
    // ADR-0080: the declared write authority beyond the parameter types.
    let authority =
        knx_productdb::query::write_authority(products, &program_id).map_err(|e| e.to_string())?;

    // Coordinator addition: `parameter_views`' inner joins silently drop
    // a row whose `parameter`/`parameter_type` does not resolve — name
    // the gap instead of letting it vanish unremarked (measured 543/543
    // on the current corpus, so this is not expected to fire on real
    // data; it is here for the day a package does not join cleanly).
    let mut diagnostics = crate::parameter_objects::object_metadata_diagnostics(
        products,
        &program_id,
        &object_metadata,
    )?;
    if views.len() != ref_ids.len() {
        let dropped = ref_ids.len().saturating_sub(views.len());
        diagnostics.push(crate::routes::ParameterDiagnosticDto {
            scope: None,
            kind: crate::routes::ParameterDiagnosticKindDto::ParametersUnreadable,
            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
            message:
                "Some declared parameters could not be read from the product database and are not shown."
                    .to_string(),
            detail: format!(
                "parameter_views returned {} row(s) but parameter_ref_ids declares {} id(s) for program '{program_id}' ({dropped} dropped by an unresolved parameter/parameter_type join)",
                views.len(),
                ref_ids.len()
            ),
        });
    }
    diagnostics.extend(evaluation_diagnostics);

    // Group `Activation::parameter_refs` into one section per distinct
    // scope (D23), preserving each ref's document-order position and the
    // order sections are first encountered.
    //
    // Fix round 1 (blocking finding 4, goal-completion task 11): this key
    // used to be the flat `Option<i64>` `module_node` D18 introduced,
    // which stopped being unique once nesting shipped —
    // `dynamic_node.node_id` resets per `(program_id, module_def_id)`
    // tree, so two distinct nesting chains can reuse the same
    // `module_node` at the same depth under different ancestors, and the
    // sections would silently merge. `ModuleScope::node_chain()` (made
    // `pub` for this) gives the same full-chain key `evaluate`'s own
    // dedup already uses.
    struct SectionBuild<'a> {
        scope: Option<std::rc::Rc<knx_productdb::dynamic::ModuleScope>>,
        ref_ids: Vec<String>,
        /// Per `ref_ids` entry: its index in `activation.parameter_refs` and
        /// its `block_access` (ADR-0139).
        activated: Vec<(usize, Option<String>)>,
        /// ADR-0139: the separators activated in this scope.
        separators: Vec<&'a knx_productdb::dynamic::ActiveSeparator>,
        /// button-literal-passive-v1: reached Buttons with an admitted literal.
        buttons: Vec<&'a knx_productdb::dynamic::ActiveButton>,
        /// nested-block-cell-passive-v1: reached nested blocks with an admitted cell.
        nested_blocks: Vec<&'a knx_productdb::dynamic::ActiveButton>,
        /// inline-section-flatten-v1: activated `Inline` block labels, in
        /// document order, to render as headings inside the parent page.
        inline_labels: Vec<&'a knx_productdb::dynamic::ActiveLabel>,
    }
    let layout =
        knx_productdb::parameter_layout::load(products, &program_id).map_err(|e| e.to_string())?;
    caption_fills.load_grid_axes(products, &program_id, &layout, "", language)?;
    diagnostics.extend(passive_label_binding_diagnostic(
        layout.button_binding(),
        activation.buttons.iter().filter(|b| b.scope.is_none()).count(),
        &program_id,
    ));
    let mut section_order: Vec<Option<Vec<i64>>> = Vec::new();
    let mut sections_by_key: HashMap<Option<Vec<i64>>, SectionBuild> = HashMap::new();
    for (index, active) in activation.parameter_refs.iter().enumerate() {
        let key = active.scope.as_ref().map(|s| s.node_chain());
        let section = sections_by_key.entry(key.clone()).or_insert_with(|| {
            section_order.push(key.clone());
            SectionBuild {
                scope: active.scope.clone(),
                ref_ids: Vec::new(),
                activated: Vec::new(),
                separators: Vec::new(),
                buttons: Vec::new(),
                nested_blocks: Vec::new(),
                inline_labels: Vec::new(),
            }
        });
        section.ref_ids.push(active.ref_id.clone());
        section.activated.push((index, active.block_access.clone()));
    }
    // A scope that activated separators but no parameter still gets its
    // section: an information page is all text (ADR-0139).
    for separator in &activation.separators {
        let key = separator.scope.as_ref().map(|s| s.node_chain());
        sections_by_key
            .entry(key.clone())
            .or_insert_with(|| {
                section_order.push(key.clone());
                SectionBuild {
                    scope: separator.scope.clone(),
                    ref_ids: Vec::new(),
                    activated: Vec::new(),
                    separators: Vec::new(),
                    buttons: Vec::new(),
                    nested_blocks: Vec::new(),
                    inline_labels: Vec::new(),
                }
            })
            .separators
            .push(separator);
    }
    // button-literal-passive-v1: an admitted literal seeds its section too, so
    // a block holding only a source Button label is still an area of its own.
    for button in &activation.buttons {
        let definition = button
            .scope
            .as_ref()
            .map_or("", |scope| scope.module_def_id.as_str());
        if layout.button(definition, button.node_id).is_none() {
            continue;
        }
        let key = button.scope.as_ref().map(|s| s.node_chain());
        sections_by_key
            .entry(key.clone())
            .or_insert_with(|| {
                section_order.push(key.clone());
                SectionBuild {
                    scope: button.scope.clone(),
                    ref_ids: Vec::new(),
                    activated: Vec::new(),
                    separators: Vec::new(),
                    buttons: Vec::new(),
                    nested_blocks: Vec::new(),
                    inline_labels: Vec::new(),
                }
            })
            .buttons
            .push(button);
    }
    // nested-block-cell-passive-v1: an admitted nested cell seeds its section
    // too, so a parent block holding only a nested block is still an area.
    for nested in &activation.nested_blocks {
        let definition = nested
            .scope
            .as_ref()
            .map_or("", |scope| scope.module_def_id.as_str());
        if layout.nested_cell(definition, nested.node_id).is_none() {
            continue;
        }
        let key = nested.scope.as_ref().map(|s| s.node_chain());
        sections_by_key
            .entry(key.clone())
            .or_insert_with(|| {
                section_order.push(key.clone());
                SectionBuild {
                    scope: nested.scope.clone(),
                    ref_ids: Vec::new(),
                    activated: Vec::new(),
                    separators: Vec::new(),
                    buttons: Vec::new(),
                    nested_blocks: Vec::new(),
                    inline_labels: Vec::new(),
                }
            })
            .nested_blocks
            .push(nested);
    }
    // inline-section-flatten-v1: an activated `Inline` block's label seeds its
    // section and is collected per section, in document order.
    for label in &activation.labels {
        if label.kind != "ParameterBlock" {
            continue;
        }
        // The layout walk assigns an inline block's children to the outer
        // group; the label's outer group is looked up again at emission time.
        let key = label.scope.as_ref().map(|s| s.node_chain());
        let section = sections_by_key.entry(key.clone()).or_insert_with(|| {
            section_order.push(key.clone());
            SectionBuild {
                scope: label.scope.clone(),
                ref_ids: Vec::new(),
                activated: Vec::new(),
                separators: Vec::new(),
                buttons: Vec::new(),
                nested_blocks: Vec::new(),
                inline_labels: Vec::new(),
            }
        });
        section.inline_labels.push(label);
    }
    // ADR-0139: an activated separator's text is its label.
    let separator_texts: HashMap<(Option<Vec<i64>>, i64), &str> = activation
        .labels
        .iter()
        .filter(|label| label.kind == "ParameterSeparator")
        .map(|label| {
            (
                (label.scope.as_ref().map(|s| s.node_chain()), label.node_id),
                label.text.as_str(),
            )
        })
        .collect();

    // S4 (fix round 2): a program that declares two `Module` elements
    // with the same `@Id` is malformed -- ETS's own id grammar makes
    // `@Id` unique per instantiation, so the corpus never shows this --
    // but nothing before this slice refused it, and two sections sharing
    // one `module_id` would silently reconstruct the identical
    // `write_ets_id`, collapsing two channels into one write target. Same
    // species of ambiguity D40 already refuses on the project side;
    // counted once here, before any section decides its own authority.
    let module_id_counts: HashMap<String, usize> = section_order
        .iter()
        .filter_map(|key| sections_by_key.get(key))
        .filter_map(|s| s.scope.as_ref().and_then(|sc| sc.module_id.clone()))
        .fold(HashMap::new(), |mut acc, module_id| {
            *acc.entry(module_id).or_insert(0) += 1;
            acc
        });

    let owners = crate::parameter_navigation::AreaOwners::new(&activation, &layout);
    let mut sections = Vec::with_capacity(section_order.len());
    for key in section_order {
        let section = sections_by_key.remove(&key).expect("just inserted above");
        // WP-05n: each section's own defining tree gets its own axis overlay,
        // so a module/Repeat-scoped grid's axes translate without touching the
        // program tree's captions.
        let section_definition = section
            .scope
            .as_ref()
            .map_or("", |s| s.module_def_id.as_str());
        caption_fills.load_grid_axes(
            products,
            &program_id,
            &layout,
            section_definition,
            language,
        )?;
        // D39: a section earns editability, it does not start with it. An
        // unscoped section is editable exactly as before D39. A
        // module-scoped section is editable only when exactly one
        // imported `ModuleInstance` is its `MI-` authority (rules 2-3);
        // every other reason is named in a section diagnostic and the
        // section stays read-only rather than guessing (D40). A module
        // with no `@Id` at all is covered by D37's own diagnostic
        // (`activation.diagnostics`, folded in below) — not repeated here.
        let mi_digits: Option<String> = match &section.scope {
            None => None,
            // ADR-0139: a section of separators alone has no field to authorize.
            Some(_) if section.ref_ids.is_empty() => None,
            Some(scope) => match &scope.module_id {
                None => None,
                Some(module_id)
                    if module_id_counts
                        .get(module_id.as_str())
                        .copied()
                        .unwrap_or(0)
                        > 1 =>
                {
                    diagnostics.push(crate::routes::ParameterDiagnosticDto {
                        scope: section.scope.as_ref().map(|s| module_scope_dto(s)),
                        kind: crate::routes::ParameterDiagnosticKindDto::DuplicateModuleId,
                        severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
                        message:
                            "Two or more sections in this program declare the same module id; its fields are read-only."
                                .to_string(),
                        detail: format!(
                            "Module id '{module_id}' is declared by more than one Module element in this program (a malformed program); refusing to guess which section is authoritative."
                        ),
                    });
                    None
                }
                Some(module_id) => match resolve_mi_authority(&module_instances, module_id) {
                    MiAuthority::Found(digits) => Some(digits),
                    MiAuthority::NoMatch => {
                        diagnostics.push(crate::routes::ParameterDiagnosticDto {
                            scope: section.scope.as_ref().map(|s| module_scope_dto(s)),
                            kind: crate::routes::ParameterDiagnosticKindDto::NoModuleInstanceMatch,
                            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
                            message:
                                "No imported module instance matches this module; its fields are read-only."
                                    .to_string(),
                            detail: format!(
                                "No imported ModuleInstance's RefId matches module '{module_id}' (D39 rule 2, zero matches)."
                            ),
                        });
                        None
                    }
                    MiAuthority::Ambiguous {
                        source_ets_id,
                        instance_ets_ids,
                    } => {
                        diagnostics.push(crate::routes::ParameterDiagnosticDto {
                            scope: section.scope.as_ref().map(|s| module_scope_dto(s)),
                            kind: crate::routes::ParameterDiagnosticKindDto::AmbiguousModuleInstance,
                            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
                            message:
                                "Two or more imported module instances share this module; its fields are read-only."
                                    .to_string(),
                            detail: format!(
                                "RefId '{source_ets_id}' matches module '{module_id}', but {} ModuleInstances claim it ({}); refusing to guess which one is 'MI-' (D40)."
                                    , instance_ets_ids.len(), instance_ets_ids.join(", ")
                            ),
                        });
                        None
                    }
                    MiAuthority::Malformed {
                        source_ets_id,
                        instance_ets_id,
                    } => {
                        diagnostics.push(crate::routes::ParameterDiagnosticDto {
                            scope: section.scope.as_ref().map(|s| module_scope_dto(s)),
                            kind: crate::routes::ParameterDiagnosticKindDto::MalformedModuleInstanceId,
                            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
                            message:
                                "An imported module instance's identifier has an unexpected shape; this module's fields are read-only."
                                    .to_string(),
                            detail: format!(
                                "The ModuleInstance for RefId '{source_ets_id}' has Id '{instance_ets_id}', which does not decompose as '<RefId>_MI-<digits>' (D39 rule 3)."
                            ),
                        });
                        None
                    }
                },
            },
        };
        let mut fields = Vec::with_capacity(section.ref_ids.len());
        // ADR-0139: per field, its index in `activation.parameter_refs`.
        let mut field_positions: Vec<usize> = Vec::with_capacity(section.ref_ids.len());
        let mut refused: Vec<(WriteRefusal, String)> = Vec::new();
        // ADR-0137: distinct (group key, block node) pairs in first-field order.
        let mut grid_groups: Vec<(String, i64)> = Vec::new();
        let definition = section
            .scope
            .as_ref()
            .map_or("", |s| s.module_def_id.as_str());
        // The group a field or separator belongs to, as the wire names it.
        let mut group_dto = |group: knx_productdb::parameter_layout::Group,
                             captions: &mut crate::parameter_captions::CaptionFills|
         -> Result<_, String> {
            let label = activation
                .labels
                .iter()
                .find(|label| label.node_id == group.node_id && label.scope == section.scope)
                .map(|label| label.text.as_str())
                .or(group.text.as_deref())
                .filter(|text| !text.trim().is_empty())
                .or_else(|| {
                    group
                        .caption_ref
                        .as_ref()
                        .and_then(|reference| views_by_id.get(reference))
                        .and_then(|caption| caption.text.as_deref().or(caption.name.as_deref()))
                });
            let key = group
                .element_id
                .unwrap_or_else(|| format!("node:{}", group.node_id));
            if !grid_groups.iter().any(|(_, node)| *node == group.node_id) {
                grid_groups.push((key.clone(), group.node_id));
            }
            let (label, label_fill) = captions.copy(
                (
                    section.scope.as_ref().map(|s| s.node_chain()),
                    group.node_id,
                ),
                label,
            )?;
            Ok(crate::routes::ParameterGroupDto {
                container: owners.container(&section.scope, group.node_id, captions)?,
                key,
                label,
                label_fill,
            })
        };
        for (ref_id, (position, block_access)) in section.ref_ids.iter().zip(&section.activated) {
            // A ref the join dropped (see the diagnostic above) has no
            // metadata to show; it is not fabricated here.
            let Some(view) = views_by_id.get(ref_id) else {
                continue;
            };
            let refusal = write_refusal(view, &authority, block_access.as_deref());
            if let Some(refusal) = refusal {
                refused.push((refusal, view.id.clone()));
            }
            // D42: display reads through `ValueMap` alone — it already
            // knows, per scope, whether a stored (possibly module-scoped)
            // value or the program default answers.
            let value = values
                .get(section.scope.as_ref().map(|s| s.as_ref()), ref_id)
                .map(str::to_string);
            let is_scoped_stored = section.scope.as_ref().is_some_and(|scope| {
                scope.module_id.as_ref().is_some_and(|module_id| {
                    validated_scoped.contains_key(&(module_id.clone(), ref_id.clone()))
                })
            });
            let value_source =
                if is_scoped_stored || (section.scope.is_none() && supplied.contains_key(ref_id)) {
                    "Stored".to_string()
                } else {
                    "ProgramDefault".to_string()
                };
            // D39/D43: the write target this field's own suffix
            // reconstructs to, if any — a per-field outcome, since one
            // field's suffix failing to strip the module prefix must not
            // silently take its section-siblings down with it. S8 (fix
            // round 2): matched on `(scope, mi_digits)` together rather
            // than gating on a separately-computed `section_earned_
            // authority` bool and falling back to an empty-string
            // sentinel for "no authority" -- a missing `MI-` authority
            // now has no string standing in for it anywhere, not even an
            // unreachable one; the `(Some(_), None)` arm returns `None`
            // directly.
            let write_ets_id = if resource_limited || refusal.is_some() || !carries_value(view) {
                None
            } else {
                match (&section.scope, mi_digits.as_deref()) {
                    (None, _) => Some(view.id.clone()),
                    (Some(_), None) => None,
                    (Some(scope), Some(digits)) => scope
                        .module_id
                        .as_ref()
                        .and_then(|module_id| module_scoped_write_id(module_id, digits, &view.id)),
                }
            };
            let editable = write_ets_id.is_some();
            let presentation = layout.field(definition, &view.id);
            let cell = presentation.cell.map(crate::parameter_grid::cell_dto);
            let group = presentation
                .group
                .map(|group| group_dto(group, &mut caption_fills))
                .transpose()?;
            field_positions.push(*position);
            fields.push(crate::routes::ParameterFieldDto {
                group,
                controls_com_objects: presentation.controls_com_objects,
                cell,
                indent_level: presentation.indent_level,
                controlled_com_object_ids: if section.scope.is_none() {
                    presentation
                        .controlled_object_refs
                        .iter()
                        .filter_map(|reference| object_control_ids.get(reference))
                        .flatten()
                        .copied()
                        .collect::<std::collections::BTreeSet<_>>()
                        .into_iter()
                        .collect()
                } else {
                    Vec::new()
                },
                ets_id: view.id.clone(),
                name: view.name.clone(),
                name_language: view.name_language.clone(),
                text: view.text.clone(),
                text_language: view.text_language.clone(),
                suffix_text: view.suffix_text.clone(),
                suffix_text_language: view.suffix_text_language.clone(),
                kind: view.kind.clone(),
                value,
                value_source,
                editable,
                min: view.min_inclusive.clone(),
                max: view.max_inclusive.clone(),
                enum_options: view
                    .enum_options
                    .iter()
                    .enumerate()
                    .map(|(i, (value, text))| crate::routes::EnumOptionDto {
                        value: value.clone(),
                        text: text.clone(),
                        language: view.enum_option_languages.get(i).cloned().flatten(),
                    })
                    .collect(),
                display_order: view.display_order,
                access: effective_access(view).map(str::to_string),
                block_access: block_access.clone(),
                write_ets_id,
            });
        }
        // ADR-0139: each separator sits before the first field activated
        // after it; its own and its blocks' `Access` stay separate facts.
        let separators = section
            .separators
            .iter()
            .map(|separator| {
                let declaration = layout
                    .separator_declaration(definition, separator.node_id)
                    .cloned()
                    .unwrap_or_default();
                let scope_key = separator.scope.as_ref().map(|s| s.node_chain());
                let (text, text_fill) = caption_fills.copy(
                    (scope_key.clone(), separator.node_id),
                    separator_texts
                        .get(&(scope_key, separator.node_id))
                        .copied(),
                )?;
                Ok(crate::routes::ParameterSeparatorDto {
                    position: field_positions
                        .partition_point(|&field| field < separator.parameter_refs_before),
                    group: declaration
                        .group
                        .map(|group| group_dto(group, &mut caption_fills))
                        .transpose()?,
                    element_id: declaration.element_id,
                    text,
                    text_fill,
                    ui_hint: declaration.ui_hint,
                    access: declaration.access,
                    block_access: separator.block_access.clone(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        // button-literal-passive-v1: literal text and cell only, charged to the
        // same copy budget; no handler data, field, value or write target.
        // inline-section-flatten-v1: an activated `Inline` block's label becomes
        // a passive heading in its outer group; no cell, no write target.
        let mut passive_labels = section
            .inline_labels
            .iter()
            .filter_map(|label| {
                layout
                    .inline_label_group(definition, label.node_id)
                    .map(|group| (label, group))
            })
            .map(|(label, group)| {
                let (text, text_fill) = caption_fills.copy(
                    (
                        label.scope.as_ref().map(|s| s.node_chain()),
                        label.node_id,
                    ),
                    Some(&label.text),
                )?;
                Ok(crate::routes::ParameterPassiveLabelDto {
                    kind: crate::routes::ParameterPassiveLabelKindDto::InlineHeading,
                    element_id: String::new(),
                    text: text.unwrap_or_default(),
                    text_fill,
                    cell: None,
                    group: group_dto(group.clone(), &mut caption_fills)?,
                    block_access: None,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        passive_labels.extend(section
            .buttons
            .iter()
            .filter_map(|button| {
                layout
                    .button(definition, button.node_id)
                    .map(|literal| (button, literal))
            })
            .map(|(button, literal)| {
                // WP-05 `button-text-parameter-ref-v1`: a placeholder in the button's
                // `@Text` fills from the text parameter its `@TextParameterRefId` names,
                // resolved in the button's own scope, through the shared budget.
                // WP-05m `button-label-fill-provenance-v1`: the shown text's provenance
                // fill travels with the label: the overlay translation's own fill, or
                // the positional fill's when a placeholder was filled.
                // WP-05 `button-text-translated-fill-v1`: a requested language's own
                // translation of the Button is applied first; its placeholder was
                // already filled, with provenance, so only an untranslated Button
                // takes the fill branch and fills the source template itself.
                let key = (
                    button.scope.as_ref().map(|s| s.node_chain()),
                    button.node_id,
                );
                let translated = caption_fills.translated_text(key.clone());
                let (text, text_fill) = match &literal.text_parameter_ref {
                    Some(reference) if literal.text.contains("{{") && translated.is_none() => {
                        // WP-05 `button-text-parameter-ref-v1`: fill the placeholder
                        // from the named text parameter through the shared budget.
                        let mut parameters =
                            knx_productdb::text_parameters::TextParameters::load(
                                products, &program_id,
                            )
                            .map_err(|e| e.to_string())?;
                        parameters
                            .extend_facts(products, &program_id, &[reference.as_str()])
                            .map_err(|e| e.to_string())?;
                        let place = match button.scope.as_ref() {
                            None => knx_productdb::text_parameters::TextParameterScope::Program,
                            Some(s) => knx_productdb::text_parameters::TextParameterScope::Module(
                                s.module_id.as_deref(),
                            ),
                        };
                        let texts = knx_productdb::text_parameters::DeviceTexts {
                            parameters: &parameters,
                            evaluation: &productdb_evaluation,
                            module_instances: &module_instances,
                        };
                        let value = {
                            let budget = caption_fills.budget_mut();
                            texts
                                .fill_rename_scoped(
                                    &literal.text,
                                    place,
                                    button.node_id,
                                    Some(reference),
                                    budget,
                                )
                                .map_err(|e| e.to_string())?
                        };
                        caption_fills
                            .admit_copy(&value.text)
                            .map_err(|e| e.to_string())?;
                        let fill = crate::com_object_activation::text_fill(
                            value.source,
                            &literal.text,
                        );
                        if let Some(fill) = &fill {
                            caption_fills
                                .admit_copy(&fill.template)
                                .map_err(|e| e.to_string())?;
                        }
                        (value.text, fill)
                    }
                    // button-text-overlay-v1 (WP-05g): a requested language's own
                    // `Text` translation for the Button's identity overlays the
                    // literal source text; no translation keeps the literal.
                    _ => {
                        // F02: the Button's exact scope key; node numbers restart per tree.
                        let (text, fill) = caption_fills
                            .copy(key, Some(translated.as_deref().unwrap_or(&literal.text)))?;
                        (text.expect("present literal"), fill)
                    }
                };
                Ok(crate::routes::ParameterPassiveLabelDto {
                    kind: crate::routes::ParameterPassiveLabelKindDto::ButtonLiteral,
                    element_id: literal.element_id.clone(),
                    text,
                    text_fill,
                    cell: Some(crate::parameter_grid::cell_dto(literal.cell)),
                    group: group_dto(literal.group.clone(), &mut caption_fills)?,
                    block_access: button.block_access.clone(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?);
        push_write_refusals(
            &mut diagnostics,
            section.scope.as_ref().map(|s| module_scope_dto(s)),
            refused,
        );
        // nested-block-cell-passive-v1: placement and literal caption only,
        // charged to the same copy budget; never a field, value or write target.
        let nested_cells = section
            .nested_blocks
            .iter()
            .filter_map(|nested| {
                layout
                    .nested_cell(definition, nested.node_id)
                    .map(|cell| (nested, cell))
            })
            .map(|(nested, cell)| {
                Ok(crate::routes::ParameterNestedCellDto {
                    element_id: cell.element_id.clone(),
                    text: cell
                        .text
                        .as_ref()
                        .map(|text| caption_fills.copy_text(Some(text)))
                        .transpose()?
                        .flatten(),
                    cell: crate::parameter_grid::cell_dto(cell.cell),
                    group: group_dto(cell.group.clone(), &mut caption_fills)?,
                    block_access: nested.block_access.clone(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let group_layouts = grid_groups
            .into_iter()
            .map(|(key, block_node)| {
                crate::parameter_grid::group_layout_dto(
                    &layout,
                    definition,
                    key,
                    block_node,
                    &mut caption_fills,
                    activation
                        .labels
                        .iter()
                        .filter(|label| label.scope == section.scope),
                )
            })
            .collect::<Result<Vec<_>, String>>()?
            .into_iter()
            .flatten()
            .collect();
        sections.push(crate::routes::ParameterSectionDto {
            scope: section.scope.as_ref().map(|s| module_scope_dto(s)),
            fields,
            separators,
            group_layouts,
            passive_labels,
            nested_cells,
        });
    }

    // D26: every `Activation` diagnostic, mapped 1:1, in order.
    for scoped in &activation.diagnostics {
        let (kind, message) = diagnostic_kind_and_message(&scoped.diagnostic);
        diagnostics.push(crate::routes::ParameterDiagnosticDto {
            scope: scoped.scope.as_ref().map(|s| module_scope_dto(s)),
            kind,
            severity: diagnostic_severity(&scoped.diagnostic),
            message: message.to_string(),
            detail: format!("{:?}", scoped.diagnostic),
        });
    }

    Ok(PanelAssembly {
        dto: crate::routes::ParameterPanelDto {
            program_id: Some(program_id.clone()),
            source_language,
            sections,
            stale,
            instance_values,
            diagnostics,
            tree: None,
            unresolved_program: None,
            last_download: None,
        },
        program_id: Some(program_id),
        views_by_id,
        ref_ids,
    })
        })
        .map_err(|e| format!("the product database is unavailable: {e}"))?
}

/// ADR-0080: why a field is not writable beyond the evaluation's own
/// reasons. Ordered as the diagnostics are emitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum WriteRefusal {
    AuthorityUnavailable,
    AccessReadOnly,
    /// ADR-0139: an enclosing `ParameterBlock` declares `None` or `Read`.
    BlockAccessRestricted,
    ManufacturerCalculation,
}

/// The access a program declares for one field: the `ParameterRef`'s when
/// present, otherwise the `Parameter`'s — the same layering `Text` and
/// `Value` use (design D22). ADR-0080 records this precedence as an
/// inference; it only decides which fields keep write authority.
fn effective_access(view: &knx_productdb::query::ParameterView) -> Option<&str> {
    view.ref_access.as_deref().or(view.access.as_deref())
}

/// Whether a field has a value at all. Kind `None` (ETS `TypeNone`, legacy
/// atomic type 0) declares a heading, label or empty spacer: it is listed
/// for display, never offered as an input and never written (KL §128).
/// It is not a refusal, so it adds no warning either.
fn carries_value(view: &knx_productdb::query::ParameterView) -> bool {
    view.kind != "None"
}

/// The first ADR-0080 reason that refuses a write to `view`, if any. An
/// absent access on both levels refuses nothing: no default is invented.
/// `block_access` is the evaluator's `ActiveRef::block_access`: present only
/// when an enclosing block restricts (ADR-0139).
fn write_refusal(
    view: &knx_productdb::query::ParameterView,
    authority: &knx_productdb::query::WriteAuthority,
    block_access: Option<&str>,
) -> Option<WriteRefusal> {
    if !authority.recorded {
        return Some(WriteRefusal::AuthorityUnavailable);
    }
    if effective_access(view).is_some_and(|access| access != "ReadWrite") {
        return Some(WriteRefusal::AccessReadOnly);
    }
    if block_access.is_some_and(|access| access != "ReadWrite") {
        return Some(WriteRefusal::BlockAccessRestricted);
    }
    if authority.calculated.contains_key(&view.id) {
        return Some(WriteRefusal::ManufacturerCalculation);
    }
    None
}

/// `button-literal-passive-v1`: one program-level warning when a refused
/// source binding hides the label of at least one reached program `Button`.
/// A refusal no reached `Button` would show stays silent.
fn passive_label_binding_diagnostic(
    binding: knx_productdb::parameter_layout::ButtonBinding,
    reached: usize,
    program_id: &str,
) -> Option<crate::routes::ParameterDiagnosticDto> {
    use knx_productdb::parameter_layout::ButtonBinding;
    let cause = match binding {
        ButtonBinding::Bound => return None,
        ButtonBinding::SourceUnavailable => {
            "sourceUnavailable: no hash-checked retained source, no unique program owner, or the read budget ran out"
        }
        ButtonBinding::StructuralDrift => {
            "structuralDrift: the stored Dynamic nodes and the retained source structure differ"
        }
        ButtonBinding::DuplicateButtonId => {
            "duplicateButtonId: two program-owned Buttons declare the same Id"
        }
    };
    (reached > 0).then(|| crate::routes::ParameterDiagnosticDto {
        scope: None,
        kind: crate::routes::ParameterDiagnosticKindDto::PassiveLabelsUnbound,
        severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
        message: "Source button labels of this program are not shown because they could not be bound to its stored product source.".to_string(),
        detail: format!(
            "{cause}; {reached} reached Button(s) show no label (program '{program_id}')."
        ),
    })
}

/// One warning per section and reason, naming every affected field in
/// `detail` (ADR-0080 rule 4). Nothing is emitted for a section without
/// refusals.
fn push_write_refusals(
    diagnostics: &mut Vec<crate::routes::ParameterDiagnosticDto>,
    scope: Option<crate::routes::ModuleScopeDto>,
    mut refused: Vec<(WriteRefusal, String)>,
) {
    refused.sort();
    let mut start = 0;
    while start < refused.len() {
        let reason = refused[start].0;
        let end = refused[start..]
            .iter()
            .position(|(r, _)| *r != reason)
            .map_or(refused.len(), |offset| start + offset);
        let ids: Vec<&str> = refused[start..end]
            .iter()
            .map(|(_, id)| id.as_str())
            .collect();
        let (kind, message, why) = match reason {
            WriteRefusal::AuthorityUnavailable => (
                crate::routes::ParameterDiagnosticKindDto::WriteAuthorityUnavailable,
                "The product database has no recorded write authority for this program; its fields are read-only. Reinstall the product to record it.",
                "no write authority recorded for this program (v20 backfill failed)",
            ),
            WriteRefusal::AccessReadOnly => (
                crate::routes::ParameterDiagnosticKindDto::ParameterAccessReadOnly,
                "Some fields are declared read-only or hidden by the manufacturer (Access); they are not writable.",
                "effective Access is not ReadWrite",
            ),
            WriteRefusal::BlockAccessRestricted => (
                crate::routes::ParameterDiagnosticKindDto::ParameterBlockAccessRestricted,
                "Some fields sit in a parameter group the manufacturer declared read-only or hidden (Access); they are not writable.",
                "an enclosing ParameterBlock's Access is not ReadWrite",
            ),
            WriteRefusal::ManufacturerCalculation => (
                crate::routes::ParameterDiagnosticKindDto::ManufacturerCalculation,
                "Some fields are inputs or results of a manufacturer calculation that KNXBench does not run; they are read-only.",
                "named by a ParameterCalculation",
            ),
        };
        diagnostics.push(crate::routes::ParameterDiagnosticDto {
            scope: scope.clone(),
            kind,
            severity: crate::routes::ParameterDiagnosticSeverityDto::Warning,
            message: message.to_string(),
            detail: format!("{} field(s), {why}: {}", ids.len(), ids.join(", ")),
        });
        start = end;
    }
}

pub(crate) fn parameter_panel_impl(
    state: &AppState,
    device_id: u32,
    language: Option<&str>,
) -> Result<crate::routes::ParameterPanelDto, String> {
    assemble_parameter_panel(state, device_id, language).map(|assembly| assembly.dto)
}

/// True if `s` holds a character outside XML 1.0's own `Char` production
/// (`#x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] |
/// [#x10000-#x10FFFF]`) — one no XML 1.0 document can represent at all,
/// escaped or not (a lone Unicode surrogate can never occur here: `char`
/// already excludes it). Such a value is unrepresentable in the markup
/// this project's documentation export writes, and was unrepresentable in
/// the `.knxproj` it was read from — accepting one would mean storing a
/// parameter value that no document can ever state again. Rejected at the
/// edit, which is the only place one can enter.
/// T18 slice 5's own addition, applied below to every kind that can carry
/// free-form text; `Number`/`Restriction` never need it (already
/// numeric/enum-only) and `None` is never writable at all.
fn contains_disallowed_xml_char(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        (cp < 0x20 && !matches!(cp, 0x9 | 0xA | 0xD)) || cp == 0xFFFE || cp == 0xFFFF
    })
}

/// The exact `TypeIPAddress` IPv6 encoding the KNX Project Schema
/// documents: "eight groups of four hexadecimal digits, separated by
/// colons, e.g. 2001:0db8:85a3:0000:0000:8a2e:0370:7334" (`Project
/// Schema23 v01.00.00.pdf`, §1.1.3.19 `simpleType Value_t`, p.31/64 — the
/// `TypeFloat` row's citation two arms up is p.30/64; the page breaks
/// between the two rows of this same table, and the IPv6 sentence lands on
/// the far side of it — extracted verbatim via `pdftotext -layout`).
/// Deliberately narrower than
/// `std::net::Ipv6Addr::from_str`, which also accepts `::`-compressed and
/// short-group forms this schema text never mentions; accepting those here
/// would be inventing a rule and presenting it as the schema's, which T18
/// slice 5 was explicitly told not to do (see
/// docs/KNOWN_LIMITATIONS.md §3 for the recorded gap).
fn is_schema_ipv6(s: &str) -> bool {
    let groups: Vec<&str> = s.split(':').collect();
    groups.len() == 8
        && groups
            .iter()
            .all(|g| g.len() == 4 && g.chars().all(|c| c.is_ascii_hexdigit()))
}

/// WP-08: `TypeDate`'s value as Project Schema23 v01.00.00 §1.1.3.19
/// (`Value_t`, p.30-31/64) spells it, `yyyy-mm-dd`, and naming a day that
/// exists in the Gregorian calendar. Exactly four year digits and two each
/// for month and day; no sign, time zone, time or padding, which that text
/// does not mention. No year range is imposed: the declared `Encoding`
/// (`DPT 11`, years 1990-2089) is not attributed to the stored value, and a
/// collection default lies before 1990 (docs/research/2026-10-28-typedate-value-form.md).
fn is_schema_date(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !digits(0..4) || !digits(5..7) {
        return false;
    }
    if !digits(8..10) {
        return false;
    }
    let number =
        |r: std::ops::Range<usize>| b[r].iter().fold(0u32, |n, d| n * 10 + u32::from(d - b'0'));
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// D24 step 3: kind-appropriate validation of a candidate raw value
/// against its declared `ParameterView`. `Number`/`Restriction` use the
/// program's own bounds/enumeration. `None` is never writable (slice 1's
/// D9). `Float`/`Text`/`IPAddress` (T18 slice 5) validate against the
/// `.knxprod`/`.knxproj` schema's own documented or corpus-observed
/// encoding for that kind — see each arm's own comment for its evidence.
/// `Time` (PDB-9) shares `Number`'s integer-and-bounds check: the Project
/// Schema's `Value_t` table documents its encoding as "Same as TypeNumber",
/// and every one of the 17 corpus `TypeTime` declarations carries integer
/// bounds. `Date` (WP-08) checks `Value_t`'s `yyyy-mm-dd` (`is_schema_date`).
/// `Picture`/`Raw`/`Color` stay a non-empty-string-plus-XML-safety
/// check: none of them has a documented value encoding in `Value_t` or in
/// either spec knowledge base. They are *not* absent from the corpus — the
/// PDB-9 read-only scan of 304 distinct programs found `TypePicture` 1,118,
/// `TypeColor` 115 and `TypeRawData` 3 times (an earlier note here said
/// zero; that scan missed the archive members) — but a declaration is not
/// an encoding, so there is still no format to validate against without
/// inventing one. Recorded, not pretended away, in
/// docs/KNOWN_LIMITATIONS.md §3.
fn validate_kind_and_bounds(
    view: &knx_productdb::query::ParameterView,
    raw: &str,
) -> Result<(), String> {
    match view.kind.as_str() {
        "None" => Err(format!(
            "'{}' has parameter kind None, which carries no writable value",
            view.id
        )),
        "Number" | "Time" => {
            if raw.is_empty() {
                return Err(format!("'{}' requires a non-empty value", view.id));
            }
            let parsed: i64 = raw.parse().map_err(|_| {
                format!(
                    "'{}' is {}-kind; '{raw}' does not parse as an integer",
                    view.id, view.kind
                )
            })?;
            if let Some(min) = &view.min_inclusive {
                let min: i64 = min.parse().map_err(|_| {
                    format!(
                        "program declares an unparsable min_inclusive '{min}' for '{}'",
                        view.id
                    )
                })?;
                if parsed < min {
                    return Err(format!("'{}' must be >= {min} (got {parsed})", view.id));
                }
            }
            if let Some(max) = &view.max_inclusive {
                let max: i64 = max.parse().map_err(|_| {
                    format!(
                        "program declares an unparsable max_inclusive '{max}' for '{}'",
                        view.id
                    )
                })?;
                if parsed > max {
                    return Err(format!("'{}' must be <= {max} (got {parsed})", view.id));
                }
            }
            Ok(())
        }
        "Restriction" => {
            if view.enum_options.iter().any(|(value, _)| value == raw) {
                Ok(())
            } else {
                Err(format!(
                    "'{}' is Restriction-kind; '{raw}' is not one of its declared values",
                    view.id
                ))
            }
        }
        "Float" => {
            if raw.is_empty() {
                return Err(format!("'{}' requires a non-empty value", view.id));
            }
            if contains_disallowed_xml_char(raw) {
                return Err(format!(
                    "'{}' contains a character no XML 1.0 document can represent",
                    view.id
                ));
            }
            // Value_t's own encoding for a stored `TypeFloat` is scientific
            // notation with 16 significant digits and a 3-digit exponent
            // ("Project Schema23 v01.00.00.pdf" §1.1.3.19, p.30/64) — but
            // that describes the wire format `value.ToString("E15", ...)`
            // produces, not what a person types into a form field, and this
            // design stores `raw` verbatim rather than reformatting it
            // (constraint 5: no change to the stored representation). So
            // this accepts any finite number in ordinary decimal or
            // scientific notation and leaves the E15 wire-format question
            // open — recorded in docs/KNOWN_LIMITATIONS.md §3.
            let parsed: f64 = raw.parse().map_err(|_| {
                format!(
                    "'{}' is Float-kind; '{raw}' does not parse as a number",
                    view.id
                )
            })?;
            if !parsed.is_finite() {
                return Err(format!(
                    "'{}' must be a finite number, not '{raw}'",
                    view.id
                ));
            }
            // `min_inclusive`/`max_inclusive` on a `Float` kind come from
            // `<TypeFloat minInclusive maxInclusive>` (corpus-observed, MDT
            // `M-0083_A-0317-31-7DC6_PT-2ByteFloatTemp`:
            // `minInclusive="-100" maxInclusive="200"`) via the same
            // generic columns `Number` already reads above.
            if let Some(min) = &view.min_inclusive {
                let min: f64 = min.parse().map_err(|_| {
                    format!(
                        "program declares an unparsable min_inclusive '{min}' for '{}'",
                        view.id
                    )
                })?;
                if !min.is_finite() {
                    return Err(format!(
                        "program declares a non-finite min_inclusive '{min}' for '{}'",
                        view.id
                    ));
                }
                if parsed < min {
                    return Err(format!("'{}' must be >= {min} (got {parsed})", view.id));
                }
            }
            if let Some(max) = &view.max_inclusive {
                let max: f64 = max.parse().map_err(|_| {
                    format!(
                        "program declares an unparsable max_inclusive '{max}' for '{}'",
                        view.id
                    )
                })?;
                if !max.is_finite() {
                    return Err(format!(
                        "program declares a non-finite max_inclusive '{max}' for '{}'",
                        view.id
                    ));
                }
                if parsed > max {
                    return Err(format!("'{}' must be <= {max} (got {parsed})", view.id));
                }
            }
            Ok(())
        }
        "Text" => {
            if raw.is_empty() {
                return Err(format!("'{}' requires a non-empty value", view.id));
            }
            if contains_disallowed_xml_char(raw) {
                return Err(format!(
                    "'{}' contains a character no XML 1.0 document can represent",
                    view.id
                ));
            }
            // `size_in_bit` on a `Text` kind comes from `<TypeText
            // SizeInBit="…">`'s own declared storage size (corpus-observed,
            // MDT `M-0083_A-0317-31-7DC6`: `SizeInBit="240"` and `"640"`).
            // UTF-8 byte length is used as the size proxy — KNX text
            // parameters are conventionally single-byte-per-character
            // (ISO 8859-1-shaped), unverified for this exact attribute, so
            // this is the conservative direction: it can only reject a
            // value ISO 8859-1 would have allowed, never accept one that
            // overflows the device's declared storage.
            if let Some(size_in_bit) = view.size_in_bit {
                // Rounded up, not floored: a device field declared
                // `SizeInBit="4"` still has a whole byte of storage — ETS
                // devices are byte-addressed, and no `.knxprod` under
                // `OriginalData/` declares a `TypeText` whose `SizeInBit`
                // is not itself a multiple of 8, so this is untested
                // against a non-multiple-of-8 real value either way. Floor
                // division would give `max_bytes = 0` for such a field —
                // unwritable by construction, which is worse than the
                // rounding-up direction's only risk (accepting one byte
                // more than the true storage, for a declaration this
                // corpus has never actually produced).
                //
                // `size_in_bit` is whatever `parse_i64` accepted from an
                // untrusted `TypeText/@SizeInBit` — a manufacturer file
                // could declare `i64::MAX`, and plain `size_in_bit + 7`
                // would panic on overflow in a debug build or wrap to a
                // negative `max_bytes` in release, rejecting every value
                // with a message quoting a negative byte count.
                // `saturating_add` keeps this a rejection-only failure
                // mode: an absurd declaration clamps to "accept anything
                // that fits in memory" rather than "accept nothing and
                // lie about why" — the old floor division could not
                // overflow either, so this restores that property.
                // A negative declaration is not a small field, it is a
                // broken one. Without this guard `max_bytes` comes out
                // non-positive and the rejection message below presents
                // `-8 bits` as though it were a legitimate declared size,
                // which tells the user nothing they can act on. Say the
                // declaration is unparsable, in the same words the
                // `min_inclusive`/`max_inclusive` arms use for theirs.
                if size_in_bit <= 0 {
                    return Err(format!(
                        "program declares an unparsable size_in_bit '{size_in_bit}' for '{}'",
                        view.id
                    ));
                }
                let max_bytes = size_in_bit.saturating_add(7) / 8;
                let actual = raw.len() as i64;
                if actual > max_bytes {
                    return Err(format!(
                        "'{}' is Text-kind with a declared size of {max_bytes} bytes ({size_in_bit} bits); '{raw}' is {actual} bytes",
                        view.id
                    ));
                }
            }
            Ok(())
        }
        "IPAddress" => {
            if raw.is_empty() {
                return Err(format!("'{}' requires a non-empty value", view.id));
            }
            // Value_t documents both address families for `TypeIPAddress`:
            // "IPv4 addresses: decimal dotted notation" and "IPv6
            // addresses: eight groups of four hexadecimal digits,
            // separated by colons" ("Project Schema23 v01.00.00.pdf"
            // §1.1.3.19, p.30-31/64) — so both are accepted here, neither
            // preferred. IPv4 is checked with `std::net::Ipv4Addr`, whose
            // parser was verified in this session (workspace's own pinned
            // std/rustc) to already reject leading zeroes and
            // out-of-range octets exactly as the schema's sibling
            // `Ipv4Address_t` restriction pattern requires. IPv6 uses
            // `is_schema_ipv6` (see its own doc comment) rather than
            // `std::net::Ipv6Addr`, which accepts compressed forms the
            // schema text does not document.
            if raw.parse::<std::net::Ipv4Addr>().is_ok() || is_schema_ipv6(raw) {
                Ok(())
            } else {
                Err(format!(
                    "'{}' is IPAddress-kind; '{raw}' is neither IPv4 in decimal-dotted notation nor IPv6 as eight colon-separated groups of four hex digits",
                    view.id
                ))
            }
        }
        "Date" => {
            if is_schema_date(raw) {
                Ok(())
            } else {
                Err(format!(
                    "'{}' is Date-kind; '{raw}' is not a calendar date written yyyy-mm-dd",
                    view.id
                ))
            }
        }
        "Picture" | "Raw" | "Color" => {
            if raw.is_empty() {
                Err(format!("'{}' requires a non-empty value", view.id))
            } else if contains_disallowed_xml_char(raw) {
                Err(format!(
                    "'{}' contains a character no XML 1.0 document can represent",
                    view.id
                ))
            } else {
                Ok(())
            }
        }
        _ => {
            if raw.is_empty() {
                Err(format!("'{}' requires a non-empty value", view.id))
            } else if contains_disallowed_xml_char(raw) {
                Err(format!(
                    "'{}' contains a character no XML 1.0 document can represent",
                    view.id
                ))
            } else {
                Ok(())
            }
        }
    }
}

/// Writes one parameter value (design D24): validates, applies exactly
/// one parameter/object command batch (undo/redo-able via the same
/// `command_stack` every other edit uses), then re-assembles and returns
/// the fresh `ParameterPanelDto` — no second request needed to see the
/// effect (D24's own rejected alternative names why) — with `apply`'s own
/// freshly rebuilt `ProjectTree` riding along in `tree` (T3 fix round 1, item
/// 6), so a caller that also needs to republish the project context has
/// the server's own answer instead of one it would otherwise have to
/// reconstruct by hand.
pub(crate) fn set_parameter_value_impl(
    state: &AppState,
    device_id: u32,
    ets_id: String,
    raw: String,
    language: Option<&str>,
    binding: Option<ParameterWriteBinding>,
) -> Result<crate::routes::ParameterPanelDto, ParameterWriteError> {
    // A stale binding is a conflict before anything is read or validated:
    // the panel of another revision could refuse or admit the wrong thing.
    if let Some(binding) = &binding {
        let _project = state.project.lock().expect("state mutex poisoned");
        if !binding.is_current(state) {
            return Err(ParameterWriteError::Conflict(PROJECT_CHANGED.into()));
        }
    }
    // Bind all preparation to the state before panel validation, including
    // legacy unbound callers. A revision change (even edit + undo) invalidates it.
    let (base, source_revision, source_incarnation, mut preview_stack) = {
        let project = state.project.lock().expect("state mutex poisoned");
        (
            project
                .as_ref()
                .ok_or_else(|| ParameterWriteError::Refused("no project open".into()))?
                .clone(),
            current_project_revision(state),
            state.project_incarnation.load(Ordering::Relaxed),
            state
                .command_stack
                .lock()
                .expect("state mutex poisoned")
                .clone(),
        )
    };
    let before = assemble_parameter_panel_for_project(state, &base, device_id, language)
        .map_err(ParameterWriteError::Refused)?;
    let program_id = before.program_id.clone().ok_or_else(|| {
        ParameterWriteError::Refused("device has no resolvable application program".into())
    })?;

    // D43: the assembled panel is the single authority on what is
    // writable — a field's `write_ets_id` (never `None` unless it is
    // read-only) is the only id this request may legitimately name.
    // Walking the panel replaces the old two-step `ref_ids`/scope check
    // entirely, rather than re-deriving an id shape independently here.
    let mut matched: Option<&crate::routes::ParameterFieldDto> = None;
    let mut bare_match_write_id: Option<Option<String>> = None;
    'search: for section in &before.dto.sections {
        for field in &section.fields {
            if field.write_ets_id.as_deref() == Some(ets_id.as_str()) {
                matched = Some(field);
                // I5 (fix round 2): S4 now refuses editability everywhere
                // two sections could otherwise reconstruct the same
                // `write_ets_id`, so at most one field in the whole panel
                // can ever satisfy this. Stop as soon as it is found
                // instead of reading like a last-wins scan over a
                // uniqueness that was only ever assumed, not enforced.
                break 'search;
            }
            if field.ets_id == ets_id {
                bare_match_write_id = Some(field.write_ets_id.clone());
            }
        }
    }

    let field = match matched {
        Some(field) => field,
        None => {
            let reason = if let Some(actual_write_id) = bare_match_write_id {
                match actual_write_id {
                    Some(correct) => format!(
                        "is shown, but must be written using its module-qualified id '{correct}', not this one"
                    ),
                    None => "is currently shown but not writable (its declared Access or a manufacturer calculation forbids writing, the program's write authority was not recorded, evaluation was incomplete, its module-scoped section has no single authoritative module instance, or its write target could not be reconstructed)".to_string(),
                }
            } else if before.ref_ids.contains(&ets_id) {
                "is declared by this program but not currently active".to_string()
            } else if decompose_module_qualified(&ets_id).is_some() {
                // S3 (fix round 2): a module-qualified id whose `MI-`
                // digit or module component doesn't match any panel
                // field used to fall through to "is not a parameter
                // declared by this program" -- false whenever the
                // parameter genuinely is declared and only the instance
                // is wrong (a stale frontend, a foreign module, a wrong
                // `MI-` digit). Reusing the existing decomposer (never a
                // second id-shape parser, per this task's own rule) tells
                // the truth instead: the shape is a module-qualified id,
                // it is simply not one any editable field targets right
                // now.
                "is a module-qualified id, but no editable field's write target matches it"
                    .to_string()
            } else {
                "is not a parameter declared by this program".to_string()
            };
            return Err(ParameterWriteError::Refused(format!(
                "'{ets_id}' {reason} (program '{program_id}')"
            )));
        }
    };

    if let Some(binding) = &binding {
        if field.value != binding.expected_value {
            return Err(ParameterWriteError::Conflict(
                "Value changed; refresh before writing. Your draft has not been applied.".into(),
            ));
        }
    }
    let view = before.views_by_id.get(&field.ets_id).ok_or_else(|| {
        ParameterWriteError::Refused(format!(
            "'{}' is declared by program '{program_id}' but its parameter/parameter_type row could not be resolved",
            field.ets_id
        ))
    })?;
    validate_kind_and_bounds(view, &raw).map_err(ParameterWriteError::Refused)?;

    let device = knx_core::DeviceId(device_id);
    // Prepare on a copy, without holding the project and catalogue locks
    // together. Publishing rechecks the exact source and revision binding.

    let existing = knx_core::stored_parameter_instance(&base, device, &ets_id)
        .map_err(|error| ParameterWriteError::Refused(error.to_string()))?;
    let mut ids = base.ids.clone();
    let planned_id = match existing {
        Some(id) => id,
        None => ids
            .next_parameter_instance_id()
            .map_err(|error| ParameterWriteError::Refused(error.to_string()))?,
    };
    let parameter = knx_core::Command::SetParameterValue {
        id: planned_id,
        device,
        ets_id: ets_id.clone(),
        raw: raw.clone(),
    };
    let cmd_name = command_name(&parameter);
    let (cmd, object_diagnostics) = {
        let owner = state
            .product_db
            .as_ref()
            .ok_or_else(|| ParameterWriteError::Refused(state.product_db_missing()))?;
        owner
            .with_read(|products| {
                crate::parameter_objects::include_missing(
                    products,
                    &base,
                    device,
                    parameter,
                    ids,
                    &program_id,
                )
                .map_err(ParameterWriteError::Refused)
            })
            .map_err(|e| {
                ParameterWriteError::Refused(format!("catalogue owner unavailable: {e}"))
            })??
    };
    // Exercise the exact reconciled command through the existing stack, not a
    // second value-mutation route. A refused projection must precede persistence.
    let mut prospective = base.clone();
    preview_stack
        .do_command(&mut prospective, cmd.clone())
        .map_err(|error| ParameterWriteError::Refused(error.to_string()))?;
    let mut panel = assemble_parameter_panel_for_project(state, &prospective, device_id, language)
        .map_err(ParameterWriteError::Refused)?
        .dto;
    let tree = {
        let mut guard = state.project.lock().expect("state mutex poisoned");
        let project = guard
            .as_mut()
            .ok_or_else(|| ParameterWriteError::Refused("no project open".into()))?;
        if *project != base
            || current_project_revision(state) != source_revision
            || state.project_incarnation.load(Ordering::Relaxed) != source_incarnation
            || binding.as_ref().is_some_and(|b| !b.is_current(state))
        {
            return Err(ParameterWriteError::Conflict(PROJECT_CHANGED.into()));
        }
        let cmd_desc = format!("{cmd:?}");
        commit_locked(state, project, &cmd_name, &cmd_name, cmd_desc, |p, s| {
            s.do_command(p, cmd).map_err(|e| e.to_string())
        })
        .map_err(ParameterWriteError::Refused)?
    };

    // Return the already admitted snapshot. No fallible catalogue reread after
    // durable publication, and no race with a subsequent edit's parameter panel.
    for diagnostic in object_diagnostics {
        if !panel.diagnostics.contains(&diagnostic) {
            panel.diagnostics.push(diagnostic);
        }
    }
    panel.tree = Some(tree);
    Ok(panel)
}

const PROJECT_CHANGED: &str =
    "Project changed; refresh before writing. Your draft has not been applied.";

/// What a revision-bound parameter write was prepared against (contract:
/// revision-bound writes): the snapshot the client read and the panel
/// `value` it expects to replace (`None` when the panel showed none).
pub(crate) struct ParameterWriteBinding {
    pub server_incarnation: String,
    pub project_incarnation: u64,
    pub snapshot_revision: u64,
    pub expected_value: Option<String>,
}

impl ParameterWriteBinding {
    fn is_current(&self, state: &AppState) -> bool {
        snapshot_is_current(
            state,
            &self.server_incarnation,
            self.project_incarnation,
            self.snapshot_revision,
        )
    }
}

/// Why a parameter write was not applied.
#[derive(Debug)]
pub(crate) enum ParameterWriteError {
    /// A bound write whose snapshot or expected value is no longer current.
    Conflict(String),
    /// Everything else, as the unbound route always reported it.
    Refused(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_scope_projection_keeps_every_ancestor_without_argument_values() {
        use knx_productdb::dynamic::{BoundArgument, ModuleScope, MAX_MODULE_NESTING_DEPTH};
        use std::rc::Rc;

        for depth in [1, 3, MAX_MODULE_NESTING_DEPTH] {
            let mut parent = None;
            let mut expected_chain = Vec::new();
            for index in 0..depth {
                // Reused local nodes and IDs cannot stand in for the full path.
                let module_node = if index % 2 == 0 { 11 } else { 7 };
                expected_chain.push(module_node);
                parent = Some(Rc::new(ModuleScope {
                    module_node,
                    module_id: Some("DUPLICATE".into()),
                    module_def_id: format!("MD-{index}"),
                    arguments: vec![BoundArgument {
                        id: format!("MD-{index}_A-1"),
                        name: "Caption".into(),
                        value: "synthetic-core-only-value".into(),
                    }],
                    parent,
                }));
            }
            let scope = parent.unwrap();
            let dto = module_scope_dto(&scope);
            assert_eq!(
                serde_json::to_value(dto).unwrap(),
                serde_json::json!({
                    "nodeChain": expected_chain,
                    "moduleNode": scope.module_node,
                    "moduleId": "DUPLICATE",
                    "moduleDefId": format!("MD-{}", depth - 1)
                })
            );
            assert_eq!(scope.arguments[0].value, "synthetic-core-only-value");
            assert_eq!(scope.node_chain(), expected_chain);
        }
    }

    #[test]
    fn offline_reconciliation_exhaustion_preserves_deletions_and_allocators() {
        let address = |device| knx_core::IndividualAddress::new(1, 1, device).unwrap();
        let range = knx_net::ScannedRange {
            area: 1,
            line: 1,
            first_device: 2,
            last_device: 4,
        };
        let occupied = knx_net::ProbeOutcome::Occupied { mask_version: None };
        for counter in [u32::MAX - 1, u32::MAX] {
            let state = AppState::default();
            new_project_impl(&state, None, None, None, None, true).unwrap();
            reconcile_scan_impl(
                &state,
                range,
                &[(address(2), occupied)],
                &HashSet::new(),
                vec![address(2)],
                vec![],
            )
            .unwrap();
            *state.command_stack.lock().unwrap() = knx_core::CommandStack::new();
            {
                let mut project = state.project.lock().unwrap();
                let project = project.as_mut().unwrap();
                let ids = &project.ids;
                project.ids = knx_core::IdAllocators::from_counts(
                    counter,
                    ids.peek_area(),
                    ids.peek_line(),
                    ids.peek_com_object_instance(),
                    ids.peek_group_range(),
                    ids.peek_group_address(),
                    ids.peek_building_part(),
                    ids.peek_parameter_instance(),
                    ids.peek_module_instance(),
                );
            }
            let before = state.project.lock().unwrap().clone();
            let results = [
                (address(2), knx_net::ProbeOutcome::Vacant),
                (address(3), occupied),
                (address(4), occupied),
            ];
            let error = reconcile_scan_impl(
                &state,
                range,
                &results,
                &HashSet::new(),
                vec![address(3), address(4)],
                vec![address(2)],
            )
            .unwrap_err();
            assert!(
                error.contains("project device ID range exhausted"),
                "{error}"
            );
            assert_eq!(*state.project.lock().unwrap(), before);
            assert!(!state.command_stack.lock().unwrap().can_undo());
        }
    }

    /// ISSUE-08: an unmatched `choose` is an expected product-data state and
    /// reports as `Info`; everything else the evaluator says stays `Warning`.
    #[test]
    fn only_an_unmatched_choose_is_informational() {
        use crate::routes::ParameterDiagnosticSeverityDto::{Info, Warning};
        use knx_productdb::dynamic::Diagnostic;
        assert_eq!(
            diagnostic_severity(&Diagnostic::NoBranchMatched {
                choose_node: 1,
                param_ref: None,
                observed_value: "3".into(),
            }),
            Info
        );
        assert_eq!(
            diagnostic_severity(&Diagnostic::UnresolvedTextPlaceholder {
                node_id: 1,
                name: "x".into(),
            }),
            Warning
        );
    }

    /// ADR-0039 Decision 4 / KNOWN_LIMITATIONS §129: a *non-destructive* CSV
    /// plan is bound to the revision it was planned against, exactly like a
    /// destructive one. An edit landing between plan and apply refuses the
    /// stale plan — the project keeps the edit and gains nothing from the
    /// plan — and re-importing afterwards succeeds.
    #[test]
    fn a_csv_plan_is_refused_when_the_project_changed_after_planning() {
        let state = AppState::default();
        {
            let mut project = knx_core::Project::new(knx_core::Language("en".into()));
            project.installations.push(knx_core::Installation {
                id: knx_core::InstallationId(0),
                name: "I".into(),
                default_line: None,
                multicast_address: None,
                completion: knx_core::CompletionStatus::FinishedDesign,
                topology: knx_core::Topology {
                    areas: vec![],
                    lines: vec![],
                    unassigned: vec![],
                },
                buildings: vec![],
                group_ranges: vec![],
                group_addresses: vec![],
                parameters: vec![],
            });
            *state.project.lock().unwrap() = Some(project);
        }
        let text = "Address,Name\n1/1/1,From CSV\n";

        let planned =
            plan_csv_import(&state, text, None, knx_csv::CsvImportOptions::default()).unwrap();
        create_group_address_impl(&state, "Interleaved".into(), "1/1/2".into(), None).unwrap();
        let after_edit = state.project.lock().unwrap().clone().unwrap();

        let source = CsvSource {
            bytes: text.as_bytes(),
            encoding: knx_csv::CsvEncoding::Utf8,
            options: knx_csv::CsvImportOptions::default(),
        };
        let err = match apply_planned_csv_import(&state, source, planned, None) {
            Ok(_) => panic!("a stale plan must be refused"),
            Err(err) => err,
        };
        assert!(err.contains("preview again"), "{err}");
        assert_eq!(state.project.lock().unwrap().as_ref(), Some(&after_edit));

        let replanned =
            plan_csv_import(&state, text, None, knx_csv::CsvImportOptions::default()).unwrap();
        let outcome = apply_planned_csv_import(&state, source, replanned, None).unwrap();
        assert!(outcome.applied);
        let names: Vec<String> = state
            .project
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .installations[0]
            .group_addresses
            .iter()
            .map(|ga| ga.name.clone())
            .collect();
        assert_eq!(
            names,
            vec!["Interleaved".to_string(), "From CSV".to_string()]
        );
    }

    #[test]
    fn save_locks_project_before_waiting_for_its_destination_path() {
        use std::sync::{Arc, TryLockError};
        use std::time::{Duration, Instant};

        let state = Arc::new(AppState::default());
        new_project_impl(&state, None, None, None, None, true).unwrap();
        let dir = tempfile::tempdir().unwrap();
        save_project_as(&state, &dir.path().join("project.knxdb")).unwrap();
        let path = state.store_path.lock().unwrap();

        // Hold the second lock, then observe the leading lock through the
        // real Save entry point. The old path-first implementation cannot
        // acquire `project` at all until this test releases `store_path`.
        let saving_state = Arc::clone(&state);
        let saving = std::thread::spawn(move || save_project(&saving_state));
        let deadline = Instant::now() + Duration::from_secs(2);
        let project_locked = loop {
            if matches!(state.project.try_lock(), Err(TryLockError::WouldBlock)) {
                break true;
            }
            if Instant::now() >= deadline {
                break false;
            }
            std::thread::yield_now();
        };
        // Release and join even on failure; no blocked worker survives the
        // assertion, and no ordering assumption depends on a fixed sleep.
        drop(path);
        saving.join().unwrap().unwrap();
        assert!(
            project_locked,
            "Save chose its path before locking its project"
        );
    }

    /// #36: a Save writes a frozen copy. Readers get the project while the file
    /// is written; a project replacement still waits for the save; an edit made
    /// meanwhile stays unsaved instead of being marked clean.
    #[test]
    fn save_lets_readers_in_while_it_writes_its_frozen_copy() {
        use std::sync::{mpsc, Arc};
        use std::time::Duration;

        let state = Arc::new(AppState::default());
        new_project_impl(&state, Some("Project A".into()), None, None, None, true).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("project.knxdb");
        save_project_as(&state, &file).unwrap();

        let (replacement_tx, replacement_rx) = mpsc::channel();
        let (during_tx, during_rx) = mpsc::channel();
        let hook_state = Arc::clone(&state);
        DURING_SAVE_WRITE.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move || {
                // A reader on another thread: the project lock is free. Polled with
                // try_lock and a deadline, so a regression fails instead of hanging.
                let reader_state = Arc::clone(&hook_state);
                let read = std::thread::spawn(move || {
                    let deadline = std::time::Instant::now() + Duration::from_secs(2);
                    loop {
                        if let Ok(project) = reader_state.project.try_lock() {
                            return Some(project.as_ref().unwrap().info.name.clone());
                        }
                        if std::time::Instant::now() >= deadline {
                            return None;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                });
                let read_name = read.join().unwrap();
                // A replacement must wait for the save to finish.
                let replacing_state = Arc::clone(&hook_state);
                std::thread::spawn(move || {
                    let result = new_project_impl(
                        &replacing_state,
                        Some("Project B".into()),
                        None,
                        None,
                        None,
                        true,
                    );
                    replacement_tx.send(result.is_ok()).unwrap();
                });
                let replacement_waited = matches!(
                    replacement_rx.recv_timeout(Duration::from_millis(200)),
                    Err(mpsc::RecvTimeoutError::Timeout)
                );
                during_tx
                    .send((read_name, replacement_waited, replacement_rx))
                    .unwrap();
            }));
        });
        save_project(&state).unwrap();

        let (read_name, replacement_waited, replacement_rx) =
            during_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(
            read_name.as_deref(),
            Some("Project A"),
            "a reader waited for the save write"
        );
        assert!(
            replacement_waited,
            "a replacement ran while Save wrote its file"
        );
        // The replacement proceeds once the save is done.
        assert!(replacement_rx.recv_timeout(Duration::from_secs(5)).unwrap());
        assert_eq!(
            state.project.lock().unwrap().as_ref().unwrap().info.name,
            "Project B"
        );
    }

    /// #36: the clean baseline is the copy Save wrote, so an edit applied while
    /// the file was written stays unsaved.
    #[test]
    fn an_edit_during_the_save_write_stays_unsaved() {
        use std::sync::Arc;

        let state = Arc::new(AppState::default());
        new_project_impl(&state, Some("Project A".into()), None, None, None, true).unwrap();
        let dir = tempfile::tempdir().unwrap();
        save_project_as(&state, &dir.path().join("project.knxdb")).unwrap();
        let hook_state = Arc::clone(&state);
        DURING_SAVE_WRITE.with(|hook| {
            *hook.borrow_mut() = Some(Box::new(move || {
                let editor = std::thread::spawn(move || {
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    loop {
                        if let Ok(mut project) = hook_state.project.try_lock() {
                            project.as_mut().unwrap().info.name = "Edited during save".into();
                            return true;
                        }
                        if std::time::Instant::now() >= deadline {
                            return false;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                });
                assert!(editor.join().unwrap(), "an edit waited for the save write");
            }));
        });
        save_project(&state).unwrap();
        let clean = state.clean_project.lock().unwrap().clone().unwrap();
        assert_eq!(clean.info.name, "Project A");
        assert!(has_unsaved_changes(&state));
    }

    #[test]
    fn save_keeps_path_and_project_together_until_the_clean_snapshot_is_published() {
        use std::sync::{mpsc, Arc};
        use std::time::Duration;

        let state = Arc::new(AppState::default());
        new_project_impl(
            &state,
            Some("Project A".into()),
            Some("Installation A".into()),
            None,
            None,
            true,
        )
        .unwrap();
        state
            .store_path
            .lock()
            .unwrap()
            .set(Some(PathBuf::from("a.knxdb")));

        let (snapshot_tx, snapshot_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let save_state = Arc::clone(&state);
        let save = std::thread::spawn(move || {
            save_project_with(&save_state, |path, project, _, _| {
                snapshot_tx
                    .send((path.to_path_buf(), project.info.name.clone()))
                    .unwrap();
                release_rx.recv().unwrap();
                Ok(())
            })
        });

        assert_eq!(
            snapshot_rx.recv_timeout(Duration::from_secs(1)).unwrap(),
            (PathBuf::from("a.knxdb"), "Project A".to_string())
        );

        let (replacement_tx, replacement_rx) = mpsc::channel();
        let replacement_state = Arc::clone(&state);
        let replacement = std::thread::spawn(move || {
            let result = new_project_impl(
                &replacement_state,
                Some("Project B".into()),
                Some("Installation B".into()),
                None,
                None,
                true,
            );
            replacement_tx.send(result).unwrap();
        });
        assert!(
            matches!(
                replacement_rx.recv_timeout(Duration::from_millis(50)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "replacement escaped while Save had not published its clean snapshot"
        );

        release_tx.send(()).unwrap();
        save.join().unwrap().unwrap();
        replacement.join().unwrap();
        replacement_rx
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .unwrap();

        let current = state.project.lock().unwrap();
        assert_eq!(current.as_ref().unwrap().info.name, "Project B");
        assert_eq!(*state.store_path.lock().unwrap(), None);
    }

    #[test]
    fn every_new_project_gets_its_own_project_id() {
        // ADR-0173 §2 judges device identity within one project id, so two
        // projects created independently must never share one.
        let ids: std::collections::BTreeSet<String> = (0..3)
            .map(|_| {
                let state = AppState::default();
                new_project_impl(&state, None, None, None, None, true).unwrap();
                let id = state
                    .project
                    .lock()
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .info
                    .project_id
                    .clone();
                id
            })
            .collect();
        assert_eq!(ids.len(), 3, "{ids:?}");
        for id in &ids {
            let hex = id.strip_prefix("P-KB-").expect("P-KB- prefix");
            assert_eq!(hex.len(), 32, "{id}");
            assert!(
                hex.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
                "{id}"
            );
        }
        // The seeded wizard path takes the same id source.
        let state = AppState::default();
        new_seeded_project_impl(&state, NewProjectSpec::default(), true).unwrap();
        let seeded = state
            .project
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .info
            .project_id
            .clone();
        assert!(
            seeded.starts_with("P-KB-") && !ids.contains(&seeded),
            "{seeded}"
        );
    }

    #[test]
    fn new_project_serializes_the_dirty_guard_replacement_and_intervening_edit() {
        use std::sync::{mpsc, Arc};
        use std::time::Duration;

        let state = Arc::new(AppState::default());
        new_project_impl(
            &state,
            Some("Old project".into()),
            Some("Old installation".into()),
            None,
            None,
            true,
        )
        .unwrap();

        let (guarded_tx, guarded_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let replacement_state = Arc::clone(&state);
        let replacement = std::thread::spawn(move || {
            new_project_impl_with_pause(
                &replacement_state,
                blank_project(
                    Some("New project".into()),
                    Some("New installation".into()),
                    None,
                    None,
                ),
                "created".to_string(),
                false,
                || {
                    guarded_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                },
            )
        });
        guarded_rx.recv_timeout(Duration::from_secs(1)).unwrap();

        let (edited_tx, edited_rx) = mpsc::channel();
        let edit_state = Arc::clone(&state);
        let edit = std::thread::spawn(move || {
            let result = create_area_impl(&edit_state, "Accepted area".into(), 1);
            edited_tx.send(result).unwrap();
        });
        assert!(
            matches!(
                edited_rx.recv_timeout(Duration::from_millis(50)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "an edit entered between the clean guard and project replacement"
        );

        release_tx.send(()).unwrap();
        replacement.join().unwrap().unwrap();
        edit.join().unwrap();
        edited_rx
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .unwrap();

        let current = current_project_tree(&state).unwrap().tree;
        assert_eq!(current.installations[0].name, "New installation");
        assert_eq!(current.installations[0].topology[0].name, "Accepted area");
        assert!(current.is_modified);
    }

    #[test]
    fn replacement_publishes_project_path_opaque_and_manifest_as_one_snapshot() {
        use std::sync::{mpsc, Arc};
        use std::time::Duration;

        fn opaque(label: &str) -> knx_store::StoredOpaqueEntry {
            knx_store::StoredOpaqueEntry {
                source_path: format!("{label}/0.xml"),
                xpath: format!("/{label}"),
                kind: "element".into(),
                name: label.into(),
                bytes: label.as_bytes().to_vec(),
                sha256: format!("{label}-opaque-hash"),
            }
        }

        fn manufacturer(label: &str) -> knx_store::ManufacturerRef {
            knx_store::ManufacturerRef {
                source_path: format!("{label}/Hardware.xml"),
                sha256: format!("{label}-manufacturer-hash"),
                len: label.len() as i64,
                kind: label.into(),
            }
        }

        let state = Arc::new(AppState::default());
        new_project_impl(
            &state,
            Some("Project A".into()),
            Some("Installation A".into()),
            None,
            None,
            true,
        )
        .unwrap();
        state
            .store_path
            .lock()
            .unwrap()
            .set(Some(PathBuf::from("a.knxdb")));
        *state.opaque.lock().unwrap() = vec![opaque("A")];
        *state.manufacturer_refs.lock().unwrap() = vec![manufacturer("A")];

        let mut project_b = knx_core::Project::new(knx_core::Language("en".into()));
        project_b.info.name = "Project B".into();
        let opaque_b = vec![opaque("B")];
        let manufacturer_b = vec![manufacturer("B")];
        let expected_opaque = opaque_b.clone();
        let expected_manufacturer = manufacturer_b.clone();

        let (published_tx, published_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let replacement_state = Arc::clone(&state);
        let replacement = std::thread::spawn(move || {
            replace_project_state_with_pause(
                &replacement_state,
                project_b,
                (0, 0),
                Some(PathBuf::from("b.knxdb")),
                opaque_b,
                manufacturer_b,
                || {
                    published_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                },
            )
        });
        published_rx.recv_timeout(Duration::from_secs(1)).unwrap();

        let (saved_tx, saved_rx) = mpsc::channel();
        let save_state = Arc::clone(&state);
        let save = std::thread::spawn(move || {
            save_project_with(&save_state, |path, project, opaque, manufacturer_refs| {
                saved_tx
                    .send((
                        path.to_path_buf(),
                        project.info.name.clone(),
                        opaque.to_vec(),
                        manufacturer_refs.to_vec(),
                    ))
                    .unwrap();
                Ok(())
            })
        });
        assert!(
            matches!(
                saved_rx.recv_timeout(Duration::from_millis(50)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "Save observed a replacement before its passthrough state was complete"
        );

        release_tx.send(()).unwrap();
        replacement.join().unwrap();
        save.join().unwrap().unwrap();
        let (path, name, saved_opaque, saved_manufacturer) =
            saved_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!(path, PathBuf::from("b.knxdb"));
        assert_eq!(name, "Project B");
        assert_eq!(saved_opaque, expected_opaque);
        assert_eq!(saved_manufacturer, expected_manufacturer);
    }

    #[test]
    fn has_unsaved_changes_mirrors_the_published_modified_flag() {
        let state = AppState::default();
        assert!(!state.has_unsaved_changes(), "no project open");
        new_project_impl(&state, None, None, None, None, true).unwrap();
        assert!(!state.has_unsaved_changes(), "fresh project");

        create_area_impl(&state, "Unsaved area".into(), 1).unwrap();
        assert!(state.has_unsaved_changes(), "after an edit");
        assert!(current_project_tree(&state).unwrap().tree.is_modified);

        undo_impl(&state).unwrap();
        assert!(!state.has_unsaved_changes(), "undone to the baseline");

        state.project.lock().unwrap().as_mut().unwrap().info.name = "direct".into();
        assert!(state.has_unsaved_changes(), "direct mutation");
    }

    #[test]
    fn modified_state_treats_an_edit_undone_to_the_baseline_as_clean() {
        let state = AppState::default();
        new_project_impl(&state, None, None, None, None, true).unwrap();

        create_area_impl(&state, "Temporary area".into(), 1).unwrap();
        let tree = undo_impl(&state).unwrap();

        assert!(tree.can_redo);
        assert!(!tree.is_modified);
    }

    #[test]
    fn modified_state_detects_direct_mutation_outside_the_command_stack() {
        let state = AppState::default();
        new_project_impl(&state, None, None, None, None, true).unwrap();
        state.project.lock().unwrap().as_mut().unwrap().info.name = "direct".into();

        let tree = current_project_tree(&state).unwrap().tree;

        assert!(!tree.can_undo);
        assert!(tree.is_modified);
        assert!(matches!(
            new_project_impl(&state, None, None, None, None, false),
            Err(UnsavedChanges)
        ));
    }

    #[test]
    fn view_key_is_a_digest_of_the_file_and_nothing_else() {
        let state = AppState::new(std::env::temp_dir());
        assert_eq!(view_key(&state), None, "nothing to name a view by");
        let house = view_key_of_path(Path::new("/p/house.knxdb"));
        assert_eq!(
            house,
            view_key_of_path(Path::new("/p/house.knxdb")),
            "deterministic"
        );
        assert_ne!(house, view_key_of_path(Path::new("/p/office.knxdb")));
        assert_eq!(house.len(), 32);
        assert!(!house.contains("house"));
        *state.view_path_key.lock().unwrap() = Some(house.clone());
        assert_eq!(view_key(&state), Some(house));
    }

    #[test]
    fn current_project_tree_waits_for_an_entire_replacement() {
        use std::sync::{mpsc, Arc, TryLockError};
        use std::time::{Duration, Instant};

        let state = Arc::new(AppState::default());
        new_project_impl(
            &state,
            Some("Old project".into()),
            Some("Old installation".into()),
            Some("en".into()),
            None,
            true,
        )
        .unwrap();
        create_area_impl(&state, "Old area".into(), 1).unwrap();
        *state.import_counts.lock().unwrap() = (7, 9);
        state
            .store_path
            .lock()
            .unwrap()
            .set(Some(PathBuf::from("old.knxdb")));

        // Stop a replacement at the second lock. A correct publication
        // keeps the first (`project`) lock until stack and counts are also
        // ready; the old three independent assignments exposed the new
        // project here while its old stack/counts were still current.
        let stack_guard = state.command_stack.lock().unwrap();
        let (started_tx, started_rx) = mpsc::channel();
        let writer_state = Arc::clone(&state);
        let writer = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            new_project_impl(
                &writer_state,
                Some("Replacement project".into()),
                Some("Replacement installation".into()),
                Some("de".into()),
                None,
                true,
            )
        });
        started_rx.recv().unwrap();

        let deadline = Instant::now() + Duration::from_secs(1);
        let project_lock_is_retained = loop {
            match state.project.try_lock() {
                Err(TryLockError::WouldBlock) => {
                    std::thread::sleep(Duration::from_millis(20));
                    break matches!(state.project.try_lock(), Err(TryLockError::WouldBlock));
                }
                Err(TryLockError::Poisoned(error)) => panic!("project mutex poisoned: {error}"),
                Ok(project) => {
                    let replacement_is_visible = project.as_ref().is_some_and(|project| {
                        project.installations[0].name == "Replacement installation"
                    });
                    if replacement_is_visible {
                        break false;
                    }
                    assert!(
                        Instant::now() < deadline,
                        "replacement never reached project publication"
                    );
                    std::thread::yield_now();
                }
            }
        };

        let (reader_tx, reader_rx) = mpsc::channel();
        let old_store_path_retained = state.store_path.lock().unwrap().is_some();
        let reader_state = Arc::clone(&state);
        let reader = std::thread::spawn(move || {
            reader_tx.send(current_project_tree(&reader_state)).unwrap();
        });
        assert!(
            matches!(
                reader_rx.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ),
            "current tree escaped while replacement state was incomplete"
        );

        drop(stack_guard);
        writer.join().unwrap().unwrap();
        reader.join().unwrap();
        assert!(
            old_store_path_retained,
            "save metadata changed before project publication"
        );
        let tree = reader_rx
            .recv_timeout(Duration::from_secs(1))
            .unwrap()
            .unwrap();

        assert!(
            project_lock_is_retained,
            "replacement project became visible before stack/count publication"
        );
        assert!(!tree.has_store_path);
        let tree = tree.tree;
        assert_eq!(tree.installations[0].name, "Replacement installation");
        assert_eq!((tree.errors, tree.warnings), (0, 0));
        assert!(!tree.can_undo);
        assert!(!tree.can_redo);
        assert!(!tree.is_modified);
    }

    fn reference_project_path() -> PathBuf {
        knx_testsupport::reference_ets4_path()
    }

    /// A minimal `ParameterView` of the given `kind`, for
    /// `validate_kind_and_bounds` tests that need no more than kind plus
    /// (optionally) bounds/size — every field beyond that is irrelevant to
    /// the function under test.
    fn view_of_kind(kind: &str) -> knx_productdb::query::ParameterView {
        knx_productdb::query::ParameterView {
            id: "P-1".to_string(),
            display_order: None,
            tag: None,
            name: None,
            name_language: None,
            text: None,
            text_layer: knx_productdb::query::ValueLayer::Program,
            text_language: None,
            kind: kind.to_string(),
            access: None,
            ref_access: None,
            min_inclusive: None,
            max_inclusive: None,
            size_in_bit: None,
            enum_options: Vec::new(),
            enum_option_languages: Vec::new(),
            suffix_text: None,
            suffix_text_language: None,
        }
    }

    /// #45: a selection parameter accepts exactly its declared values; the
    /// empty string the editor used to offer as "(keine)" is not one of them.
    #[test]
    fn restriction_accepts_only_declared_values() {
        let mut view = view_of_kind("Restriction");
        view.enum_options = vec![("0".to_string(), None), ("1".to_string(), None)];
        for good in ["0", "1"] {
            assert!(validate_kind_and_bounds(&view, good).is_ok(), "{good}");
        }
        for bad in ["", "2", " 0", "00"] {
            let error = validate_kind_and_bounds(&view, bad).unwrap_err();
            assert!(
                error.contains("not one of its declared values"),
                "{bad:?}: {error}"
            );
        }
    }

    /// WP-08: Schema23's `yyyy-mm-dd` with calendar days, nothing wider.
    #[test]
    fn date_accepts_only_schema_spelled_calendar_dates() {
        let view = view_of_kind("Date");
        for good in [
            "2022-09-15",
            "1964-06-17",
            "2000-02-29",
            "2024-02-29",
            "0001-01-01",
            "9999-12-31",
            "2026-04-30",
        ] {
            assert!(validate_kind_and_bounds(&view, good).is_ok(), "{good}");
        }
        for bad in [
            "",
            "2018-1-24",
            "18-01-24",
            "2018/01/24",
            "24.01.2018",
            "2022-09-15T00:00:00",
            "2022-09-15Z",
            " 2022-09-15",
            "2022-09-15 ",
            "+2022-09-15",
            "20180124",
            "2018-00-10",
            "2018-13-01",
            "2018-01-00",
            "2018-01-32",
            "2026-04-31",
            "1900-02-29",
            "2023-02-29",
            "２０１８-01-24",
            "2018-0a-24",
        ] {
            let error = validate_kind_and_bounds(&view, bad).unwrap_err();
            assert!(error.contains("Date-kind"), "{bad}: {error}");
        }
    }

    // T18 slice 5: `Float`/`Text`/`IPAddress`/`Picture`/`Raw` deep format
    // validation — accept/reject pairs including the boundary cases, per
    // task-10's own acceptance criterion. `Picture`/`Raw` only get the
    // universal non-empty/XML-safety checks (see `validate_kind_and_bounds`'s
    // own doc comment for why nothing deeper is defensible), so their cases
    // live here too, to keep that absence visibly tested rather than
    // silently unexercised.

    #[test]
    fn float_rejects_non_finite_declared_bounds() {
        for declared in ["NaN", "inf", "-inf", "1e999", "-1e999"] {
            for minimum in [true, false] {
                let mut view = view_of_kind("Float");
                if minimum {
                    view.min_inclusive = Some(declared.to_string());
                } else {
                    view.max_inclusive = Some(declared.to_string());
                }
                assert!(
                    validate_kind_and_bounds(&view, "1.5").is_err(),
                    "non-finite declared bound {declared}, minimum={minimum}"
                );
            }
        }
    }

    #[test]
    fn float_accepts_a_plain_decimal_within_declared_bounds() {
        let mut view = view_of_kind("Float");
        view.min_inclusive = Some("-100".to_string());
        view.max_inclusive = Some("200".to_string());
        assert!(validate_kind_and_bounds(&view, "36.6").is_ok());
    }

    #[test]
    fn float_accepts_the_inclusive_boundary_values() {
        let mut view = view_of_kind("Float");
        view.min_inclusive = Some("-100".to_string());
        view.max_inclusive = Some("200".to_string());
        assert!(validate_kind_and_bounds(&view, "-100").is_ok());
        assert!(validate_kind_and_bounds(&view, "200").is_ok());
    }

    #[test]
    fn float_rejects_one_past_each_bound() {
        let mut view = view_of_kind("Float");
        view.min_inclusive = Some("-100".to_string());
        view.max_inclusive = Some("200".to_string());
        assert!(validate_kind_and_bounds(&view, "-100.0001").is_err());
        assert!(validate_kind_and_bounds(&view, "200.0001").is_err());
    }

    #[test]
    fn float_rejects_unparsable_and_non_finite_input() {
        let view = view_of_kind("Float");
        assert!(validate_kind_and_bounds(&view, "not-a-number").is_err());
        assert!(validate_kind_and_bounds(&view, "NaN").is_err());
        assert!(validate_kind_and_bounds(&view, "inf").is_err());
        assert!(validate_kind_and_bounds(&view, "").is_err());
    }

    #[test]
    fn float_accepts_scientific_notation_without_bounds() {
        let view = view_of_kind("Float");
        assert!(validate_kind_and_bounds(&view, "1.5E+003").is_ok());
    }

    #[test]
    fn number_rejects_empty_with_the_same_message_every_kind_shares() {
        // Item 8 of the whole-branch review: the `Number` arm's empty-string
        // case was added to match `Float`/`Text`/`IPAddress`'s pre-existing
        // one instead of falling through to a generic parse-failure
        // message. Nothing exercised that until now.
        let view = view_of_kind("Number");
        let err = validate_kind_and_bounds(&view, "").unwrap_err();
        assert_eq!(err, "'P-1' requires a non-empty value");
    }

    #[test]
    fn text_accepts_a_value_within_its_declared_size() {
        let mut view = view_of_kind("Text");
        view.size_in_bit = Some(240); // 30 bytes, corpus-observed shape
        assert!(validate_kind_and_bounds(&view, "hello").is_ok());
    }

    #[test]
    fn text_accepts_exactly_the_declared_byte_boundary() {
        let mut view = view_of_kind("Text");
        view.size_in_bit = Some(240); // 30 bytes
        let exactly_30 = "a".repeat(30);
        assert!(validate_kind_and_bounds(&view, &exactly_30).is_ok());
    }

    #[test]
    fn text_rejects_one_byte_past_its_declared_size() {
        let mut view = view_of_kind("Text");
        view.size_in_bit = Some(240); // 30 bytes
        let thirty_one = "a".repeat(31);
        assert!(validate_kind_and_bounds(&view, &thirty_one).is_err());
    }

    #[test]
    fn text_with_a_negative_declared_size_says_the_declaration_is_broken() {
        // `parse_i64` accepts `SizeInBit="-8"` as happily as `"240"`, and
        // a negative field is not a small field. Before the guard this
        // rejected every value while quoting `-8 bits` back at the user
        // as though the device really had a negative amount of storage.
        let mut view = view_of_kind("Text");
        view.size_in_bit = Some(-8);
        let err = validate_kind_and_bounds(&view, "a")
            .expect_err("a negative declared size must be rejected");
        assert!(
            err.contains("unparsable size_in_bit"),
            "the message must blame the declaration, not the value: {err}"
        );
    }

    #[test]
    fn text_declared_narrower_than_a_byte_still_accepts_one_byte() {
        // `SizeInBit="4"` still has a whole byte of storage (ETS devices
        // are byte-addressed) — this is the ceiling-vs-floor case the
        // whole-branch review's item 4 asked for: floor division
        // (`size_in_bit / 8`) gives `max_bytes = 0` here, an unwritable
        // field by construction, so this test fails if `(size_in_bit + 7)
        // / 8` is ever reverted to plain floor division.
        let mut view = view_of_kind("Text");
        view.size_in_bit = Some(4);
        assert!(validate_kind_and_bounds(&view, "a").is_ok());
    }

    #[test]
    fn text_without_a_declared_size_has_no_length_cap() {
        let view = view_of_kind("Text");
        let long = "a".repeat(10_000);
        assert!(validate_kind_and_bounds(&view, &long).is_ok());
    }

    #[test]
    fn text_rejects_empty_and_a_raw_control_character() {
        let view = view_of_kind("Text");
        assert!(validate_kind_and_bounds(&view, "").is_err());
        assert!(validate_kind_and_bounds(&view, "a\u{1}b").is_err());
    }

    #[test]
    fn ip_address_accepts_ipv4_decimal_dotted_notation() {
        let view = view_of_kind("IPAddress");
        assert!(validate_kind_and_bounds(&view, "192.0.2.1").is_ok());
        assert!(validate_kind_and_bounds(&view, "0.0.0.0").is_ok());
        assert!(validate_kind_and_bounds(&view, "255.255.255.255").is_ok());
    }

    #[test]
    fn ip_address_rejects_leading_zeroes_and_out_of_range_octets() {
        let view = view_of_kind("IPAddress");
        assert!(validate_kind_and_bounds(&view, "192.0.2.001").is_err());
        assert!(validate_kind_and_bounds(&view, "256.1.1.1").is_err());
        assert!(validate_kind_and_bounds(&view, "1.2.3").is_err());
    }

    #[test]
    fn ip_address_accepts_the_schema_example_ipv6_form() {
        let view = view_of_kind("IPAddress");
        assert!(validate_kind_and_bounds(&view, "2001:0db8:85a3:0000:0000:8a2e:0370:7334").is_ok());
    }

    #[test]
    fn ip_address_rejects_compressed_ipv6_notation() {
        // `::1` is valid IPv6 generally, but not the exact eight-group,
        // four-hex-digit form Value_t documents for `TypeIPAddress` — see
        // `is_schema_ipv6`'s own doc comment.
        let view = view_of_kind("IPAddress");
        assert!(validate_kind_and_bounds(&view, "::1").is_err());
        assert!(validate_kind_and_bounds(&view, "2001:db8::1").is_err());
    }

    #[test]
    fn ip_address_rejects_empty_and_garbage() {
        let view = view_of_kind("IPAddress");
        assert!(validate_kind_and_bounds(&view, "").is_err());
        assert!(validate_kind_and_bounds(&view, "not-an-address").is_err());
    }

    #[test]
    fn picture_and_raw_accept_any_non_empty_xml_safe_string() {
        for kind in ["Picture", "Raw", "Color"] {
            let view = view_of_kind(kind);
            assert!(validate_kind_and_bounds(&view, "anything at all").is_ok());
        }
    }

    #[test]
    fn picture_and_raw_reject_empty_and_a_raw_control_character() {
        for kind in ["Picture", "Raw", "Color"] {
            let view = view_of_kind(kind);
            assert!(validate_kind_and_bounds(&view, "").is_err());
            assert!(validate_kind_and_bounds(&view, "a\u{1}b").is_err());
        }
    }

    /// PDB-9: `TypeTime` is validated exactly like `TypeNumber` (Value_t:
    /// "Same as TypeNumber"), bounds included, and says which kind failed.
    #[test]
    fn time_is_an_integer_within_its_declared_bounds() {
        let mut view = view_of_kind("Time");
        view.min_inclusive = Some("0".to_string());
        view.max_inclusive = Some("3600".to_string());
        assert!(validate_kind_and_bounds(&view, "90").is_ok());
        assert!(validate_kind_and_bounds(&view, "3601").is_err());
        assert!(validate_kind_and_bounds(&view, "-1").is_err());
        assert_eq!(
            validate_kind_and_bounds(&view, "1:30").unwrap_err(),
            "'P-1' is Time-kind; '1:30' does not parse as an integer"
        );
        assert!(validate_kind_and_bounds(&view, "").is_err());
    }

    // Fix round 1, item 3: an id containing two syntactically valid
    // `_M-<digits>_MI-<digits>_` markers must decompose on the rightmost
    // one, matching `^(.*)_M-(\d+)_MI-(\d+)_(.*)$`'s greedy-backtracking
    // semantics (D21). This id's first marker (`_M-1_MI-1_`) is itself
    // immediately followed by a second, later one (`_M-2_MI-2_`); only the
    // rightmost split's prefix/suffix are correct.
    #[test]
    fn evaluation_findings_keep_the_panels_wording() {
        let unscoped = finding_dto(&EvaluationFinding::DuplicateUnscopedValue {
            ets_id: "P-1_R-1".into(),
            kept_raw: "3".into(),
        });
        assert!(unscoped.scope.is_none());
        assert_eq!(
            unscoped.message,
            "Two stored values target the same parameter; the later one is ignored."
        );
        assert_eq!(
            unscoped.detail,
            "'P-1_R-1' has more than one stored row for this device; keeping '3'."
        );
        let scoped = finding_dto(&EvaluationFinding::DuplicateModuleScopedValue {
            scope: None,
            winner_ets_id: "MOD-1_M-1_MI-1_P-1_R-1".into(),
            ets_id: "MOD-1_M-1_MI-2_P-1_R-1".into(),
            module_id: "MOD-1_M-1".into(),
            declared_id: "MOD-1_P-1_R-1".into(),
        });
        assert_eq!(
            scoped.detail,
            "'MOD-1_M-1_MI-1_P-1_R-1' and 'MOD-1_M-1_MI-2_P-1_R-1' both resolve to module 'MOD-1_M-1' parameter 'MOD-1_P-1_R-1'; keeping 'MOD-1_M-1_MI-1_P-1_R-1'."
        );
    }

    #[test]
    fn decompose_module_qualified_keeps_the_rightmost_of_two_valid_markers() {
        let id = "P_M-1_MI-1_P_M-2_MI-2_TAIL";
        let (prefix, module_digits, mi_digits, suffix) =
            decompose_module_qualified(id).expect("two valid markers should decompose");
        assert_eq!(prefix, "P_M-1_MI-1_P");
        assert_eq!(module_digits, "2");
        assert_eq!(mi_digits, "2");
        assert_eq!(suffix, "TAIL");
    }

    // Fix round 1, finding F4. The import path's stage order is asserted
    // twice over (`knx-etsproj`'s own recorder and
    // `crates/knx-app/tests/load_progress.rs`); the native open's five
    // phases were wired by inspection only. A label naming the wrong work
    // is exactly as misleading on this path as on the other one.
    #[test]
    fn a_native_open_reports_its_five_phases_in_the_order_it_does_them() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("villa.knxdb");
        let project = knx_core::Project::new(knx_core::Language("en".into()));
        save_project_as_impl(&db_path, &project, &[], &[]).unwrap();

        let operations = std::sync::Arc::new(crate::load_progress::LoadOperations::default());
        let handle = operations
            .begin(crate::LoadKind::Open, "villa.knxdb", None)
            .expect("a fresh registry has no operation in flight");
        load_native(&db_path, &handle).unwrap();
        handle.succeed();

        assert_eq!(
            operations.recorded_phases(),
            vec![
                "openStore",
                "loadStoredProject",
                "loadOpaque",
                "loadManufacturerRefs",
                "buildProjectTree",
            ]
        );
    }

    // The same path, one step further: a `.knxdb` that is not a store at
    // all fails in the phase that opens it, and the phase name says so
    // rather than blaming the last step that happened to be announced.
    #[test]
    fn a_native_open_that_cannot_open_the_store_fails_in_that_phase() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("not-a-store.knxdb");
        std::fs::write(&db_path, b"this is not SQLite").unwrap();

        let operations = std::sync::Arc::new(crate::load_progress::LoadOperations::default());
        let handle = operations
            .begin(crate::LoadKind::Open, "not-a-store.knxdb", None)
            .expect("a fresh registry has no operation in flight");
        let error = load_native(&db_path, &handle).unwrap_err();
        handle.fail(error.message);

        assert_eq!(operations.recorded_phases(), vec!["openStore"]);
        let snapshot = operations.snapshot().unwrap();
        assert_eq!(snapshot.phase.as_str(), "openStore");
        assert_eq!(snapshot.status, crate::load_progress::LoadStatus::Failed);
    }

    #[test]
    #[ignore = "requires the gitignored OriginalData/ corpus; run with --ignored"]
    fn opening_a_project_through_a_wired_product_db_enriches_more_than_without() {
        assert!(
            reference_project_path().exists(),
            "OriginalData/ corpus not present (gitignored, local-only); this test is #[ignore]d and must be run explicitly on a machine that has it"
        );
        let dir = tempfile::tempdir().unwrap();
        let products_path = dir.path().join("products.sqlite");
        {
            // Ingest the reference project's own manufacturer files into a
            // fresh product database — same two-step dance
            // `crates/knx-app/tests/product_db.rs` already uses.
            let throwaway = knx_store::open_and_migrate_in_memory().unwrap();
            let products = knx_productdb::open_and_migrate(&products_path).unwrap();
            knx_app::import_ets_project_with(
                &reference_project_path(),
                &throwaway,
                ImportOptions {
                    product_db: Some(&products),
                },
            )
            .unwrap();
        }

        let (_, without, _, _) = import_and_project(
            &reference_project_path(),
            None,
            None,
            &detached_progress(crate::LoadKind::Import, &reference_project_path()),
        )
        .unwrap();
        let without_filled = without
            .devices
            .com_objects()
            .filter(|c| c.dpt.value().is_some())
            .count();

        let products = knx_productdb::open_and_migrate(&products_path).unwrap();
        let state = AppState {
            product_db: Some(
                crate::CatalogueOwner::adopt_opened(products, products_path.clone()).unwrap(),
            ),
            ..AppState::default()
        };
        open_project(
            &state,
            &reference_project_path(),
            &detached_progress(crate::LoadKind::Import, &reference_project_path()),
        )
        .unwrap();
        let project = state.project.lock().unwrap();
        let project = project.as_ref().unwrap();
        let with_filled = project
            .devices
            .com_objects()
            .filter(|c| c.dpt.value().is_some())
            .count();

        assert!(
            with_filled > without_filled,
            "wiring state.product_db through open_project should enrich at least \
             one more com object's dpt ({with_filled} vs {without_filled})"
        );
    }

    // The `product_db = None` line below is a deliberate, documented
    // reassignment (see its own comment) — not an oversight clippy should
    // fold into a `..Default::default()` struct literal.
    #[allow(clippy::field_reassign_with_default)]
    fn state_with_one_installation() -> AppState {
        let mut project = knx_core::Project::new(knx_core::Language("en".into()));
        project.installations.push(knx_core::Installation {
            id: knx_core::InstallationId(0),
            name: "I".into(),
            default_line: None,
            multicast_address: None,
            completion: knx_core::CompletionStatus::FinishedDesign,
            topology: knx_core::Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![],
            parameters: vec![],
        });
        let mut state = AppState::default();
        // `AppState::default()` opens no product database (AR18 M8), so
        // the user's own catalogue cannot leak in. Set `None` explicitly
        // anyway: `creating_a_device_without_a_product_database_is_an_error`
        // must keep its "no product database configured" guarantee even if
        // the default changes.
        state.product_db = None;
        *state.project.lock().unwrap() = Some(project);
        state
    }

    #[test]
    fn catalog_batch_refuses_out_of_range_quantity_and_empty_name_before_database_access() {
        let state = state_with_one_installation();
        for quantity in [0, 33] {
            let error =
                create_devices_impl(&state, None, "item".into(), "Actuator".into(), quantity)
                    .unwrap_err();
            assert_eq!(error, "catalog quantity must be between 1 and 32");
        }
        assert_eq!(
            create_devices_impl(&state, None, "item".into(), "  ".into(), 2).unwrap_err(),
            "device name must not be blank"
        );
        assert_eq!(
            create_devices_impl(&state, None, "item".into(), "Actuator".into(), 32).unwrap_err(),
            "no product database configured"
        );
        let project = state.project.lock().unwrap();
        let project = project.as_ref().unwrap();
        assert!(project.installations[0].topology.unassigned.is_empty());
        assert_eq!(project.ids.peek_device(), 0);
        assert!(!state.command_stack.lock().unwrap().can_undo());
    }

    #[test]
    fn catalog_batch_error_reports_the_failed_device_index_without_losing_its_cause() {
        let error = knx_core::CommandError::BatchItem {
            index: 2, // internal command 0 reserves IDs, device 2 is command 2
            source: Box::new(knx_core::CommandError::DeviceNotFound(knx_core::DeviceId(
                7,
            ))),
        };
        assert_eq!(
            catalog_creation_error(3, 1, error),
            "item 2: device 7 not found"
        );
    }

    #[test]
    fn allocated_batches_map_both_children_of_an_item_to_that_item() {
        // Children: 0 ReserveIds, then (CreateDevice, SetIndividualAddress) per item.
        for (index, item) in [(1, 1), (2, 1), (3, 2), (6, 3)] {
            let error = knx_core::CommandError::BatchItem {
                index,
                source: Box::new(knx_core::CommandError::DeviceNotFound(knx_core::DeviceId(
                    7,
                ))),
            };
            assert_eq!(
                catalog_creation_error(3, 2, error),
                format!("item {item}: device 7 not found")
            );
        }
        let reservation = knx_core::CommandError::BatchItem {
            index: 0,
            source: Box::new(knx_core::CommandError::DeviceNotFound(knx_core::DeviceId(
                7,
            ))),
        };
        assert!(!catalog_creation_error(3, 2, reservation).starts_with("item"));
    }

    /// ADR-0093: placement for a catalog request across two installations.
    #[test]
    fn catalog_placement_agrees_across_line_installation_and_building_part() {
        let mut project = blank_project(None, None, None, None);
        let seed = knx_app::project_seed::ProjectSeed {
            buildings: vec![knx_app::project_seed::SeedBuildingPart {
                name: "Room A".into(),
                kind: knx_app::project_seed::SeedBuildingKind::Room,
                children: vec![],
            }],
            ..Default::default()
        };
        knx_app::project_seed::apply_project_seed(&mut project, knx_core::InstallationId(0), &seed)
            .unwrap();
        let room_a = project.installations[0].buildings[0].id.0;
        let mut second = project.installations[0].clone();
        second.id = knx_core::InstallationId(1);
        second.buildings = vec![knx_core::BuildingPart {
            id: knx_core::BuildingPartId(60),
            source: knx_core::SourceRef {
                path: "b".into(),
                ets_id: "b".into(),
            },
            name: "Room B".into(),
            number: None,
            kind: knx_core::BuildingPartType::Room,
            default_line: None,
            completion: knx_core::CompletionStatus::Editing,
            children: vec![],
            devices: vec![],
            parent: None,
        }];
        second.topology.lines = vec![knx_core::Line {
            id: knx_core::LineId(50),
            source: knx_core::SourceRef {
                path: "l".into(),
                ets_id: "l".into(),
            },
            name: "Line B".into(),
            address: 1,
            medium_ref: "MT-0".into(),
            domain_address: None,
            domain_address_is_checked: None,
            ip_routing_multicast_address: None,
            multicast_ttl: None,
            completion: knx_core::CompletionStatus::Editing,
            devices: vec![],
        }];
        project.installations.push(second);

        let resolve = |line: Option<u32>, installation: Option<u8>, part: Option<u32>| {
            resolve_catalog_installation(
                &project,
                line,
                CatalogCreateOptions {
                    installation_id: installation,
                    building_part_id: part,
                    ..Default::default()
                },
            )
        };
        let second = Ok(Some(knx_core::InstallationId(1)));
        assert_eq!(resolve(None, None, None), Ok(None));
        assert_eq!(resolve(Some(50), None, None), second);
        assert_eq!(resolve(None, Some(1), None), second);
        assert_eq!(resolve(None, None, Some(60)), second);
        assert_eq!(resolve(Some(50), Some(1), Some(60)), second);
        assert_eq!(
            resolve(Some(50), Some(0), None),
            Err(
                "the target line belongs to installation 1, not to the requested installation 0"
                    .into()
            )
        );
        assert_eq!(
            resolve(Some(50), None, Some(room_a)),
            Err(format!(
                "building part {room_a} belongs to installation 0, not installation 1"
            ))
        );
        assert_eq!(
            resolve(None, Some(1), Some(room_a)),
            Err(format!(
                "building part {room_a} belongs to installation 0, not installation 1"
            ))
        );
    }

    #[test]
    fn scan_reconciliation_uses_a_matching_line_in_a_later_installation() {
        let state = state_with_one_installation();
        {
            let mut project = state.project.lock().unwrap();
            let project = project.as_mut().unwrap();
            project.installations.push(knx_core::Installation {
                id: knx_core::InstallationId(1),
                name: "Second".into(),
                default_line: None,
                multicast_address: None,
                completion: knx_core::CompletionStatus::FinishedDesign,
                topology: knx_core::Topology {
                    areas: vec![knx_core::Area {
                        id: knx_core::AreaId(1),
                        source: knx_core::SourceRef {
                            path: "test-area".into(),
                            ets_id: "test-area".into(),
                        },
                        name: "Area".into(),
                        address: 1,
                        completion: knx_core::CompletionStatus::FinishedDesign,
                        lines: vec![knx_core::LineId(1)],
                    }],
                    lines: vec![knx_core::Line {
                        id: knx_core::LineId(1),
                        source: knx_core::SourceRef {
                            path: "test-line".into(),
                            ets_id: "test-line".into(),
                        },
                        name: "Line".into(),
                        address: 1,
                        medium_ref: String::new(),
                        domain_address: None,
                        domain_address_is_checked: None,
                        ip_routing_multicast_address: None,
                        multicast_ttl: None,
                        completion: knx_core::CompletionStatus::FinishedDesign,
                        devices: vec![],
                    }],
                    unassigned: vec![],
                },
                buildings: vec![],
                group_ranges: vec![],
                group_addresses: vec![],
                parameters: vec![],
            });
        }
        let address = knx_core::IndividualAddress::new(1, 1, 4).unwrap();

        reconcile_scan_impl(
            &state,
            knx_net::ScannedRange {
                area: 1,
                line: 1,
                first_device: 4,
                last_device: 4,
            },
            &[(
                address,
                knx_net::ProbeOutcome::Occupied {
                    mask_version: Some(0x0701),
                },
            )],
            &HashSet::new(),
            vec![address],
            vec![],
        )
        .unwrap();

        let project = state.project.lock().unwrap();
        let project = project.as_ref().unwrap();
        let added = project
            .devices
            .iter()
            .find(|device| device.address == Some(address))
            .unwrap();
        assert!(project.installations[0].topology.unassigned.is_empty());
        assert_eq!(
            project.installations[1].topology.lines[0].devices,
            vec![added.id]
        );
    }

    const CATALOG_HARDWARE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-1">
<Hardware><Hardware Id="H-1" Name="X" SerialNumber="S" VersionNumber="1">
<Products><Product Id="M-1_P-1" /></Products>
<Hardware2Programs><Hardware2Program Id="H-1_HP-1" MediumTypes="MT-0">
<ApplicationProgramRef RefId="A-1" /></Hardware2Program></Hardware2Programs>
</Hardware></Hardware></Manufacturer></ManufacturerData></KNX>"#;

    const CATALOG_PROGRAM: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-1">
<ApplicationPrograms><ApplicationProgram Id="A-1" Name="P" ApplicationVersion="1"
  MaskVersion="MV-0701"><Static>
<ComObjectTable>
  <ComObject Id="A-1_O-1" Number="1" Text="Schalten" ObjectSize="1 Bit"
             DatapointType="DPST-1-1" WriteFlag="Enabled" />
</ComObjectTable>
<ComObjectRefs>
  <ComObjectRef Id="A-1_O-1_R-1" RefId="A-1_O-1" />
</ComObjectRefs>
</Static></ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#;

    const CATALOG_ITEM: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<KNX xmlns="http://knx.org/xml/project/11">
  <ManufacturerData>
    <Manufacturer RefId="M-1">
      <Catalog>
        <CatalogSection Id="M-1_CG-1" Name="Actuators" Number="1" DefaultLanguage="de-DE">
          <CatalogItem Id="M-1_CI-1" Name="Schaltaktor" Number="ACT-1"
                       DefaultLanguage="de-DE"
                       ProductRefId="M-1_P-1"
                       Hardware2ProgramRefId="H-1_HP-1" />
        </CatalogSection>
      </Catalog>
    </Manufacturer>
  </ManufacturerData>
</KNX>"#;

    /// Returns the backing `TempDir` alongside the state — same shape as
    /// `knx-productdb`'s own `db()` test helpers — so the temp file isn't
    /// deleted out from under the connection while the test still needs
    /// it.
    fn state_with_product_db() -> (tempfile::TempDir, AppState) {
        let state = state_with_one_installation();
        let dir = tempfile::tempdir().unwrap();
        let products_path = dir.path().join("products.sqlite");
        let products = knx_productdb::open_and_migrate(&products_path).unwrap();
        knx_productdb::parse::hardware::ingest_hardware(
            &products,
            "sha-h",
            "M-1/Hardware.xml",
            CATALOG_HARDWARE.as_bytes(),
        )
        .unwrap();
        knx_productdb::parse::program::ingest_program(
            &products,
            "sha-p",
            "M-1/A.xml",
            CATALOG_PROGRAM.as_bytes(),
        )
        .unwrap();
        knx_productdb::parse::catalog::ingest_catalog(
            &products,
            "sha-c",
            "M-1/Catalog.xml",
            CATALOG_ITEM.as_bytes(),
        )
        .unwrap();
        let mut state = state;
        state.product_db =
            Some(crate::CatalogueOwner::adopt_opened(products, products_path).unwrap());
        (dir, state)
    }

    #[test]
    fn creating_a_device_without_a_product_database_is_an_error() {
        let state = state_with_one_installation();
        let result = create_device_impl(&state, None, "anything".into(), "D".into());
        assert_eq!(result.unwrap_err(), "no product database configured");
    }

    #[test]
    fn creating_a_device_with_an_unknown_catalog_item_is_an_error() {
        let (_dir, state) = state_with_product_db();
        let result = create_device_impl(&state, None, "nope".into(), "D".into());
        assert_eq!(result.unwrap_err(), "catalog item not found");
    }

    #[test]
    fn quantity_one_preserves_the_existing_api_name_exactly() {
        let (_dir, state) = state_with_product_db();
        let created =
            create_device_impl(&state, None, "M-1_CI-1".into(), "  Actuator  ".into()).unwrap();
        assert_eq!(
            created.tree.installations[0].unassigned[0].name,
            "  Actuator  "
        );
    }

    #[test]
    fn catalog_batch_refuses_exhausted_device_or_communication_object_ids_without_mutation() {
        for (device, com_object) in [(u32::MAX, 0), (0, u32::MAX)] {
            let (_dir, state) = state_with_product_db();
            {
                let mut project = state.project.lock().unwrap();
                project.as_mut().unwrap().ids =
                    knx_core::IdAllocators::from_counts(device, 0, 0, com_object, 0, 0, 0, 0, 0);
            }
            let before = state.project.lock().unwrap().clone();
            assert_eq!(
                create_devices_impl(&state, None, "M-1_CI-1".into(), "Actuator".into(), 2)
                    .unwrap_err(),
                "catalog ID range exhausted"
            );
            assert_eq!(*state.project.lock().unwrap(), before);
        }
    }

    // Regression for fix-round-1 finding 1: `create_device_impl` calls
    // `do_command` directly instead of through `apply()` (it needs the
    // enrichment pass to run under the same `project` lock, and returns a
    // richer type than `apply()` can), so it must push its own log entries
    // rather than silently skipping the session log for every device
    // created. Note: catalog-lookup failures (unknown product database /
    // catalog item) happen *before* a `Command` is even built and stay
    // unlogged, same as e.g. `set_individual_address_impl`'s own
    // pre-`apply()` address-parse failure — only the `do_command` outcome
    // itself is in scope here.
    #[test]
    fn creating_a_device_logs_an_info_entry_and_a_failed_creation_logs_an_error_entry() {
        let (_dir, state) = state_with_product_db();

        // `do_command` itself fails: line 999 doesn't exist.
        create_device_impl(&state, Some(999), "M-1_CI-1".into(), "Actuator 1".into()).unwrap_err();
        create_device_impl(&state, None, "M-1_CI-1".into(), "Actuator 1".into()).unwrap();

        let log = state.session_log.lock().unwrap();
        let entries = log.entries();
        assert_eq!(
            entries.len(),
            2,
            "both the failed and the successful CreateDevice should reach the session log: {entries:?}"
        );
        assert_eq!(entries[0].severity, Severity::Error);
        assert_eq!(entries[1].severity, Severity::Info);
        assert_eq!(
            entries[1].source, "CreateDevice",
            "source should be the command's short variant name, not its full Debug dump"
        );
        assert!(
            entries[1]
                .detail
                .as_deref()
                .is_some_and(|d| d.contains("CreateDevice")),
            "detail should carry the command's full Debug dump: {:?}",
            entries[1].detail
        );
    }

    #[test]
    fn creating_a_device_seeds_its_com_objects_and_deleting_it_round_trips() {
        let (_dir, state) = state_with_product_db();
        let response =
            create_device_impl(&state, None, "M-1_CI-1".into(), "Actuator 1".into()).unwrap();
        assert_eq!(
            response.tree.installations[0].unassigned.len(),
            1,
            "the new device lands in unassigned when no line is given"
        );
        let device_id = response.tree.installations[0].unassigned[0].id;

        let detail = device_detail(&state, device_id, None).unwrap();
        assert_eq!(detail.com_objects.len(), 1);
        assert!(
            detail.com_objects[0].dpt.is_some(),
            "the com object was enriched at creation time from the product database"
        );

        let tree = delete_device_impl(&state, device_id).unwrap();
        assert!(tree.installations[0].unassigned.is_empty());
    }

    // `enrich::apply` (the only source feeding `create_device_impl`'s own
    // `from_enrichment` call) never emits `EnrichmentIssue::ProgramMissing`
    // today — only the top-level `enrich()` pass does. Test the mapping
    // directly and totally anyway, so a `ProgramMissing` issue can never
    // silently collapse back onto `ComObjectRefMissing` if `from_enrichment`
    // is ever reused against that pass's `EnrichmentReport.issues`.
    #[test]
    fn from_enrichment_keeps_program_and_com_object_issues_distinct() {
        let program_missing =
            CreationDiagnostic::from_enrichment(knx_productdb::EnrichmentIssue::ProgramMissing {
                device_ets_id: "KB-DEV-1".into(),
                program_ref: "A-1".into(),
            });
        assert_eq!(
            program_missing,
            CreationDiagnostic::ProgramRefMissing {
                program_ref: "A-1".into(),
            }
        );
        assert_eq!(
            program_missing.detail(),
            "The installed application program reference is missing: A-1."
        );

        let com_object_missing = CreationDiagnostic::from_enrichment(
            knx_productdb::EnrichmentIssue::ComObjectRefMissing {
                device_ets_id: "KB-DEV-1".into(),
                ref_id: "A-1_O-1_R-1".into(),
            },
        );
        assert_eq!(
            com_object_missing,
            CreationDiagnostic::ComObjectRefMissing {
                ref_id: "A-1_O-1_R-1".into(),
            }
        );
        assert_ne!(program_missing, com_object_missing);
    }

    fn push_sentinel(state: &AppState) {
        state.session_log.lock().unwrap().push(LogEntry {
            timestamp: session_log::now(),
            severity: Severity::Info,
            source: "sentinel".into(),
            message: "pre-existing entry".into(),
            location: None,
            diagnostic: None,
            detail: None,
        });
    }

    #[test]
    fn a_failed_import_appends_an_error_entry_without_resetting_the_log() {
        let state = AppState::default();
        push_sentinel(&state);

        let result = open_project(
            &state,
            Path::new("/does/not/exist.knxproj"),
            &detached_progress(
                crate::LoadKind::Import,
                Path::new("/does/not/exist.knxproj"),
            ),
        );
        assert!(result.is_err());

        let entries = state.session_log.lock().unwrap().entries().to_vec();
        assert_eq!(
            entries.len(),
            2,
            "the sentinel entry must survive a failed import"
        );
        assert_eq!(entries[0].source, "sentinel");
        assert_eq!(entries[1].source, "import");
        assert_eq!(entries[1].severity, Severity::Error);
    }

    #[test]
    #[ignore = "requires the gitignored OriginalData/ corpus; run with --ignored"]
    fn a_successful_import_resets_and_repopulates_the_log() {
        assert!(
            reference_project_path().exists(),
            "OriginalData/ corpus not present (gitignored, local-only); this test is #[ignore]d and must be run explicitly on a machine that has it"
        );
        let state = AppState::default();
        push_sentinel(&state);

        let result = open_project(
            &state,
            &reference_project_path(),
            &detached_progress(crate::LoadKind::Import, &reference_project_path()),
        );
        assert!(result.is_ok());

        let entries = state.session_log.lock().unwrap().entries().to_vec();
        assert!(
            entries.iter().all(|e| e.source != "sentinel"),
            "a successful import must reset the log, dropping any prior entries"
        );
        let last = entries.last().expect("at least the final import notice");
        assert_eq!(last.source, "import");
        assert_eq!(last.severity, Severity::Info);
    }

    /// ADR-0039 Decision 7 end to end: a `.knxdb` whose stored device
    /// counter is below a device it holds opens with the counter raised, the
    /// repair is a session-log warning (never silent), and the next create
    /// gets an id no existing device holds.
    #[test]
    fn opening_a_file_with_a_stale_id_counter_repairs_it_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("stale-counter.knxdb");
        {
            let mut project = knx_core::Project::new(knx_core::string_table::Language("en".into()));
            project.installations.push(knx_core::Installation {
                id: knx_core::InstallationId(0),
                name: "I".into(),
                default_line: None,
                multicast_address: None,
                completion: knx_core::CompletionStatus::FinishedDesign,
                topology: knx_core::topology::Topology {
                    areas: vec![],
                    lines: vec![],
                    unassigned: vec![knx_core::DeviceId(3)],
                },
                buildings: vec![],
                group_ranges: vec![],
                group_addresses: vec![],
                parameters: vec![],
            });
            project.devices.insert(knx_core::DeviceInstance {
                id: knx_core::DeviceId(3),
                source: knx_core::SourceRef {
                    path: "t".into(),
                    ets_id: "t".into(),
                },
                name: "Existing".into(),
                description: None,
                address: None,
                product_ref: "P".into(),
                program_ref: "H".into(),
                commissioning: Default::default(),
                visibility_calculated: true,
                com_objects: vec![],
                binary_data: vec![],
            });
            // Device counter 1 while device 3 exists — the pre-fix shape.
            project.ids = knx_core::project::IdAllocators::from_counts(1, 0, 0, 0, 0, 0, 0, 0, 0);
            let conn = knx_store::open_and_migrate(&db_path).unwrap();
            knx_store::save_project(&conn, &project).unwrap();
        }

        let state = AppState::default();
        open_native_project(
            &state,
            &db_path,
            false,
            &detached_progress(crate::LoadKind::Open, &db_path),
        )
        .unwrap();

        let entries = state.session_log.lock().unwrap().entries().to_vec();
        let repair = entries
            .iter()
            .find(|e| e.source == "open" && e.severity == Severity::Warning)
            .expect("an allocator repair must be reported in the session log");
        assert!(repair.message.contains("id counter"), "{}", repair.message);

        let project = state.project.lock().unwrap();
        let project = project.as_ref().expect("the opened project is installed");
        assert_eq!(project.ids.peek_device(), 3);
    }

    #[test]
    fn the_test_default_state_has_no_product_database() {
        // AR18 review M8: `Default` used to open (and, if missing, create)
        // the developer's own product database.
        assert!(AppState::default().product_db.is_none());
    }

    #[test]
    fn the_plain_constructor_touches_no_product_database_outside_its_dir() {
        // AR18 re-check N4: `new` used to open, create or migrate
        // `~/.local/share/knx/products.sqlite`; ten server test files use it.
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::new(dir.path().to_path_buf());
        assert!(state.product_db.is_none());
    }

    #[test]
    fn the_replacement_itself_refuses_over_unsaved_edits_unless_told_to() {
        // AR18 review F1, inner layer: the route checks first, but an edit
        // can land while a file is being read. The replacement re-checks
        // under the project lock.
        let state = AppState::default();
        new_project_impl(&state, Some("Before".into()), None, None, None, true).unwrap();
        state.project.lock().unwrap().as_mut().unwrap().info.name = "Edited, not saved".into();
        let replacement = || knx_core::Project::new(knx_core::Language("en".into()));
        assert!(matches!(
            replace_unless_unsaved(
                &state,
                replacement(),
                (0, 0),
                None,
                Vec::new(),
                Vec::new(),
                false
            ),
            Err(UnsavedChanges)
        ));
        assert_eq!(
            state.project.lock().unwrap().as_ref().unwrap().info.name,
            "Edited, not saved"
        );
        assert!(replace_unless_unsaved(
            &state,
            replacement(),
            (0, 0),
            None,
            Vec::new(),
            Vec::new(),
            true
        )
        .is_ok());
        assert_eq!(
            state.project.lock().unwrap().as_ref().unwrap().info.name,
            ""
        );
    }

    #[test]
    fn opening_a_consistent_file_logs_no_allocator_repair() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("consistent.knxdb");
        {
            let project = knx_core::Project::new(knx_core::string_table::Language("en".into()));
            let conn = knx_store::open_and_migrate(&db_path).unwrap();
            knx_store::save_project(&conn, &project).unwrap();
        }
        let state = AppState::default();
        open_native_project(
            &state,
            &db_path,
            false,
            &detached_progress(crate::LoadKind::Open, &db_path),
        )
        .unwrap();
        let entries = state.session_log.lock().unwrap().entries().to_vec();
        assert!(
            entries.iter().all(|e| e.severity != Severity::Warning),
            "{entries:?}"
        );
    }

    // Fix round 1 (Q2): `diagnostic_kind_and_message`'s sixteen literals
    // (twelve at fix round 1, plus three more folded in by this round's
    // merge of main's T12 module-argument work, plus PDB-9's
    // `refBelowSkippedNode`) and `messages/en.ts`'s
    // `parameters.diagnostic.*` entries for the same sixteen kinds are two
    // independent sources of the same English
    // sentence, and nothing before this test asserted they had to agree.
    // This pins this file's half of that pair: every string below is
    // copied verbatim from `apps/knx-web/src/messages/en.ts` (as of this
    // fix round), so an edit to either side that isn't mirrored on the
    // other fails here, on this side, immediately. It does not and
    // cannot fail on a divergence introduced by editing `en.ts` alone —
    // that half has no Rust test to run against it — but a `git blame`
    // on this test block is now the pointer from here to there.
    #[test]
    fn unsupported_controller_has_a_distinct_warning_tag_and_english_fallback() {
        use crate::routes::{ParameterDiagnosticDto, ParameterDiagnosticKindDto as Kind};
        use knx_productdb::dynamic::Diagnostic;

        let diagnostic = Diagnostic::UnsupportedControlKind {
            choose_node: 7,
            param_ref: Some("P-Control".to_string()),
            kind: "Text".to_string(),
        };
        let (kind, message) = diagnostic_kind_and_message(&diagnostic);
        assert_eq!(kind, Kind::UnsupportedControlKind);
        let severity = diagnostic_severity(&diagnostic);
        assert_eq!(
            severity,
            crate::routes::ParameterDiagnosticSeverityDto::Warning
        );
        let dto = ParameterDiagnosticDto {
            scope: None,
            kind,
            severity,
            message: message.to_string(),
            detail: format!("{diagnostic:?}"),
        };
        let json = serde_json::to_value(dto).unwrap();
        assert_eq!(json["kind"], "unsupportedControlKind");
        assert_eq!(json["severity"], "warning");
        assert_eq!(
            json["message"],
            "A choice's controlling parameter uses an unsupported type; its branches were not evaluated."
        );
        assert!(json["detail"].as_str().unwrap().contains("Text"));
        assert!(!json["message"].as_str().unwrap().contains("P-Control"));
    }

    #[test]
    fn diagnostic_kind_and_message_matches_the_english_catalogue() {
        use crate::routes::ParameterDiagnosticKindDto as Kind;
        use knx_productdb::dynamic::Diagnostic;

        let cases: Vec<(Diagnostic, Kind, &str)> = vec![
            (
                Diagnostic::NoBranchMatched {
                    choose_node: 1,
                    param_ref: None,
                    observed_value: "x".to_string(),
                },
                Kind::NoBranchMatched,
                "A choice did not match any of its options.",
            ),
            (
                Diagnostic::UnparsableTest {
                    when_node: 1,
                    raw: "x".to_string(),
                },
                Kind::UnparsableTest,
                "A choice's condition could not be understood.",
            ),
            (
                Diagnostic::UnresolvedParamRef {
                    choose_node: 1,
                    param_ref: None,
                },
                Kind::UnresolvedParamRef,
                "A choice's controlling parameter could not be found.",
            ),
            (
                Diagnostic::NonNumericValue {
                    choose_node: 1,
                    param_ref: None,
                    raw: "x".to_string(),
                },
                Kind::NonNumericValue,
                "A choice's controlling value was not a valid number.",
            ),
            (
                Diagnostic::UnexpectedTypeNoneShape { choose_node: 1 },
                Kind::UnexpectedTypeNoneShape,
                "An unusual choice structure was skipped.",
            ),
            (
                Diagnostic::UnrecognizedNode {
                    node_id: 1,
                    kind: "x".to_string(),
                },
                Kind::UnrecognizedNode,
                "An unrecognized program element was skipped.",
            ),
            (
                Diagnostic::RefBelowSkippedNode {
                    skipped_node: 1,
                    ref_node: 2,
                    kind: "ParameterRefRef".to_string(),
                    ref_id: None,
                },
                Kind::RefBelowSkippedNode,
                "A parameter, object or module inside a skipped element was not evaluated.",
            ),
            (
                Diagnostic::ModuleDefNotFound {
                    node_id: 1,
                    ref_id: None,
                },
                Kind::ModuleDefNotFound,
                "A module could not be found in this program.",
            ),
            (
                Diagnostic::ModuleCycleDetected {
                    node_id: 1,
                    ref_id: None,
                },
                Kind::ModuleCycleDetected,
                "A module refers back to one of its own enclosing modules and was not expanded.",
            ),
            (
                Diagnostic::ModuleNestingTooDeep {
                    node_id: 1,
                    ref_id: None,
                    depth: 9,
                },
                Kind::ModuleNestingTooDeep,
                "A module is nested deeper than this program will expand.",
            ),
            (
                Diagnostic::ModuleExpansionBudgetExhausted {
                    node_id: 1,
                    ref_id: None,
                    budget: 9,
                },
                Kind::ModuleExpansionBudgetExhausted,
                "This program's modules are too numerous to fully expand; the rest were skipped.",
            ),
            (
                Diagnostic::MissingValue {
                    choose_node: 1,
                    param_ref: None,
                },
                Kind::MissingValue,
                "A choice's controlling parameter has no value.",
            ),
            (
                Diagnostic::ModuleWithoutId { node_id: 1 },
                Kind::ModuleWithoutId,
                "A module instance has no identifier and cannot be matched to stored values.",
            ),
            (
                Diagnostic::ModuleArgumentNotBound {
                    node_id: 1,
                    ref_id: None,
                },
                Kind::ModuleArgumentNotBound,
                "A module argument could not be matched to the module's declaration and was ignored.",
            ),
            (
                Diagnostic::UnsupportedModuleArgumentKind {
                    node_id: 1,
                    kind: "x".to_string(),
                },
                Kind::UnsupportedModuleArgumentKind,
                "A module argument uses a kind this build does not interpret and was ignored.",
            ),
            (
                Diagnostic::UnresolvedTextPlaceholder {
                    node_id: 1,
                    name: "x".to_string(),
                },
                Kind::UnresolvedTextPlaceholder,
                "A text placeholder had no matching module argument and was left as written.",
            ),
            (
                Diagnostic::AssignedControllerDiffers {
                    assign_node: 1,
                    param_ref: "x".to_string(),
                    assigned_value: Some("1".to_string()),
                    observed_value: Some("0".to_string()),
                },
                Kind::AssignedControllerDiffers,
                "A hidden choice's controlling parameter is set by an assignment KNXBench does not run, to a different value; the result is incomplete.",
            ),
        ];

        for (diagnostic, expected_kind, expected_message) in cases {
            let (kind, message) = diagnostic_kind_and_message(&diagnostic);
            assert_eq!(
                kind, expected_kind,
                "diagnostic_kind_and_message returned the wrong kind for {diagnostic:?}"
            );
            assert_eq!(
                message, expected_message,
                "diagnostic_kind_and_message drifted from messages/en.ts for {diagnostic:?}"
            );
        }
    }
}
