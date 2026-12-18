//! K5: a download to a device, started and watched through the web API, landed in the simulator.
//!
//! The saved K3 project (`KNXBench 1.1.67 option C.knxdb`) is opened through
//! `/api/project/open`, planned through `/api/device-download/plan`,
//! started with the phrase the plan names and polled through
//! `/api/device-download/status`. The gateway is a [`SimTunnel`]: the
//! production route, session and executor, with the bus replaced by a
//! simulated mask-`0701h` device answering at `1.1.67`. No socket anywhere.
//!
//! Refusals (wrong phrase, stale plan, edited project, monitor running) are
//! checked to happen *before* the gateway is asked for a tunnel: the
//! connector counts its calls, and the simulator counts its writes.
//!
//! `#[ignore]`d: it needs the private product corpus and the saved K3
//! project (`KNXBENCH_PRODUCT_CORPUS`, `KNXBENCH_K3_PROJECT`, or the
//! gitignored `OriginalData/`).

use std::future::Future;
use std::net::SocketAddrV4;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use knx_core::commissioning::load_state::LoadState;
use knx_core::commissioning::properties::{
    ObjectIndex, PID_HARDWARE_TYPE, PID_MANUFACTURER_ID, PID_PROGRAM_VERSION,
};
use knx_core::IndividualAddress;
use knx_net::commissioning::programming_button_wait::{
    AddressProgrammingAuthorisation, ButtonWait,
};
use knx_net::commissioning::simulator::{Seen, SimulatedDevice, SimulatorConfig};
use knx_net::{
    ApplicationService, BusError, Destination, DiscoveredGateway, ManagementTransport,
    SessionTiming, Tpci, TunnelEvent,
};
use knx_server::{BusSessionError, BusTunnel, GatewayConnector};
use serde_json::{json, Value};
use tokio::sync::broadcast;
use tower::ServiceExt;

const PACKAGE: &str = "MDT_KP_BE_01_Push_Button_V15a.knxprod";
const PROJECT: &str = "KNXBench 1.1.67 option C.knxdb";
const GATEWAY: &str = "192.0.2.10:3671";

mod tcp;

fn original_data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../OriginalData")
}

/// The server's tunnel, backed by one simulated device.
struct SimTunnel(
    Arc<SimulatedDevice>,
    Arc<AtomicUsize>,
    Option<(PathBuf, Arc<CleanupFault>)>,
);

/// Test-only adapter faults around the device-result and cleanup boundaries.
#[derive(Default)]
struct CleanupFault {
    return_error: AtomicBool,
    panic: AtomicBool,
    history_refusal: AtomicBool,
    terminal_history_refusal: AtomicBool,
    terminal_refusal_row: Mutex<Option<Value>>,
    hold_during_write: AtomicBool,
    write_entered: tokio::sync::Notify,
    before_write_drop: Mutex<Option<Value>>,
    hold: AtomicBool,
    entered: tokio::sync::Notify,
    refusal_database: Mutex<Option<Vec<u8>>>,
    terminal_before_disconnect: Mutex<Option<Value>>,
}

impl BusTunnel for SimTunnel {
    fn assigned_address(&self) -> IndividualAddress {
        ManagementTransport::assigned_address(self.0.as_ref())
    }

    fn subscribe(&self) -> broadcast::Receiver<TunnelEvent> {
        ManagementTransport::subscribe(self.0.as_ref())
    }

    fn send(
        &self,
        _destination: Destination,
        _service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send + '_>> {
        panic!("a download sends no group telegram")
    }

    fn send_frame(
        &self,
        destination: Destination,
        transport: Tpci,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusError>> + Send + '_>> {
        Box::pin(async move {
            let result =
                ManagementTransport::send_frame(self.0.as_ref(), destination, transport, service)
                    .await;
            if result.is_ok() {
                if let Some((path, fault)) = self
                    .2
                    .as_ref()
                    .filter(|(_, fault)| fault.hold_during_write.load(Ordering::SeqCst))
                {
                    if self
                        .0
                        .seen()
                        .iter()
                        .any(|frame| matches!(frame, Seen::MemoryWrite { .. }))
                        && fault.hold_during_write.swap(false, Ordering::SeqCst)
                    {
                        let history =
                            knx_store::activity_history::ActivityHistory::open_existing(path)
                                .expect("midwrite-shutdown/pre-drop-history");
                        let (rows, _) = history
                            .page(0, 100)
                            .expect("midwrite-shutdown/pre-drop-page");
                        let entry = rows.into_iter().find_map(|row| {
                            let mut value: Value = serde_json::from_str(&row.document).ok()?;
                            if value["kind"] != "deviceDownload" {
                                return None;
                            }
                            value["sequence"] = json!(row.sequence);
                            value["serverIncarnation"] = json!(row.incarnation);
                            Some(value)
                        });
                        *fault.before_write_drop.lock().unwrap() = entry;
                        drop(history);
                        fault.write_entered.notify_one();
                        // Keep the write outcome unwitnessed until owned runtime shutdown.
                        std::future::pending::<()>().await;
                    }
                }
                if let Some((path, fault)) = self
                    .2
                    .as_ref()
                    .filter(|(_, fault)| fault.terminal_history_refusal.load(Ordering::SeqCst))
                {
                    if self
                        .0
                        .seen()
                        .iter()
                        .any(|frame| matches!(frame, Seen::Restart { .. }))
                        && fault.terminal_history_refusal.swap(false, Ordering::SeqCst)
                    {
                        // Fault the owned metadata only after the simulator's restart send.
                        let history =
                            knx_store::activity_history::ActivityHistory::open_existing(path)
                                .expect("terminal-storage/pre-fault-history");
                        let (rows, _) = history
                            .page(0, 100)
                            .expect("terminal-storage/pre-fault-page");
                        let entry = rows.into_iter().find_map(|row| {
                            let mut value: Value = serde_json::from_str(&row.document).ok()?;
                            if value["kind"] != "deviceDownload" {
                                return None;
                            }
                            value["sequence"] = json!(row.sequence);
                            value["serverIncarnation"] = json!(row.incarnation);
                            Some(value)
                        });
                        *fault.terminal_refusal_row.lock().unwrap() = entry;
                        drop(history);
                        let mut database = std::fs::read(path).expect("terminal-storage/read");
                        assert!(
                            database.get(18..20) == Some(&[1, 1][..]),
                            "terminal-storage/header"
                        );
                        database[18..20].copy_from_slice(&[2, 2]);
                        std::fs::write(path, &database).expect("terminal-storage/inject");
                        *fault.refusal_database.lock().unwrap() = Some(database);
                    }
                }
            }
            result
        })
    }

    fn disconnect(
        self: Box<Self>,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send>> {
        Box::pin(async move {
            self.1.fetch_add(1, Ordering::SeqCst);
            if let Some((path, fault)) = self.2 {
                if fault.return_error.load(Ordering::SeqCst)
                    || fault.panic.load(Ordering::SeqCst)
                    || fault.history_refusal.load(Ordering::SeqCst)
                    || fault.hold.load(Ordering::SeqCst)
                {
                    let history =
                        knx_store::activity_history::ActivityHistory::open_existing(&path)
                            .expect("cleanup-fault/pre-cleanup-history");
                    let (rows, _) = history
                        .page(0, 100)
                        .expect("cleanup-fault/pre-cleanup-page");
                    let entry = rows.into_iter().find_map(|row| {
                        let mut value: Value = serde_json::from_str(&row.document).ok()?;
                        if value["kind"] != "deviceDownload" {
                            return None;
                        }
                        // These API fields belong to the row, not its document.
                        value["sequence"] = json!(row.sequence);
                        value["serverIncarnation"] = json!(row.incarnation);
                        Some(value)
                    });
                    *fault.terminal_before_disconnect.lock().unwrap() = entry;
                    drop(history);
                    if fault.hold.load(Ordering::SeqCst) {
                        fault.entered.notify_one();
                        // Shutdown drops this yielded future, never reporting disconnect success.
                        std::future::pending::<()>().await;
                    }
                    if fault.history_refusal.load(Ordering::SeqCst) {
                        // Synthetic unsupported-header admission fault, not a real WAL.
                        let mut database = std::fs::read(&path).expect("cleanup-storage/read");
                        assert!(
                            database.get(18..20) == Some(&[1, 1][..]),
                            "cleanup-storage/header"
                        );
                        database[18..20].copy_from_slice(&[2, 2]);
                        std::fs::write(&path, &database).expect("cleanup-storage/inject");
                        *fault.refusal_database.lock().unwrap() = Some(database);
                        return Ok(());
                    }
                    assert!(
                        !fault.panic.load(Ordering::SeqCst),
                        "synthetic tunnel cleanup panic"
                    );
                    return Err(BusSessionError::Transport(BusError::Timeout));
                }
            }
            Ok(())
        })
    }
}

/// A local admission refusal after the durable start, not a real WAL/crash.
#[derive(Default)]
struct HistoryFault {
    enabled: AtomicBool,
    refusal_database: Mutex<Option<Vec<u8>>>,
}

/// Hands out the one simulated device as a tunnel and counts every ask.
struct SimConnector {
    device: Arc<SimulatedDevice>,
    calls: Arc<AtomicUsize>,
    disconnects: Arc<AtomicUsize>,
    history_fault: Arc<HistoryFault>,
    cleanup_fault: Arc<CleanupFault>,
    history_path: PathBuf,
    start_receipts_at_connect: Arc<Mutex<Vec<Option<Value>>>>,
    refuse_connect: Arc<AtomicBool>,
}

impl GatewayConnector for SimConnector {
    fn connect_tunnel(
        &self,
        _gateway: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let receipt =
            knx_store::activity_history::ActivityHistory::open_existing(&self.history_path)
                .ok()
                .and_then(|history| history.page(0, 100).ok())
                .and_then(|(rows, _)| {
                    rows.into_iter().find_map(|row| {
                        let value: Value = serde_json::from_str(&row.document).ok()?;
                        (value["kind"] == "deviceDownload").then_some(value)
                    })
                });
        self.start_receipts_at_connect.lock().unwrap().push(receipt);
        if self.refuse_connect.load(Ordering::SeqCst) {
            return Box::pin(async { Err(BusSessionError::Transport(BusError::Timeout)) });
        }
        if self.history_fault.enabled.load(Ordering::SeqCst) {
            // SQLite file-format §1.3.3: write/read versions, not user_version.
            // A marker alone with a rollback header did not force admission error.
            const JOURNAL_VERSION_BYTES: std::ops::Range<usize> = 18..20;
            let mut database = std::fs::read(&self.history_path).unwrap();
            assert!(database.get(JOURNAL_VERSION_BYTES) == Some(&[1, 1][..]));
            database[JOURNAL_VERSION_BYTES].copy_from_slice(&[2, 2]);
            std::fs::write(&self.history_path, &database).unwrap();
            *self.history_fault.refusal_database.lock().unwrap() = Some(database);
            let mut sidecar = self.history_path.as_os_str().to_os_string();
            sidecar.push("-wal");
            std::fs::write(PathBuf::from(sidecar), b"synthetic admission refusal").unwrap();
        }
        let tunnel: Box<dyn BusTunnel> = Box::new(SimTunnel(
            Arc::clone(&self.device),
            Arc::clone(&self.disconnects),
            Some((self.history_path.clone(), Arc::clone(&self.cleanup_fault))),
        ));
        Box::pin(async move { Ok(tunnel) })
    }

    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>
    {
        Box::pin(async { Ok(Vec::new()) })
    }
}

/// A simulated mask-`0701h` MDT device at `1.1.67`, as the CLI's K4 tests
/// set one up.
fn mdt(config: SimulatorConfig) -> Arc<SimulatedDevice> {
    let device = SimulatedDevice::with_config_at(
        "1.1.67".parse().unwrap(),
        SimulatorConfig {
            mask_version: 0x0701,
            ..config
        },
    );
    device.preset_property(0, PID_MANUFACTURER_ID, &[0x00, 0x83]);
    device.preset_property(0, PID_HARDWARE_TYPE, &[0, 0, 0, 0, 0x01, 0x27]);
    device.preset_memory(0x4000, &[0x05]);
    device.preset_memory(0x4001, &[0x11, 0x43]);
    for machine in [1, 2, 3] {
        device.preset_load_state(ObjectIndex::new(machine), LoadState::Loaded);
    }
    Arc::new(device)
}

fn fast() -> SessionTiming {
    SessionTiming {
        connection_timeout: Duration::from_millis(50),
        response_timeout: Duration::from_millis(50),
        answer_timeout: None,
        poll_interval: Duration::from_millis(1),
        max_transition: Duration::from_millis(40),
        programming_delay: Duration::from_millis(0),
        restart_basic_t1: Duration::from_millis(1),
        restart_responsive_again: Duration::from_millis(5),
        post_restart_disconnect_wait: Duration::from_millis(5),
        programming_mode_broadcast_timeout: Duration::from_millis(20),
    }
}

struct Harness {
    _dir: tempfile::TempDir,
    app: axum::Router,
    state: Arc<knx_server::AppState>,
    device: Arc<SimulatedDevice>,
    calls: Arc<AtomicUsize>,
    disconnects: Arc<AtomicUsize>,
    history_fault: Arc<HistoryFault>,
    cleanup_fault: Arc<CleanupFault>,
    start_receipts_at_connect: Arc<Mutex<Vec<Option<Value>>>>,
    refuse_connect: Arc<AtomicBool>,
}

/// An app with the product file installed and the saved K3 project open,
/// the gateway answering with a simulated MDT device.
async fn harness(config: SimulatorConfig) -> Harness {
    harness_with_device(mdt(config)).await
}

async fn harness_with_device(device: Arc<SimulatedDevice>) -> Harness {
    harness_timed(device, fast()).await
}

async fn harness_timed(device: Arc<SimulatedDevice>, timing: SessionTiming) -> Harness {
    let root = std::env::var_os("KNXBENCH_PRODUCT_CORPUS")
        .map(PathBuf::from)
        .unwrap_or_else(|| original_data().join("ProductDatabases"));
    let package = knx_testsupport::find_corpus_file(&root, PACKAGE)
        .unwrap_or_else(|| panic!("{PACKAGE} not under {}", root.display()));
    let project = std::env::var_os("KNXBENCH_K3_PROJECT")
        .map(PathBuf::from)
        .unwrap_or_else(|| original_data().join("DemoProjects").join(PROJECT));
    assert!(project.exists(), "{} not present", project.display());

    let dir = tempfile::tempdir().unwrap();
    // A copy: opening may migrate the file in place.
    std::fs::copy(&project, dir.path().join("k3.knxdb")).unwrap();
    let products = knx_productdb::open_and_migrate(&dir.path().join("p.sqlite")).unwrap();
    knx_productdb::install_package(&products, PACKAGE, &std::fs::read(package).unwrap()).unwrap();

    let calls = Arc::new(AtomicUsize::new(0));
    let disconnects = Arc::new(AtomicUsize::new(0));
    let history_fault = Arc::new(HistoryFault::default());
    let cleanup_fault = Arc::new(CleanupFault::default());
    let start_receipts_at_connect = Arc::new(Mutex::new(Vec::new()));
    let refuse_connect = Arc::new(AtomicBool::new(false));
    let state = Arc::new(knx_server::AppState {
        product_db: Some(
            knx_server::CatalogueOwner::adopt_opened(products, std::path::PathBuf::new()).unwrap(),
        ),
        data_dir: dir.path().to_path_buf(),
        connector: Box::new(SimConnector {
            device: Arc::clone(&device),
            calls: Arc::clone(&calls),
            disconnects: Arc::clone(&disconnects),
            history_fault: Arc::clone(&history_fault),
            cleanup_fault: Arc::clone(&cleanup_fault),
            history_path: dir.path().join("activity-history.sqlite"),
            start_receipts_at_connect: Arc::clone(&start_receipts_at_connect),
            refuse_connect: Arc::clone(&refuse_connect),
        }),
        device_download_timing: timing,
        ..knx_server::AppState::new(dir.path().to_path_buf())
    });
    let app = knx_server::app(Arc::clone(&state), None);
    let (status, body) = send(
        &app,
        post("/api/project/open", json!({ "path": "k3.knxdb" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    Harness {
        _dir: dir,
        app,
        state,
        device,
        calls,
        disconnects,
        history_fault,
        cleanup_fault,
        start_receipts_at_connect,
        refuse_connect,
    }
}

fn post(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

async fn send(app: &axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    (status, body)
}

async fn plan(h: &Harness) -> Value {
    let (status, body) = send(
        &h.app,
        post("/api/device-download/plan", json!({ "address": "1.1.67" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

async fn start(h: &Harness, plan_id: &Value, confirmation: &str) -> (StatusCode, Value) {
    send(
        &h.app,
        post(
            "/api/device-download/start",
            json!({ "planId": plan_id, "gateway": GATEWAY, "confirmation": confirmation }),
        ),
    )
    .await
}

/// Polls until the run ends, collecting every event exactly once.
async fn finish(h: &Harness) -> (Value, Vec<Value>) {
    let mut since = 0;
    let mut events = Vec::new();
    for _ in 0..2000 {
        let (status, body) = send(
            &h.app,
            get(&format!("/api/device-download/status?since={since}")),
        )
        .await;
        if status == StatusCode::CONFLICT {
            tokio::time::sleep(Duration::from_millis(5)).await;
            continue;
        }
        assert_eq!(status, StatusCode::OK, "{body}");
        events.extend(body["events"].as_array().unwrap().iter().cloned());
        since = body["nextSince"].as_u64().unwrap() as usize;
        if body["status"]["state"] != "running" {
            return (body["status"].clone(), events);
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the download did not end");
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_start_is_durable_before_tunnel_contact() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert!(status == StatusCode::OK, "simulated start refused");
    tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        slot.as_mut().unwrap().join().await;
    })
    .await
    .expect("simulated worker cleanup did not end");

    let receipts = h.start_receipts_at_connect.lock().unwrap();
    assert_eq!(receipts.len(), 1);
    let entry = receipts[0]
        .as_ref()
        .expect("durable download start missing before tunnel contact");
    assert!(entry["downloadEvidence"]["sessionId"] == shown["planId"]);
    assert!(entry["state"] == "running");
    assert!(entry["finishedAt"].is_null());
    assert!(entry["downloadEvidence"]["written"].is_null());
    assert!(entry["downloadEvidence"]["restart"].is_null());
    assert!(entry["downloadEvidence"]["cleanup"] == "pending");
    assert!(entry["writeEvidence"]["backupRecorded"] == false);
    assert!(entry["writeEvidence"]["sendPossible"] == false);
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_tunnel_that_never_opens_is_recorded_as_failed_with_nothing_written() {
    // AR18 review M6: the guard's drop used to record `unknown`, telling the
    // user a write might have happened when none could.
    let h = harness(SimulatorConfig::default()).await;
    h.refuse_connect.store(true, Ordering::SeqCst);
    let shown = plan(&h).await;
    let (status, body) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(h.calls.load(Ordering::SeqCst), 1);
    assert!(h.device.seen().is_empty(), "no frame may reach the device");
    let (status, history) = send(&h.app, get("/api/bus/history")).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let entry = &history["entries"][0];
    assert_eq!(entry["kind"], "deviceDownload", "{history}");
    assert_eq!(entry["state"], "failed", "{entry}");
    assert_eq!(entry["downloadEvidence"]["written"], "no", "{entry}");
    assert_eq!(entry["writeEvidence"]["sendPossible"], false, "{entry}");
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_terminal_receipt_survives_worker_completion() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert!(status == StatusCode::OK, "simulated start refused");
    let end = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().unwrap();
        worker.join().await;
        serde_json::to_value(worker.status()).unwrap()
    })
    .await
    .expect("simulated worker cleanup did not end");
    assert!(
        end["state"] == "finished",
        "simulated download did not finish"
    );
    assert!(end["written"] == "yes", "simulated download did not write");
    assert!(end["restart"] == "acknowledged");

    let contacts = h.calls.load(Ordering::SeqCst);
    let frames = h.device.seen().len();
    let (status, history) = send(&h.app, get("/api/bus/history")).await;
    assert!(
        status == StatusCode::OK,
        "history unavailable after cleanup"
    );
    assert!(history["format"] == 2);
    assert!(history["coverage"] == "partial");
    assert!(history["hasMore"] == false);
    let entries = history["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert!(
        entry["state"] == end["state"],
        "download terminal receipt missing after worker completion"
    );
    assert!(entry["kind"] == "deviceDownload");
    assert!(entry["interrupted"] == false);
    assert!(entry["downloadEvidence"]["sessionId"] == shown["planId"]);
    assert!(entry["downloadEvidence"]["written"] == end["written"]);
    assert!(entry["downloadEvidence"]["restart"] == end["restart"]);
    assert!(entry["downloadEvidence"]["cleanup"] == "returnedOk");
    assert!(entry["writeEvidence"]["backupRecorded"] == true);
    assert!(entry["writeEvidence"]["sendPossible"] == true);
    assert!(entry["finishedAt"].is_string());
    let keys = [
        "sequence",
        "serverIncarnation",
        "interrupted",
        "id",
        "kind",
        "address",
        "state",
        "startedAt",
        "finishedAt",
        "writeEvidence",
        "downloadEvidence",
    ];
    assert!(entry
        .as_object()
        .unwrap()
        .keys()
        .all(|key| keys.contains(&key.as_str())));
    assert!(entry["writeEvidence"].as_object().unwrap().len() == 2);
    // The run-scoped receipt is two more fields next to the check. Absence is
    // asserted by key before the exact count so a failure names no payload.
    let evidence = entry["downloadEvidence"].as_object().unwrap();
    assert!(
        evidence.contains_key("preparation"),
        "download preparation receipt absent"
    );
    assert!(
        evidence.contains_key("settlement"),
        "download settlement receipt absent"
    );
    // The read-only check after the written transfer is the fifth field.
    // This fixture presets no application identity, so it is whatever the
    // simulator answers; only its presence and its runtime claim are fixed.
    assert_eq!(evidence.len(), 7, "download evidence key count");
    let preparation = &entry["downloadEvidence"]["preparation"];
    assert!(preparation["format"] == 1, "preparation format");
    assert!(preparation["state"] == "available", "preparation state");
    assert!(preparation["scope"] == "complete", "preparation scope");
    let settlement = &entry["downloadEvidence"]["settlement"];
    assert!(settlement["format"] == 1, "settlement format");
    assert!(
        settlement["project"] == "sessionOnly" || settlement["project"] == "persisted",
        "settlement project state"
    );
    assert!(settlement["source"] == "unchanged", "settlement source");
    assert!(settlement["settledAt"].is_string(), "settlement time");
    assert!(entry["downloadEvidence"]["postDownloadCheck"]["runtime"] == "unknown");
    let (status, route) = send(&h.app, get("/api/device-download/status?since=0")).await;
    assert_eq!(status, StatusCode::OK, "{route}");
    assert_eq!(
        route["status"]["postDownloadCheck"], entry["downloadEvidence"]["postDownloadCheck"],
        "the route's status and the history carry the same check"
    );
    assert_eq!(h.calls.load(Ordering::SeqCst), contacts);
    assert_eq!(h.device.seen().len(), frames);
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_cleanup_error_preserves_witnessed_device_result() {
    assert_cleanup_failure_preserves_result(false, "returnedError").await;
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_cleanup_panic_preserves_witnessed_device_result() {
    assert_cleanup_failure_preserves_result(true, "unknown").await;
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_cleanup_recording_refusal_preserves_witnessed_result() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    h.cleanup_fault
        .history_refusal
        .store(true, Ordering::SeqCst);
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"]
            .as_str()
            .expect("cleanup-storage/phrase"),
    )
    .await;
    assert!(status == StatusCode::OK, "cleanup-storage/start");
    let (end, backup, running) = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().expect("cleanup-storage/worker");
        worker.join().await;
        (
            serde_json::to_value(worker.status()).expect("cleanup-storage/status-shape"),
            worker.backup_file(),
            worker.is_running(),
        )
    })
    .await
    .expect("cleanup-storage/timeout");
    assert!(
        end["state"] == "finished" && end["written"] == "yes" && end["restart"] == "acknowledged",
        "cleanup-storage/device-outcome"
    );
    assert!(
        !running && backup.is_some_and(|path| path.is_file()),
        "cleanup-storage/backup-reservation"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1 && h.disconnects.load(Ordering::SeqCst) == 1,
        "cleanup-storage/adapter-counts"
    );
    let before = h
        .cleanup_fault
        .terminal_before_disconnect
        .lock()
        .unwrap()
        .clone()
        .expect("cleanup-storage/terminal-before-cleanup");
    assert!(
        before["state"] == "finished"
            && before["downloadEvidence"]["written"] == "yes"
            && before["downloadEvidence"]["restart"] == "acknowledged"
            && before["downloadEvidence"]["cleanup"] == "pending"
            && before["finishedAt"].is_string(),
        "cleanup-storage/witnessed-terminal"
    );
    let frames = h.device.seen().len();
    let (status, activity) = send(&h.app, get("/api/bus/activity")).await;
    assert!(
        status == StatusCode::OK && activity["historyState"] == "unavailable",
        "cleanup-storage/unavailable-latch"
    );
    let (status, _) = send(&h.app, get("/api/bus/history")).await;
    assert!(
        status == StatusCode::SERVICE_UNAVAILABLE,
        "cleanup-storage/history-refusal"
    );
    let fresh = plan(&h).await;
    let (status, _) = start(
        &h,
        &fresh["planId"],
        fresh["confirmationPhrase"]
            .as_str()
            .expect("cleanup-storage/fresh-phrase"),
    )
    .await;
    assert!(
        status == StatusCode::SERVICE_UNAVAILABLE,
        "cleanup-storage/new-start-refusal"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1
            && h.disconnects.load(Ordering::SeqCst) == 1
            && h.device.seen().len() == frames,
        "cleanup-storage/no-extra-contact"
    );
    let refusal = h.cleanup_fault.refusal_database.lock().unwrap();
    assert!(
        std::fs::read(h._dir.path().join("activity-history.sqlite"))
            .expect("cleanup-storage/final-read")
            .as_slice()
            == refusal
                .as_ref()
                .expect("cleanup-storage/refusal-baseline")
                .as_slice(),
        "cleanup-storage/refused-input-preservation"
    );
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(
            !h._dir
                .path()
                .join(format!("activity-history.sqlite{suffix}"))
                .exists(),
            "cleanup-storage/no-sidecar-creation"
        );
    }
}

#[test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
fn download_runtime_shutdown_during_cleanup_preserves_witnessed_result() {
    // Synchronous test: fully drop the worker runtime before observing its guard.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("cleanup-shutdown/runtime");
    let (h, before, frames) = runtime.block_on(async {
        let h = harness(SimulatorConfig::default()).await;
        h.cleanup_fault.hold.store(true, Ordering::SeqCst);
        let shown = plan(&h).await;
        let (status, _) = start(
            &h,
            &shown["planId"],
            shown["confirmationPhrase"]
                .as_str()
                .expect("cleanup-shutdown/phrase"),
        )
        .await;
        assert!(status == StatusCode::OK, "cleanup-shutdown/start");
        tokio::time::timeout(Duration::from_secs(5), h.cleanup_fault.entered.notified())
            .await
            .expect("cleanup-shutdown/entered-timeout");
        {
            let slot = h.state.device_download.lock().await;
            let worker = slot.as_ref().expect("cleanup-shutdown/pending-worker");
            let status =
                serde_json::to_value(worker.status()).expect("cleanup-shutdown/pending-status");
            assert!(
                worker.is_running()
                    && status["state"] == "finished"
                    && status["written"] == "yes"
                    && status["restart"] == "acknowledged",
                "cleanup-shutdown/pending-reservation"
            );
            assert!(
                worker.backup_file().is_some_and(|path| path.is_file()),
                "cleanup-shutdown/pending-backup"
            );
        }
        let before = h
            .cleanup_fault
            .terminal_before_disconnect
            .lock()
            .unwrap()
            .clone()
            .expect("cleanup-shutdown/terminal-before-cleanup");
        assert!(
            before["state"] == "finished"
                && before["finishedAt"].is_string()
                && before["sequence"].is_u64()
                && before["serverIncarnation"].is_string()
                && before["downloadEvidence"]["written"] == "yes"
                && before["downloadEvidence"]["restart"] == "acknowledged"
                && before["downloadEvidence"]["cleanup"] == "pending",
            "cleanup-shutdown/witnessed-terminal"
        );
        let frames = h.device.seen().len();
        (h, before, frames)
    });
    drop(runtime);
    let observer = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("cleanup-shutdown/observer-runtime");
    observer.block_on(async {
        {
            let mut slot = h.state.device_download.lock().await;
            let worker = slot.as_mut().expect("cleanup-shutdown/worker");
            assert!(!worker.is_running(), "cleanup-shutdown/reservation-release");
            tokio::time::timeout(Duration::from_secs(5), worker.join())
                .await
                .expect("cleanup-shutdown/join-timeout");
            let status = serde_json::to_value(worker.status()).expect("cleanup-shutdown/status");
            assert!(
                status["state"] == "finished"
                    && status["written"] == "yes"
                    && status["restart"] == "acknowledged",
                "cleanup-shutdown/device-outcome"
            );
            assert!(
                worker.backup_file().is_some_and(|path| path.is_file()),
                "cleanup-shutdown/backup"
            );
        }
        let (status, history) = send(&h.app, get("/api/bus/history")).await;
        assert!(status == StatusCode::OK, "cleanup-shutdown/history-status");
        let entries = history["entries"]
            .as_array()
            .expect("cleanup-shutdown/history-shape");
        assert!(entries.len() == 1, "cleanup-shutdown/history-count");
        let after = &entries[0];
        assert!(
            after["state"] == before["state"]
                && after["finishedAt"] == before["finishedAt"]
                && after["id"] == before["id"]
                && after["sequence"] == before["sequence"]
                && after["serverIncarnation"] == before["serverIncarnation"]
                && after["downloadEvidence"]["written"] == before["downloadEvidence"]["written"]
                && after["downloadEvidence"]["restart"] == before["downloadEvidence"]["restart"],
            "cleanup-shutdown/outcome-preservation"
        );
        assert!(
            after["downloadEvidence"]["cleanup"] == "unknown",
            "cleanup-shutdown/cleanup-unknown"
        );
        assert!(
            after["writeEvidence"]["backupRecorded"] == true
                && after["writeEvidence"]["sendPossible"] == true
                && after["interrupted"] == false,
            "cleanup-shutdown/write-evidence"
        );
        assert!(
            h.calls.load(Ordering::SeqCst) == 1
                && h.disconnects.load(Ordering::SeqCst) == 1
                && h.device.seen().len() == frames,
            "cleanup-shutdown/no-extra-contact"
        );
    });
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_terminal_recording_refusal_preserves_witnessed_result() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    h.cleanup_fault
        .terminal_history_refusal
        .store(true, Ordering::SeqCst);
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"]
            .as_str()
            .expect("terminal-storage/phrase"),
    )
    .await;
    assert!(status == StatusCode::OK, "terminal-storage/start");
    let (end, backup, running) = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().expect("terminal-storage/worker");
        worker.join().await;
        (
            serde_json::to_value(worker.status()).expect("terminal-storage/status-shape"),
            worker.backup_file(),
            worker.is_running(),
        )
    })
    .await
    .expect("terminal-storage/timeout");
    assert!(
        !h.cleanup_fault
            .terminal_history_refusal
            .load(Ordering::SeqCst),
        "terminal-storage/fault-trigger"
    );
    assert!(
        end["state"] == "finished" && end["written"] == "yes" && end["restart"] == "acknowledged",
        "terminal-storage/device-outcome"
    );
    assert!(
        !running && backup.is_some_and(|path| path.is_file()),
        "terminal-storage/backup-reservation"
    );
    let before = h
        .cleanup_fault
        .terminal_refusal_row
        .lock()
        .unwrap()
        .clone()
        .expect("terminal-storage/intent-before-fault");
    assert!(
        before["state"] == "running"
            && before["finishedAt"].is_null()
            && before["downloadEvidence"]["written"].is_null()
            && before["downloadEvidence"]["restart"].is_null()
            && before["downloadEvidence"]["cleanup"] == "pending"
            && before["writeEvidence"]["backupRecorded"] == true
            && before["writeEvidence"]["sendPossible"] == true,
        "terminal-storage/persisted-intent"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1 && h.disconnects.load(Ordering::SeqCst) == 1,
        "terminal-storage/adapter-counts"
    );
    let frames = h.device.seen().len();
    assert!(
        h.device
            .seen()
            .iter()
            .filter(|frame| matches!(frame, Seen::Restart { .. }))
            .count()
            == 1,
        "terminal-storage/restart-witness"
    );
    let (status, activity) = send(&h.app, get("/api/bus/activity")).await;
    assert!(
        status == StatusCode::OK && activity["historyState"] == "unavailable",
        "terminal-storage/unavailable-latch"
    );
    let (status, _) = send(&h.app, get("/api/bus/history")).await;
    assert!(
        status == StatusCode::SERVICE_UNAVAILABLE,
        "terminal-storage/history-refusal"
    );
    let fresh = plan(&h).await;
    let (status, _) = start(
        &h,
        &fresh["planId"],
        fresh["confirmationPhrase"]
            .as_str()
            .expect("terminal-storage/fresh-phrase"),
    )
    .await;
    assert!(
        status == StatusCode::SERVICE_UNAVAILABLE,
        "terminal-storage/new-start-refusal"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1
            && h.disconnects.load(Ordering::SeqCst) == 1
            && h.device.seen().len() == frames,
        "terminal-storage/no-extra-contact"
    );
    let refusal = h.cleanup_fault.refusal_database.lock().unwrap();
    assert!(
        std::fs::read(h._dir.path().join("activity-history.sqlite"))
            .expect("terminal-storage/final-read")
            .as_slice()
            == refusal
                .as_ref()
                .expect("terminal-storage/refusal-baseline")
                .as_slice(),
        "terminal-storage/refused-input-preservation"
    );
    for suffix in ["-wal", "-shm", "-journal"] {
        assert!(
            !h._dir
                .path()
                .join(format!("activity-history.sqlite{suffix}"))
                .exists(),
            "terminal-storage/no-sidecar-creation"
        );
    }
}

#[test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
fn download_runtime_shutdown_during_write_preserves_uncertainty() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("midwrite-shutdown/runtime");
    let (h, before, frames) = runtime.block_on(async {
        let h = harness(SimulatorConfig::default()).await;
        h.cleanup_fault
            .hold_during_write
            .store(true, Ordering::SeqCst);
        let shown = plan(&h).await;
        let (status, _) = start(
            &h,
            &shown["planId"],
            shown["confirmationPhrase"]
                .as_str()
                .expect("midwrite-shutdown/phrase"),
        )
        .await;
        assert!(status == StatusCode::OK, "midwrite-shutdown/start");
        tokio::time::timeout(
            Duration::from_secs(5),
            h.cleanup_fault.write_entered.notified(),
        )
        .await
        .expect("midwrite-shutdown/entered-timeout");
        {
            let slot = h.state.device_download.lock().await;
            let worker = slot.as_ref().expect("midwrite-shutdown/pending-worker");
            let status =
                serde_json::to_value(worker.status()).expect("midwrite-shutdown/pending-status");
            assert!(
                worker.is_running() && status["state"] == "running",
                "midwrite-shutdown/pending-reservation"
            );
            assert!(
                worker.backup_file().is_some_and(|path| path.is_file()),
                "midwrite-shutdown/pending-backup"
            );
        }
        let before = h
            .cleanup_fault
            .before_write_drop
            .lock()
            .unwrap()
            .clone()
            .expect("midwrite-shutdown/intent-before-drop");
        assert!(
            before["state"] == "running"
                && before["finishedAt"].is_null()
                && before["sequence"].is_u64()
                && before["serverIncarnation"].is_string()
                && before["downloadEvidence"]["written"].is_null()
                && before["downloadEvidence"]["restart"].is_null()
                && before["downloadEvidence"]["cleanup"] == "pending"
                && before["writeEvidence"]["backupRecorded"] == true
                && before["writeEvidence"]["sendPossible"] == true,
            "midwrite-shutdown/persisted-intent"
        );
        assert!(
            h.device
                .seen()
                .iter()
                .any(|frame| matches!(frame, Seen::MemoryWrite { .. }))
                && !h
                    .device
                    .seen()
                    .iter()
                    .any(|frame| matches!(frame, Seen::Restart { .. })),
            "midwrite-shutdown/send-witness"
        );
        let frames = h.device.seen().len();
        (h, before, frames)
    });
    drop(runtime);
    let observer = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("midwrite-shutdown/observer-runtime");
    observer.block_on(async {
        {
            let mut slot = h.state.device_download.lock().await;
            let worker = slot.as_mut().expect("midwrite-shutdown/worker");
            assert!(
                !worker.is_running(),
                "midwrite-shutdown/reservation-release"
            );
            tokio::time::timeout(Duration::from_secs(5), worker.join())
                .await
                .expect("midwrite-shutdown/join-timeout");
            let status = serde_json::to_value(worker.status()).expect("midwrite-shutdown/status");
            assert!(
                status["state"] == "failed"
                    && status["written"] == "partially"
                    && status["restart"].is_null(),
                "midwrite-shutdown/live-partial"
            );
            assert!(
                worker.backup_file().is_some_and(|path| path.is_file()),
                "midwrite-shutdown/backup"
            );
        }
        let (status, history) = send(&h.app, get("/api/bus/history")).await;
        assert!(status == StatusCode::OK, "midwrite-shutdown/history-status");
        let entries = history["entries"]
            .as_array()
            .expect("midwrite-shutdown/history-shape");
        assert!(entries.len() == 1, "midwrite-shutdown/history-count");
        let after = &entries[0];
        assert!(
            after["state"] == "unknown"
                && after["finishedAt"].is_string()
                && after["id"] == before["id"]
                && after["sequence"] == before["sequence"]
                && after["serverIncarnation"] == before["serverIncarnation"],
            "midwrite-shutdown/unknown-identity"
        );
        assert!(
            after["downloadEvidence"]["written"].is_null()
                && after["downloadEvidence"]["restart"].is_null()
                && after["downloadEvidence"]["cleanup"] == "unknown",
            "midwrite-shutdown/nullable-uncertainty"
        );
        assert!(
            after["writeEvidence"]["backupRecorded"] == true
                && after["writeEvidence"]["sendPossible"] == true
                && after["interrupted"] == false,
            "midwrite-shutdown/write-evidence"
        );
        assert!(
            h.calls.load(Ordering::SeqCst) == 1
                && h.disconnects.load(Ordering::SeqCst) == 0
                && h.device.seen().len() == frames,
            "midwrite-shutdown/no-extra-contact"
        );
    });
}

async fn assert_cleanup_failure_preserves_result(panics: bool, expected_cleanup: &str) {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    h.cleanup_fault
        .return_error
        .store(!panics, Ordering::SeqCst);
    h.cleanup_fault.panic.store(panics, Ordering::SeqCst);
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"]
            .as_str()
            .expect("cleanup-fault/phrase"),
    )
    .await;
    assert!(status == StatusCode::OK, "cleanup-fault/start");
    let (end, backup, running) = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().expect("cleanup-fault/worker");
        worker.join().await;
        (
            serde_json::to_value(worker.status()).expect("cleanup-fault/status-shape"),
            worker.backup_file(),
            worker.is_running(),
        )
    })
    .await
    .expect("cleanup-fault/timeout");
    assert!(
        end["state"] == "finished" && end["written"] == "yes" && end["restart"] == "acknowledged",
        "cleanup-fault/device-outcome"
    );
    assert!(!running, "cleanup-fault/reservation");
    assert!(
        backup.is_some_and(|path| path.is_file()),
        "cleanup-fault/backup"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1,
        "cleanup-fault/connect-count"
    );
    assert!(
        h.disconnects.load(Ordering::SeqCst) == 1,
        "cleanup-fault/cleanup-count"
    );
    let before = h
        .cleanup_fault
        .terminal_before_disconnect
        .lock()
        .unwrap()
        .clone()
        .expect("cleanup-fault/terminal-before-cleanup");
    assert!(
        before["sequence"].is_u64() && before["serverIncarnation"].is_string(),
        "cleanup-fault/pre-cleanup-identity"
    );
    assert!(
        before["state"] == "finished"
            && before["downloadEvidence"]["written"] == "yes"
            && before["downloadEvidence"]["restart"] == "acknowledged"
            && before["downloadEvidence"]["cleanup"] == "pending"
            && before["finishedAt"].is_string(),
        "cleanup-fault/pre-cleanup-result"
    );
    let frames = h.device.seen().len();
    let (status, history) = send(&h.app, get("/api/bus/history")).await;
    assert!(status == StatusCode::OK, "cleanup-fault/history-status");
    let entries = history["entries"]
        .as_array()
        .expect("cleanup-fault/history-shape");
    assert!(entries.len() == 1, "cleanup-fault/history-count");
    let after = &entries[0];
    assert!(
        after["state"] == before["state"]
            && after["finishedAt"] == before["finishedAt"]
            && after["id"] == before["id"]
            && after["sequence"] == before["sequence"]
            && after["serverIncarnation"] == before["serverIncarnation"]
            && after["downloadEvidence"]["written"] == before["downloadEvidence"]["written"]
            && after["downloadEvidence"]["restart"] == before["downloadEvidence"]["restart"],
        "cleanup-fault/history-outcome-preservation"
    );
    assert!(
        after["downloadEvidence"]["cleanup"] == expected_cleanup,
        "cleanup-fault/history-cleanup"
    );
    assert!(
        after["writeEvidence"]["backupRecorded"] == true
            && after["writeEvidence"]["sendPossible"] == true,
        "cleanup-fault/history-write-evidence"
    );
    assert!(
        after["interrupted"] == false,
        "cleanup-fault/history-incarnation"
    );
    // The run-scoped receipts were recorded before the cleanup and survive it.
    assert!(
        before["downloadEvidence"]["preparation"].is_object()
            && before["downloadEvidence"]["settlement"].is_object()
            && after["downloadEvidence"]["preparation"]
                == before["downloadEvidence"]["preparation"]
            && after["downloadEvidence"]["settlement"] == before["downloadEvidence"]["settlement"],
        "cleanup-fault/receipts-preserved"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1 && h.device.seen().len() == frames,
        "cleanup-fault/history-extra-contact"
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_history_refusal_after_start_prevents_device_mutation() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    h.history_fault.enabled.store(true, Ordering::SeqCst);
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert!(status == StatusCode::OK, "simulated start refused");
    let (end, retained_backup) = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().unwrap();
        worker.join().await;
        (
            serde_json::to_value(worker.status()).unwrap(),
            worker.backup_file(),
        )
    })
    .await
    .expect("simulated worker cleanup did not end");
    assert!(
        end["state"] == "failed",
        "history refusal did not stop worker"
    );
    assert!(end["written"] != "yes");
    assert!(
        retained_backup.is_some_and(|path| path.is_file()),
        "backup not retained before intent refusal"
    );
    let seen = h.device.seen();
    assert!(seen
        .iter()
        .any(|frame| matches!(frame, Seen::PropertyRead { .. })));
    assert!(
        !seen.iter().any(|frame| matches!(
            frame,
            Seen::PropertyWrite { .. } | Seen::MemoryWrite { .. } | Seen::Restart { .. }
        )),
        "history refusal allowed a device mutation"
    );
    assert_eq!(h.calls.load(Ordering::SeqCst), 1);
    assert_eq!(h.disconnects.load(Ordering::SeqCst), 1);
    {
        let snapshot = h.history_fault.refusal_database.lock().unwrap();
        assert!(
            std::fs::read(h._dir.path().join("activity-history.sqlite"))
                .unwrap()
                .as_slice()
                == snapshot.as_ref().unwrap().as_slice()
        );
    }
    assert!(
        std::fs::read(h._dir.path().join("activity-history.sqlite-wal")).unwrap()
            == b"synthetic admission refusal"
    );
    assert!(!h._dir.path().join("activity-history.sqlite-shm").exists());
    let frames = h.device.seen().len();
    let (status, activity) = send(&h.app, get("/api/bus/activity")).await;
    assert!(status == StatusCode::OK);
    assert!(activity["historyState"] == "unavailable");
    let (status, _) = send(&h.app, get("/api/bus/history")).await;
    assert!(status == StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(h.device.seen().len(), frames);

    let fresh = plan(&h).await;
    let (status, _) = start(
        &h,
        &fresh["planId"],
        fresh["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert!(status == StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(h.calls.load(Ordering::SeqCst), 1);
    assert_eq!(h.device.seen().len(), frames);
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn download_backup_save_failure_prevents_device_mutation() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    // Black-box path of the route's private BACKUP_DIR; no permission assumptions.
    let blocker = h.state.data_dir.join("device-backups");
    assert!(!blocker.exists(), "backup-fault/blocker-precondition");
    std::fs::write(&blocker, b"synthetic backup directory blocker")
        .expect("backup-fault/blocker-creation");
    let (status, _) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert!(status == StatusCode::OK, "backup-fault/start-refused");
    let (end, retained_backup) = tokio::time::timeout(Duration::from_secs(5), async {
        let mut slot = h.state.device_download.lock().await;
        let worker = slot.as_mut().expect("backup-fault/worker-missing");
        worker.join().await;
        (
            serde_json::to_value(worker.status()).expect("backup-fault/outcome-serialization"),
            worker.backup_file(),
        )
    })
    .await
    .expect("backup-fault/cleanup-timeout");
    assert!(
        end["state"] == "failed",
        "backup save failure did not stop worker"
    );
    assert!(end["written"] == "no", "backup-fault/worker-written");
    assert!(
        retained_backup.is_none(),
        "failed backup was claimed retained"
    );
    let seen = h.device.seen();
    assert!(
        seen.iter()
            .any(|frame| matches!(frame, Seen::PropertyRead { .. })),
        "backup-fault/read-witness"
    );
    assert!(
        !seen.iter().any(|frame| matches!(
            frame,
            Seen::PropertyWrite { .. } | Seen::MemoryWrite { .. } | Seen::Restart { .. }
        )),
        "backup save failure allowed a device mutation"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1,
        "backup-fault/connect-count"
    );
    assert!(
        h.disconnects.load(Ordering::SeqCst) == 1,
        "backup-fault/cleanup-count"
    );
    assert!(
        std::fs::read(&blocker).expect("backup-fault/blocker-read")
            == b"synthetic backup directory blocker",
        "backup-fault/blocker-preservation"
    );
    let frames = h.device.seen().len();
    let (status, activity) = send(&h.app, get("/api/bus/activity")).await;
    assert!(
        status == StatusCode::OK && activity["historyState"] == "configured",
        "backup-fault/history-availability"
    );
    let (status, history) = send(&h.app, get("/api/bus/history")).await;
    assert!(status == StatusCode::OK, "backup-fault/history-status");
    let entries = history["entries"]
        .as_array()
        .expect("backup-fault/history-shape");
    assert!(entries.len() == 1, "backup-fault/history-row-count");
    let entry = &entries[0];
    assert!(
        entry["kind"] == "deviceDownload" && entry["state"] == "failed",
        "backup-fault/history-outcome"
    );
    assert!(
        entry["downloadEvidence"]["written"] == "no",
        "backup-fault/history-written"
    );
    assert!(
        entry["downloadEvidence"]["cleanup"] == "returnedOk",
        "backup-fault/history-cleanup"
    );
    assert!(
        entry["writeEvidence"]["backupRecorded"] == false,
        "backup-fault/history-backup"
    );
    assert!(
        entry["writeEvidence"]["sendPossible"] == false,
        "backup-fault/history-intent"
    );
    assert!(
        entry["finishedAt"].is_string(),
        "backup-fault/history-finished"
    );
    assert!(
        h.calls.load(Ordering::SeqCst) == 1,
        "backup-fault/connect-count"
    );
    assert!(
        h.device.seen().len() == frames,
        "backup-fault/history-extra-contact"
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn the_ui_route_writes_the_saved_project_and_shows_every_block() {
    let h = harness(SimulatorConfig::default()).await;
    let plan = plan(&h).await;
    assert_eq!(plan["address"], "1.1.67");
    assert_eq!(plan["dataOctets"], 1416);
    assert_eq!(plan["steps"].as_array().unwrap().len(), 25);
    assert_eq!(plan["confirmationPhrase"], "I confirm download to 1.1.67");
    assert_eq!(h.calls.load(Ordering::SeqCst), 0, "a plan opens no tunnel");
    assert!(!h.device.memory_was_written());

    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, events) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["written"], "yes");
    assert_eq!(end["restart"], "acknowledged");
    let (status, activity) = send(&h.app, get("/api/bus/activity")).await;
    assert_eq!(status, StatusCode::OK, "{activity}");
    let session = &activity["sessions"][0];
    assert_eq!(session["kind"], "deviceDownload");
    assert_eq!(session["id"], plan["planId"]);
    assert_eq!(session["address"], "1.1.67");
    assert_eq!(session["state"], "finished");
    assert_eq!(session["completedSteps"], 25);
    assert_eq!(session["totalSteps"], 25);
    assert_eq!(session["writtenOctets"], 1416);
    assert_eq!(session["totalOctets"], 1416);
    assert!(session.get("octets").is_none(), "no raw memory in activity");

    let started: Vec<u64> = events
        .iter()
        .filter(|e| e["kind"] == "stepStarted")
        .map(|e| e["number"].as_u64().unwrap())
        .collect();
    assert_eq!(
        started,
        (1..=25).collect::<Vec<_>>(),
        "every step, once, in order"
    );
    let blocks: Vec<&Value> = events
        .iter()
        .filter(|e| e["kind"] == "dataWritten")
        .collect();
    assert!(!blocks.is_empty());
    let shown: usize = blocks
        .iter()
        .map(|b| b["octets"].as_array().unwrap().len())
        .sum();
    assert_eq!(shown, 1416, "every written octet is shown once");
    assert_eq!(blocks.last().unwrap()["written"], 1416);
    assert_eq!(blocks.last().unwrap()["of"], 1416);
    assert!(
        blocks.iter().any(|b| b["address"] == 0x4003),
        "the block after the address is shown"
    );
    // Each block is shown with the octets that are now in the device.
    for block in &blocks {
        let address = block["address"].as_u64().unwrap() as u32;
        let octets: Vec<Option<u8>> = block["octets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| Some(o.as_u64().unwrap() as u8))
            .collect();
        assert_eq!(
            h.device.memory(address, octets.len()),
            octets,
            "block {address:04X}h"
        );
    }
    assert_eq!(
        h.device.memory(0x4001, 2),
        vec![Some(0x11), Some(0x43)],
        "address kept"
    );
    assert_eq!(h.calls.load(Ordering::SeqCst), 1);

    // A plan is written once; the same id is refused afterwards.
    let (status, _) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(h.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn unavailable_history_refuses_download_before_connect() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    std::fs::create_dir(h._dir.path().join("activity-history.sqlite")).unwrap();
    let (status, _) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(h.calls.load(Ordering::SeqCst), 0);
    assert!(h.device.seen().is_empty());
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn an_unanswered_restart_is_written_but_unconfirmed() {
    let h = harness(SimulatorConfig {
        restart_unanswered: true,
        ..SimulatorConfig::default()
    })
    .await;
    let plan = plan(&h).await;
    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["written"], "yes");
    assert_eq!(end["restart"], "unconfirmed");
    assert!(
        end["restartNote"].as_str().is_some_and(|n| !n.is_empty()),
        "{end}"
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_connection_lost_mid_download_says_partially_and_where() {
    // Frame 400 lies in the segment writes; frame 12 would now fall in the
    // backup's reads, which stop the run with nothing written.
    let h = harness(SimulatorConfig {
        drop_connection_after: Some(400),
        ..SimulatorConfig::default()
    })
    .await;
    let plan = plan(&h).await;
    let (status, _) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "failed", "{end}");
    assert_eq!(end["written"], "partially");
    assert!(end["stoppedInStep"].as_u64().is_some(), "{end}");
    assert!(end["error"].as_str().is_some_and(|e| !e.is_empty()));
    let (_, status) = send(&h.app, get("/api/device-download/status")).await;
    assert!(
        status["backupFile"].is_string(),
        "the way back is kept: {status}"
    );

    let early = harness(SimulatorConfig {
        drop_connection_after: Some(12),
        ..SimulatorConfig::default()
    })
    .await;
    let plan = self::plan(&early).await;
    let (status, _) = start(&early, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, _) = finish(&early).await;
    assert_eq!(end["written"], "no", "{end}");
    assert!(
        end["error"]
            .as_str()
            .unwrap()
            .contains("nothing was written"),
        "{end}"
    );
    assert!(!early.device.memory_was_written());
}

/// A device locked above its free level. Without a key in the project the
/// route stops with a hint and sends no key; with the project's
/// `Installation/@BCUKey` the same route unlocks it through MP §3.5.2 and
/// the key appears in no response.
#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_locked_device_takes_the_projects_key_and_no_response_shows_it() {
    let locked = SimulatorConfig {
        free_access_level: 3,
        key: Some(0x0BAD_CAFE),
        key_level: 1,
        write_requires_level: 2,
        ..SimulatorConfig::default()
    };

    let h = harness(locked.clone()).await;
    let plan_body = plan(&h).await;
    assert_eq!(
        plan_body["accessKey"], "none (the device's free access level)",
        "{plan_body}"
    );
    let (status, _) = start(&h, &plan_body["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, events) = finish(&h).await;
    assert_eq!(end["state"], "failed", "{end}");
    assert!(
        end["hint"]
            .as_str()
            .is_some_and(|hint| hint.contains("never guess")),
        "{end}"
    );
    assert!(events
        .iter()
        .any(|e| e["kind"] == "authorised" && e["level"].is_null()));
    assert_eq!(h.device.authorize_requests(), 0, "nothing was guessed");

    let h = harness(locked).await;
    h.state
        .opaque
        .lock()
        .unwrap()
        .push(knx_store::StoredOpaqueEntry {
            source_path: "P-0001/0.xml".into(),
            xpath: "/KNX/Project/Installations/Installation".into(),
            kind: "RetainedAttribute".into(),
            name: "BCUKey".into(),
            bytes: b"195939070".to_vec(),
            sha256: String::new(),
        });
    let plan_body = plan(&h).await;
    assert_eq!(
        plan_body["accessKey"],
        "from the project (Installation/@BCUKey)"
    );
    let (status, _) = start(&h, &plan_body["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, events) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(h.device.authorize_requests(), 2, "free key, then the key");
    assert!(events
        .iter()
        .any(|e| e["kind"] == "authorised" && e["level"] == 1));
    let everything = format!("{plan_body}{end}{}", Value::Array(events));
    for shown in ["195939070", "0BADCAFE", "0badcafe"] {
        assert!(!everything.contains(shown), "the key leaked");
    }
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn another_device_type_stops_before_the_first_write() {
    // Answers at 1.1.67, but with mask 0705h and no MDT identity.
    let h = harness_with_device(Arc::new(SimulatedDevice::with_config_at(
        "1.1.67".parse().unwrap(),
        SimulatorConfig {
            mask_version: 0x0705,
            ..SimulatorConfig::default()
        },
    )))
    .await;
    let plan = plan(&h).await;
    let (status, _) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "failed", "{end}");
    assert_eq!(end["written"], "no");
    assert!(!h.device.memory_was_written());
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn refusals_happen_before_any_tunnel_opens() {
    let h = harness(SimulatorConfig::default()).await;
    let plan = plan(&h).await;

    // The phrase for another device.
    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.68").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    // No phrase at all.
    let (status, _) = start(&h, &plan["planId"], "").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A plan id that was never shown.
    let (status, _) = start(&h, &json!(9999), "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT);
    // A newer plan replaces the shown one.
    let newer = self::plan(&h).await;
    let (status, _) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT);

    // The project changes after the plan was shown: the linked object
    // gets a second, listening group address through the link route. The
    // configuration stays valid, and the plan it gives is a different one.
    let linked = {
        let project = h.state.project.lock().unwrap();
        let project = project.as_ref().unwrap();
        let object = project
            .devices
            .com_objects()
            .find(|o| !o.links.is_empty())
            .expect("the saved project links one object");
        object.id.0
    };
    let (status, tree) = send(
        &h.app,
        post(
            "/api/group-addresses",
            json!({ "name": "K5 edited after the plan", "address": "2/0/54" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{tree}");
    let ga = {
        let project = h.state.project.lock().unwrap();
        project.as_ref().unwrap().installations[0]
            .group_addresses
            .iter()
            .find(|g| g.name == "K5 edited after the plan")
            .expect("created")
            .id
            .0
    };
    let (status, body) = send(
        &h.app,
        post(
            "/api/group-links",
            json!({ "comObjectId": linked, "gaId": ga, "direction": "Receive" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = start(&h, &newer["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.to_string().contains("changed"), "{body}");

    // An excluded address cannot even be planned.
    let (status, _) = send(
        &h.app,
        post("/api/device-download/plan", json!({ "address": "1.1.220" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    assert_eq!(h.calls.load(Ordering::SeqCst), 0, "no tunnel was asked for");
    assert!(!h.device.memory_was_written());
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn the_gateway_serves_one_tunnel_in_both_directions() {
    // A monitor is running: no download starts, and no tunnel is asked for.
    let h = harness(SimulatorConfig::default()).await;
    let (status, body) = send(
        &h.app,
        post("/api/bus/monitor/start", json!({ "gateway": GATEWAY })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let shown = self::plan(&h).await;
    let (status, body) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.to_string().contains("monitor"), "{body}");
    // Issue #10: the holder is named, with the monitor's gateway.
    assert_eq!(body["kind"], "gatewayBusy", "{body}");
    assert_eq!(body["holder"]["kind"], "busMonitor", "{body}");
    assert_eq!(body["holder"]["gateway"], GATEWAY, "{body}");
    assert_eq!(
        h.calls.load(Ordering::SeqCst),
        1,
        "only the monitor's tunnel"
    );
    assert!(!h.device.memory_was_written());

    // A download is running (a silent device, a two-second connect
    // time-out): neither a monitor nor a scan starts.
    let silent = Arc::new(SimulatedDevice::with_config_at(
        "1.1.67".parse().unwrap(),
        SimulatorConfig {
            silent: true,
            ..SimulatorConfig::default()
        },
    ));
    let h = harness_timed(
        silent,
        SessionTiming {
            connection_timeout: Duration::from_secs(2),
            ..fast()
        },
    )
    .await;
    let shown = self::plan(&h).await;
    let (status, body) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = send(
        &h.app,
        post("/api/bus/monitor/start", json!({ "gateway": GATEWAY })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.to_string().contains("download"), "{body}");
    assert_eq!(
        body["holder"],
        json!({ "kind": "deviceDownload", "address": "1.1.67", "state": "running" }),
        "{body}"
    );
    let (status, body) = send(
        &h.app,
        post(
            "/api/bus/scan/start",
            json!({
                "gateway": GATEWAY,
                "area": 1,
                "line": 1,
                "firstDevice": 1,
                "lastDevice": 2,
                "responseTimeoutMs": 100,
                "interProbePauseMs": 0
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["holder"]["kind"], "deviceDownload", "{body}");
    assert_eq!(
        h.calls.load(Ordering::SeqCst),
        1,
        "only the download's tunnel"
    );
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "failed", "{end}");
    assert_eq!(end["written"], "no");
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_waiting_simulated_address_programming_holds_off_the_download() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = self::plan(&h).await;
    // The public start route is intentionally fail-closed without a verified
    // backup. Inject a simulator session directly to keep the cross-session
    // exclusion test without creating a public write bypass.
    let address: IndividualAddress = "1.1.30".parse().unwrap();
    let authorisation = AddressProgrammingAuthorisation::for_hardware(
        address,
        "I confirm individual-address programming to 1.1.30",
    )
    .unwrap();
    let id = h
        .state
        .next_address_programming_id
        .fetch_add(1, Ordering::SeqCst);
    *h.state.address_programming.lock().await = Some(knx_server::AddressProgrammingSession::start(
        id,
        Box::new(SimTunnel(
            Arc::clone(&h.device),
            Arc::clone(&h.disconnects),
            None,
        )),
        address,
        authorisation,
        fast(),
        ButtonWait {
            give_up_after: Duration::from_secs(30),
            pause_between_rounds: Duration::from_millis(10),
        },
        Box::new(|_| {}),
    ));
    let (status, body) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(body.to_string().contains("programming"), "{body}");
    assert_eq!(h.calls.load(Ordering::SeqCst), 0, "no public tunnel opened");
    assert!(!h.device.memory_was_written());
    let (status, _) = send(
        &h.app,
        post("/api/device-address/stop", json!({ "programmingId": id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

/// K15 over HTTP: a partial plan is shown as one, the start runs exactly
/// the shown partial steps, and the application is never unloaded.
#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_partial_download_runs_the_partial_plan_that_was_shown() {
    let h = harness(SimulatorConfig::default()).await;
    h.device
        .preset_property(3, PID_PROGRAM_VERSION, &[0x00, 0x83, 0x00, 0x27, 0x15]);
    let (status, plan) = send(
        &h.app,
        post(
            "/api/device-download/plan",
            json!({
                "address": "1.1.67",
                "partial": { "parameters": true, "groupAddresses": false }
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["partial"], true);
    assert_eq!(plan["dataOctets"], 394);
    let steps: Vec<String> = plan["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| step.as_str().unwrap().to_string())
        .collect();
    assert_eq!(steps.len(), 11, "{steps:?}");
    assert!(
        steps.iter().all(|step| !step.contains("unload")),
        "{steps:?}"
    );
    assert!(
        steps.contains(&"compare property 3/13 with 00 83 00 27 15".to_string()),
        "{steps:?}"
    );

    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, events) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["written"], "yes");
    let started = events.iter().filter(|e| e["kind"] == "stepStarted").count();
    assert_eq!(started, 11, "the shown steps, no more");
    for machine in [1, 2, 3] {
        assert_eq!(
            h.device.load_state(ObjectIndex::new(machine)),
            LoadState::Loaded
        );
    }
}

/// Without a `partial` field the plan stays the complete one: the field is
/// an addition, not a change of the existing request.
#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_plan_without_partial_is_still_the_complete_download() {
    let h = harness(SimulatorConfig::default()).await;
    let plan = plan(&h).await;
    assert_eq!(plan["partial"], false);
    assert_eq!(plan["dataOctets"], 1416);
    assert_eq!(plan["notWritten"], json!([]));
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_partial_plan_with_nothing_selected_is_refused() {
    let h = harness(SimulatorConfig::default()).await;
    let (status, body) = send(
        &h.app,
        post(
            "/api/device-download/plan",
            json!({
                "address": "1.1.67",
                "partial": { "parameters": false, "groupAddresses": false }
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(h.calls.load(Ordering::SeqCst), 0);
}

/// The plan says how far the download is supported, and the run keeps a
/// backup of what it overwrites before the first write.
#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_verified_download_says_so_and_keeps_a_backup_first() {
    let h = harness(SimulatorConfig::default()).await;
    // What the device answers for its application before the first write
    // is what the durable backup must record, not what the plan names.
    h.device
        .preset_property(3, PID_PROGRAM_VERSION, &[0x00, 0x83, 0x00, 0x27, 0x15]);
    // The durable file records the Device Object serial the device reports, privately.
    h.device.preset_property(
        0,
        knx_core::commissioning::properties::PID_SERIAL_NUMBER,
        &[0x00, 0x83, 0x12, 0x34, 0x56, 0x78],
    );
    let old: Vec<Option<u8>> = h.device.memory(0x4400, 394);
    let plan = plan(&h).await;
    assert_eq!(plan["support"]["level"], "verified", "{plan}");
    assert!(
        plan["support"]["evidence"]
            .as_str()
            .unwrap()
            .contains("RESEARCH.md"),
        "{plan}"
    );
    assert_eq!(plan["untestedAcknowledgement"], Value::Null);
    // Its base image holds defaults high octet first, as written (ADR-0120).
    assert_eq!(plan["warnings"], json!([]), "{plan}");

    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, events) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    let backup = events
        .iter()
        .position(|e| e["kind"] == "backupTaken")
        .expect("the backup is an event");
    let first_write = events
        .iter()
        .position(|e| e["kind"] == "stepStarted" && e["step"].as_str().unwrap().contains("unload"))
        .expect("an unload");
    assert!(backup < first_write, "{events:?}");
    assert_eq!(events[backup]["octets"], 1416);

    // The tester's report (ADR-0121): the program, scope, outcome and values,
    // never the address or the device.
    let (code, body) = send(&h.app, get("/api/device-download/report")).await;
    assert_eq!(code, StatusCode::OK, "{body}");
    let report = &body["report"];
    assert_eq!(report["kind"], "knxbench-download-report");
    assert_eq!(report["program"]["id"], plan["programId"]);
    assert_eq!(report["program"]["mask"], "0701");
    assert_eq!(report["scope"], "complete");
    assert_eq!(report["support"], "verified");
    assert_eq!(report["outcome"]["completed"], true);
    assert_eq!(report["outcome"]["written"], "yes");
    assert_eq!(report["plan"]["dataOctets"], plan["dataOctets"]);
    assert_eq!(
        report["parameterValues"].as_object().unwrap().len(),
        plan["parameterValues"].as_u64().unwrap() as usize
    );
    assert!(report["program"]["sourceSha256"].as_str().unwrap().len() == 64);
    // The read-only check: on the route's status, announced after every
    // transfer step, and in the report, one and the same record.
    let check = &end["postDownloadCheck"];
    assert_eq!(check["runtime"], "unknown", "{end}");
    assert_ne!(check["observation"]["status"], "notChecked", "{end}");
    assert_eq!(
        events.last().unwrap()["kind"],
        "postDownloadCheckStarted",
        "{events:?}"
    );
    assert_eq!(&report["postDownloadCheck"], check);
    let text = body.to_string();
    assert!(!text.contains("1.1.67"), "no address anywhere: {text}");
    assert!(
        !text.contains(plan["deviceName"].as_str().unwrap()),
        "no device name"
    );
    assert!(body["issueUrl"].as_str().unwrap().starts_with(
        "https://github.com/KNXBench-Labs/KNXBench/issues/new?template=download-report.yml"
    ));
    assert!(body["mailto"]
        .as_str()
        .unwrap()
        .starts_with("mailto:issue@knxbench.com?"));

    let (_, status) = send(&h.app, get("/api/device-download/status")).await;
    let file = status["backupFile"]
        .as_str()
        .expect("a backup file")
        .to_owned();
    assert!(file.starts_with("device-backups/1.1.67_"), "{file}");
    let stored = knx_app::device_backup::read_backup(&h.state.data_dir.join(&file)).unwrap();
    assert_eq!(stored.application, plan["programId"].as_str().unwrap());
    assert_eq!(
        stored.backup.prior_application,
        knx_core::commissioning::device_backup::PriorApplication::Recorded([
            0x00, 0x83, 0x00, 0x27, 0x15
        ]),
        "the durable file holds the pre-write observation"
    );
    assert_eq!(
        stored.backup.exemplar_serial,
        knx_core::commissioning::device_backup::ExemplarEvidence::Recorded(
            knx_core::commissioning::memory_download::ExemplarSerial::new([
                0x00, 0x83, 0x12, 0x34, 0x56, 0x78
            ])
        ),
        "the durable file holds the pre-write serial"
    );
    let on_disk = std::fs::read_to_string(h.state.data_dir.join(&file)).unwrap();
    assert!(
        on_disk.contains("\"exemplar_serial\": \"008312345678\""),
        "{on_disk}"
    );
    for shared in [status.to_string(), plan.to_string()] {
        assert!(
            !shared.contains("008312345678"),
            "the serial reached an HTTP body"
        );
    }
    let region = stored
        .backup
        .regions
        .iter()
        .find(|r| r.address == 0x4400)
        .expect("the parameter segment");
    let expected: Vec<u8> = old.into_iter().map(|o| o.unwrap_or(0)).collect();
    assert_eq!(region.octets, expected, "what the device held before");
}

/// Use another installed, plannable program without shipped evidence. The
/// original fixture's complete and all partial scopes are now verified.
/// `start` still refuses an untested program before any tunnel opens unless
/// the acknowledgement names this target exactly.
#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn an_untested_download_needs_its_acknowledgement_before_any_tunnel() {
    let h = harness(SimulatorConfig::default()).await;
    let mut project = knx_core::Project::new(knx_core::Language("en".into()));
    let mut device = h
        .state
        .project
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .devices
        .iter()
        .find(|device| device.address == Some("1.1.67".parse().unwrap()))
        .unwrap()
        .clone();
    device.id = project.ids.next_device_id().unwrap();
    device.com_objects.clear();
    h.state
        .product_db
        .as_ref()
        .unwrap()
        .with_read(|products| {
            let evidence = knx_app::download_support::shipped_evidence().unwrap();
            let mut statement = products
                .prepare("SELECT id, application_program_ref FROM hardware2program ORDER BY id")
                .unwrap();
            let candidates = statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            let parts = knx_core::commissioning::partial_memory_download::PartialDownloadParts {
                parameters: false,
                group_addresses: true,
            };
            let found = candidates.into_iter().any(|(program_ref, program_id)| {
                if evidence.contains_key(&program_id) {
                    return false;
                }
                device.program_ref = program_ref;
                project.devices.insert(device.clone());
                knx_app::device_download::prepare_device_download(
                    products,
                    &project,
                    device.address.unwrap(),
                )
                .ok()
                .and_then(|prepared| prepared.into_partial(parts).ok())
                .is_some()
            });
            assert!(
                found,
                "fixture must include an unverified plannable program"
            );
            Ok::<(), std::convert::Infallible>(())
        })
        .unwrap()
        .unwrap();
    *h.state.project.lock().unwrap() = Some(project);
    let (status, plan) = send(
        &h.app,
        post(
            "/api/device-download/plan",
            json!({
                "address": "1.1.67",
                "partial": { "parameters": false, "groupAddresses": true }
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert_eq!(plan["support"]["level"], "untested", "{plan}");
    assert_eq!(
        plan["untestedAcknowledgement"],
        "I accept an untested download to 1.1.67"
    );
    for accept in [
        Value::Null,
        json!("yes"),
        json!("I accept an untested download to 1.1.68"),
    ] {
        let (status, body) = send(
            &h.app,
            post(
                "/api/device-download/start",
                json!({
                    "planId": plan["planId"],
                    "gateway": GATEWAY,
                    "confirmation": "I confirm download to 1.1.67",
                    "acceptUntested": accept,
                }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body.to_string().contains("untested"), "{body}");
    }
    assert_eq!(h.calls.load(Ordering::SeqCst), 0, "no tunnel opened");
    assert!(!h.device.memory_was_written());

    let (status, body) = send(
        &h.app,
        post(
            "/api/device-download/start",
            json!({
                "planId": plan["planId"],
                "gateway": GATEWAY,
                "confirmation": "I confirm download to 1.1.67",
                "acceptUntested": "I accept an untested download to 1.1.67",
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        h.calls.load(Ordering::SeqCst),
        1,
        "exact acknowledgement opens one simulated tunnel"
    );
    // This is an acknowledgement-gate test, not hardware evidence for the
    // selected sibling program. Identity/load checks can still refuse it.
    let _ = finish(&h).await;
}

// --- P3 (ADR-0129): the programming belief follows the run ---------------

/// Sets every part of the project device at 1.1.67 programmed or pending.
fn set_belief(h: &Harness, programmed: bool) {
    let mut project = h.state.project.lock().unwrap();
    let project = project.as_mut().unwrap();
    let address: IndividualAddress = "1.1.67".parse().unwrap();
    let id = project
        .devices
        .iter()
        .find(|d| d.address == Some(address))
        .unwrap()
        .id;
    let state = &mut project.devices.get_mut(id).unwrap().commissioning;
    state.individual_address_loaded = programmed;
    state.application_program_loaded = programmed;
    state.parameters_loaded = programmed;
    state.communication_part_loaded = programmed;
}

/// The device node of 1.1.67 in a fresh `GET /api/project`.
async fn node_at_67(h: &Harness) -> Value {
    let (status, tree) = send(&h.app, get("/api/project")).await;
    assert_eq!(status, StatusCode::OK, "{tree}");
    fn find(value: &Value) -> Option<Value> {
        match value {
            Value::Object(map) => {
                if map.get("address") == Some(&json!("1.1.67"))
                    && map.contains_key("pending_programming")
                {
                    return Some(value.clone());
                }
                map.values().find_map(find)
            }
            Value::Array(items) => items.iter().find_map(find),
            _ => None,
        }
    }
    find(&tree).expect("1.1.67 is in the tree")
}

fn pending(address: bool, application: bool, parameters: bool, tables: bool) -> Value {
    json!({
        "address": address,
        "application": application,
        "parameters": parameters,
        "group_addresses": tables,
    })
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_complete_download_leaves_nothing_pending() {
    let h = harness(SimulatorConfig::default()).await;
    set_belief(&h, false);
    let plan = plan(&h).await;
    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["written"], "yes");
    let node = node_at_67(&h).await;
    assert_eq!(
        node["pending_programming"],
        pending(false, false, false, false),
        "{node}"
    );
    let project = h.state.project.lock().unwrap().clone().unwrap();
    let device = project
        .devices
        .iter()
        .find(|d| d.address.map(|a| a.to_string()).as_deref() == Some("1.1.67"))
        .unwrap();
    assert!(device.commissioning.last_download.is_some());
    assert_eq!(
        h.state.command_stack.lock().unwrap().history_lengths(),
        (0, 0),
        "a download is not an undo step"
    );
    let (_, log) = send(&h.app, get("/api/log")).await;
    assert!(
        log.to_string().contains(
            "finished: address, application, parameters and group addresses marked programmed"
        ),
        "{log}"
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn verified_memory_clears_pending_parts_even_when_the_restart_is_unconfirmed() {
    let h = harness(SimulatorConfig {
        restart_unanswered: true,
        ..SimulatorConfig::default()
    })
    .await;
    set_belief(&h, false);
    let shown = plan(&h).await;
    let (status, body) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["restart"], "unconfirmed", "the warning remains visible");
    assert_eq!(
        node_at_67(&h).await["pending_programming"],
        pending(false, false, false, false)
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_partial_download_clears_only_what_it_wrote() {
    let h = harness(SimulatorConfig::default()).await;
    h.device
        .preset_property(3, PID_PROGRAM_VERSION, &[0x00, 0x83, 0x00, 0x27, 0x15]);
    set_belief(&h, false);
    let (status, plan) = send(
        &h.app,
        post(
            "/api/device-download/plan",
            json!({
                "address": "1.1.67",
                "partial": { "parameters": true, "groupAddresses": false }
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    let (status, body) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (end, _) = finish(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    let node = node_at_67(&h).await;
    assert_eq!(
        node["pending_programming"],
        pending(true, true, false, true),
        "{node}"
    );
}

#[tokio::test]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn a_download_lost_partway_marks_what_it_touched_even_when_clean() {
    let h = harness(SimulatorConfig {
        drop_connection_after: Some(400),
        ..SimulatorConfig::default()
    })
    .await;
    set_belief(&h, true);
    let plan = plan(&h).await;
    let (status, _) = start(&h, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, _) = finish(&h).await;
    assert_eq!(end["written"], "partially", "{end}");
    let node = node_at_67(&h).await;
    assert_eq!(
        node["pending_programming"],
        pending(false, true, true, true),
        "the address was not written: {node}"
    );

    // Nothing written: nothing changes.
    let early = harness(SimulatorConfig {
        drop_connection_after: Some(12),
        ..SimulatorConfig::default()
    })
    .await;
    set_belief(&early, true);
    let plan = self::plan(&early).await;
    let (status, _) = start(&early, &plan["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::OK);
    let (end, _) = finish(&early).await;
    assert_eq!(end["written"], "no", "{end}");
    let node = node_at_67(&early).await;
    assert_eq!(
        node["pending_programming"],
        pending(false, false, false, false),
        "{node}"
    );
}
